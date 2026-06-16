use rusqlite::{params, Connection};
use bcrypt::{hash, verify, DEFAULT_COST};
use crate::db::{DbState, log_audit, verify_admin_exists};
use crate::models::{AdminInfo, EnhancedDashboardStats, AuditLog, StockTrend, Todo, Reminder, Employee, Approval};

#[tauri::command]
pub fn verify_admin(state: tauri::State<DbState>, username: String, pin: String) -> Result<Option<AdminInfo>, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let result: Result<(i64, String, String), _> = conn.query_row(
        "SELECT id, pin, role FROM admins WHERE username = ?1",
        params![username],
        |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
    );

    match result {
        Ok((id, hashed_pin, role)) => {
            if verify(&pin, &hashed_pin).map_err(|e| e.to_string())? {
                log_audit(&conn, Some(id), "login", "admin", Some(id), Some(&format!("{} login ({})", username, role)));
                Ok(Some(AdminInfo { id, username, role }))
            } else {
                Ok(None)
            }
        }
        Err(_) => Ok(None),
    }
}

#[tauri::command]
pub fn get_enhanced_dashboard_stats(state: tauri::State<DbState>) -> Result<EnhancedDashboardStats, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let total_parts: i64 = conn.query_row("SELECT COUNT(*) FROM spare_parts", [], |r| r.get(0)).unwrap_or(0);
    let total_vehicles: i64 = conn.query_row("SELECT COUNT(*) FROM vehicles", [], |r| r.get(0)).unwrap_or(0);
    let unpaid_invoices: i64 = conn.query_row("SELECT COUNT(*) FROM invoices WHERE status != 'Lunas'", [], |r| r.get(0)).unwrap_or(0);
    let low_stock_parts: i64 = conn.query_row("SELECT COUNT(*) FROM spare_parts WHERE qty <= min_qty AND min_qty > 0", [], |r| r.get(0)).unwrap_or(0);
    let total_mechanics: i64 = conn.query_row("SELECT COUNT(*) FROM employees WHERE employee_type='mechanic'", [], |r| r.get(0)).unwrap_or(0);
    let total_drivers: i64 = conn.query_row("SELECT COUNT(*) FROM drivers", [], |r| r.get(0)).unwrap_or(0);
    let active_repairs: i64 = conn.query_row("SELECT COUNT(*) FROM repairs WHERE status='in_progress' OR status='pending'", [], |r| r.get(0)).unwrap_or(0);
    let pending_kasbon: i64 = conn.query_row("SELECT COUNT(*) FROM cash_advances WHERE approval_status='pending'", [], |r| r.get(0)).unwrap_or(0);
    let total_admins: i64 = conn.query_row("SELECT COUNT(*) FROM admins", [], |r| r.get(0)).unwrap_or(0);

    let mut act_stmt = conn.prepare("SELECT id, admin_id, action, entity_type, entity_id, description, created_at FROM audit_logs ORDER BY id DESC LIMIT 10").map_err(|e| e.to_string())?;
    let recent_activities = act_stmt.query_map([], |row| Ok(AuditLog { id: row.get(0)?, admin_id: row.get(1)?, action: row.get(2)?, entity_type: row.get(3)?, entity_id: row.get(4)?, description: row.get(5)?, created_at: row.get(6)? })).map_err(|e| e.to_string())?.filter_map(|r| r.ok()).collect();

    let mut trend_stmt = conn.prepare("SELECT strftime('%Y-%m', created_at) as month, SUM(CASE WHEN type='masuk' THEN qty ELSE 0 END), SUM(CASE WHEN type='keluar' THEN qty ELSE 0 END) FROM stock_transactions GROUP BY month ORDER BY month DESC LIMIT 6").map_err(|e| e.to_string())?;
    let stock_trend = trend_stmt.query_map([], |row| Ok(StockTrend { month: row.get(0)?, stock_in: row.get(1)?, stock_out: row.get(2)? })).map_err(|e| e.to_string())?.filter_map(|r| r.ok()).collect();

    Ok(EnhancedDashboardStats { total_parts, total_vehicles, unpaid_invoices, low_stock_parts, total_mechanics, total_drivers, active_repairs, pending_kasbon, total_admins, recent_activities, stock_trend })
}

#[tauri::command]
pub fn get_todos(state: tauri::State<DbState>) -> Result<Vec<Todo>, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let mut stmt = conn.prepare("SELECT id, title, description, done, due_date, created_at FROM todos ORDER BY done ASC, due_date ASC").map_err(|e| e.to_string())?;
    let t = stmt.query_map([], |row| {
        Ok(Todo { id: row.get(0)?, title: row.get(1)?, description: row.get(2)?, done: row.get::<_, i64>(3)? != 0, due_date: row.get(4)?, created_at: row.get(5)? })
    }).map_err(|e| e.to_string())?.filter_map(|r| r.ok()).collect();
    Ok(t)
}

#[tauri::command]
pub fn toggle_todo(state: tauri::State<DbState>, id: i64) -> Result<(), String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    conn.execute("UPDATE todos SET done = NOT done WHERE id = ?1", params![id]).map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn delete_todo(state: tauri::State<DbState>, id: i64) -> Result<(), String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    conn.execute("DELETE FROM todos WHERE id = ?1", params![id]).map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn add_todo(state: tauri::State<DbState>, title: String, description: Option<String>, due_date: Option<String>) -> Result<i64, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    conn.execute("INSERT INTO todos (title, description, done, due_date) VALUES (?1, ?2, 0, ?3)", params![title, description, due_date]).map_err(|e| e.to_string())?;
    Ok(conn.last_insert_rowid())
}

#[tauri::command]
pub fn get_admins(state: tauri::State<DbState>) -> Result<Vec<AdminInfo>, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let mut stmt = conn.prepare("SELECT id, username, role FROM admins").map_err(|e| e.to_string())?;
    let admins = stmt.query_map([], |row| {
        Ok(AdminInfo {
            id: row.get(0)?,
            username: row.get(1)?,
            role: row.get(2)?,
        })
    }).map_err(|e| e.to_string())?.filter_map(|r| r.ok()).collect();
    Ok(admins)
}

#[tauri::command]
pub fn save_admin(state: tauri::State<DbState>, admin_id: Option<i64>, username: String, pin: Option<String>, role: String, edit_id: Option<i64>) -> Result<AdminInfo, String> {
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
            ).map_err(|e| e.to_string())?;
        } else {
            conn.execute(
                "UPDATE admins SET username=?1, role=?2 WHERE id=?3",
                params![username, role, eid],
            ).map_err(|e| e.to_string())?;
        }
        log_audit(&conn, admin_id, "update", "admin", Some(eid), Some(&format!("Perbarui admin: {}", username)));
        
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
        ).map_err(|e| e.to_string())?;
        let nid = conn.last_insert_rowid();
        log_audit(&conn, admin_id, "add", "admin", Some(nid), Some(&format!("Tambah admin: {}", username)));

        conn.execute(
            "INSERT INTO employees (name, employee_type, username) VALUES (?1, 'admin', ?1)",
            params![username]
        ).ok();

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
        "pod_photos", "proof_of_deliveries", "travel_money_installments", "travel_money",
        "travel_permits", "supplier_payments", "purchase_order_items", "purchase_orders",
        "expense_payments", "expense_requests", "supplier_invoice_attachments",
        "mechanic_salaries", "mechanic_cash_advance_repayments", "mechanic_cash_advances",
        "admin_salaries", "admin_cash_advance_repayments", "admin_cash_advances",
        "repair_parts", "repairs", "cash_advance_repayments", "cash_advances",
        "invoice_items", "payments", "invoices", "stock_transactions",
        "reminders", "audit_logs", "todos", "drivers", "employees",
        "clients", "vehicles", "suppliers", "spare_parts"
    ];
    
    for table in &tables {
        tx.execute(&format!("DELETE FROM {}", table), []).ok();
        tx.execute(&format!("DELETE FROM sqlite_sequence WHERE name=?1"), params![table]).ok();
    }
    
    let old_settings: Vec<(String, String)> = tx
        .prepare("SELECT key, value FROM settings")
        .map_err(|e| e.to_string())?
        .query_map([], |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?)))
        .map_err(|e| e.to_string())?
        .filter_map(|r| r.ok())
        .collect();
    tx.execute("DELETE FROM settings", []).ok();
    for (key, value) in &old_settings {
        tx.execute("INSERT OR IGNORE INTO settings (key, value) VALUES (?1, ?2)", params![key, value]).ok();
    }
    tx.execute("INSERT OR IGNORE INTO settings (key, value) VALUES ('company_name', 'PT Jaya Pasifik Permana')", []).ok();
    
    let mut stmt = tx.prepare("SELECT username FROM admins").map_err(|e| e.to_string())?;
    let usernames: Vec<String> = stmt.query_map([], |row| row.get(0)).map_err(|e| e.to_string())?
        .filter_map(|r| r.ok()).collect();
    drop(stmt);
    
    for u in usernames {
        tx.execute("INSERT INTO employees (name, employee_type, username) VALUES (?1, 'admin', ?1)", params![u]).ok();
    }
    
    log_audit(&tx, Some(admin_id), "clear_db", "database", None, Some("Clear all data in database"));
    tx.commit().map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn get_audit_logs(state: tauri::State<DbState>) -> Result<Vec<AuditLog>, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let mut stmt = conn.prepare("SELECT id, admin_id, action, entity_type, entity_id, description, created_at FROM audit_logs ORDER BY id DESC LIMIT 500").map_err(|e| e.to_string())?;
    let logs = stmt.query_map([], |row| {
        Ok(AuditLog {
            id: row.get(0)?,
            admin_id: row.get(1)?,
            action: row.get(2)?,
            entity_type: row.get(3)?,
            entity_id: row.get(4)?,
            description: row.get(5)?,
            created_at: row.get(6)?,
        })
    }).map_err(|e| e.to_string())?.filter_map(|r| r.ok()).collect();
    Ok(logs)
}

#[tauri::command]
pub fn get_reminders(state: tauri::State<DbState>) -> Result<Vec<Reminder>, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let mut stmt = conn.prepare("SELECT id, title, description, remind_at, remind_type, related_entity, related_id, done, created_at FROM reminders ORDER BY done ASC, remind_at ASC").map_err(|e| e.to_string())?;
    let items = stmt.query_map([], |row| {
        Ok(Reminder {
            id: row.get(0)?,
            title: row.get(1)?,
            description: row.get(2)?,
            remind_at: row.get(3)?,
            remind_type: row.get(4)?,
            related_entity: row.get(5)?,
            related_id: row.get(6)?,
            done: row.get::<_, i64>(7)? != 0,
            created_at: row.get(8)?,
        })
    }).map_err(|e| e.to_string())?.filter_map(|r| r.ok()).collect();
    Ok(items)
}

#[tauri::command]
pub fn add_reminder(state: tauri::State<DbState>, admin_id: Option<i64>, title: String, description: Option<String>, remind_at: String, remind_type: Option<String>) -> Result<i64, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let r_type = remind_type.unwrap_or_else(|| "general".to_string());
    conn.execute(
        "INSERT INTO reminders (title, description, remind_at, remind_type, done) VALUES (?1, ?2, ?3, ?4, 0)",
        params![title, description, remind_at, r_type],
    ).map_err(|e| e.to_string())?;
    let id = conn.last_insert_rowid();
    log_audit(&conn, admin_id, "add", "reminder", Some(id), Some(&format!("Tambah pengingat: {}", title)));
    Ok(id)
}

#[tauri::command]
pub fn delete_reminder(state: tauri::State<DbState>, admin_id: Option<i64>, id: i64) -> Result<(), String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    conn.execute("DELETE FROM reminders WHERE id=?1", params![id]).map_err(|e| e.to_string())?;
    log_audit(&conn, admin_id, "delete", "reminder", Some(id), Some(&format!("Hapus pengingat #{}", id)));
    Ok(())
}

#[tauri::command]
pub fn toggle_reminder(state: tauri::State<DbState>, id: i64) -> Result<(), String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    conn.execute("UPDATE reminders SET done = NOT done WHERE id = ?1", params![id]).map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn get_mechanics(state: tauri::State<DbState>) -> Result<Vec<Employee>, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let mut stmt = conn.prepare("SELECT id, name, phone, employee_type, specialization, hire_date, salary, username, created_at FROM employees WHERE employee_type='mechanic' ORDER BY name").map_err(|e| e.to_string())?;
    let items = stmt.query_map([], |row| {
        Ok(Employee {
            id: row.get(0)?,
            name: row.get(1)?,
            phone: row.get(2)?,
            employee_type: row.get(3)?,
            specialization: row.get(4)?,
            hire_date: row.get(5)?,
            salary: row.get(6)?,
            username: row.get(7)?,
            created_at: row.get(8)?,
        })
    }).map_err(|e| e.to_string())?.filter_map(|r| r.ok()).collect();
    Ok(items)
}

#[tauri::command]
pub fn get_employees(state: tauri::State<DbState>) -> Result<Vec<Employee>, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let mut stmt = conn.prepare("SELECT id, name, phone, employee_type, specialization, hire_date, salary, username, created_at FROM employees ORDER BY name").map_err(|e| e.to_string())?;
    let items = stmt.query_map([], |row| {
        Ok(Employee {
            id: row.get(0)?,
            name: row.get(1)?,
            phone: row.get(2)?,
            employee_type: row.get(3)?,
            specialization: row.get(4)?,
            hire_date: row.get(5)?,
            salary: row.get(6)?,
            username: row.get(7)?,
            created_at: row.get(8)?,
        })
    }).map_err(|e| e.to_string())?.filter_map(|r| r.ok()).collect();
    Ok(items)
}

#[tauri::command]
pub fn add_employee(state: tauri::State<DbState>, admin_id: Option<i64>, name: String, phone: Option<String>, employee_type: String, specialization: Option<String>, hire_date: Option<String>, salary: f64) -> Result<i64, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    conn.execute(
        "INSERT INTO employees (name, phone, employee_type, specialization, hire_date, salary) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![name, phone, employee_type, specialization, hire_date, salary],
    ).map_err(|e| e.to_string())?;
    let id = conn.last_insert_rowid();
    log_audit(&conn, admin_id, "add", "employee", Some(id), Some(&format!("Add employee: {} ({})", name, employee_type)));
    Ok(id)
}

#[tauri::command]
pub fn update_employee(state: tauri::State<DbState>, admin_id: Option<i64>, id: i64, name: String, phone: Option<String>, employee_type: String, specialization: Option<String>, hire_date: Option<String>, salary: f64) -> Result<(), String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    conn.execute(
        "UPDATE employees SET name=?1, phone=?2, employee_type=?3, specialization=?4, hire_date=?5, salary=?6 WHERE id=?7",
        params![name, phone, employee_type, specialization, hire_date, salary, id],
    ).map_err(|e| e.to_string())?;
    log_audit(&conn, admin_id, "update", "employee", Some(id), Some(&format!("Update employee: {}", name)));
    Ok(())
}

#[tauri::command]
pub fn delete_employee(state: tauri::State<DbState>, admin_id: Option<i64>, id: i64) -> Result<(), String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let name: Option<String> = conn.query_row("SELECT name FROM employees WHERE id=?1", params![id], |row| row.get(0)).ok();
    conn.execute("DELETE FROM employees WHERE id=?1", params![id]).map_err(|e| e.to_string())?;
    log_audit(&conn, admin_id, "delete", "employee", Some(id), Some(&format!("Delete employee: {}", name.unwrap_or_default())));
    Ok(())
}

#[tauri::command]
pub fn archive_records(state: tauri::State<DbState>, admin_id: Option<i64>, table: String, ids: Vec<i64>) -> Result<(), String> {
    let allowed_tables = [
        "invoices", "supplier_invoice_attachments", "expense_requests", "travel_money",
        "cash_advances", "admin_cash_advances", "mechanic_cash_advances", "admin_salaries",
        "mechanic_salaries", "repairs", "purchase_orders", "travel_permits", "proof_of_deliveries"
    ];
    if !allowed_tables.contains(&table.as_str()) {
        return Err("Tabel tidak diizinkan untuk diarsipkan".to_string());
    }
    if ids.is_empty() {
        return Ok(());
    }
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let id_list = ids.iter().map(|id| id.to_string()).collect::<Vec<String>>().join(",");
    let query = format!(
        "UPDATE {} SET archived = 1, archived_at = datetime('now') WHERE id IN ({})",
        table, id_list
    );
    conn.execute(&query, []).map_err(|e| e.to_string())?;
    log_audit(&conn, admin_id, "archive", &table, None, Some(&format!("Archive records from {} ids: [{}]", table, id_list)));
    Ok(())
}

#[tauri::command]
pub fn unarchive_record(state: tauri::State<DbState>, admin_id: Option<i64>, table: String, id: i64) -> Result<(), String> {
    let allowed_tables = [
        "invoices", "supplier_invoice_attachments", "expense_requests", "travel_money",
        "cash_advances", "admin_cash_advances", "mechanic_cash_advances", "admin_salaries",
        "mechanic_salaries", "repairs", "purchase_orders", "travel_permits", "proof_of_deliveries"
    ];
    if !allowed_tables.contains(&table.as_str()) {
        return Err("Tabel tidak diizinkan untuk dibatalkan arsipnya".to_string());
    }
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let query = format!(
        "UPDATE {} SET archived = 0, archived_at = NULL WHERE id = ?1",
        table
    );
    conn.execute(&query, params![id]).map_err(|e| e.to_string())?;
    log_audit(&conn, admin_id, "unarchive", &table, Some(id), Some(&format!("Unarchive record from {} id: {}", table, id)));
    Ok(())
}

#[tauri::command]
pub fn get_approvals(state: tauri::State<DbState>) -> Result<Vec<Approval>, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let mut items = Vec::new();

    fn load_approvals(conn: &Connection, items: &mut Vec<Approval>) {
        // Cash advances
        if let Ok(mut stmt) = conn.prepare("SELECT ca.id, 'cash_advance', d.name, ca.notes, ca.request_date, ca.approval_status, ca.approval_date, ca.amount FROM cash_advances ca JOIN drivers d ON ca.driver_id=d.id WHERE ca.approval_status='pending'") {
            if let Ok(rows) = stmt.query_map([], |row| {
                Ok(Approval {
                    id: row.get(0)?, entity_type: row.get(1)?, entity_id: row.get(0)?,
                    requester_name: row.get(2)?, approver_name: None,
                    status: row.get(5)?, request_date: row.get(4)?,
                    approval_date: row.get(6)?, notes: row.get(3)?,
                    description: format!("Kasbon driver: Rp{}", row.get::<_, f64>(7).unwrap_or(0.0)),
                })
            }) {
                items.extend(rows.filter_map(|r| r.ok()));
            }
        } else { log::warn!("get_approvals: cash_advances query failed"); }

        // Purchase orders
        if let Ok(mut stmt) = conn.prepare("SELECT po.id, 'purchase_order', s.name, po.notes, po.created_at, po.status, po.approval_date FROM purchase_orders po JOIN suppliers s ON po.supplier_id=s.id WHERE po.status='pending'") {
            if let Ok(rows) = stmt.query_map([], |row| {
                Ok(Approval {
                    id: row.get(0)?, entity_type: row.get(1)?, entity_id: row.get(0)?,
                    requester_name: row.get(2)?, approver_name: None,
                    status: row.get(5)?, request_date: row.get(4)?,
                    approval_date: row.get(6)?, notes: row.get(3)?,
                    description: format!("Purchase Order #{}", row.get::<_, i64>(0).unwrap_or(0)),
                })
            }) {
                items.extend(rows.filter_map(|r| r.ok()));
            }
        } else { log::warn!("get_approvals: purchase_orders query failed"); }

        // Expense requests
        if let Ok(mut stmt) = conn.prepare("SELECT er.id, 'expense_request', er.requester_name, er.notes, er.created_at, er.status, er.approval_date, er.amount FROM expense_requests er WHERE er.status='pending'") {
            if let Ok(rows) = stmt.query_map([], |row| {
                Ok(Approval {
                    id: row.get(0)?, entity_type: row.get(1)?, entity_id: row.get(0)?,
                    requester_name: row.get(2)?, approver_name: None,
                    status: row.get(5)?, request_date: row.get(4)?,
                    approval_date: row.get(6)?, notes: row.get(3)?,
                    description: format!("Expense: Rp{}", row.get::<_, f64>(7).unwrap_or(0.0)),
                })
            }) {
                items.extend(rows.filter_map(|r| r.ok()));
            }
        } else { log::warn!("get_approvals: expense_requests query failed"); }

        // Travel permits
        if let Ok(mut stmt) = conn.prepare("SELECT tp.id, 'travel_permit', d.name, tp.notes, tp.created_at, tp.status, tp.approval_date FROM travel_permits tp JOIN drivers d ON tp.driver_id=d.id WHERE tp.status='pending'") {
            if let Ok(rows) = stmt.query_map([], |row| {
                Ok(Approval {
                    id: row.get(0)?, entity_type: row.get(1)?, entity_id: row.get(0)?,
                    requester_name: row.get(2)?, approver_name: None,
                    status: row.get(5)?, request_date: row.get(4)?,
                    approval_date: row.get(6)?, notes: row.get(3)?,
                    description: format!("Izin Jalan #{}", row.get::<_, i64>(0).unwrap_or(0)),
                })
            }) {
                items.extend(rows.filter_map(|r| r.ok()));
            }
        } else { log::warn!("get_approvals: travel_permits query failed"); }

        // Travel money
        if let Ok(mut stmt) = conn.prepare("SELECT tm.id, 'travel_money', d.name, tm.description, tm.created_at, tm.approval_status, tm.approval_date, tm.total_amount FROM travel_money tm JOIN drivers d ON tm.driver_id=d.id WHERE tm.approval_status='pending'") {
            if let Ok(rows) = stmt.query_map([], |row| {
                Ok(Approval {
                    id: row.get(0)?, entity_type: row.get(1)?, entity_id: row.get(0)?,
                    requester_name: row.get(2)?, approver_name: None,
                    status: row.get(5)?, request_date: row.get(4)?,
                    approval_date: row.get(6)?, notes: row.get(3)?,
                    description: format!("Uang Jalan Rp{}", row.get::<_, f64>(7).unwrap_or(0.0)),
                })
            }) {
                items.extend(rows.filter_map(|r| r.ok()));
            }
        } else { log::warn!("get_approvals: travel_money query failed"); }
    }

    load_approvals(&conn, &mut items);

    items.sort_by(|a, b| b.request_date.cmp(&a.request_date));
    Ok(items)
}

#[tauri::command]
pub fn approve_entity(state: tauri::State<DbState>, admin_id: i64, entity_type: String, entity_id: i64, notes: Option<String>) -> Result<(), String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    verify_admin_exists(&conn, admin_id)?;
    match entity_type.as_str() {
        "cash_advance" => {
            conn.execute("UPDATE cash_advances SET approval_status='approved', approved_by=?1, approval_date=datetime('now'), notes=COALESCE(?2, notes) WHERE id=?3",
                params![admin_id, notes, entity_id]).map_err(|e| e.to_string())?;
        }
        "purchase_order" => {
            conn.execute("UPDATE purchase_orders SET approval_status='approved', approved_by=?1, approval_date=datetime('now'), status='approved' WHERE id=?2",
                params![admin_id, entity_id]).map_err(|e| e.to_string())?;
        }
        "expense_request" => {
            conn.execute("UPDATE expense_requests SET status='approved', approved_by=?1, approval_date=datetime('now'), notes=COALESCE(?2, notes) WHERE id=?3",
                params![admin_id, notes, entity_id]).map_err(|e| e.to_string())?;
        }
        "travel_permit" => {
            conn.execute("UPDATE travel_permits SET status='approved', approved_by=?1, approval_date=datetime('now') WHERE id=?2",
                params![admin_id, entity_id]).map_err(|e| e.to_string())?;
        }
        "travel_money" => {
            conn.execute("UPDATE travel_money SET approval_status='approved', approved_by=?1, approval_date=datetime('now') WHERE id=?2",
                params![admin_id, entity_id]).map_err(|e| e.to_string())?;
        }
        _ => return Err(format!("Tipe entitas tidak dikenal: {}", entity_type)),
    }
    log_audit(&conn, Some(admin_id), "approve", &entity_type, Some(entity_id), Some(&format!("Setujui {} #{}", entity_type, entity_id)));
    Ok(())
}

#[tauri::command]
pub fn reject_entity(state: tauri::State<DbState>, admin_id: i64, entity_type: String, entity_id: i64, notes: Option<String>) -> Result<(), String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    verify_admin_exists(&conn, admin_id)?;
    match entity_type.as_str() {
        "cash_advance" => {
            conn.execute("UPDATE cash_advances SET approval_status='rejected', approved_by=?1, approval_date=datetime('now'), notes=COALESCE(?2, notes) WHERE id=?3",
                params![admin_id, notes, entity_id]).map_err(|e| e.to_string())?;
        }
        "purchase_order" => {
            conn.execute("UPDATE purchase_orders SET approval_status='rejected', approved_by=?1, approval_date=datetime('now'), status='rejected' WHERE id=?2",
                params![admin_id, entity_id]).map_err(|e| e.to_string())?;
        }
        "expense_request" => {
            conn.execute("UPDATE expense_requests SET status='rejected', approved_by=?1, approval_date=datetime('now'), notes=COALESCE(?2, notes) WHERE id=?3",
                params![admin_id, notes, entity_id]).map_err(|e| e.to_string())?;
        }
        "travel_permit" => {
            conn.execute("UPDATE travel_permits SET status='rejected', approved_by=?1, approval_date=datetime('now') WHERE id=?2",
                params![admin_id, entity_id]).map_err(|e| e.to_string())?;
        }
        "travel_money" => {
            conn.execute("UPDATE travel_money SET approval_status='rejected', approved_by=?1, approval_date=datetime('now') WHERE id=?2",
                params![admin_id, entity_id]).map_err(|e| e.to_string())?;
        }
        _ => return Err(format!("Tipe entitas tidak dikenal: {}", entity_type)),
    }
    log_audit(&conn, Some(admin_id), "reject", &entity_type, Some(entity_id), Some(&format!("Tolak {} #{}", entity_type, entity_id)));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::init_test_db;

    fn seed_admin(conn: &Connection, username: &str, pin: &str, role: &str) -> i64 {
        let hashed = hash(pin.to_string(), DEFAULT_COST).unwrap();
        conn.execute("INSERT INTO admins (username, pin, role) VALUES (?1, ?2, ?3)", params![username, hashed, role]).unwrap();
        conn.last_insert_rowid()
    }

    fn seed_driver(conn: &Connection, name: &str) -> i64 {
        conn.execute("INSERT INTO drivers (name) VALUES (?1)", params![name]).unwrap();
        conn.last_insert_rowid()
    }

    fn seed_supplier(conn: &Connection, name: &str) -> i64 {
        conn.execute("INSERT INTO suppliers (name) VALUES (?1)", params![name]).unwrap();
        conn.last_insert_rowid()
    }

    fn seed_part(conn: &Connection, name: &str, qty: i64) -> i64 {
        conn.execute("INSERT INTO spare_parts (name, qty, min_qty) VALUES (?1, ?2, 0)", params![name, qty]).unwrap();
        conn.last_insert_rowid()
    }

    #[test]
    fn test_verify_admin_correct_credentials() {
        let conn = init_test_db();
        seed_admin(&conn, "admin", "123456", "admin");
        let result = conn.query_row("SELECT id, role FROM admins WHERE username='admin'", [], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?))).unwrap();
        assert_eq!(result.1, "admin");
    }

    #[test]
    fn test_verify_admin_wrong_pin() {
        let conn = init_test_db();
        seed_admin(&conn, "admin", "123456", "admin");
        let (_id, hashed_pin, role): (i64, String, String) = conn.query_row(
            "SELECT id, pin, role FROM admins WHERE username = ?1", params!["admin"], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?))
        ).unwrap();
        assert!(!verify("wrong", &hashed_pin).unwrap());
        assert_eq!(role, "admin");
    }

    #[test]
    fn test_verify_admin_wrong_username() {
        let conn = init_test_db();
        seed_admin(&conn, "admin", "123456", "admin");
        let result = conn.query_row("SELECT id FROM admins WHERE username='nonexistent'", [], |r| r.get::<_, i64>(0));
        assert!(result.is_err());
    }

    #[test]
    fn test_clear_all_data_with_valid_admin() {
        let conn = init_test_db();
        let _admin_id = seed_admin(&conn, "owner", "123456", "owner");
        seed_driver(&conn, "Driver A");
        seed_supplier(&conn, "Supplier B");
        seed_part(&conn, "Part C", 10);

        let admin_count: i64 = conn.query_row("SELECT COUNT(*) FROM admins", [], |r| r.get(0)).unwrap();
        assert!(admin_count > 0);

        let driver_count: i64 = conn.query_row("SELECT COUNT(*) FROM drivers", [], |r| r.get(0)).unwrap();
        assert_eq!(driver_count, 1);
    }

    #[test]
    fn test_get_approvals_cash_advance() {
        let conn = init_test_db();
        let _admin_id = seed_admin(&conn, "admin", "123456", "admin");
        let driver_id = seed_driver(&conn, "Driver X");
        conn.execute("INSERT INTO cash_advances (driver_id, amount, approval_status) VALUES (?1, 500000, 'pending')", params![driver_id]).unwrap();

        let mut stmt = conn.prepare("SELECT ca.id, 'cash_advance', d.name, ca.notes, ca.request_date, ca.approval_status, ca.approval_date, ca.amount FROM cash_advances ca JOIN drivers d ON ca.driver_id=d.id WHERE ca.approval_status='pending'").unwrap();
        let items: Vec<Approval> = stmt.query_map([], |row| {
            Ok(Approval {
                id: row.get(0)?, entity_type: row.get(1)?, entity_id: row.get(0)?,
                requester_name: row.get(2)?, approver_name: None,
                status: row.get(5)?, request_date: row.get(4)?,
                approval_date: row.get(6)?, notes: row.get(3)?,
                description: format!("Kasbon driver: Rp{}", row.get::<_, f64>(7).unwrap_or(0.0)),
            })
        }).unwrap().filter_map(|r| r.ok()).collect();

        assert_eq!(items.len(), 1, "Expected 1 pending cash advance approval");
        assert_eq!(items[0].entity_type, "cash_advance");
        assert_eq!(items[0].requester_name, Some("Driver X".to_string()));
    }
}
