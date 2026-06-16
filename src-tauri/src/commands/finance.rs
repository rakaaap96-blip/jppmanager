use rusqlite::params;
use crate::db::{DbState, DataDirState, prepare_paginated, log_audit, base64_encode, validate_source_path};
use crate::models::{Invoice, CashAdvance, AdminCashAdvance, MechanicCashAdvance, MechanicKasbonBalance, CashAdvanceRepayment, AdminCashAdvanceRepayment, MechanicCashAdvanceRepayment, AdminSalary, MechanicSalary, ExpenseRequest, ExpensePayment, Supplier, Client, SupplierInvoiceAttachment, SupplierPayment, PurchaseOrder, PurchaseOrderItem};

// --- SUPPLIERS ---
#[tauri::command]
pub fn get_suppliers(state: tauri::State<DbState>) -> Result<Vec<Supplier>, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let mut stmt = conn
        .prepare("SELECT id, name, contact, address FROM suppliers ORDER BY name")
        .map_err(|e| e.to_string())?;
    let s = stmt
        .query_map([], |row| {
            Ok(Supplier {
                id: row.get(0)?,
                name: row.get(1)?,
                contact: row.get(2)?,
                address: row.get(3)?,
            })
        })
        .map_err(|e| e.to_string())?
        .filter_map(|r| r.ok())
        .collect();
    Ok(s)
}

#[tauri::command]
pub fn add_supplier(state: tauri::State<DbState>, admin_id: Option<i64>, name: String, contact: Option<String>, address: Option<String>) -> Result<i64, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    conn.execute(
        "INSERT INTO suppliers (name, contact, address) VALUES (?1, ?2, ?3)",
        params![name, contact, address],
    )
    .map_err(|e| e.to_string())?;
    let id = conn.last_insert_rowid();
    log_audit(&conn, admin_id, "add", "supplier", Some(id), Some(&format!("Menambah supplier: {}", name)));
    Ok(id)
}

#[tauri::command]
pub fn update_supplier(state: tauri::State<DbState>, admin_id: Option<i64>, id: i64, name: String, contact: Option<String>, address: Option<String>) -> Result<(), String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    conn.execute(
        "UPDATE suppliers SET name=?1, contact=?2, address=?3 WHERE id=?4",
        params![name, contact, address, id],
    )
    .map_err(|e| e.to_string())?;
    log_audit(&conn, admin_id, "update", "supplier", Some(id), Some(&format!("Mengupdate supplier: {}", name)));
    Ok(())
}

#[tauri::command]
pub fn delete_supplier(state: tauri::State<DbState>, admin_id: Option<i64>, id: i64) -> Result<(), String> {
    let mut conn = state.0.lock().map_err(|e| e.to_string())?;
    let tx = conn.transaction().map_err(|e| e.to_string())?;
    let name: Option<String> = tx.query_row("SELECT name FROM suppliers WHERE id=?1", params![id], |row| row.get(0)).ok();
    tx.execute("DELETE FROM purchase_order_items WHERE po_id IN (SELECT id FROM purchase_orders WHERE supplier_id=?1)", params![id]).map_err(|e| e.to_string())?;
    tx.execute("DELETE FROM purchase_orders WHERE supplier_id=?1", params![id]).map_err(|e| e.to_string())?;
    tx.execute("UPDATE supplier_invoice_attachments SET is_active=0 WHERE supplier_id=?1", params![id]).map_err(|e| e.to_string())?;
    tx.execute("UPDATE stock_transactions SET supplier_id=NULL WHERE supplier_id=?1", params![id]).map_err(|e| e.to_string())?;
    tx.execute("DELETE FROM suppliers WHERE id=?1", params![id]).map_err(|e| e.to_string())?;
    log_audit(&tx, admin_id, "delete", "supplier", Some(id), Some(&format!("Menghapus supplier: {}", name.unwrap_or_default())));
    tx.commit().map_err(|e| e.to_string())?;
    Ok(())
}

// --- CLIENTS ---
#[tauri::command]
pub fn get_clients(state: tauri::State<DbState>) -> Result<Vec<Client>, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let mut stmt = conn
        .prepare("SELECT id, name, contact, address FROM clients ORDER BY name")
        .map_err(|e| e.to_string())?;
    let c = stmt
        .query_map([], |row| {
            Ok(Client {
                id: row.get(0)?,
                name: row.get(1)?,
                contact: row.get(2)?,
                address: row.get(3)?,
            })
        })
        .map_err(|e| e.to_string())?
        .filter_map(|r| r.ok())
        .collect();
    Ok(c)
}

#[tauri::command]
pub fn add_client(state: tauri::State<DbState>, admin_id: Option<i64>, name: String, contact: Option<String>, address: Option<String>) -> Result<i64, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    conn.execute(
        "INSERT INTO clients (name, contact, address) VALUES (?1, ?2, ?3)",
        params![name, contact, address],
    )
    .map_err(|e| e.to_string())?;
    let id = conn.last_insert_rowid();
    log_audit(&conn, admin_id, "add", "client", Some(id), Some(&format!("Menambah client: {}", name)));
    Ok(id)
}

#[tauri::command]
pub fn update_client(state: tauri::State<DbState>, admin_id: Option<i64>, id: i64, name: String, contact: Option<String>, address: Option<String>) -> Result<(), String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    conn.execute(
        "UPDATE clients SET name=?1, contact=?2, address=?3 WHERE id=?4",
        params![name, contact, address, id],
    )
    .map_err(|e| e.to_string())?;
    log_audit(&conn, admin_id, "update", "client", Some(id), Some(&format!("Mengupdate client: {}", name)));
    Ok(())
}

#[tauri::command]
pub fn delete_client(state: tauri::State<DbState>, admin_id: Option<i64>, id: i64) -> Result<(), String> {
    let mut conn = state.0.lock().map_err(|e| e.to_string())?;
    let tx = conn.transaction().map_err(|e| e.to_string())?;
    let name: Option<String> = tx.query_row("SELECT name FROM clients WHERE id=?1", params![id], |row| row.get(0)).ok();
    tx.execute("DELETE FROM pod_photos WHERE pod_id IN (SELECT id FROM proof_of_deliveries WHERE client_id=?1)", params![id]).map_err(|e| e.to_string())?;
    tx.execute("DELETE FROM proof_of_deliveries WHERE client_id=?1", params![id]).map_err(|e| e.to_string())?;
    tx.execute("DELETE FROM payments WHERE invoice_id IN (SELECT id FROM invoices WHERE client_id=?1)", params![id]).map_err(|e| e.to_string())?;
    tx.execute("DELETE FROM invoice_items WHERE invoice_id IN (SELECT id FROM invoices WHERE client_id=?1)", params![id]).map_err(|e| e.to_string())?;
    tx.execute("DELETE FROM invoices WHERE client_id=?1", params![id]).map_err(|e| e.to_string())?;
    tx.execute("DELETE FROM clients WHERE id=?1", params![id]).map_err(|e| e.to_string())?;
    log_audit(&tx, admin_id, "delete", "client", Some(id), Some(&format!("Menghapus client: {}", name.unwrap_or_default())));
    tx.commit().map_err(|e| e.to_string())?;
    Ok(())
}

// --- INVOICES ---
#[tauri::command]
pub fn get_invoices(state: tauri::State<DbState>, limit: Option<i64>, offset: Option<i64>) -> Result<Vec<Invoice>, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let mut stmt = prepare_paginated(&conn, "SELECT id, client_id, total, paid, status, due_date, COALESCE(attached_delivery_orders, 0), created_at, archived, archived_at FROM invoices WHERE COALESCE(archived, 0) = 0 ORDER BY id DESC", limit, offset)?;
    let inv = stmt.query_map([], |row| {
        Ok(Invoice { id: row.get(0)?, client_id: row.get(1)?, total: row.get(2)?, paid: row.get(3)?, status: row.get(4)?, due_date: row.get(5)?, attached_delivery_orders: row.get(6)?, created_at: row.get(7)?, archived: row.get(8)?, archived_at: row.get(9)? })
    }).map_err(|e| e.to_string())?.filter_map(|r| r.ok()).collect();
    Ok(inv)
}

#[tauri::command]
pub fn get_archived_invoices(state: tauri::State<DbState>) -> Result<Vec<Invoice>, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let mut stmt = conn.prepare("SELECT id, client_id, total, paid, status, due_date, COALESCE(attached_delivery_orders, 0), created_at, archived, archived_at FROM invoices WHERE COALESCE(archived, 0) = 1 ORDER BY id DESC").map_err(|e| e.to_string())?;
    let items = stmt.query_map([], |row| {
        Ok(Invoice { id: row.get(0)?, client_id: row.get(1)?, total: row.get(2)?, paid: row.get(3)?, status: row.get(4)?, due_date: row.get(5)?, attached_delivery_orders: row.get(6)?, created_at: row.get(7)?, archived: row.get(8)?, archived_at: row.get(9)? })
    }).map_err(|e| e.to_string())?.filter_map(|r| r.ok()).collect();
    Ok(items)
}

#[tauri::command]
pub fn add_invoice(state: tauri::State<DbState>, admin_id: Option<i64>, client_id: i64, total: f64, due_date: Option<String>, attached_delivery_orders: Option<i64>) -> Result<i64, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    conn.execute("INSERT INTO invoices (client_id, total, paid, status, due_date, attached_delivery_orders) VALUES (?1, ?2, 0, 'Belum Lunas', ?3, COALESCE(?4, 0))", params![client_id, total, due_date, attached_delivery_orders]).map_err(|e| e.to_string())?;
    let id = conn.last_insert_rowid();
    log_audit(&conn, admin_id, "add", "invoice", Some(id), Some(&format!("Menambah invoice #{} total Rp{}", id, total)));
    Ok(id)
}

#[tauri::command]
pub fn add_payment(state: tauri::State<DbState>, admin_id: Option<i64>, invoice_id: i64, amount: f64, method: String) -> Result<(), String> {
    let mut conn = state.0.lock().map_err(|e| e.to_string())?;
    let tx = conn.transaction().map_err(|e| e.to_string())?;
    let current: f64 = tx.query_row("SELECT COALESCE(paid, 0) FROM invoices WHERE id = ?1", params![invoice_id], |row| row.get(0)).map_err(|e| e.to_string())?;
    let total: f64 = tx.query_row("SELECT total FROM invoices WHERE id = ?1", params![invoice_id], |row| row.get(0)).map_err(|e| e.to_string())?;
    if amount > (total - current) { return Err("Jumlah pembayaran melebihi sisa tagihan".into()); }
    tx.execute("INSERT INTO payments (invoice_id, amount, method) VALUES (?1, ?2, ?3)", params![invoice_id, amount, method]).map_err(|e| e.to_string())?;
    tx.execute("UPDATE invoices SET paid = paid + ?1 WHERE id = ?2", params![amount, invoice_id]).map_err(|e| e.to_string())?;
    tx.execute("UPDATE invoices SET status = CASE WHEN paid >= total THEN 'Lunas' ELSE 'Angsuran' END WHERE id = ?1", params![invoice_id]).map_err(|e| e.to_string())?;
    log_audit(&tx, admin_id, "payment", "invoice", Some(invoice_id), Some(&format!("Bayar invoice #{} Rp{}", invoice_id, amount)));
    tx.commit().map_err(|e| e.to_string())?;
    Ok(())
}

// --- CASH ADVANCES ---
#[tauri::command]
pub fn get_cash_advances(state: tauri::State<DbState>, limit: Option<i64>, offset: Option<i64>) -> Result<Vec<CashAdvance>, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let mut stmt = prepare_paginated(&conn, "SELECT ca.id, ca.driver_id, ca.amount, COALESCE((SELECT SUM(amount) FROM cash_advance_repayments WHERE cash_advance_id = ca.id), 0), ca.disbursed_amount, ca.request_date, ca.approval_status, ca.approved_by, ca.notes, ca.created_at, ca.archived, ca.archived_at FROM cash_advances ca WHERE COALESCE(ca.archived, 0) = 0 ORDER BY ca.id DESC", limit, offset)?;
    let items = stmt.query_map([], |row| {
        let amount: f64 = row.get(2)?;
        let paid: f64 = row.get(3)?;
        let disb: f64 = row.get(4)?;
        Ok(CashAdvance { id: row.get(0)?, driver_id: row.get(1)?, amount, paid_amount: paid, remaining: disb - paid, disbursed_amount: disb, request_date: row.get(5)?, approval_status: row.get(6)?, approved_by: row.get(7)?, notes: row.get(8)?, created_at: row.get(9)?, archived: row.get(10)?, archived_at: row.get(11)? })
    }).map_err(|e| e.to_string())?.filter_map(|r| r.ok()).collect();
    Ok(items)
}

#[tauri::command]
pub fn get_archived_cash_advances(state: tauri::State<DbState>) -> Result<Vec<CashAdvance>, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let mut stmt = conn.prepare("SELECT ca.id, ca.driver_id, ca.amount, COALESCE((SELECT SUM(amount) FROM cash_advance_repayments WHERE cash_advance_id = ca.id), 0), ca.disbursed_amount, ca.request_date, ca.approval_status, ca.approved_by, ca.notes, ca.created_at, ca.archived, ca.archived_at FROM cash_advances ca WHERE COALESCE(ca.archived, 0) = 1 ORDER BY ca.id DESC").map_err(|e| e.to_string())?;
    let items = stmt.query_map([], |row| {
        let amount: f64 = row.get(2)?;
        let paid: f64 = row.get(3)?;
        let disb: f64 = row.get(4)?;
        Ok(CashAdvance { id: row.get(0)?, driver_id: row.get(1)?, amount, paid_amount: paid, remaining: disb - paid, disbursed_amount: disb, request_date: row.get(5)?, approval_status: row.get(6)?, approved_by: row.get(7)?, notes: row.get(8)?, created_at: row.get(9)?, archived: row.get(10)?, archived_at: row.get(11)? })
    }).map_err(|e| e.to_string())?.filter_map(|r| r.ok()).collect();
    Ok(items)
}

#[tauri::command]
pub fn add_cash_advance(state: tauri::State<DbState>, admin_id: Option<i64>, driver_id: i64, amount: f64, notes: Option<String>) -> Result<i64, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    conn.execute("INSERT INTO cash_advances (driver_id, amount, approval_status, notes) VALUES (?1, ?2, 'pending', ?3)", params![driver_id, amount, notes]).map_err(|e| e.to_string())?;
    let id = conn.last_insert_rowid();
    log_audit(&conn, admin_id, "add", "cash_advance", Some(id), Some(&format!("Kasbon driver #{} Rp{}", driver_id, amount)));
    Ok(id)
}

#[tauri::command]
pub fn update_cash_advance(state: tauri::State<DbState>, admin_id: Option<i64>, id: i64, approval_status: String, approved_by: Option<i64>, notes: Option<String>) -> Result<(), String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    conn.execute("UPDATE cash_advances SET approval_status=?1, approved_by=?2, approval_date=datetime('now'), notes=?3 WHERE id=?4", params![approval_status, approved_by, notes, id]).map_err(|e| e.to_string())?;
    log_audit(&conn, admin_id, "update", "cash_advance", Some(id), Some(&format!("Update kasbon #{} status={}", id, approval_status)));
    Ok(())
}

#[tauri::command]
pub fn disburse_cash_advance(state: tauri::State<DbState>, admin_id: Option<i64>, id: i64, amount: f64) -> Result<(), String> {
    if amount <= 0.0 { return Err("Jumlah pencairan harus lebih dari 0".to_string()); }
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let (requested, current_disbursed): (f64, f64) = conn.query_row("SELECT amount, disbursed_amount FROM cash_advances WHERE id=?1", params![id], |r| Ok((r.get(0)?, r.get(1)?))).map_err(|e| e.to_string())?;
    if current_disbursed + amount > requested { return Err("Jumlah pencairan melebihi sisa kasbon".to_string()); }
    conn.execute("UPDATE cash_advances SET disbursed_amount = disbursed_amount + ?1, approval_status = ?2 WHERE id = ?3", params![amount, if current_disbursed + amount >= requested { "settled" } else { "paid" }, id]).map_err(|e| e.to_string())?;
    log_audit(&conn, admin_id, "disburse", "cash_advance", Some(id), Some(&format!("Cairkan kasbon #{} Rp{}", id, amount)));
    Ok(())
}

#[tauri::command]
pub fn delete_cash_advance(state: tauri::State<DbState>, admin_id: Option<i64>, id: i64) -> Result<(), String> {     
    let mut conn = state.0.lock().map_err(|e| e.to_string())?;
    let tx = conn.transaction().map_err(|e| e.to_string())?;
    tx.execute("DELETE FROM cash_advance_repayments WHERE cash_advance_id=?1", params![id]).map_err(|e| e.to_string())?;
    tx.execute("DELETE FROM cash_advances WHERE id=?1", params![id]).map_err(|e| e.to_string())?;
    log_audit(&tx, admin_id, "delete", "cash_advance", Some(id), Some(&format!("Hapus kasbon #{}", id)));    
    tx.commit().map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn add_cash_advance_repayment(state: tauri::State<DbState>, admin_id: Option<i64>, cash_advance_id: i64, amount: f64, notes: Option<String>, source: Option<String>, travel_money_id: Option<i64>) -> Result<(), String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let src = source.unwrap_or_else(|| "manual".to_string());
    conn.execute("INSERT INTO cash_advance_repayments (cash_advance_id, amount, notes, source, travel_money_id) VALUES (?1, ?2, ?3, ?4, ?5)", params![cash_advance_id, amount, notes, src, travel_money_id]).map_err(|e| e.to_string())?;
    
    let total_repaid: f64 = conn.query_row("SELECT SUM(amount) FROM cash_advance_repayments WHERE cash_advance_id=?1", params![cash_advance_id], |r| r.get(0)).unwrap_or(0.0);
    let disbursed: f64 = conn.query_row("SELECT disbursed_amount FROM cash_advances WHERE id=?1", params![cash_advance_id], |r| r.get(0)).unwrap_or(0.0);
    if total_repaid >= disbursed {
        conn.execute("UPDATE cash_advances SET approval_status='settled' WHERE id=?1", params![cash_advance_id]).ok();
    }
    
    log_audit(&conn, admin_id, "add_repayment", "cash_advance", Some(cash_advance_id), Some(&format!("Add kasbon repayment Rp{}", amount)));
    Ok(())
}

#[tauri::command]
pub fn get_cash_advance_repayments(state: tauri::State<DbState>, cash_advance_id: i64) -> Result<Vec<CashAdvanceRepayment>, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let mut stmt = conn.prepare("SELECT id, cash_advance_id, amount, date, notes, source, travel_money_id FROM cash_advance_repayments WHERE cash_advance_id=?1 ORDER BY id DESC").map_err(|e| e.to_string())?;
    let items = stmt.query_map(params![cash_advance_id], |row| {
        Ok(CashAdvanceRepayment { id: row.get(0)?, cash_advance_id: row.get(1)?, amount: row.get(2)?, date: row.get(3)?, notes: row.get(4)?, source: row.get(5)?, travel_money_id: row.get(6)? })
    }).map_err(|e| e.to_string())?.filter_map(|r| r.ok()).collect();
    Ok(items)
}

#[tauri::command]
pub fn get_driver_kasbon_balances(state: tauri::State<DbState>) -> Result<Vec<MechanicKasbonBalance>, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let mut stmt = conn.prepare("SELECT d.id, d.name, d.phone, COALESCE((SELECT SUM(disbursed_amount) FROM cash_advances WHERE driver_id=d.id), 0), COALESCE((SELECT SUM(r.amount) FROM cash_advance_repayments r JOIN cash_advances ca ON r.cash_advance_id=ca.id WHERE ca.driver_id=d.id), 0) FROM drivers d").map_err(|e| e.to_string())?;
    let items = stmt.query_map([], |row| {
        let total_kasbon: f64 = row.get(3)?;
        let total_repaid: f64 = row.get(4)?;
        Ok(MechanicKasbonBalance {
            employee_id: row.get(0)?,
            employee_name: row.get(1)?,
            phone: row.get(2)?,
            total_kasbon,
            total_repaid,
            outstanding_balance: total_kasbon - total_repaid,
        })
    }).map_err(|e| e.to_string())?.filter_map(|r| r.ok()).collect();
    Ok(items)
}

// --- ADMIN CASH ADVANCE ---
#[tauri::command]
pub fn get_admin_cash_advances(state: tauri::State<DbState>) -> Result<Vec<AdminCashAdvance>, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let mut stmt = conn.prepare("SELECT aca.id, aca.employee_id, COALESCE(e.name,''), aca.amount, COALESCE((SELECT SUM(amount) FROM admin_cash_advance_repayments WHERE admin_cash_advance_id = aca.id), 0), aca.disbursed_amount, aca.request_date, aca.approval_status, aca.approved_by, aca.approval_date, aca.notes, aca.created_at, COALESCE((SELECT name FROM employees WHERE id = aca.approved_by), ''), aca.archived, aca.archived_at FROM admin_cash_advances aca LEFT JOIN employees e ON aca.employee_id = e.id WHERE COALESCE(aca.archived, 0) = 0 ORDER BY aca.id DESC").map_err(|e| e.to_string())?;
    let items = stmt.query_map([], |row| {
        let amount: f64 = row.get(3)?;
        let paid: f64 = row.get(4)?;
        let disb: f64 = row.get(5)?;
        Ok(AdminCashAdvance { id: row.get(0)?, employee_id: row.get(1)?, employee_name: row.get(2)?, amount, paid_amount: paid, remaining: disb - paid, disbursed_amount: disb, request_date: row.get(6)?, approval_status: row.get(7)?, approved_by: row.get(8)?, approval_date: row.get(9)?, notes: row.get(10)?, created_at: row.get(11)?, approver_name: row.get(12)?, archived: row.get(13)?, archived_at: row.get(14)? })
    }).map_err(|e| e.to_string())?.filter_map(|r| r.ok()).collect();
    Ok(items)
}

#[tauri::command]
pub fn get_archived_admin_cash_advances(state: tauri::State<DbState>) -> Result<Vec<AdminCashAdvance>, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let mut stmt = conn.prepare("SELECT aca.id, aca.employee_id, COALESCE(e.name,''), aca.amount, COALESCE((SELECT SUM(amount) FROM admin_cash_advance_repayments WHERE admin_cash_advance_id = aca.id), 0), aca.disbursed_amount, aca.request_date, aca.approval_status, aca.approved_by, aca.approval_date, aca.notes, aca.created_at, COALESCE((SELECT name FROM employees WHERE id = aca.approved_by), ''), aca.archived, aca.archived_at FROM admin_cash_advances aca LEFT JOIN employees e ON aca.employee_id = e.id WHERE COALESCE(aca.archived, 0) = 1 ORDER BY aca.id DESC").map_err(|e| e.to_string())?;
    let items = stmt.query_map([], |row| {
        let amount: f64 = row.get(3)?;
        let paid: f64 = row.get(4)?;
        let disb: f64 = row.get(5)?;
        Ok(AdminCashAdvance { id: row.get(0)?, employee_id: row.get(1)?, employee_name: row.get(2)?, amount, paid_amount: paid, remaining: disb - paid, disbursed_amount: disb, request_date: row.get(6)?, approval_status: row.get(7)?, approved_by: row.get(8)?, approval_date: row.get(9)?, notes: row.get(10)?, created_at: row.get(11)?, approver_name: row.get(12)?, archived: row.get(13)?, archived_at: row.get(14)? })
    }).map_err(|e| e.to_string())?.filter_map(|r| r.ok()).collect();
    Ok(items)
}

#[tauri::command]
pub fn add_admin_cash_advance(state: tauri::State<DbState>, admin_id: Option<i64>, employee_id: i64, amount: f64, notes: Option<String>) -> Result<i64, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    conn.execute("INSERT INTO admin_cash_advances (employee_id, amount, approval_status, notes) VALUES (?1, ?2, 'pending', ?3)", params![employee_id, amount, notes]).map_err(|e| e.to_string())?;
    let id = conn.last_insert_rowid();
    log_audit(&conn, admin_id, "add", "admin_cash_advance", Some(id), Some(&format!("Kasbon admin Rp{}", amount)));
    Ok(id)
}

#[tauri::command]
pub fn update_admin_cash_advance(state: tauri::State<DbState>, admin_id: Option<i64>, id: i64, approval_status: String, approved_by: Option<i64>, notes: Option<String>) -> Result<(), String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    conn.execute("UPDATE admin_cash_advances SET approval_status=?1, approved_by=?2, approval_date=datetime('now'), notes=?3 WHERE id=?4", params![approval_status, approved_by, notes, id]).map_err(|e| e.to_string())?;
    log_audit(&conn, admin_id, "update", "admin_cash_advance", Some(id), Some(&format!("Update admin kasbon #{} status={}", id, approval_status)));
    Ok(())
}

#[tauri::command]
pub fn disburse_admin_cash_advance(state: tauri::State<DbState>, admin_id: Option<i64>, id: i64, amount: f64) -> Result<(), String> {
    if amount <= 0.0 { return Err("Jumlah pencairan harus lebih dari 0".to_string()); }
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let (requested, current_disbursed): (f64, f64) = conn.query_row("SELECT amount, disbursed_amount FROM admin_cash_advances WHERE id=?1", params![id], |r| Ok((r.get(0)?, r.get(1)?))).map_err(|e| e.to_string())?;
    if current_disbursed + amount > requested { return Err("Jumlah pencairan melebihi sisa kasbon".to_string()); }
    conn.execute("UPDATE admin_cash_advances SET disbursed_amount = disbursed_amount + ?1, approval_status = ?2 WHERE id = ?3", params![amount, if current_disbursed + amount >= requested { "settled" } else { "paid" }, id]).map_err(|e| e.to_string())?;
    log_audit(&conn, admin_id, "disburse", "admin_cash_advance", Some(id), Some(&format!("Disburse admin kasbon #{} Rp{}", id, amount)));
    Ok(())
}

#[tauri::command]
pub fn delete_admin_cash_advance(state: tauri::State<DbState>, admin_id: Option<i64>, id: i64) -> Result<(), String> {
    let mut conn = state.0.lock().map_err(|e| e.to_string())?;
    let tx = conn.transaction().map_err(|e| e.to_string())?;
    tx.execute("DELETE FROM admin_cash_advance_repayments WHERE admin_cash_advance_id=?1", params![id]).map_err(|e| e.to_string())?;
    tx.execute("DELETE FROM admin_cash_advances WHERE id=?1", params![id]).map_err(|e| e.to_string())?;
    log_audit(&tx, admin_id, "delete", "admin_cash_advance", Some(id), Some(&format!("Delete admin kasbon #{}", id)));
    tx.commit().map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn add_admin_cash_advance_repayment(state: tauri::State<DbState>, admin_id: Option<i64>, admin_cash_advance_id: i64, amount: f64, notes: Option<String>, source: Option<String>, salary_id: Option<i64>) -> Result<(), String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let src = source.unwrap_or_else(|| "manual".to_string());
    conn.execute("INSERT INTO admin_cash_advance_repayments (admin_cash_advance_id, amount, notes, source, salary_id) VALUES (?1, ?2, ?3, ?4, ?5)", params![admin_cash_advance_id, amount, notes, src, salary_id]).map_err(|e| e.to_string())?;
    
    let total_repaid: f64 = conn.query_row("SELECT SUM(amount) FROM admin_cash_advance_repayments WHERE admin_cash_advance_id=?1", params![admin_cash_advance_id], |r| r.get(0)).unwrap_or(0.0);
    let disbursed: f64 = conn.query_row("SELECT disbursed_amount FROM admin_cash_advances WHERE id=?1", params![admin_cash_advance_id], |r| r.get(0)).unwrap_or(0.0);
    if total_repaid >= disbursed {
        conn.execute("UPDATE admin_cash_advances SET approval_status='settled' WHERE id=?1", params![admin_cash_advance_id]).ok();
    }
    
    log_audit(&conn, admin_id, "add_repayment", "admin_cash_advance", Some(admin_cash_advance_id), Some(&format!("Add admin kasbon repayment Rp{}", amount)));
    Ok(())
}

#[tauri::command]
pub fn get_admin_cash_advance_repayments(state: tauri::State<DbState>, admin_cash_advance_id: i64) -> Result<Vec<AdminCashAdvanceRepayment>, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let mut stmt = conn.prepare("SELECT id, admin_cash_advance_id, amount, date, notes, source, salary_id FROM admin_cash_advance_repayments WHERE admin_cash_advance_id=?1 ORDER BY id DESC").map_err(|e| e.to_string())?;
    let items = stmt.query_map(params![admin_cash_advance_id], |row| {
        Ok(AdminCashAdvanceRepayment { id: row.get(0)?, admin_cash_advance_id: row.get(1)?, amount: row.get(2)?, date: row.get(3)?, notes: row.get(4)?, source: row.get(5)?, salary_id: row.get(6)? })
    }).map_err(|e| e.to_string())?.filter_map(|r| r.ok()).collect();
    Ok(items)
}

#[tauri::command]
pub fn get_admin_kasbon_balances(state: tauri::State<DbState>) -> Result<Vec<MechanicKasbonBalance>, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let mut stmt = conn.prepare("SELECT e.id, e.name, e.phone, COALESCE((SELECT SUM(disbursed_amount) FROM admin_cash_advances WHERE employee_id=e.id), 0), COALESCE((SELECT SUM(r.amount) FROM admin_cash_advance_repayments r JOIN admin_cash_advances ca ON r.admin_cash_advance_id=ca.id WHERE ca.employee_id=e.id), 0) FROM employees e WHERE e.employee_type='admin'").map_err(|e| e.to_string())?;
    let items = stmt.query_map([], |row| {
        let total_kasbon: f64 = row.get(3)?;
        let total_repaid: f64 = row.get(4)?;
        Ok(MechanicKasbonBalance {
            employee_id: row.get(0)?,
            employee_name: row.get(1)?,
            phone: row.get(2)?,
            total_kasbon,
            total_repaid,
            outstanding_balance: total_kasbon - total_repaid,
        })
    }).map_err(|e| e.to_string())?.filter_map(|r| r.ok()).collect();
    Ok(items)
}

// --- MECHANIC CASH ADVANCE ---
#[tauri::command]
pub fn get_mechanic_cash_advances(state: tauri::State<DbState>) -> Result<Vec<MechanicCashAdvance>, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let mut stmt = conn.prepare("SELECT mca.id, mca.employee_id, COALESCE(e.name,''), mca.amount, COALESCE((SELECT SUM(amount) FROM mechanic_cash_advance_repayments WHERE mechanic_cash_advance_id = mca.id), 0), mca.disbursed_amount, mca.request_date, mca.approval_status, mca.approved_by, mca.approval_date, mca.notes, mca.created_at, COALESCE((SELECT name FROM employees WHERE id = mca.approved_by), ''), mca.archived, mca.archived_at FROM mechanic_cash_advances mca LEFT JOIN employees e ON mca.employee_id = e.id WHERE COALESCE(mca.archived, 0) = 0 ORDER BY mca.id DESC").map_err(|e| e.to_string())?;
    let items = stmt.query_map([], |row| {
        let amount: f64 = row.get(3)?;
        let paid: f64 = row.get(4)?;
        let disb: f64 = row.get(5)?;
        Ok(MechanicCashAdvance { id: row.get(0)?, employee_id: row.get(1)?, employee_name: row.get(2)?, amount, paid_amount: paid, remaining: disb - paid, disbursed_amount: disb, request_date: row.get(6)?, approval_status: row.get(7)?, approved_by: row.get(8)?, approval_date: row.get(9)?, notes: row.get(10)?, created_at: row.get(11)?, approver_name: row.get(12)?, archived: row.get(13)?, archived_at: row.get(14)? })
    }).map_err(|e| e.to_string())?.filter_map(|r| r.ok()).collect();
    Ok(items)
}

#[tauri::command]
pub fn get_archived_mechanic_cash_advances(state: tauri::State<DbState>) -> Result<Vec<MechanicCashAdvance>, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let mut stmt = conn.prepare("SELECT mca.id, mca.employee_id, COALESCE(e.name,''), mca.amount, COALESCE((SELECT SUM(amount) FROM mechanic_cash_advance_repayments WHERE mechanic_cash_advance_id = mca.id), 0), mca.disbursed_amount, mca.request_date, mca.approval_status, mca.approved_by, mca.approval_date, mca.notes, mca.created_at, COALESCE((SELECT name FROM employees WHERE id = mca.approved_by), ''), mca.archived, mca.archived_at FROM mechanic_cash_advances mca LEFT JOIN employees e ON mca.employee_id = e.id WHERE COALESCE(mca.archived, 0) = 1 ORDER BY mca.id DESC").map_err(|e| e.to_string())?;
    let items = stmt.query_map([], |row| {
        let amount: f64 = row.get(3)?;
        let paid: f64 = row.get(4)?;
        let disb: f64 = row.get(5)?;
        Ok(MechanicCashAdvance { id: row.get(0)?, employee_id: row.get(1)?, employee_name: row.get(2)?, amount, paid_amount: paid, remaining: disb - paid, disbursed_amount: disb, request_date: row.get(6)?, approval_status: row.get(7)?, approved_by: row.get(8)?, approval_date: row.get(9)?, notes: row.get(10)?, created_at: row.get(11)?, approver_name: row.get(12)?, archived: row.get(13)?, archived_at: row.get(14)? })
    }).map_err(|e| e.to_string())?.filter_map(|r| r.ok()).collect();
    Ok(items)
}

#[tauri::command]
pub fn add_mechanic_cash_advance(state: tauri::State<DbState>, admin_id: Option<i64>, employee_id: i64, amount: f64, notes: Option<String>) -> Result<i64, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    conn.execute("INSERT INTO mechanic_cash_advances (employee_id, amount, approval_status, notes) VALUES (?1, ?2, 'pending', ?3)", params![employee_id, amount, notes]).map_err(|e| e.to_string())?;
    let id = conn.last_insert_rowid();
    log_audit(&conn, admin_id, "add", "mechanic_cash_advance", Some(id), Some(&format!("Add mechanic kasbon Rp{}", amount)));
    Ok(id)
}

#[tauri::command]
pub fn update_mechanic_cash_advance(state: tauri::State<DbState>, admin_id: Option<i64>, id: i64, approval_status: String, approved_by: Option<i64>, notes: Option<String>) -> Result<(), String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    conn.execute("UPDATE mechanic_cash_advances SET approval_status=?1, approved_by=?2, approval_date=datetime('now'), notes=?3 WHERE id=?4", params![approval_status, approved_by, notes, id]).map_err(|e| e.to_string())?;
    log_audit(&conn, admin_id, "update", "mechanic_cash_advance", Some(id), Some(&format!("Update mechanic kasbon #{} status={}", id, approval_status)));
    Ok(())
}

#[tauri::command]
pub fn disburse_mechanic_cash_advance(state: tauri::State<DbState>, admin_id: Option<i64>, id: i64, amount: f64) -> Result<(), String> {
    if amount <= 0.0 { return Err("Jumlah pencairan harus lebih dari 0".to_string()); }
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let (requested, current_disbursed): (f64, f64) = conn.query_row("SELECT amount, disbursed_amount FROM mechanic_cash_advances WHERE id=?1", params![id], |r| Ok((r.get(0)?, r.get(1)?))).map_err(|e| e.to_string())?;
    if current_disbursed + amount > requested { return Err("Jumlah pencairan melebihi sisa kasbon".to_string()); }
    conn.execute("UPDATE mechanic_cash_advances SET disbursed_amount = disbursed_amount + ?1, approval_status = ?2 WHERE id = ?3", params![amount, if current_disbursed + amount >= requested { "settled" } else { "paid" }, id]).map_err(|e| e.to_string())?;
    log_audit(&conn, admin_id, "disburse", "mechanic_cash_advance", Some(id), Some(&format!("Disburse mechanic kasbon #{} Rp{}", id, amount)));
    Ok(())
}

#[tauri::command]
pub fn delete_mechanic_cash_advance(state: tauri::State<DbState>, admin_id: Option<i64>, id: i64) -> Result<(), String> {
    let mut conn = state.0.lock().map_err(|e| e.to_string())?;
    let tx = conn.transaction().map_err(|e| e.to_string())?;
    tx.execute("DELETE FROM mechanic_cash_advance_repayments WHERE mechanic_cash_advance_id=?1", params![id]).map_err(|e| e.to_string())?;
    tx.execute("DELETE FROM mechanic_cash_advances WHERE id=?1", params![id]).map_err(|e| e.to_string())?;
    log_audit(&tx, admin_id, "delete", "mechanic_cash_advance", Some(id), Some(&format!("Delete mechanic kasbon #{}", id)));
    tx.commit().map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn add_mechanic_cash_advance_repayment(state: tauri::State<DbState>, admin_id: Option<i64>, mechanic_cash_advance_id: i64, amount: f64, notes: Option<String>, source: Option<String>, salary_id: Option<i64>) -> Result<(), String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let src = source.unwrap_or_else(|| "manual".to_string());
    conn.execute("INSERT INTO mechanic_cash_advance_repayments (mechanic_cash_advance_id, amount, notes, source, salary_id) VALUES (?1, ?2, ?3, ?4, ?5)", params![mechanic_cash_advance_id, amount, notes, src, salary_id]).map_err(|e| e.to_string())?;
    
    let total_repaid: f64 = conn.query_row("SELECT SUM(amount) FROM mechanic_cash_advance_repayments WHERE mechanic_cash_advance_id=?1", params![mechanic_cash_advance_id], |r| r.get(0)).unwrap_or(0.0);
    let disbursed: f64 = conn.query_row("SELECT disbursed_amount FROM mechanic_cash_advances WHERE id=?1", params![mechanic_cash_advance_id], |r| r.get(0)).unwrap_or(0.0);
    if total_repaid >= disbursed {
        conn.execute("UPDATE mechanic_cash_advances SET approval_status='settled' WHERE id=?1", params![mechanic_cash_advance_id]).ok();
    }
    
    log_audit(&conn, admin_id, "add_repayment", "mechanic_cash_advance", Some(mechanic_cash_advance_id), Some(&format!("Add mechanic kasbon repayment Rp{}", amount)));
    Ok(())
}

#[tauri::command]
pub fn get_mechanic_cash_advance_repayments(state: tauri::State<DbState>, mechanic_cash_advance_id: i64) -> Result<Vec<MechanicCashAdvanceRepayment>, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let mut stmt = conn.prepare("SELECT id, mechanic_cash_advance_id, amount, date, notes, source, salary_id FROM mechanic_cash_advance_repayments WHERE mechanic_cash_advance_id=?1 ORDER BY id DESC").map_err(|e| e.to_string())?;
    let items = stmt.query_map(params![mechanic_cash_advance_id], |row| {
        Ok(MechanicCashAdvanceRepayment { id: row.get(0)?, mechanic_cash_advance_id: row.get(1)?, amount: row.get(2)?, date: row.get(3)?, notes: row.get(4)?, source: row.get(5)?, salary_id: row.get(6)? })
    }).map_err(|e| e.to_string())?.filter_map(|r| r.ok()).collect();
    Ok(items)
}

#[tauri::command]
pub fn get_mechanic_kasbon_balances(state: tauri::State<DbState>) -> Result<Vec<MechanicKasbonBalance>, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let mut stmt = conn.prepare("SELECT e.id, e.name, e.phone, COALESCE((SELECT SUM(disbursed_amount) FROM mechanic_cash_advances WHERE employee_id=e.id), 0), COALESCE((SELECT SUM(r.amount) FROM mechanic_cash_advance_repayments r JOIN mechanic_cash_advances ca ON r.mechanic_cash_advance_id=ca.id WHERE ca.employee_id=e.id), 0) FROM employees e WHERE e.employee_type='mechanic'").map_err(|e| e.to_string())?;
    let items = stmt.query_map([], |row| {
        let total_kasbon: f64 = row.get(3)?;
        let total_repaid: f64 = row.get(4)?;
        Ok(MechanicKasbonBalance {
            employee_id: row.get(0)?,
            employee_name: row.get(1)?,
            phone: row.get(2)?,
            total_kasbon,
            total_repaid,
            outstanding_balance: total_kasbon - total_repaid,
        })
    }).map_err(|e| e.to_string())?.filter_map(|r| r.ok()).collect();
    Ok(items)
}

// --- SALARIES ---
#[tauri::command]
pub fn get_admin_salaries(state: tauri::State<DbState>) -> Result<Vec<AdminSalary>, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let mut stmt = conn.prepare("SELECT s.id, s.employee_id, COALESCE(e.name,''), s.amount, s.paid_amount, s.period, s.status, s.payment_date, s.notes, s.created_at, s.archived, s.archived_at FROM admin_salaries s LEFT JOIN employees e ON s.employee_id = e.id WHERE COALESCE(s.archived, 0) = 0 ORDER BY s.id DESC").map_err(|e| e.to_string())?;
    let items = stmt.query_map([], |row| {
        let amt: f64 = row.get(3)?;
        let paid: f64 = row.get(4)?;
        Ok(AdminSalary { id: row.get(0)?, employee_id: row.get(1)?, employee_name: row.get(2)?, amount: amt, paid_amount: paid, remaining: (amt - paid).max(0.0), period: row.get(5)?, status: row.get(6)?, payment_date: row.get(7)?, notes: row.get(8)?, created_at: row.get(9)?, archived: row.get(10)?, archived_at: row.get(11)? })
    }).map_err(|e| e.to_string())?.filter_map(|r| r.ok()).collect();
    Ok(items)
}

#[tauri::command]
pub fn get_archived_admin_salaries(state: tauri::State<DbState>) -> Result<Vec<AdminSalary>, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let mut stmt = conn.prepare("SELECT s.id, s.employee_id, COALESCE(e.name,''), s.amount, s.paid_amount, s.period, s.status, s.payment_date, s.notes, s.created_at, s.archived, s.archived_at FROM admin_salaries s LEFT JOIN employees e ON s.employee_id = e.id WHERE COALESCE(s.archived, 0) = 1 ORDER BY s.id DESC").map_err(|e| e.to_string())?;
    let items = stmt.query_map([], |row| {
        let amt: f64 = row.get(3)?;
        let paid: f64 = row.get(4)?;
        Ok(AdminSalary { id: row.get(0)?, employee_id: row.get(1)?, employee_name: row.get(2)?, amount: amt, paid_amount: paid, remaining: (amt - paid).max(0.0), period: row.get(5)?, status: row.get(6)?, payment_date: row.get(7)?, notes: row.get(8)?, created_at: row.get(9)?, archived: row.get(10)?, archived_at: row.get(11)? })
    }).map_err(|e| e.to_string())?.filter_map(|r| r.ok()).collect();
    Ok(items)
}

#[tauri::command]
pub fn add_admin_salary(state: tauri::State<DbState>, admin_id: Option<i64>, employee_id: i64, amount: f64, period: Option<String>, notes: Option<String>) -> Result<i64, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    conn.execute("INSERT INTO admin_salaries (employee_id, amount, paid_amount, period, status, notes) VALUES (?1, ?2, 0, ?3, 'pending', ?4)", params![employee_id, amount, period, notes]).map_err(|e| e.to_string())?;
    let id = conn.last_insert_rowid();
    log_audit(&conn, admin_id, "add", "admin_salary", Some(id), Some(&format!("Add admin salary Rp{}", amount)));
    Ok(id)
}

#[tauri::command]
pub fn update_admin_salary(state: tauri::State<DbState>, admin_id: Option<i64>, id: i64, amount: f64, paid_amount: f64, status: String, payment_date: Option<String>, notes: Option<String>, kasbon_deduction: Option<f64>) -> Result<(), String> {
    let mut conn = state.0.lock().map_err(|e| e.to_string())?;
    let tx = conn.transaction().map_err(|e| e.to_string())?;
    tx.execute("UPDATE admin_salaries SET amount=?1, paid_amount=?2, status=?3, payment_date=?4, notes=?5 WHERE id=?6", params![amount, paid_amount, status, payment_date, notes, id]).map_err(|e| e.to_string())?;
    
    if let Some(ded) = kasbon_deduction {
        if ded > 0.0 {
            let employee_id: i64 = tx.query_row("SELECT employee_id FROM admin_salaries WHERE id=?1", params![id], |r| r.get(0)).map_err(|e| e.to_string())?;
            let mut stmt = tx.prepare("SELECT id, disbursed_amount, COALESCE((SELECT SUM(amount) FROM admin_cash_advance_repayments WHERE admin_cash_advance_id=aca.id), 0) FROM admin_cash_advances aca WHERE employee_id=?1 AND approval_status IN ('paid', 'partial')").map_err(|e| e.to_string())?;
            let kasbons: Vec<(i64, f64, f64)> = stmt.query_map(params![employee_id], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?))).map_err(|e| e.to_string())?.filter_map(|r| r.ok()).collect();
            drop(stmt);
            
            let mut remaining_ded = ded;
            for (ca_id, disb, rep) in kasbons {
                let outstanding = disb - rep;
                if outstanding > 0.0 && remaining_ded > 0.0 {
                    let deduct = outstanding.min(remaining_ded);
                    tx.execute("INSERT INTO admin_cash_advance_repayments (admin_cash_advance_id, amount, notes, source, salary_id) VALUES (?1, ?2, 'Potongan gaji', 'salary', ?3)", params![ca_id, deduct, id]).map_err(|e| e.to_string())?;
                    
                    let new_rep = rep + deduct;
                    if new_rep >= disb {
                        tx.execute("UPDATE admin_cash_advances SET approval_status='settled' WHERE id=?1", params![ca_id]).ok();
                    }
                    remaining_ded -= deduct;
                }
            }
        }
    }
    
    log_audit(&tx, admin_id, "update", "admin_salary", Some(id), Some(&format!("Update admin salary #{} paid Rp{}", id, paid_amount)));
    tx.commit().map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn delete_admin_salary(state: tauri::State<DbState>, admin_id: Option<i64>, id: i64) -> Result<(), String> {
    let mut conn = state.0.lock().map_err(|e| e.to_string())?;
    let tx = conn.transaction().map_err(|e| e.to_string())?;
    tx.execute("DELETE FROM admin_cash_advance_repayments WHERE salary_id=?1", params![id]).ok();
    tx.execute("DELETE FROM admin_salaries WHERE id=?1", params![id]).map_err(|e| e.to_string())?;
    log_audit(&tx, admin_id, "delete", "admin_salary", Some(id), Some(&format!("Delete admin salary #{}", id)));
    tx.commit().map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn get_mechanic_salaries(state: tauri::State<DbState>) -> Result<Vec<MechanicSalary>, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let mut stmt = conn.prepare("SELECT s.id, s.employee_id, COALESCE(e.name,''), s.amount, s.paid_amount, s.period, s.status, s.payment_date, s.notes, s.created_at, s.archived, s.archived_at FROM mechanic_salaries s LEFT JOIN employees e ON s.employee_id = e.id WHERE COALESCE(s.archived, 0) = 0 ORDER BY s.id DESC").map_err(|e| e.to_string())?;
    let items = stmt.query_map([], |row| {
        let amt: f64 = row.get(3)?;
        let paid: f64 = row.get(4)?;
        Ok(MechanicSalary { id: row.get(0)?, employee_id: row.get(1)?, employee_name: row.get(2)?, amount: amt, paid_amount: paid, remaining: (amt - paid).max(0.0), period: row.get(5)?, status: row.get(6)?, payment_date: row.get(7)?, notes: row.get(8)?, created_at: row.get(9)?, archived: row.get(10)?, archived_at: row.get(11)? })
    }).map_err(|e| e.to_string())?.filter_map(|r| r.ok()).collect();
    Ok(items)
}

#[tauri::command]
pub fn get_archived_mechanic_salaries(state: tauri::State<DbState>) -> Result<Vec<MechanicSalary>, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let mut stmt = conn.prepare("SELECT s.id, s.employee_id, COALESCE(e.name,''), s.amount, s.paid_amount, s.period, s.status, s.payment_date, s.notes, s.created_at, s.archived, s.archived_at FROM mechanic_salaries s LEFT JOIN employees e ON s.employee_id = e.id WHERE COALESCE(s.archived, 0) = 1 ORDER BY s.id DESC").map_err(|e| e.to_string())?;
    let items = stmt.query_map([], |row| {
        let amt: f64 = row.get(3)?;
        let paid: f64 = row.get(4)?;
        Ok(MechanicSalary { id: row.get(0)?, employee_id: row.get(1)?, employee_name: row.get(2)?, amount: amt, paid_amount: paid, remaining: (amt - paid).max(0.0), period: row.get(5)?, status: row.get(6)?, payment_date: row.get(7)?, notes: row.get(8)?, created_at: row.get(9)?, archived: row.get(10)?, archived_at: row.get(11)? })
    }).map_err(|e| e.to_string())?.filter_map(|r| r.ok()).collect();
    Ok(items)
}

#[tauri::command]
pub fn add_mechanic_salary(state: tauri::State<DbState>, admin_id: Option<i64>, employee_id: i64, amount: f64, period: Option<String>, notes: Option<String>) -> Result<i64, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    conn.execute("INSERT INTO mechanic_salaries (employee_id, amount, paid_amount, period, status, notes) VALUES (?1, ?2, 0, ?3, 'pending', ?4)", params![employee_id, amount, period, notes]).map_err(|e| e.to_string())?;
    let id = conn.last_insert_rowid();
    log_audit(&conn, admin_id, "add", "mechanic_salary", Some(id), Some(&format!("Add mechanic salary Rp{}", amount)));
    Ok(id)
}

#[tauri::command]
pub fn update_mechanic_salary(state: tauri::State<DbState>, admin_id: Option<i64>, id: i64, amount: f64, paid_amount: f64, status: String, payment_date: Option<String>, notes: Option<String>, kasbon_deduction: Option<f64>) -> Result<(), String> {
    let mut conn = state.0.lock().map_err(|e| e.to_string())?;
    let tx = conn.transaction().map_err(|e| e.to_string())?;
    tx.execute("UPDATE mechanic_salaries SET amount=?1, paid_amount=?2, status=?3, payment_date=?4, notes=?5 WHERE id=?6", params![amount, paid_amount, status, payment_date, notes, id]).map_err(|e| e.to_string())?;
    
    if let Some(ded) = kasbon_deduction {
        if ded > 0.0 {
            let employee_id: i64 = tx.query_row("SELECT employee_id FROM mechanic_salaries WHERE id=?1", params![id], |r| r.get(0)).map_err(|e| e.to_string())?;
            let mut stmt = tx.prepare("SELECT id, disbursed_amount, COALESCE((SELECT SUM(amount) FROM mechanic_cash_advance_repayments WHERE mechanic_cash_advance_id=mca.id), 0) FROM mechanic_cash_advances mca WHERE employee_id=?1 AND approval_status IN ('paid', 'partial')").map_err(|e| e.to_string())?;
            let kasbons: Vec<(i64, f64, f64)> = stmt.query_map(params![employee_id], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?))).map_err(|e| e.to_string())?.filter_map(|r| r.ok()).collect();
            drop(stmt);
            
            let mut remaining_ded = ded;
            for (ca_id, disb, rep) in kasbons {
                let outstanding = disb - rep;
                if outstanding > 0.0 && remaining_ded > 0.0 {
                    let deduct = outstanding.min(remaining_ded);
                    tx.execute("INSERT INTO mechanic_cash_advance_repayments (mechanic_cash_advance_id, amount, notes, source, salary_id) VALUES (?1, ?2, 'Potongan gaji', 'salary', ?3)", params![ca_id, deduct, id]).map_err(|e| e.to_string())?;
                    
                    let new_rep = rep + deduct;
                    if new_rep >= disb {
                        tx.execute("UPDATE mechanic_cash_advances SET approval_status='settled' WHERE id=?1", params![ca_id]).ok();
                    }
                    remaining_ded -= deduct;
                }
            }
        }
    }
    
    log_audit(&tx, admin_id, "update", "mechanic_salary", Some(id), Some(&format!("Update mechanic salary #{} paid Rp{}", id, paid_amount)));
    tx.commit().map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn delete_mechanic_salary(state: tauri::State<DbState>, admin_id: Option<i64>, id: i64) -> Result<(), String> {
    let mut conn = state.0.lock().map_err(|e| e.to_string())?;
    let tx = conn.transaction().map_err(|e| e.to_string())?;
    tx.execute("DELETE FROM mechanic_cash_advance_repayments WHERE salary_id=?1", params![id]).ok();
    tx.execute("DELETE FROM mechanic_salaries WHERE id=?1", params![id]).map_err(|e| e.to_string())?;
    log_audit(&tx, admin_id, "delete", "mechanic_salary", Some(id), Some(&format!("Delete mechanic salary #{}", id)));
    tx.commit().map_err(|e| e.to_string())?;
    Ok(())
}

// --- EXPENSES ---
#[tauri::command]
pub fn get_expense_requests(state: tauri::State<DbState>, limit: Option<i64>, offset: Option<i64>) -> Result<Vec<ExpenseRequest>, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let mut stmt = prepare_paginated(&conn, "SELECT id, title, description, amount, COALESCE((SELECT SUM(amount) FROM expense_payments WHERE expense_id = expense_requests.id), 0), expense_type, status, requester_id, requester_name, request_date, approval_date, approved_by, notes, created_at, archived, archived_at FROM expense_requests WHERE COALESCE(archived, 0) = 0 ORDER BY id DESC", limit, offset)?;
    let items = stmt.query_map([], |row| {
        let amt: f64 = row.get(3)?;
        let paid: f64 = row.get(4)?;
        Ok(ExpenseRequest { id: row.get(0)?, title: row.get(1)?, description: row.get(2)?, amount: amt, paid_amount: paid, remaining: amt - paid, expense_type: row.get(5)?, status: row.get(6)?, requester_id: row.get(7)?, requester_name: row.get(8)?, request_date: row.get(9)?, approval_date: row.get(10)?, approved_by: row.get(11)?, notes: row.get(12)?, created_at: row.get(13)?, archived: row.get(14)?, archived_at: row.get(15)? })
    }).map_err(|e| e.to_string())?.filter_map(|r| r.ok()).collect();
    Ok(items)
}

#[tauri::command]
pub fn get_archived_expense_requests(state: tauri::State<DbState>) -> Result<Vec<ExpenseRequest>, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let mut stmt = conn.prepare("SELECT id, title, description, amount, COALESCE((SELECT SUM(amount) FROM expense_payments WHERE expense_id = expense_requests.id), 0), expense_type, status, requester_id, requester_name, request_date, approval_date, approved_by, notes, created_at, archived, archived_at FROM expense_requests WHERE COALESCE(archived, 0) = 1 ORDER BY id DESC").map_err(|e| e.to_string())?;
    let items = stmt.query_map([], |row| {
        let amt: f64 = row.get(3)?;
        let paid: f64 = row.get(4)?;
        Ok(ExpenseRequest { id: row.get(0)?, title: row.get(1)?, description: row.get(2)?, amount: amt, paid_amount: paid, remaining: amt - paid, expense_type: row.get(5)?, status: row.get(6)?, requester_id: row.get(7)?, requester_name: row.get(8)?, request_date: row.get(9)?, approval_date: row.get(10)?, approved_by: row.get(11)?, notes: row.get(12)?, created_at: row.get(13)?, archived: row.get(14)?, archived_at: row.get(15)? })
    }).map_err(|e| e.to_string())?.filter_map(|r| r.ok()).collect();
    Ok(items)
}

#[tauri::command]
pub fn add_expense_request(state: tauri::State<DbState>, admin_id: Option<i64>, title: String, description: Option<String>, amount: f64, expense_type: String) -> Result<i64, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    conn.execute("INSERT INTO expense_requests (title, description, amount, expense_type, status, requester_id, requester_name) VALUES (?1, ?2, ?3, ?4, 'pending', ?5, (SELECT username FROM admins WHERE id=?5))", params![title, description, amount, expense_type, admin_id]).map_err(|e| e.to_string())?;
    let id = conn.last_insert_rowid();
    log_audit(&conn, admin_id, "add", "expense_request", Some(id), Some(&format!("Add expense request: {} Rp{}", title, amount)));
    Ok(id)
}

#[tauri::command]
pub fn update_expense_request(state: tauri::State<DbState>, admin_id: Option<i64>, id: i64, title: Option<String>, description: Option<String>, amount: Option<f64>, expense_type: Option<String>, requester_name: Option<String>, status: Option<String>, notes: Option<String>) -> Result<(), String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    if let Some(s) = status {
        if s == "approved" {
            conn.execute("UPDATE expense_requests SET status=?1, approved_by=?2, approval_date=datetime('now'), notes=?3 WHERE id=?4", params![s, admin_id, notes, id]).map_err(|e| e.to_string())?;
        } else {
            conn.execute("UPDATE expense_requests SET status=?1, notes=?2 WHERE id=?3", params![s, notes, id]).map_err(|e| e.to_string())?;
        }
        log_audit(&conn, admin_id, "update", "expense_request", Some(id), Some(&format!("Update expense status #{} to {}", id, s)));
    } else {
        conn.execute("UPDATE expense_requests SET title=COALESCE(?1, title), description=COALESCE(?2, description), amount=COALESCE(?3, amount), expense_type=COALESCE(?4, expense_type), requester_name=COALESCE(?5, requester_name) WHERE id=?6",
            params![title, description, amount, expense_type, requester_name, id]).map_err(|e| e.to_string())?;
        log_audit(&conn, admin_id, "update", "expense_request", Some(id), Some(&format!("Edit expense request #{}", id)));
    }
    Ok(())
}

#[tauri::command]
pub fn delete_expense_request(state: tauri::State<DbState>, admin_id: Option<i64>, id: i64) -> Result<(), String> {
    let mut conn = state.0.lock().map_err(|e| e.to_string())?;
    let tx = conn.transaction().map_err(|e| e.to_string())?;
    tx.execute("DELETE FROM expense_payments WHERE expense_id=?1", params![id]).ok();
    tx.execute("DELETE FROM expense_requests WHERE id=?1", params![id]).map_err(|e| e.to_string())?;
    log_audit(&tx, admin_id, "delete", "expense_request", Some(id), Some(&format!("Delete expense #{}", id)));
    tx.commit().map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn add_expense_payment(state: tauri::State<DbState>, admin_id: Option<i64>, expense_id: i64, amount: f64, notes: Option<String>) -> Result<(), String> {
    let mut conn = state.0.lock().map_err(|e| e.to_string())?;
    let tx = conn.transaction().map_err(|e| e.to_string())?;
    tx.execute("INSERT INTO expense_payments (expense_id, amount, notes) VALUES (?1, ?2, ?3)", params![expense_id, amount, notes]).map_err(|e| e.to_string())?;
    
    let total_paid: f64 = tx.query_row("SELECT SUM(amount) FROM expense_payments WHERE expense_id=?1", params![expense_id], |r| r.get(0)).unwrap_or(0.0);
    let amount_req: f64 = tx.query_row("SELECT amount FROM expense_requests WHERE id=?1", params![expense_id], |r| r.get(0)).unwrap_or(0.0);
    if total_paid >= amount_req {
        tx.execute("UPDATE expense_requests SET status='paid' WHERE id=?1", params![expense_id]).ok();
    } else {
        tx.execute("UPDATE expense_requests SET status='partial' WHERE id=?1", params![expense_id]).ok();
    }
    
    log_audit(&tx, admin_id, "add_payment", "expense_request", Some(expense_id), Some(&format!("Add expense payment Rp{}", amount)));
    tx.commit().map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn get_expense_payments(state: tauri::State<DbState>, expense_id: i64) -> Result<Vec<ExpensePayment>, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let mut stmt = conn.prepare("SELECT id, expense_id, amount, payment_date, notes, created_at FROM expense_payments WHERE expense_id=?1 ORDER BY id DESC").map_err(|e| e.to_string())?;
    let items = stmt.query_map(params![expense_id], |row| {
        Ok(ExpensePayment { id: row.get(0)?, expense_id: row.get(1)?, amount: row.get(2)?, payment_date: row.get(3)?, notes: row.get(4)?, created_at: row.get(5)? })
    }).map_err(|e| e.to_string())?.filter_map(|r| r.ok()).collect();
    Ok(items)
}

// --- SUPPLIER INVOICES ---
#[tauri::command]
pub fn get_supplier_invoices(state: tauri::State<DbState>) -> Result<Vec<SupplierInvoiceAttachment>, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let mut stmt = conn.prepare("SELECT sia.id, sia.invoice_number, sia.supplier_id, s.name, sia.invoice_date, sia.total_amount, COALESCE((SELECT SUM(amount) FROM supplier_payments WHERE invoice_id=sia.id), 0), sia.file_name, sia.stored_path, sia.file_type, sia.file_size, sia.po_id, sia.expense_id, sia.stock_transaction_id, sia.uploaded_by, COALESCE(e.name, 'Admin'), sia.upload_date, sia.is_active, sia.replaced_by, sia.archived, sia.archived_at FROM supplier_invoice_attachments sia JOIN suppliers s ON sia.supplier_id=s.id LEFT JOIN employees e ON sia.uploaded_by = e.id WHERE COALESCE(sia.archived, 0) = 0 ORDER BY sia.id DESC LIMIT 500").map_err(|e| e.to_string())?;
    let items = stmt.query_map([], |row| {
        Ok(SupplierInvoiceAttachment {
            id: row.get(0)?,
            invoice_number: row.get(1)?,
            supplier_id: row.get(2)?,
            supplier_name: row.get(3)?,
            invoice_date: row.get(4)?,
            total_amount: row.get(5)?,
            paid_amount: row.get(6)?,
            file_name: row.get(7)?,
            stored_path: row.get(8)?,
            file_type: row.get(9)?,
            file_size: row.get(10)?,
            po_id: row.get(11)?,
            expense_id: row.get(12)?,
            stock_transaction_id: row.get(13)?,
            uploaded_by: row.get(14)?,
            uploader_name: row.get(15)?,
            upload_date: row.get(16)?,
            is_active: row.get::<_, i64>(17)? != 0,
            replaced_by: row.get(18)?,
            archived: row.get(19)?,
            archived_at: row.get(20)?,
        })
    }).map_err(|e| e.to_string())?.filter_map(|r| r.ok()).collect();
    Ok(items)
}

#[tauri::command]
pub fn get_archived_supplier_invoices(state: tauri::State<DbState>) -> Result<Vec<SupplierInvoiceAttachment>, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let mut stmt = conn.prepare("SELECT sia.id, sia.invoice_number, sia.supplier_id, s.name, sia.invoice_date, sia.total_amount, COALESCE((SELECT SUM(amount) FROM supplier_payments WHERE invoice_id=sia.id), 0), sia.file_name, sia.stored_path, sia.file_type, sia.file_size, sia.po_id, sia.expense_id, sia.stock_transaction_id, sia.uploaded_by, COALESCE(e.name, 'Admin'), sia.upload_date, sia.is_active, sia.replaced_by, sia.archived, sia.archived_at FROM supplier_invoice_attachments sia JOIN suppliers s ON sia.supplier_id=s.id LEFT JOIN employees e ON sia.uploaded_by = e.id WHERE COALESCE(sia.archived, 0) = 1 ORDER BY sia.id DESC").map_err(|e| e.to_string())?;
    let items = stmt.query_map([], |row| {
        Ok(SupplierInvoiceAttachment {
            id: row.get(0)?,
            invoice_number: row.get(1)?,
            supplier_id: row.get(2)?,
            supplier_name: row.get(3)?,
            invoice_date: row.get(4)?,
            total_amount: row.get(5)?,
            paid_amount: row.get(6)?,
            file_name: row.get(7)?,
            stored_path: row.get(8)?,
            file_type: row.get(9)?,
            file_size: row.get(10)?,
            po_id: row.get(11)?,
            expense_id: row.get(12)?,
            stock_transaction_id: row.get(13)?,
            uploaded_by: row.get(14)?,
            uploader_name: row.get(15)?,
            upload_date: row.get(16)?,
            is_active: row.get::<_, i64>(17)? != 0,
            replaced_by: row.get(18)?,
            archived: row.get(19)?,
            archived_at: row.get(20)?,
        })
    }).map_err(|e| e.to_string())?.filter_map(|r| r.ok()).collect();
    Ok(items)
}

#[tauri::command]
pub fn upload_supplier_invoice(state: tauri::State<DbState>, data_dir: tauri::State<DataDirState>, admin_id: Option<i64>, invoice_number: String, supplier_id: i64, invoice_date: Option<String>, total_amount: f64, source_path: String, po_id: Option<i64>, expense_id: Option<i64>, stock_transaction_id: Option<i64>) -> Result<(), String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let validated = validate_source_path(&source_path)?;
    let ext = validated.split('.').last().unwrap_or("jpg").to_lowercase();
    let filename = format!("invoice_{}_{}.{}", supplier_id, invoice_number, ext);
    let inv_dir = data_dir.0.join("supplier_invoices");
    std::fs::create_dir_all(&inv_dir).map_err(|e| e.to_string())?;
    let dest = inv_dir.join(&filename);
    let dest_str = dest.to_string_lossy().to_string();
    
    let bytes = std::fs::read(&validated).map_err(|e| format!("Gagal membaca file: {}", e))?;
    let file_size = bytes.len() as i64;
    std::fs::write(&dest, &bytes).map_err(|e| format!("Gagal menyimpan file: {}", e))?;
    
    conn.execute("INSERT INTO supplier_invoice_attachments (invoice_number, supplier_id, invoice_date, total_amount, file_name, stored_path, file_type, file_size, po_id, expense_id, stock_transaction_id, uploaded_by) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
        params![invoice_number, supplier_id, invoice_date, total_amount, filename, dest_str, ext, file_size, po_id, expense_id, stock_transaction_id, admin_id]
    ).map_err(|e| e.to_string())?;
    
    log_audit(&conn, admin_id, "upload_invoice", "supplier_invoice", None, Some(&format!("Upload invoice {} supplier #{}", invoice_number, supplier_id)));
    Ok(())
}

#[tauri::command]
pub fn replace_supplier_invoice(state: tauri::State<DbState>, data_dir: tauri::State<DataDirState>, admin_id: Option<i64>, id: i64, source_path: String) -> Result<(), String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let (inv_num, sup_id, orig_amount, orig_date): (String, i64, f64, Option<String>) = conn.query_row("SELECT invoice_number, supplier_id, total_amount, invoice_date FROM supplier_invoice_attachments WHERE id=?1", params![id], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?))).map_err(|e| e.to_string())?;
    
    let validated = validate_source_path(&source_path)?;
    let ext = validated.split('.').last().unwrap_or("jpg").to_lowercase();
    let filename = format!("invoice_{}_{}_replaced.{}", sup_id, inv_num, ext);
    let inv_dir = data_dir.0.join("supplier_invoices");
    std::fs::create_dir_all(&inv_dir).map_err(|e| e.to_string())?;
    let dest = inv_dir.join(&filename);
    let dest_str = dest.to_string_lossy().to_string();
    
    let bytes = std::fs::read(&validated).map_err(|e| format!("Gagal membaca file: {}", e))?;
    let file_size = bytes.len() as i64;
    std::fs::write(&dest, &bytes).map_err(|e| format!("Gagal menyimpan file: {}", e))?;
    
    conn.execute("UPDATE supplier_invoice_attachments SET is_active=0 WHERE id=?1", params![id]).ok();
    conn.execute("INSERT INTO supplier_invoice_attachments (invoice_number, supplier_id, total_amount, invoice_date, file_name, stored_path, file_type, file_size, uploaded_by, replaced_by) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
        params![inv_num, sup_id, orig_amount, orig_date, filename, dest_str, ext, file_size, admin_id, id]
    ).map_err(|e| e.to_string())?;
    
    log_audit(&conn, admin_id, "replace_invoice", "supplier_invoice", Some(id), Some(&format!("Replace invoice {}", inv_num)));
    Ok(())
}

#[tauri::command]
pub fn delete_supplier_invoice(state: tauri::State<DbState>, admin_id: Option<i64>, id: i64) -> Result<(), String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    conn.execute("DELETE FROM supplier_payments WHERE invoice_id=?1", params![id]).ok();
    conn.execute("DELETE FROM supplier_invoice_attachments WHERE id=?1", params![id]).map_err(|e| e.to_string())?;
    log_audit(&conn, admin_id, "delete", "supplier_invoice", Some(id), Some(&format!("Delete supplier invoice #{}", id)));
    Ok(())
}

#[tauri::command]
pub fn get_supplier_invoice_file(state: tauri::State<DbState>, id: i64) -> Result<String, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let (stored_path, file_name): (String, String) = conn.query_row("SELECT stored_path, file_name FROM supplier_invoice_attachments WHERE id=?1", params![id], |r| Ok((r.get(0)?, r.get(1)?))).map_err(|e| e.to_string())?;
    let bytes = std::fs::read(&stored_path).map_err(|e| format!("Gagal membaca file: {}", e))?;
    let mime = if file_name.ends_with(".pdf") {
        "application/pdf"
    } else if file_name.ends_with(".jpg") || file_name.ends_with(".jpeg") {
        "image/jpeg"
    } else if file_name.ends_with(".png") {
        "image/png"
    } else {
        "application/octet-stream"
    };
    let b64 = base64_encode(&bytes);
    Ok(format!("data:{};base64,{}", mime, b64))
}

#[tauri::command]
pub fn add_supplier_payment(state: tauri::State<DbState>, admin_id: Option<i64>, invoice_id: i64, amount: f64, method: String, notes: Option<String>, proof_path: Option<String>) -> Result<(), String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    conn.execute("INSERT INTO supplier_payments (invoice_id, amount, method, notes, proof_path) VALUES (?1, ?2, ?3, ?4, ?5)", params![invoice_id, amount, method, notes, proof_path]).map_err(|e| e.to_string())?;
    log_audit(&conn, admin_id, "add_payment", "supplier_invoice", Some(invoice_id), Some(&format!("Add supplier payment Rp{}", amount)));
    Ok(())
}

#[tauri::command]
pub fn get_supplier_payments(state: tauri::State<DbState>, invoice_id: i64) -> Result<Vec<SupplierPayment>, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let mut stmt = conn.prepare("SELECT id, invoice_id, amount, method, payment_date, proof_path, notes, created_at FROM supplier_payments WHERE invoice_id=?1 ORDER BY id DESC").map_err(|e| e.to_string())?;
    let items = stmt.query_map(params![invoice_id], |row| {
        Ok(SupplierPayment { id: row.get(0)?, invoice_id: row.get(1)?, amount: row.get(2)?, method: row.get(3)?, payment_date: row.get(4)?, proof_path: row.get(5)?, notes: row.get(6)?, created_at: row.get(7)? })
    }).map_err(|e| e.to_string())?.filter_map(|r| r.ok()).collect();
    Ok(items)
}

// --- PURCHASE ORDERS ---
#[tauri::command]
pub fn add_purchase_order(state: tauri::State<DbState>, admin_id: Option<i64>, supplier_id: i64, order_date: String, expected_date: Option<String>, notes: Option<String>) -> Result<i64, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    conn.execute("INSERT INTO purchase_orders (supplier_id, order_date, expected_date, notes, status, admin_id) VALUES (?1, ?2, ?3, ?4, 'pending', ?5)", params![supplier_id, order_date, expected_date, notes, admin_id]).map_err(|e| e.to_string())?;
    let id = conn.last_insert_rowid();
    log_audit(&conn, admin_id, "add", "purchase_order", Some(id), Some(&format!("Add PO #{}", id)));
    Ok(id)
}

#[tauri::command]
pub fn get_purchase_orders(state: tauri::State<DbState>) -> Result<Vec<PurchaseOrder>, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let mut stmt = conn.prepare("SELECT id, supplier_id, order_date, expected_date, status, notes, admin_id, created_at, approval_status, approved_by, approval_date, archived, archived_at FROM purchase_orders WHERE COALESCE(archived, 0) = 0 ORDER BY id DESC").map_err(|e| e.to_string())?;
    let items = stmt.query_map([], |row| {
        Ok(PurchaseOrder { id: row.get(0)?, supplier_id: row.get(1)?, order_date: row.get(2)?, expected_date: row.get(3)?, status: row.get(4)?, notes: row.get(5)?, admin_id: row.get(6)?, created_at: row.get(7)?, approval_status: row.get(8)?, approved_by: row.get(9)?, approval_date: row.get(10)?, archived: row.get(11)?, archived_at: row.get(12)? })
    }).map_err(|e| e.to_string())?.filter_map(|r| r.ok()).collect();
    Ok(items)
}

#[tauri::command]
pub fn get_archived_purchase_orders(state: tauri::State<DbState>) -> Result<Vec<PurchaseOrder>, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let mut stmt = conn.prepare("SELECT id, supplier_id, order_date, expected_date, status, notes, admin_id, created_at, approval_status, approved_by, approval_date, archived, archived_at FROM purchase_orders WHERE COALESCE(archived, 0) = 1 ORDER BY id DESC").map_err(|e| e.to_string())?;
    let items = stmt.query_map([], |row| {
        Ok(PurchaseOrder { id: row.get(0)?, supplier_id: row.get(1)?, order_date: row.get(2)?, expected_date: row.get(3)?, status: row.get(4)?, notes: row.get(5)?, admin_id: row.get(6)?, created_at: row.get(7)?, approval_status: row.get(8)?, approved_by: row.get(9)?, approval_date: row.get(10)?, archived: row.get(11)?, archived_at: row.get(12)? })
    }).map_err(|e| e.to_string())?.filter_map(|r| r.ok()).collect();
    Ok(items)
}

#[tauri::command]
pub fn add_po_item(state: tauri::State<DbState>, po_id: i64, part_id: i64, qty: i64, price: f64) -> Result<(), String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    conn.execute("INSERT INTO purchase_order_items (po_id, part_id, qty, price) VALUES (?1, ?2, ?3, ?4)", params![po_id, part_id, qty, price]).map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn get_po_items(state: tauri::State<DbState>, po_id: i64) -> Result<Vec<PurchaseOrderItem>, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let mut stmt = conn.prepare("SELECT id, po_id, part_id, qty, price FROM purchase_order_items WHERE po_id=?1").map_err(|e| e.to_string())?;
    let items = stmt.query_map(params![po_id], |row| {
        Ok(PurchaseOrderItem { id: row.get(0)?, po_id: row.get(1)?, part_id: row.get(2)?, qty: row.get(3)?, price: row.get(4)? })
    }).map_err(|e| e.to_string())?.filter_map(|r| r.ok()).collect();
    Ok(items)
}

#[tauri::command]
pub fn update_purchase_order(state: tauri::State<DbState>, admin_id: Option<i64>, id: i64, status: String) -> Result<(), String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let old_status: String = conn.query_row("SELECT status FROM purchase_orders WHERE id=?1", params![id], |r| r.get(0)).map_err(|e| e.to_string())?;
    
    conn.execute("UPDATE purchase_orders SET status=?1 WHERE id=?2", params![status, id]).map_err(|e| e.to_string())?;
    
    let is_completed = status == "completed" || status == "diterima";
    let was_already_completed = old_status == "completed" || old_status == "diterima";
    
    if is_completed && !was_already_completed {
        let mut stmt = conn.prepare("SELECT part_id, qty FROM purchase_order_items WHERE po_id=?1").map_err(|e| e.to_string())?;
        let items: Vec<(i64, i64)> = stmt.query_map(params![id], |r| Ok((r.get(0)?, r.get(1)?))).map_err(|e| e.to_string())?.filter_map(|r| r.ok()).collect();
        drop(stmt);
        
        for (part_id, qty) in items {
            conn.execute("UPDATE spare_parts SET qty = qty + ?1 WHERE id = ?2", params![qty, part_id]).ok();
            conn.execute("INSERT INTO stock_transactions (part_id, qty, type, reason) VALUES (?1, ?2, 'masuk', 'PO Selesai')", params![part_id, qty]).ok();
        }
    }
    
    log_audit(&conn, admin_id, "update", "purchase_order", Some(id), Some(&format!("Update PO #{} status={}", id, status)));
    Ok(())
}

#[tauri::command]
pub fn delete_purchase_order(state: tauri::State<DbState>, admin_id: Option<i64>, id: i64) -> Result<(), String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    conn.execute("DELETE FROM purchase_order_items WHERE po_id=?1", params![id]).ok();
    conn.execute("DELETE FROM purchase_orders WHERE id=?1", params![id]).map_err(|e| e.to_string())?;
    log_audit(&conn, admin_id, "delete", "purchase_order", Some(id), Some(&format!("Delete PO #{}", id)));
    Ok(())
}
