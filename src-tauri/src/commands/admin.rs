use rusqlite::params;
use bcrypt::{hash, verify, DEFAULT_COST};
use crate::db::{DbState, log_audit};
use crate::models::{AdminInfo, EnhancedDashboardStats, AuditLog, StockTrend, Todo, Reminder, Employee};

#[tauri::command]
pub fn login(state: tauri::State<DbState>, username: String, pin: String) -> Result<AdminInfo, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let (id, hashed_pin, role): (i64, String, String) = conn.query_row(
        "SELECT id, pin, role FROM admins WHERE username = ?1",
        params![username],
        |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
    ).map_err(|_| "Username tidak ditemukan".to_string())?;

    if verify(&pin, &hashed_pin).map_err(|e| e.to_string())? {
        log_audit(&conn, Some(id), "login", "admin", Some(id), Some(&format!("Admin {} login", username)));
        Ok(AdminInfo { id, username, role })
    } else {
        Err("PIN salah".to_string())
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
    let active_repairs: i64 = conn.query_row("SELECT COUNT(*) FROM repairs WHERE status='in_progress' OR status='in_progress'", [], |r| r.get(0)).unwrap_or(0);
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
        log_audit(&conn, admin_id, "update", "admin", Some(eid), Some(&format!("Update admin: {}", username)));
        
        conn.execute(
            "UPDATE employees SET name=?1, username=?1 WHERE username=(SELECT username FROM admins WHERE id=?2)",
            params![username, eid]
        ).ok();

        eid
    } else {
        let h_pin = hashed_pin.ok_or_else(|| "PIN is required for new admin".to_string())?;
        conn.execute(
            "INSERT INTO admins (username, pin, role) VALUES (?1, ?2, ?3)",
            params![username, h_pin, role],
        ).map_err(|e| e.to_string())?;
        let nid = conn.last_insert_rowid();
        log_audit(&conn, admin_id, "add", "admin", Some(nid), Some(&format!("Add admin: {}", username)));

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
    let tx = conn.transaction().map_err(|e| e.to_string())?;
    
    let tables = [
        "spare_parts", "suppliers", "vehicles", "clients", "invoices", "invoice_items",
        "payments", "todos", "stock_transactions", "drivers", "repairs", "repair_parts",
        "cash_advances", "cash_advance_repayments", "audit_logs", "purchase_orders",
        "purchase_order_items", "reminders", "expense_requests", "expense_payments",
        "supplier_invoice_attachments", "travel_permits", "travel_money", "travel_money_installments",
        "supplier_payments", "proof_of_deliveries", "pod_photos", "employees",
        "admin_cash_advances", "admin_cash_advance_repayments", "mechanic_cash_advances",
        "mechanic_cash_advance_repayments", "admin_salaries", "mechanic_salaries", "settings"
    ];
    
    for table in &tables {
        tx.execute(&format!("DELETE FROM {}", table), []).ok();
        tx.execute(&format!("DELETE FROM sqlite_sequence WHERE name=?1"), params![table]).ok();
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
    let mut stmt = conn.prepare("SELECT id, admin_id, action, entity_type, entity_id, description, created_at FROM audit_logs ORDER BY id DESC").map_err(|e| e.to_string())?;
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
    log_audit(&conn, admin_id, "add", "reminder", Some(id), Some(&format!("Add reminder: {}", title)));
    Ok(id)
}

#[tauri::command]
pub fn delete_reminder(state: tauri::State<DbState>, admin_id: Option<i64>, id: i64) -> Result<(), String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    conn.execute("DELETE FROM reminders WHERE id=?1", params![id]).map_err(|e| e.to_string())?;
    log_audit(&conn, admin_id, "delete", "reminder", Some(id), Some(&format!("Delete reminder #{}", id)));
    Ok(())
}

#[tauri::command]
pub fn toggle_reminder(state: tauri::State<DbState>, id: i64) -> Result<(), String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    conn.execute("UPDATE reminders SET done = NOT done WHERE id = ?1", params![id]).map_err(|e| e.to_string())?;
    Ok(())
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
        return Err("Table not allowed for archiving".to_string());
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
        return Err("Table not allowed for unarchiving".to_string());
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
