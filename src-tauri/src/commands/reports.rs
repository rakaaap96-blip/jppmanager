use printpdf::*;
use std::fs::File;
use std::io::BufWriter;
use rusqlite::params;
use crate::db::{DbState, get_company_name, base64_encode};
use crate::models::{InventoryReport, MechanicReport, CashAdvanceReport, FinancialReport, VehicleCostReport, SupplierReport, DriverReport, InvoiceComplianceReport, OwnerDashboardStats, Part, StockTransaction, MechanicStat, CashAdvanceWithDriver, MonthlyExpense, TopVehicleCost, TopSparePart, VehicleExpiry, RepairSummary, SupplierStat, SupplierInvoiceStat};

#[tauri::command]
pub fn generate_invoice_pdf(state: tauri::State<DbState>, invoice_id: i64) -> Result<String, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let company_name = get_company_name(&conn);
    
    let (doc, page1, layer1) = PdfDocument::new("Invoice", Mm(210.0), Mm(297.0), "Layer 1");
    let font = doc.add_builtin_font(BuiltinFont::Courier).map_err(|e| e.to_string())?;
    let current_layer = doc.get_page(page1).get_layer(layer1);
    current_layer.use_text(format!("Invoice #{}", invoice_id), 12.0, Mm(20.0), Mm(270.0), &font);
    current_layer.use_text(company_name, 10.0, Mm(20.0), Mm(260.0), &font);

    let mut buf_writer = BufWriter::new(Vec::new());
    doc.save(&mut buf_writer).map_err(|e| e.to_string())?;
    let buffer = buf_writer.into_inner().map_err(|e| e.to_string())?;
    Ok(base64_encode(&buffer))
}

#[tauri::command]
pub fn get_inventory_report(state: tauri::State<DbState>) -> Result<InventoryReport, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let total_parts: i64 = conn.query_row("SELECT COUNT(*) FROM spare_parts", [], |r| r.get(0)).unwrap_or(0);
    let total_stock_in: i64 = conn.query_row("SELECT COALESCE(SUM(qty), 0) FROM stock_transactions WHERE type='masuk'", [], |r| r.get(0)).unwrap_or(0);
    let total_stock_out: i64 = conn.query_row("SELECT COALESCE(SUM(qty), 0) FROM stock_transactions WHERE type='keluar'", [], |r| r.get(0)).unwrap_or(0);
    
    let mut stmt = conn.prepare("SELECT id, name, sku, qty, min_qty, unit, category FROM spare_parts WHERE qty <= min_qty AND min_qty > 0").map_err(|e| e.to_string())?;
    let low_stock_parts = stmt.query_map([], |row| {
        Ok(Part { id: row.get(0)?, name: row.get(1)?, sku: row.get(2)?, qty: row.get(3)?, min_qty: row.get(4)?, unit: row.get(5)?, category: row.get(6)? })
    }).map_err(|e| e.to_string())?.filter_map(|r| r.ok()).collect();
    
    let mut stmt = conn.prepare("SELECT t.id, t.part_id, t.qty, t.type, t.reason, t.admin_id, t.created_at, p.name, t.supplier_id, s.name FROM stock_transactions t JOIN spare_parts p ON t.part_id=p.id LEFT JOIN suppliers s ON t.supplier_id=s.id ORDER BY t.id DESC LIMIT 10").map_err(|e| e.to_string())?;
    let recent_transactions = stmt.query_map([], |row| {
        Ok(StockTransaction { id: row.get(0)?, part_id: row.get(1)?, qty: row.get(2)?, r#type: row.get(3)?, reason: row.get(4)?, admin_id: row.get(5)?, created_at: row.get(6)?, part_name: row.get(7)?, supplier_id: row.get(8)?, supplier_name: row.get(9)? })
    }).map_err(|e| e.to_string())?.filter_map(|r| r.ok()).collect();
    
    let total_expenses: f64 = conn.query_row("SELECT COALESCE(SUM(qty * price), 0) FROM purchase_order_items poi JOIN purchase_orders po ON poi.po_id=po.id WHERE po.status IN ('completed', 'diterima')", [], |r| r.get(0)).unwrap_or(0.0);
    
    Ok(InventoryReport { total_parts, total_stock_in, total_stock_out, low_stock_parts, recent_transactions, total_expenses })
}

#[tauri::command]
pub fn get_mechanic_report(state: tauri::State<DbState>) -> Result<MechanicReport, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let total_repairs: i64 = conn.query_row("SELECT COUNT(*) FROM repairs", [], |r| r.get(0)).unwrap_or(0);
    let completed_repairs: i64 = conn.query_row("SELECT COUNT(*) FROM repairs WHERE status='completed' OR status='selesai'", [], |r| r.get(0)).unwrap_or(0);
    let total_cost: f64 = conn.query_row("SELECT COALESCE(SUM(total_cost), 0) FROM repairs", [], |r| r.get(0)).unwrap_or(0.0);
    
    let mut stmt = conn.prepare("SELECT e.id, e.name, COUNT(r.id) as count, COALESCE(SUM(r.total_cost), 0) as total FROM employees e LEFT JOIN repairs r ON e.id=r.mechanic_id WHERE e.employee_type='mechanic' GROUP BY e.id").map_err(|e| e.to_string())?;
    let mechanics = stmt.query_map([], |row| {
        Ok(MechanicStat { mechanic_id: row.get(0)?, mechanic_name: row.get(1)?, repair_count: row.get(2)?, total_cost: row.get(3)? })
    }).map_err(|e| e.to_string())?.filter_map(|r| r.ok()).collect();
    
    Ok(MechanicReport { total_repairs, completed_repairs, total_cost, mechanics })
}

#[tauri::command]
pub fn get_cash_advance_report(state: tauri::State<DbState>) -> Result<CashAdvanceReport, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let total_issued: f64 = conn.query_row("SELECT COALESCE(SUM(disbursed_amount), 0) FROM cash_advances WHERE approval_status IN ('paid', 'settled')", [], |r| r.get(0)).unwrap_or(0.0);
    let total_repaid: f64 = conn.query_row("SELECT COALESCE(SUM(amount), 0) FROM cash_advance_repayments", [], |r| r.get(0)).unwrap_or(0.0);
    let outstanding = total_issued - total_repaid;
    
    let mut stmt = conn.prepare("SELECT ca.id, d.name, ca.amount, COALESCE((SELECT SUM(amount) FROM cash_advance_repayments WHERE cash_advance_id=ca.id), 0) as repaid, ca.request_date, ca.approval_status FROM cash_advances ca JOIN drivers d ON ca.driver_id=d.id ORDER BY ca.id DESC LIMIT 100").map_err(|e| e.to_string())?;
    let advances = stmt.query_map([], |row| {
        let amt: f64 = row.get(2)?;
        let rep: f64 = row.get(3)?;
        Ok(CashAdvanceWithDriver { id: row.get(0)?, driver_name: row.get(1)?, amount: amt, repaid: rep, outstanding: amt - rep, request_date: row.get(4)?, approval_status: row.get(5)? })
    }).map_err(|e| e.to_string())?.filter_map(|r| r.ok()).collect();
    
    Ok(CashAdvanceReport { total_issued, total_repaid, outstanding, advances })
}

#[tauri::command]
pub fn get_financial_report(state: tauri::State<DbState>) -> Result<FinancialReport, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let total_inventory_expense: f64 = conn.query_row("SELECT COALESCE(SUM(qty * price), 0) FROM purchase_order_items poi JOIN purchase_orders po ON poi.po_id=po.id WHERE po.status IN ('completed', 'diterima')", [], |r| r.get(0)).unwrap_or(0.0);
    let total_repair_expense: f64 = conn.query_row("SELECT COALESCE(SUM(total_cost), 0) FROM repairs", [], |r| r.get(0)).unwrap_or(0.0);
    let total_kasbon: f64 = conn.query_row("SELECT COALESCE(SUM(disbursed_amount), 0) FROM cash_advances WHERE approval_status IN ('paid', 'settled')", [], |r| r.get(0)).unwrap_or(0.0);
    let total_operational: f64 = conn.query_row("SELECT COALESCE(SUM(amount), 0) FROM expense_payments", [], |r| r.get(0)).unwrap_or(0.0);
    
    let mut stmt = conn.prepare("
        SELECT strftime('%Y-%m', created_at) as month,
        SUM(CASE WHEN entity_type='inventory' THEN cost ELSE 0 END),
        SUM(CASE WHEN entity_type='repair' THEN cost ELSE 0 END),
        SUM(CASE WHEN entity_type='kasbon' THEN cost ELSE 0 END)
        FROM (
            SELECT order_date as created_at, 'inventory' as entity_type, (SELECT SUM(qty*price) FROM purchase_order_items WHERE po_id=po.id) as cost FROM purchase_orders po WHERE status IN ('completed', 'diterima')
            UNION ALL
            SELECT created_at, 'repair' as entity_type, total_cost as cost FROM repairs
            UNION ALL
            SELECT created_at, 'kasbon' as entity_type, disbursed_amount as cost FROM cash_advances WHERE approval_status IN ('paid', 'settled')
        ) GROUP BY month ORDER BY month DESC LIMIT 12
    ").map_err(|e| e.to_string())?;
    
    let monthly_breakdown = stmt.query_map([], |row| {
        Ok(MonthlyExpense { month: row.get(0)?, inventory: row.get(1)?, repairs: row.get(2)?, kasbon: row.get(3)? })
    }).map_err(|e| e.to_string())?.filter_map(|r| r.ok()).collect();
    
    Ok(FinancialReport { total_inventory_expense, total_repair_expense, total_kasbon, total_operational, monthly_breakdown })
}

#[tauri::command]
pub fn get_vehicle_cost_report(state: tauri::State<DbState>) -> Result<Vec<VehicleCostReport>, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let mut stmt = conn.prepare("SELECT v.id, v.plate, COALESCE(SUM(r.total_cost), 0) FROM vehicles v LEFT JOIN repairs r ON v.id=r.vehicle_id GROUP BY v.id").map_err(|e| e.to_string())?;
    let items = stmt.query_map([], |row| {
        let cost: f64 = row.get(2)?;
        Ok(VehicleCostReport { vehicle_id: row.get(0)?, plate: row.get(1)?, total_repair_cost: cost, total_cost: cost })
    }).map_err(|e| e.to_string())?.filter_map(|r| r.ok()).collect();
    Ok(items)
}

#[tauri::command]
pub fn get_supplier_report(state: tauri::State<DbState>) -> Result<SupplierReport, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let total_orders: i64 = conn.query_row("SELECT COUNT(*) FROM purchase_orders", [], |r| r.get(0)).unwrap_or(0);
    let total_spent: f64 = conn.query_row("SELECT COALESCE(SUM(qty*price), 0) FROM purchase_order_items poi JOIN purchase_orders po ON poi.po_id=po.id WHERE po.status IN ('completed', 'diterima')", [], |r| r.get(0)).unwrap_or(0.0);
    let pending_orders: i64 = conn.query_row("SELECT COUNT(*) FROM purchase_orders WHERE status='pending'", [], |r| r.get(0)).unwrap_or(0);
    
    let mut stmt = conn.prepare("SELECT s.id, s.name, COUNT(po.id), COALESCE(SUM((SELECT SUM(qty*price) FROM purchase_order_items WHERE po_id=po.id)), 0) FROM suppliers s LEFT JOIN purchase_orders po ON s.id=po.supplier_id GROUP BY s.id").map_err(|e| e.to_string())?;
    let supplier_stats = stmt.query_map([], |row| {
        Ok(SupplierStat { supplier_id: row.get(0)?, supplier_name: row.get(1)?, order_count: row.get(2)?, total_spent: row.get(3)? })
    }).map_err(|e| e.to_string())?.filter_map(|r| r.ok()).collect();
    
    Ok(SupplierReport { total_orders, total_spent, pending_orders, supplier_stats })
}

#[tauri::command]
pub fn get_driver_report(state: tauri::State<DbState>) -> Result<Vec<DriverReport>, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let mut stmt = conn.prepare("SELECT d.id, d.name, d.phone, d.license_number, v.plate, COALESCE((SELECT SUM(disbursed_amount) FROM cash_advances WHERE driver_id=d.id), 0), COALESCE((SELECT SUM(r.amount) FROM cash_advance_repayments r JOIN cash_advances ca ON r.cash_advance_id=ca.id WHERE ca.driver_id=d.id), 0) FROM drivers d LEFT JOIN vehicles v ON d.vehicle_id=v.id").map_err(|e| e.to_string())?;
    let items = stmt.query_map([], |row| {
        let total_kasbon: f64 = row.get(5)?;
        let total_repaid: f64 = row.get(6)?;
        Ok(DriverReport {
            driver_id: row.get(0)?,
            driver_name: row.get(1)?,
            phone: row.get(2)?,
            license_number: row.get(3)?,
            assigned_vehicle_plate: row.get(4)?,
            total_kasbon,
            total_repaid,
            outstanding_balance: total_kasbon - total_repaid,
        })
    }).map_err(|e| e.to_string())?.filter_map(|r| r.ok()).collect();
    Ok(items)
}

#[tauri::command]
pub fn get_invoice_compliance(state: tauri::State<DbState>) -> Result<InvoiceComplianceReport, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let total_pos: i64 = conn.query_row("SELECT COUNT(*) FROM purchase_orders", [], |r| r.get(0)).unwrap_or(0);
    let total_attached: i64 = conn.query_row("SELECT COUNT(DISTINCT po_id) FROM supplier_invoice_attachments WHERE po_id IS NOT NULL", [], |r| r.get(0)).unwrap_or(0);
    let total_missing = total_pos - total_attached;
    let compliance_pct = if total_pos > 0 { (total_attached as f64 / total_pos as f64) * 100.0 } else { 100.0 };
    
    let mut stmt = conn.prepare("SELECT s.id, s.name, COUNT(po.id) as total, COUNT(sia.id) as with_inv FROM suppliers s LEFT JOIN purchase_orders po ON s.id=po.supplier_id LEFT JOIN supplier_invoice_attachments sia ON po.id=sia.po_id GROUP BY s.id").map_err(|e| e.to_string())?;
    let by_supplier = stmt.query_map([], |row| {
        let tot: i64 = row.get(2)?;
        let with_inv: i64 = row.get(3)?;
        Ok(SupplierInvoiceStat { supplier_id: row.get(0)?, supplier_name: row.get(1)?, total_pos: tot, with_invoice: with_inv, without_invoice: tot - with_inv })
    }).map_err(|e| e.to_string())?.filter_map(|r| r.ok()).collect();
    
    Ok(InvoiceComplianceReport { total_attached, total_missing, compliance_pct, by_supplier })
}

#[tauri::command]
pub fn get_owner_kpi_stats(state: tauri::State<DbState>) -> Result<OwnerDashboardStats, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    
    let total_expenses_this_month: f64 = conn.query_row("SELECT COALESCE(SUM(amount), 0) FROM expense_payments WHERE strftime('%Y-%m', payment_date) = strftime('%Y-%m', 'now')", [], |r| r.get(0)).unwrap_or(0.0);
    let total_expenses_this_year: f64 = conn.query_row("SELECT COALESCE(SUM(amount), 0) FROM expense_payments WHERE strftime('%Y', payment_date) = strftime('%Y', 'now')", [], |r| r.get(0)).unwrap_or(0.0);
    
    let mut stmt = conn.prepare("SELECT v.id, v.plate, COALESCE(SUM(r.total_cost), 0) as total FROM vehicles v LEFT JOIN repairs r ON v.id=r.vehicle_id GROUP BY v.id ORDER BY total DESC LIMIT 5").map_err(|e| e.to_string())?;
    let top_vehicle_costs = stmt.query_map([], |row| {
        let cost: f64 = row.get(2)?;
        Ok(TopVehicleCost { vehicle_id: row.get(0)?, plate: row.get(1)?, total_repair_cost: cost, total_cost: cost })
    }).map_err(|e| e.to_string())?.filter_map(|r| r.ok()).collect();
    
    let mut stmt = conn.prepare("SELECT t.part_id, p.name, SUM(t.qty) as usage FROM stock_transactions t JOIN spare_parts p ON t.part_id=p.id WHERE t.type='keluar' GROUP BY t.part_id ORDER BY usage DESC LIMIT 5").map_err(|e| e.to_string())?;
    let top_spare_parts = stmt.query_map([], |row| {
        Ok(TopSparePart { part_id: row.get(0)?, part_name: row.get(1)?, usage_count: row.get(2)? })
    }).map_err(|e| e.to_string())?.filter_map(|r| r.ok()).collect();
    
    let total_active_cash_advances: i64 = conn.query_row("SELECT COUNT(*) FROM cash_advances WHERE approval_status IN ('paid', 'partial')", [], |r| r.get(0)).unwrap_or(0);
    
    let total_issued: f64 = conn.query_row("SELECT COALESCE(SUM(disbursed_amount), 0) FROM cash_advances WHERE approval_status IN ('paid', 'partial', 'settled')", [], |r| r.get(0)).unwrap_or(0.0);
    let total_repaid: f64 = conn.query_row("SELECT COALESCE(SUM(amount), 0) FROM cash_advance_repayments", [], |r| r.get(0)).unwrap_or(0.0);
    let total_outstanding_kasbon = total_issued - total_repaid;
    
    let critical_inventory_items: i64 = conn.query_row("SELECT COUNT(*) FROM spare_parts WHERE qty <= min_qty AND min_qty > 0", [], |r| r.get(0)).unwrap_or(0);
    
    let mut stmt = conn.prepare("SELECT id, plate, stnk_expiry FROM vehicles WHERE stnk_expiry IS NOT NULL AND julianday(stnk_expiry) - julianday('now') <= 30").map_err(|e| e.to_string())?;
    let upcoming_stnk = stmt.query_map([], |row| {
        Ok(VehicleExpiry { vehicle_id: row.get(0)?, plate: row.get(1)?, expiry_date: row.get(2)?, expiry_type: "stnk".to_string() })
    }).map_err(|e| e.to_string())?.filter_map(|r| r.ok()).collect();
    
    let mut stmt = conn.prepare("SELECT id, plate, kir_expiry FROM vehicles WHERE kir_expiry IS NOT NULL AND julianday(kir_expiry) - julianday('now') <= 30").map_err(|e| e.to_string())?;
    let upcoming_kir = stmt.query_map([], |row| {
        Ok(VehicleExpiry { vehicle_id: row.get(0)?, plate: row.get(1)?, expiry_date: row.get(2)?, expiry_type: "kir".to_string() })
    }).map_err(|e| e.to_string())?.filter_map(|r| r.ok()).collect();
    
    let mut stmt = conn.prepare("SELECT r.id, r.vehicle_id, v.plate, r.description, r.status, r.total_cost, r.created_at FROM repairs r JOIN vehicles v ON r.vehicle_id=v.id ORDER BY r.id DESC LIMIT 5").map_err(|e| e.to_string())?;
    let recent_repairs = stmt.query_map([], |row| {
        Ok(RepairSummary { id: row.get(0)?, vehicle_id: row.get(1)?, plate: row.get(2)?, description: row.get(3)?, status: row.get(4)?, total_cost: row.get(5)?, created_at: row.get(6)? })
    }).map_err(|e| e.to_string())?.filter_map(|r| r.ok()).collect();
    
    let recent_inventory_movements: i64 = conn.query_row("SELECT COUNT(*) FROM stock_transactions WHERE julianday('now') - julianday(created_at) <= 30", [], |r| r.get(0)).unwrap_or(0);
    let recent_payments_total: f64 = conn.query_row("SELECT COALESCE(SUM(amount), 0) FROM payments WHERE julianday('now') - julianday(date) <= 30", [], |r| r.get(0)).unwrap_or(0.0);
    
    Ok(OwnerDashboardStats {
        total_expenses_this_month,
        total_expenses_this_year,
        top_vehicle_costs,
        top_spare_parts,
        total_active_cash_advances,
        total_outstanding_kasbon,
        critical_inventory_items,
        upcoming_stnk,
        upcoming_kir,
        recent_repairs,
        recent_inventory_movements,
        recent_payments_total,
    })
}

#[tauri::command]
pub fn generate_pdf_report(state: tauri::State<DbState>, report_type: String, file_path: String) -> Result<String, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let company_name = get_company_name(&conn);
    
    let label = format!("LAPORAN {}", report_type.to_uppercase());
    let (doc, page_idx, layer_idx) = PdfDocument::new(&label, Mm(210.0), Mm(297.0), "Layer 1");
    let layer = doc.get_page(page_idx).get_layer(layer_idx);
    let font = doc.add_builtin_font(BuiltinFont::Courier).map_err(|e| e.to_string())?;
    
    let x = Mm(20.0);
    let mut y = Mm(270.0);
    layer.use_text("JPP MANAGER", 18.0, x, y, &font);
    y = y - Mm(10.0);
    layer.use_text(&company_name, 11.0, x, y, &font);
    y = y - Mm(14.0);
    layer.use_text(&label, 14.0, x, y, &font);
    y = y - Mm(10.0);
    
    let time_str = chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
    layer.use_text(format!("Generated at: {}", time_str), 10.0, x, y, &font);
    
    let path = std::path::PathBuf::from(&file_path);
    if let Some(parent) = path.parent() { std::fs::create_dir_all(parent).ok(); }
    let file = File::create(&path).map_err(|e| e.to_string())?;
    doc.save(&mut BufWriter::new(file)).map_err(|e| e.to_string())?;
    Ok(path.to_string_lossy().to_string())
}
