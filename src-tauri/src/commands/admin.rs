use crate::constants::{
    CA_APPROVED, CA_PENDING, CA_REJECTED, CA_SETTLED, ER_APPROVED, ER_PENDING, ER_REJECTED,
    INVOICE_LUNAS, PO_APPROVAL_PENDING, PO_APPROVAL_REJECTED, PO_APPROVED, PO_PENDING,
    REPAIR_IN_PROGRESS, TM_APPROVAL_PENDING, TM_APPROVAL_REJECTED, TM_APPROVED, TP_APPROVED,
    TP_PENDING, TP_REJECTED,
};
use crate::db::{
    archive_audit_logs, log_audit, perform_auto_backup, run_analyze, run_vacuum,
    verify_admin_exists, DataDirState, DbState,
};
use crate::models::{
    AdminInfo, Approval, AuditLog, Employee, EnhancedDashboardStats, StockTrend, Todo, VehicleExpiry,
};
use bcrypt::{hash, verify, DEFAULT_COST};
use rusqlite::{params, Connection, Error as RusqliteError};

#[tauri::command]
pub fn verify_admin(
    state: tauri::State<DbState>,
    username: String,
    pin: String,
) -> Result<Option<AdminInfo>, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let result: Result<(i64, String, String), _> = conn.query_row(
        "SELECT id, pin, role FROM admins WHERE username = ?1",
        params![username],
        |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
    );

    match result {
        Ok((id, hashed_pin, role)) => {
            if verify(&pin, &hashed_pin).map_err(|e| e.to_string())? {
                log_audit(
                    &conn,
                    Some(id),
                    "login",
                    "admin",
                    Some(id),
                    Some(&format!("{username} login ({role})")),
                );
                Ok(Some(AdminInfo { id, username, role }))
            } else {
                Ok(None)
            }
        }
        Err(RusqliteError::QueryReturnedNoRows) => Ok(None),
        Err(e) => Err(e.to_string()),
    }
}

#[tauri::command]
pub fn get_enhanced_dashboard_stats(
    state: tauri::State<DbState>,
    requester_id: i64,
) -> Result<EnhancedDashboardStats, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let role: String = conn
        .query_row(
            "SELECT role FROM admins WHERE id=?1",
            params![requester_id],
            |r| r.get(0),
        )
        .unwrap_or_else(|_| "admin".to_string());

    let total_parts: i64 = conn
        .query_row("SELECT COUNT(*) FROM spare_parts", [], |r| r.get(0))
        .unwrap_or(0);
    let total_vehicles: i64 = conn
        .query_row("SELECT COUNT(*) FROM vehicles", [], |r| r.get(0))
        .unwrap_or(0);
    let unpaid_invoices: i64 = conn
        .query_row(
            &format!("SELECT COUNT(*) FROM invoices WHERE status != '{INVOICE_LUNAS}'"),
            [],
            |r| r.get(0),
        )
        .unwrap_or(0);
    let low_stock_parts: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM spare_parts WHERE qty <= min_qty AND min_qty > 0",
            [],
            |r| r.get(0),
        )
        .unwrap_or(0);
    let total_mechanics: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM employees WHERE employee_type='mechanic'",
            [],
            |r| r.get(0),
        )
        .unwrap_or(0);
    let total_drivers: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM employees WHERE employee_type='driver'",
            [],
            |r| r.get(0),
        )
        .unwrap_or(0);
    let active_repairs: i64 = conn
        .query_row(
            &format!("SELECT COUNT(*) FROM repairs WHERE status='{REPAIR_IN_PROGRESS}'"),
            [],
            |r| r.get(0),
        )
        .unwrap_or(0);

    let mut kasbon_filter = "";
    if role != "owner" {
        kasbon_filter =
            " AND employee_id NOT IN (SELECT id FROM employees WHERE employee_type='admin')";
    }
    let pending_kasbon: i64 = conn
        .query_row(
            &format!(
                "SELECT COUNT(*) FROM cash_advances WHERE approval_status='{CA_PENDING}'{kasbon_filter}"
            ),
            [],
            |r| r.get(0),
        )
        .unwrap_or(0);

    let total_admins: i64 = conn
        .query_row("SELECT COUNT(*) FROM admins", [], |r| r.get(0))
        .unwrap_or(0);

    let mut act_stmt = conn.prepare("SELECT id, admin_id, action, entity_type, entity_id, description, created_at FROM audit_logs ORDER BY id DESC LIMIT 10").map_err(|e| e.to_string())?;
    let recent_activities = act_stmt
        .query_map([], |row| {
            Ok(AuditLog {
                id: row.get(0)?,
                admin_id: row.get(1)?,
                action: row.get(2)?,
                entity_type: row.get(3)?,
                entity_id: row.get(4)?,
                description: row.get(5)?,
                created_at: row.get(6)?,
            })
        })
        .map_err(|e| e.to_string())?
        .filter_map(std::result::Result::ok)
        .collect();

    let mut trend_stmt = conn.prepare("SELECT strftime('%Y-%m', created_at) as month, SUM(CASE WHEN type='masuk' THEN qty ELSE 0 END), SUM(CASE WHEN type='keluar' THEN qty ELSE 0 END) FROM stock_transactions GROUP BY month ORDER BY month DESC LIMIT 6").map_err(|e| e.to_string())?;
    let stock_trend = trend_stmt
        .query_map([], |row| {
            Ok(StockTrend {
                month: row.get(0)?,
                stock_in: row.get(1)?,
                stock_out: row.get(2)?,
            })
        })
        .map_err(|e| e.to_string())?
        .filter_map(std::result::Result::ok)
        .collect();

    let mut stmt = conn.prepare("SELECT id, plate, stnk_expiry FROM vehicles WHERE stnk_expiry IS NOT NULL AND julianday(stnk_expiry) - julianday('now') <= 30").map_err(|e| e.to_string())?;
    let upcoming_stnk = stmt
        .query_map([], |row| {
            Ok(VehicleExpiry {
                vehicle_id: row.get(0)?,
                plate: row.get(1)?,
                expiry_date: row.get(2)?,
                expiry_type: "STNK".to_string(),
            })
        })
        .map_err(|e| e.to_string())?
        .filter_map(std::result::Result::ok)
        .collect();

    let mut stmt = conn.prepare("SELECT id, plate, kir_expiry FROM vehicles WHERE kir_expiry IS NOT NULL AND julianday(kir_expiry) - julianday('now') <= 30").map_err(|e| e.to_string())?;
    let upcoming_kir = stmt
        .query_map([], |row| {
            Ok(VehicleExpiry {
                vehicle_id: row.get(0)?,
                plate: row.get(1)?,
                expiry_date: row.get(2)?,
                expiry_type: "KIR".to_string(),
            })
        })
        .map_err(|e| e.to_string())?
        .filter_map(std::result::Result::ok)
        .collect();

    Ok(EnhancedDashboardStats {
        total_parts,
        total_vehicles,
        unpaid_invoices,
        low_stock_parts,
        total_mechanics,
        total_drivers,
        active_repairs,
        pending_kasbon,
        total_admins,
        recent_activities,
        stock_trend,
        upcoming_stnk,
        upcoming_kir,
    })
}

#[tauri::command]
pub fn get_todos(state: tauri::State<DbState>) -> Result<Vec<Todo>, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let mut stmt = conn.prepare("SELECT id, title, description, done, due_date, created_at FROM todos ORDER BY done ASC, due_date ASC").map_err(|e| e.to_string())?;
    let t = stmt
        .query_map([], |row| {
            Ok(Todo {
                id: row.get(0)?,
                title: row.get(1)?,
                description: row.get(2)?,
                done: row.get::<_, i64>(3)? != 0,
                due_date: row.get(4)?,
                created_at: row.get(5)?,
            })
        })
        .map_err(|e| e.to_string())?
        .filter_map(std::result::Result::ok)
        .collect();
    Ok(t)
}

#[tauri::command]
pub fn toggle_todo(state: tauri::State<DbState>, id: i64) -> Result<(), String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    conn.execute(
        "UPDATE todos SET done = NOT done WHERE id = ?1",
        params![id],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn delete_todo(state: tauri::State<DbState>, id: i64) -> Result<(), String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    conn.execute("DELETE FROM todos WHERE id = ?1", params![id])
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn add_todo(
    state: tauri::State<DbState>,
    title: String,
    description: Option<String>,
    due_date: Option<String>,
) -> Result<i64, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    conn.execute(
        "INSERT INTO todos (title, description, done, due_date) VALUES (?1, ?2, 0, ?3)",
        params![title, description, due_date],
    )
    .map_err(|e| e.to_string())?;
    Ok(conn.last_insert_rowid())
}

#[tauri::command]
pub fn get_admins(state: tauri::State<DbState>) -> Result<Vec<AdminInfo>, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let mut stmt = conn
        .prepare("SELECT id, username, role FROM admins")
        .map_err(|e| e.to_string())?;
    let admins = stmt
        .query_map([], |row| {
            Ok(AdminInfo {
                id: row.get(0)?,
                username: row.get(1)?,
                role: row.get(2)?,
            })
        })
        .map_err(|e| e.to_string())?
        .filter_map(std::result::Result::ok)
        .collect();
    Ok(admins)
}

#[tauri::command]
pub fn save_admin(
    state: tauri::State<DbState>,
    admin_id: Option<i64>,
    username: String,
    pin: Option<String>,
    role: String,
    edit_id: Option<i64>,
) -> Result<AdminInfo, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;

    let hashed_pin = if let Some(p) = pin {
        Some(hash(p, DEFAULT_COST).map_err(|e| e.to_string())?)
    } else {
        None
    };

    let id = if let Some(eid) = edit_id {
        if let Some(h_pin) = hashed_pin {
            conn.execute(
                "UPDATE admins SET username=?1, pin=?2, role=?3 WHERE id=?4",
                params![username, h_pin, role, eid],
            )
            .map_err(|e| e.to_string())?;
        } else {
            conn.execute(
                "UPDATE admins SET username=?1, role=?2 WHERE id=?3",
                params![username, role, eid],
            )
            .map_err(|e| e.to_string())?;
        }
        log_audit(
            &conn,
            admin_id,
            "update",
            "admin",
            Some(eid),
            Some(&format!("Perbarui admin: {username}")),
        );

        conn.execute(
            "UPDATE employees SET username=?1 WHERE username=(SELECT username FROM admins WHERE id=?2)",
            params![username, eid]
        ).ok();

        eid
    } else {
        let h_pin = hashed_pin.ok_or_else(|| "PIN wajib diisi untuk admin baru".to_string())?;
        conn.execute(
            "INSERT INTO admins (username, pin, role) VALUES (?1, ?2, ?3)",
            params![username, h_pin, role],
        )
        .map_err(|e| e.to_string())?;
        let nid = conn.last_insert_rowid();
        log_audit(
            &conn,
            admin_id,
            "add",
            "admin",
            Some(nid),
            Some(&format!("Tambah admin: {username}")),
        );

        conn.execute(
            "INSERT INTO employees (name, employee_type, username) VALUES (?1, 'admin', ?1)",
            params![username],
        )
        .ok();

        nid
    };

    Ok(AdminInfo { id, username, role })
}

#[tauri::command]
pub fn clear_all_data(state: tauri::State<DbState>, admin_id: i64) -> Result<(), String> {
    let mut conn = state.0.lock().map_err(|e| e.to_string())?;
    verify_admin_exists(&conn, admin_id)?;
    let tx = conn.transaction().map_err(|e| e.to_string())?;

    let tables = [
        "pod_photos",
        "proof_of_deliveries",
        "travel_money_installments",
        "travel_money",
        "travel_permits",
        "supplier_payments",
        "purchase_order_items",
        "purchase_orders",
        "expense_payments",
        "expense_requests",
        "supplier_invoice_attachments",
        "repair_parts",
        "repairs",
        "cash_advance_repayments",
        "cash_advances",
        "invoice_items",
        "payments",
        "invoices",
        "stock_transactions",
        "reminders",
        "audit_logs",
        "todos",
        "employees",
        "clients",
        "vehicles",
        "suppliers",
        "spare_parts",
        "salaries",
    ];

    for table in &tables {
        tx.execute(&format!("DELETE FROM {table}"), []).ok();
        tx.execute("DELETE FROM sqlite_sequence WHERE name=?1", params![table])
            .ok();
    }

    let old_settings: Vec<(String, String)> = tx
        .prepare("SELECT key, value FROM settings")
        .map_err(|e| e.to_string())?
        .query_map([], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })
        .map_err(|e| e.to_string())?
        .filter_map(std::result::Result::ok)
        .collect();
    tx.execute("DELETE FROM settings", []).ok();
    for (key, value) in &old_settings {
        tx.execute(
            "INSERT OR IGNORE INTO settings (key, value) VALUES (?1, ?2)",
            params![key, value],
        )
        .ok();
    }
    tx.execute("INSERT OR IGNORE INTO settings (key, value) VALUES ('company_name', 'PT Jaya Pasifik Permana')", []).ok();

    let mut stmt = tx
        .prepare("SELECT username FROM admins")
        .map_err(|e| e.to_string())?;
    let usernames: Vec<String> = stmt
        .query_map([], |row| row.get(0))
        .map_err(|e| e.to_string())?
        .filter_map(std::result::Result::ok)
        .collect();
    drop(stmt);

    for u in usernames {
        tx.execute(
            "INSERT INTO employees (name, employee_type, username) VALUES (?1, 'admin', ?1)",
            params![u],
        )
        .ok();
    }

    log_audit(
        &tx,
        Some(admin_id),
        "clear_db",
        "database",
        None,
        Some("Clear all data in database"),
    );
    tx.commit().map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn delete_admin(
    state: tauri::State<DbState>,
    admin_id: i64,
    id: i64,
) -> Result<(), String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let requester_role: String = conn
        .query_row(
            "SELECT role FROM admins WHERE id=?1",
            params![admin_id],
            |r| r.get(0),
        )
        .map_err(|_| "Unauthorized".to_string())?;
    if requester_role != "owner" {
        return Err("Hanya Owner yang dapat menghapus admin".to_string());
    }
    let target_role: String = conn
        .query_row(
            "SELECT role FROM admins WHERE id=?1",
            params![id],
            |r| r.get(0),
        )
        .map_err(|_| "Admin tidak ditemukan".to_string())?;
    if target_role == "owner" {
        return Err("Tidak dapat menghapus akun Owner".to_string());
    }
    let username: String = conn
        .query_row("SELECT username FROM admins WHERE id=?1", params![id], |r| {
            r.get(0)
        })
        .map_err(|_| "Admin tidak ditemukan".to_string())?;
    conn.execute("DELETE FROM admins WHERE id=?1", params![id])
        .map_err(|e| e.to_string())?;
    conn.execute(
        "DELETE FROM employees WHERE username=?1 AND employee_type='admin'",
        params![username],
    )
    .ok();
    log_audit(
        &conn,
        Some(admin_id),
        "delete",
        "admin",
        Some(id),
        Some(&format!("Hapus admin: {username}")),
    );
    Ok(())
}

#[tauri::command]
pub fn get_audit_logs(
    state: tauri::State<DbState>,
    requester_id: i64,
) -> Result<Vec<AuditLog>, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    fetch_audit_logs(&conn, requester_id)
}

fn fetch_audit_logs(conn: &Connection, requester_id: i64) -> Result<Vec<AuditLog>, String> {
    verify_admin_exists(conn, requester_id)?;
    let requester_role = conn
        .query_row(
            "SELECT role FROM admins WHERE id = ?1",
            params![requester_id],
            |row| row.get::<_, String>(0),
        )
        .map_err(|e| e.to_string())?;
    let is_owner = requester_role.trim().eq_ignore_ascii_case("owner");

    let sql = if is_owner {
        "SELECT a.id, a.admin_id, a.action, a.entity_type, a.entity_id, a.description, a.created_at FROM audit_logs a ORDER BY a.id DESC LIMIT 500"
    } else {
        "SELECT a.id, a.admin_id, a.action, a.entity_type, a.entity_id, a.description, a.created_at FROM audit_logs a LEFT JOIN admins ad ON a.admin_id = ad.id WHERE ad.role IS NULL OR ad.role != 'owner' OR (ad.role = 'owner' AND a.action NOT IN ('login', 'logout')) ORDER BY a.id DESC LIMIT 500"
    };

    let mut stmt = conn.prepare(sql).map_err(|e| e.to_string())?;
    let logs = stmt
        .query_map([], |row| {
            Ok(AuditLog {
                id: row.get(0)?,
                admin_id: row.get(1)?,
                action: row.get(2)?,
                entity_type: row.get(3)?,
                entity_id: row.get(4)?,
                description: row.get(5)?,
                created_at: row.get(6)?,
            })
        })
        .map_err(|e| e.to_string())?
        .filter_map(std::result::Result::ok)
        .collect();
    Ok(logs)
}

#[tauri::command]
pub fn archive_old_audit_logs(
    state: tauri::State<DbState>,
    admin_id: i64,
    months: i64,
) -> Result<i64, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    verify_admin_exists(&conn, admin_id)?;
    archive_audit_logs(&conn, months)
}

#[tauri::command]
pub fn run_maintenance(
    state: tauri::State<DbState>,
    data_dir: tauri::State<DataDirState>,
    admin_id: i64,
    action: String,
) -> Result<String, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    verify_admin_exists(&conn, admin_id)?;
    match action.as_str() {
        "vacuum" => {
            run_vacuum(&conn).map_err(|e| e)?;
            Ok("vacuum completed".to_string())
        }
        "analyze" => {
            run_analyze(&conn).map_err(|e| e)?;
            Ok("analyze completed".to_string())
        }
        "backup" => {
            perform_auto_backup(&data_dir.0).map_err(|e| e)?;
            Ok("backup completed".to_string())
        }
        _ => Err("Unknown maintenance action".to_string()),
    }
}

#[tauri::command]
pub fn get_mechanics(state: tauri::State<DbState>) -> Result<Vec<Employee>, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let mut stmt = conn.prepare("SELECT id, name, phone, employee_type, specialization, hire_date, salary, username, license_number, vehicle_id, ktp_path, sim_path, created_at FROM employees WHERE employee_type='mechanic' ORDER BY name").map_err(|e| e.to_string())?;
    let items = stmt
        .query_map([], |row| {
            Ok(Employee {
                id: row.get(0)?,
                name: row.get(1)?,
                phone: row.get(2)?,
                employee_type: row.get(3)?,
                specialization: row.get(4)?,
                hire_date: row.get(5)?,
                salary: row.get(6)?,
                username: row.get(7)?,
                license_number: row.get(8)?,
                vehicle_id: row.get(9)?,
                ktp_path: row.get(10)?,
                sim_path: row.get(11)?,
                created_at: row.get(12)?,
            })
        })
        .map_err(|e| e.to_string())?
        .filter_map(std::result::Result::ok)
        .collect();
    Ok(items)
}

#[tauri::command]
pub fn get_employees(state: tauri::State<DbState>) -> Result<Vec<Employee>, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let mut stmt = conn.prepare("SELECT id, name, phone, employee_type, specialization, hire_date, salary, username, license_number, vehicle_id, ktp_path, sim_path, created_at FROM employees ORDER BY name").map_err(|e| e.to_string())?;
    let items = stmt
        .query_map([], |row| {
            Ok(Employee {
                id: row.get(0)?,
                name: row.get(1)?,
                phone: row.get(2)?,
                employee_type: row.get(3)?,
                specialization: row.get(4)?,
                hire_date: row.get(5)?,
                salary: row.get(6)?,
                username: row.get(7)?,
                license_number: row.get(8)?,
                vehicle_id: row.get(9)?,
                ktp_path: row.get(10)?,
                sim_path: row.get(11)?,
                created_at: row.get(12)?,
            })
        })
        .map_err(|e| e.to_string())?
        .filter_map(std::result::Result::ok)
        .collect();
    Ok(items)
}

#[tauri::command]
pub fn add_employee(
    state: tauri::State<DbState>,
    admin_id: Option<i64>,
    name: String,
    phone: Option<String>,
    employee_type: String,
    specialization: Option<String>,
    hire_date: Option<String>,
    salary: f64,
) -> Result<i64, String> {
    if salary < 0.0 {
        return Err("Gaji tidak boleh negatif".to_string());
    }
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    conn.execute(
        "INSERT INTO employees (name, phone, employee_type, specialization, hire_date, salary) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![name, phone, employee_type, specialization, hire_date, salary],
    ).map_err(|e| e.to_string())?;
    let id = conn.last_insert_rowid();
    log_audit(
        &conn,
        admin_id,
        "add",
        "employee",
        Some(id),
        Some(&format!("Add employee: {name} ({employee_type})")),
    );
    Ok(id)
}

#[tauri::command]
pub fn update_employee(
    state: tauri::State<DbState>,
    admin_id: Option<i64>,
    id: i64,
    name: String,
    phone: Option<String>,
    employee_type: String,
    specialization: Option<String>,
    hire_date: Option<String>,
    salary: f64,
) -> Result<(), String> {
    if salary < 0.0 {
        return Err("Gaji tidak boleh negatif".to_string());
    }
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    conn.execute(
        "UPDATE employees SET name=?1, phone=?2, employee_type=?3, specialization=?4, hire_date=?5, salary=?6 WHERE id=?7",
        params![name, phone, employee_type, specialization, hire_date, salary, id],
    ).map_err(|e| e.to_string())?;
    log_audit(
        &conn,
        admin_id,
        "update",
        "employee",
        Some(id),
        Some(&format!("Update employee: {name}")),
    );
    Ok(())
}

#[tauri::command]
pub fn delete_employee(
    state: tauri::State<DbState>,
    admin_id: Option<i64>,
    id: i64,
) -> Result<(), String> {
    let mut conn = state.0.lock().map_err(|e| e.to_string())?;
    let tx = conn.transaction().map_err(|e| e.to_string())?;
    let name: String = tx
        .query_row(
            "SELECT name FROM employees WHERE id=?1",
            params![id],
            |row| row.get(0),
        )
        .map_err(|e| e.to_string())?;
    // Nullify references to avoid FK violations
    tx.execute(
        "UPDATE repairs SET mechanic_id=NULL WHERE mechanic_id=?1",
        params![id],
    )
    .ok();
    tx.execute(
        "UPDATE employees SET vehicle_id=NULL WHERE vehicle_id=?1",
        params![id],
    )
    .ok();
    tx.execute("DELETE FROM employees WHERE id=?1", params![id])
        .map_err(|e| e.to_string())?;
    log_audit(
        &tx,
        admin_id,
        "delete",
        "employee",
        Some(id),
        Some(&format!("Delete employee: {name}")),
    );
    tx.commit().map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn archive_records(
    state: tauri::State<DbState>,
    admin_id: Option<i64>,
    table: String,
    ids: Vec<i64>,
) -> Result<(), String> {
    let allowed_tables = [
        "invoices",
        "supplier_invoice_attachments",
        "expense_requests",
        "travel_money",
        "cash_advances",
        "repairs",
        "purchase_orders",
        "travel_permits",
        "proof_of_deliveries",
        "salaries",
    ];
    if !allowed_tables.contains(&table.as_str()) {
        return Err("Tabel tidak diizinkan untuk diarsipkan".to_string());
    }
    if ids.is_empty() {
        return Ok(());
    }
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let placeholders: Vec<String> = ids.iter().map(|_| "?".to_string()).collect();
    let query = format!(
        "UPDATE {} SET archived = 1, archived_at = datetime('now') WHERE id IN ({})",
        table,
        placeholders.join(",")
    );
    let params_refs: Vec<&dyn rusqlite::types::ToSql> = ids
        .iter()
        .map(|id| id as &dyn rusqlite::types::ToSql)
        .collect();
    conn.execute(&query, params_refs.as_slice())
        .map_err(|e| e.to_string())?;
    let id_list = ids
        .iter()
        .map(std::string::ToString::to_string)
        .collect::<Vec<String>>()
        .join(",");
    log_audit(
        &conn,
        admin_id,
        "archive",
        &table,
        None,
        Some(&format!("Archive records from {table} ids: [{id_list}]")),
    );
    Ok(())
}

#[tauri::command]
pub fn unarchive_record(
    state: tauri::State<DbState>,
    admin_id: Option<i64>,
    table: String,
    id: i64,
) -> Result<(), String> {
    let allowed_tables = [
        "invoices",
        "supplier_invoice_attachments",
        "expense_requests",
        "travel_money",
        "cash_advances",
        "repairs",
        "purchase_orders",
        "travel_permits",
        "proof_of_deliveries",
        "salaries",
    ];
    if !allowed_tables.contains(&table.as_str()) {
        return Err("Tabel tidak diizinkan untuk dibatalkan arsipnya".to_string());
    }
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let query = format!("UPDATE {table} SET archived = 0, archived_at = NULL WHERE id = ?1");
    conn.execute(&query, params![id])
        .map_err(|e| e.to_string())?;
    log_audit(
        &conn,
        admin_id,
        "unarchive",
        &table,
        Some(id),
        Some(&format!("Unarchive record from {table} id: {id}")),
    );
    Ok(())
}

#[tauri::command]
pub fn get_approvals(
    state: tauri::State<DbState>,
    requester_id: i64,
) -> Result<Vec<Approval>, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let role: String = conn
        .query_row(
            "SELECT role FROM admins WHERE id=?1",
            params![requester_id],
            |r| r.get(0),
        )
        .unwrap_or_else(|_| "admin".to_string());
    let mut items = Vec::new();

    // Unified Cash advances
    let mut ca_filter = "";
    if role != "owner" {
        ca_filter = " AND e.employee_type != 'admin'";
    }
    let ca_sql = format!("SELECT ca.id, 'cash_advance', e.name, ca.notes, ca.request_date, ca.approval_status, ca.approval_date, ca.amount, e.employee_type FROM cash_advances ca JOIN employees e ON ca.employee_id=e.id WHERE ca.approval_status='{CA_PENDING}'{ca_filter}");
    if let Ok(mut stmt) = conn.prepare(&ca_sql) {
        if let Ok(rows) = stmt.query_map([], |row| {
            let etype: String = row.get(8)?;
            Ok(Approval {
                id: row.get(0)?,
                entity_type: row.get(1)?,
                entity_id: row.get(0)?,
                requester_name: row.get(2)?,
                approver_name: None,
                status: row.get(5)?,
                request_date: row.get(4)?,
                approval_date: row.get(6)?,
                notes: row.get(3)?,
                description: format!(
                    "Kasbon {}: Rp{}",
                    etype,
                    row.get::<_, f64>(7).unwrap_or(0.0)
                ),
            })
        }) {
            items.extend(rows.filter_map(std::result::Result::ok));
        }
    }

    // Purchase orders
    if let Ok(mut stmt) = conn.prepare(&format!("SELECT po.id, 'purchase_order', COALESCE(s.name, 'Supplier #' || po.supplier_id), po.notes, po.created_at, po.approval_status, po.approval_date FROM purchase_orders po LEFT JOIN suppliers s ON po.supplier_id=s.id WHERE po.approval_status='{PO_APPROVAL_PENDING}'")) {
        if let Ok(rows) = stmt.query_map([], |row| {
            Ok(Approval {
                id: row.get(0)?, entity_type: row.get(1)?, entity_id: row.get(0)?,
                requester_name: row.get(2)?, approver_name: None,
                status: row.get(5)?, request_date: row.get(4)?,
                approval_date: row.get(6)?, notes: row.get(3)?,
                description: format!("Purchase Order #{}", row.get::<_, i64>(0).unwrap_or(0)),
            })
        }) {
            items.extend(rows.filter_map(std::result::Result::ok));
        }
    }

    // Expense requests
    if let Ok(mut stmt) = conn.prepare(&format!("SELECT er.id, 'expense_request', er.requester_name, er.notes, er.created_at, er.status, er.approval_date, er.amount FROM expense_requests er WHERE er.status='{ER_PENDING}'")) {
        if let Ok(rows) = stmt.query_map([], |row| {
            Ok(Approval {
                id: row.get(0)?, entity_type: row.get(1)?, entity_id: row.get(0)?,
                requester_name: row.get(2)?, approver_name: None,
                status: row.get(5)?, request_date: row.get(4)?,
                approval_date: row.get(6)?, notes: row.get(3)?,
                description: format!("Expense: Rp{}", row.get::<_, f64>(7).unwrap_or(0.0)),
            })
        }) {
            items.extend(rows.filter_map(std::result::Result::ok));
        }
    }

    // Travel permits
    if let Ok(mut stmt) = conn.prepare(&format!("SELECT tp.id, 'travel_permit', e.name, tp.notes, tp.created_at, tp.status, tp.approval_date FROM travel_permits tp JOIN employees e ON tp.driver_id=e.id WHERE tp.status='{TP_PENDING}'")) {
        if let Ok(rows) = stmt.query_map([], |row| {
            Ok(Approval {
                id: row.get(0)?, entity_type: row.get(1)?, entity_id: row.get(0)?,
                requester_name: row.get(2)?, approver_name: None,
                status: row.get(5)?, request_date: row.get(4)?,
                approval_date: row.get(6)?, notes: row.get(3)?,
                description: format!("Izin Jalan #{}", row.get::<_, i64>(0).unwrap_or(0)),
            })
        }) {
            items.extend(rows.filter_map(std::result::Result::ok));
        }
    }

    // Travel money
    if let Ok(mut stmt) = conn.prepare(&format!("SELECT tm.id, 'travel_money', e.name, tm.description, tm.created_at, tm.approval_status, tm.approval_date, tm.total_amount FROM travel_money tm JOIN employees e ON tm.driver_id=e.id WHERE tm.approval_status='{TM_APPROVAL_PENDING}'")) {
        if let Ok(rows) = stmt.query_map([], |row| {
            Ok(Approval {
                id: row.get(0)?, entity_type: row.get(1)?, entity_id: row.get(0)?,
                requester_name: row.get(2)?, approver_name: None,
                status: row.get(5)?, request_date: row.get(4)?,
                approval_date: row.get(6)?, notes: row.get(3)?,
                description: format!("Uang Jalan Rp{}", row.get::<_, f64>(7).unwrap_or(0.0)),
            })
        }) {
            items.extend(rows.filter_map(std::result::Result::ok));
        }
    }

    items.sort_by(|a, b| b.request_date.cmp(&a.request_date));
    Ok(items)
}

#[tauri::command]
pub fn approve_entity(
    state: tauri::State<DbState>,
    admin_id: i64,
    entity_type: String,
    entity_id: i64,
    notes: Option<String>,
) -> Result<(), String> {
    let mut conn = state.0.lock().map_err(|e| e.to_string())?;
    verify_admin_exists(&conn, admin_id)?;
    let tx = conn.transaction().map_err(|e| e.to_string())?;

    match entity_type.as_str() {
        "cash_advance" => {
            tx.execute(&format!("UPDATE cash_advances SET approval_status='{CA_APPROVED}', approved_by=?1, approval_date=datetime('now'), notes=COALESCE(?2, notes) WHERE id=?3"),
                params![admin_id, notes, entity_id]).map_err(|e| e.to_string())?;
        }
        "purchase_order" => {
            tx.execute(&format!("UPDATE purchase_orders SET approval_status='{PO_APPROVED}', approved_by=?1, approval_date=datetime('now') WHERE id=?2"),
                params![admin_id, entity_id]).map_err(|e| e.to_string())?;
        }
        "expense_request" => {
            tx.execute(&format!("UPDATE expense_requests SET status='{ER_APPROVED}', approved_by=?1, approval_date=datetime('now'), notes=COALESCE(?2, notes) WHERE id=?3"),
                params![admin_id, notes, entity_id]).map_err(|e| e.to_string())?;
        }
        "travel_permit" => {
            tx.execute(&format!("UPDATE travel_permits SET status='{TP_APPROVED}', approved_by=?1, approval_date=datetime('now') WHERE id=?2"),
                params![admin_id, entity_id]).map_err(|e| e.to_string())?;
        }
        "travel_money" => {
            tx.execute(&format!("UPDATE travel_money SET approval_status='{TM_APPROVED}', approved_by=?1, approval_date=datetime('now') WHERE id=?2"),
                params![admin_id, entity_id]).map_err(|e| e.to_string())?;

            // If approved, handle kasbon deduction!
            let (ca_id, ded): (Option<i64>, f64) = tx
                .query_row(
                    "SELECT cash_advance_id, kasbon_deduction FROM travel_money WHERE id=?1",
                    params![entity_id],
                    |r| Ok((r.get(0)?, r.get(1)?)),
                )
                .map_err(|e| e.to_string())?;
            if let Some(c_id) = ca_id {
                if ded > 0.0 {
                    tx.execute("INSERT INTO cash_advance_repayments (cash_advance_id, amount, notes, source, travel_money_id) VALUES (?1, ?2, 'Potongan uang jalan', 'travel_money', ?3)", params![c_id, ded, entity_id]).map_err(|e| e.to_string())?;
                    let total_repaid: f64 = tx.query_row("SELECT SUM(amount) FROM cash_advance_repayments WHERE cash_advance_id=?1", params![c_id], |r| r.get(0)).unwrap_or(0.0);
                    let disbursed: f64 = tx
                        .query_row(
                            "SELECT disbursed_amount FROM cash_advances WHERE id=?1",
                            params![c_id],
                            |r| r.get(0),
                        )
                        .unwrap_or(0.0);
                    if total_repaid >= disbursed {
                        tx.execute(
                            &format!(
                                "UPDATE cash_advances SET approval_status='{CA_SETTLED}' WHERE id=?1"
                            ),
                            params![c_id],
                        )
                        .ok();
                    }
                }
            }
        }
        _ => return Err(format!("Tipe entitas tidak dikenal: {entity_type}")),
    }
    log_audit(
        &tx,
        Some(admin_id),
        "approve",
        &entity_type,
        Some(entity_id),
        Some(&format!("Setujui {entity_type} #{entity_id}")),
    );
    tx.commit().map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn reject_entity(
    state: tauri::State<DbState>,
    admin_id: i64,
    entity_type: String,
    entity_id: i64,
    notes: Option<String>,
) -> Result<(), String> {
    let mut conn = state.0.lock().map_err(|e| e.to_string())?;
    verify_admin_exists(&conn, admin_id)?;
    let tx = conn.transaction().map_err(|e| e.to_string())?;

    match entity_type.as_str() {
        "cash_advance" => {
            tx.execute(&format!("UPDATE cash_advances SET approval_status='{CA_REJECTED}', approved_by=?1, approval_date=datetime('now'), notes=COALESCE(?2, notes) WHERE id=?3"),
                params![admin_id, notes, entity_id]).map_err(|e| e.to_string())?;
        }
        "purchase_order" => {
            tx.execute(&format!("UPDATE purchase_orders SET approval_status='{PO_APPROVAL_REJECTED}', approved_by=?1, approval_date=datetime('now'), status='{PO_PENDING}' WHERE id=?2"),
                params![admin_id, entity_id]).map_err(|e| e.to_string())?;
        }
        "expense_request" => {
            tx.execute(&format!("UPDATE expense_requests SET status='{ER_REJECTED}', approved_by=?1, approval_date=datetime('now'), notes=COALESCE(?2, notes) WHERE id=?3"),
                params![admin_id, notes, entity_id]).map_err(|e| e.to_string())?;
        }
        "travel_permit" => {
            tx.execute(&format!("UPDATE travel_permits SET status='{TP_REJECTED}', approved_by=?1, approval_date=datetime('now') WHERE id=?2"),
                params![admin_id, entity_id]).map_err(|e| e.to_string())?;
        }
        "travel_money" => {
            tx.execute(&format!("UPDATE travel_money SET approval_status='{TM_APPROVAL_REJECTED}', approved_by=?1, approval_date=datetime('now') WHERE id=?2"),
                params![admin_id, entity_id]).map_err(|e| e.to_string())?;
        }
        _ => return Err(format!("Tipe entitas tidak dikenal: {entity_type}")),
    }
    log_audit(
        &tx,
        Some(admin_id),
        "reject",
        &entity_type,
        Some(entity_id),
        Some(&format!("Tolak {entity_type} #{entity_id}")),
    );
    tx.commit().map_err(|e| e.to_string())?;
    Ok(())
}
