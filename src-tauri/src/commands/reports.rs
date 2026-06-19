use crate::db::{get_company_name, DbState};
use crate::models::{
    CashAdvanceReport, CashAdvanceWithDriver, DriverReport, FinancialReport, InventoryReport,
    InvoiceComplianceReport, MechanicReport, MechanicStat, MonthlyExpense, OwnerDashboardStats,
    Part, RepairSummary, StockTransaction, SupplierInvoiceStat, SupplierReport, SupplierStat,
    TopSparePart, TopVehicleCost, VehicleCostReport, VehicleExpiry,
};
use chrono::Local;
use printpdf::{BuiltinFont, Color, Greyscale, Mm, PdfDocument, PdfLayerReference};
use rusqlite::params;
use std::fs::File;
use std::io::BufWriter;

const TOP_GAP: f64 = 40.0; // Mm gap for letterhead

fn draw_line(layer: &PdfLayerReference, x_start: Mm, x_end: Mm, y: Mm, thickness: f32) {
    let points = vec![(printpdf::Point::new(x_start, y), false), (printpdf::Point::new(x_end, y), false)];
    layer.set_outline_thickness(thickness);
    layer.add_line(printpdf::Line {
        points,
        is_closed: false,
    });
}

fn draw_rect(layer: &PdfLayerReference, x: Mm, y: Mm, w: Mm, h: Mm, _fill: Option<Color>) {
    let points = vec![
        (printpdf::Point::new(x, y), false),
        (printpdf::Point::new(x + w, y), false),
        (printpdf::Point::new(x + w, y + h), false),
        (printpdf::Point::new(x, y + h), false),
    ];
    layer.set_outline_thickness(0.1);
    layer.add_line(printpdf::Line {
        points,
        is_closed: true,
    });
}

#[tauri::command]
pub fn generate_invoice_pdf(
    state: tauri::State<DbState>,
    invoice_id: i64,
    file_path: String,
) -> Result<String, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let company_name = get_company_name(&conn);

    // Fetch invoice
    let (client_id, total, paid, status, due_date, created_at): (
        i64,
        f64,
        f64,
        String,
        Option<String>,
        String,
    ) = conn
        .query_row(
            "SELECT client_id, total, paid, status, due_date, created_at FROM invoices WHERE id=?1",
            params![invoice_id],
            |r| {
                Ok((
                    r.get(0)?,
                    r.get(1)?,
                    r.get(2)?,
                    r.get(3)?,
                    r.get(4)?,
                    r.get(5)?,
                ))
            },
        )
        .map_err(|e| e.to_string())?;

    // Fetch client name
    let client_name: String = conn
        .query_row(
            "SELECT name FROM clients WHERE id=?1",
            params![client_id],
            |r| r.get(0),
        )
        .map_err(|e| e.to_string())?;

    // Fetch invoice items
    let mut stmt = conn
        .prepare(
            "SELECT description, qty, price, (qty * price) AS total FROM invoice_items WHERE invoice_id=?1",
        )
        .map_err(|e| e.to_string())?;
    let items: Vec<(String, i64, f64, f64)> = stmt
        .query_map(params![invoice_id], |r| {
            Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?))
        })
        .map_err(|e| e.to_string())?
        .filter_map(std::result::Result::ok)
        .collect();

    // Fetch payments
    let mut stmt = conn
        .prepare(
            "SELECT amount, method, date FROM payments WHERE invoice_id=?1 ORDER BY id",
        )
        .map_err(|e| e.to_string())?;
    let payments: Vec<(f64, String, String)> = stmt
        .query_map(params![invoice_id], |r| {
            Ok((r.get(0)?, r.get(1)?, r.get(2)?))
        })
        .map_err(|e| e.to_string())?
        .filter_map(std::result::Result::ok)
        .collect();

    let (doc, page_idx, layer_idx) = PdfDocument::new("Invoice", Mm(210.0), Mm(297.0), "Layer 1");
    let font = doc
        .add_builtin_font(BuiltinFont::Helvetica)
        .map_err(|e| e.to_string())?;
    let font_bold = doc
        .add_builtin_font(BuiltinFont::HelveticaBold)
        .map_err(|e| e.to_string())?;
    let layer = doc.get_page(page_idx).get_layer(layer_idx);

    let x_start = Mm(20.0);
    let x_end = Mm(190.0);
    let mut y = Mm(297.0 - TOP_GAP as f32);

    // Header - Company Info
    layer.use_text("JPP MANAGER", 20.0, x_start, y, &font_bold);
    y -= Mm(8.0);
    layer.use_text(&company_name, 11.0, x_start, y, &font);
    
    // Invoice Title & Info (Right Aligned concept)
    y -= Mm(12.0);
    layer.use_text(format!("INVOICE #{invoice_id}"), 16.0, x_start, y, &font_bold);
    
    y -= Mm(10.0);
    draw_line(&layer, x_start, x_end, y + Mm(2.0), 0.5);

    // Metadata
    y -= Mm(6.0);
    layer.use_text(format!("Klien: {client_name}"), 10.0, x_start, y, &font_bold);
    layer.use_text(format!("Tanggal: {}", &created_at[..10.min(created_at.len())]), 10.0, Mm(140.0), y, &font);
    
    y -= Mm(6.0);
    layer.use_text(format!("Status: {status}"), 10.0, x_start, y, &font);
    if let Some(ref dd) = due_date {
        layer.use_text(format!("Jatuh Tempo: {dd}"), 10.0, Mm(140.0), y, &font);
    }
    
    y -= Mm(12.0);

    // Table Header
    draw_rect(&layer, x_start, y - Mm(2.0), x_end - x_start, Mm(8.0), Some(Color::Greyscale(Greyscale::new(0.9, None))));
    layer.use_text("DESKRIPSI", 10.0, x_start + Mm(2.0), y, &font_bold);
    layer.use_text("QTY", 10.0, Mm(120.0), y, &font_bold);
    layer.use_text("HARGA", 10.0, Mm(140.0), y, &font_bold);
    layer.use_text("TOTAL", 10.0, Mm(170.0), y, &font_bold);
    y -= Mm(8.0);

    // Items
    for (i, item) in items.iter().enumerate() {
        if y < Mm(40.0) { break; }
        
        if i % 2 == 1 {
            draw_rect(&layer, x_start, y - Mm(2.0), x_end - x_start, Mm(7.0), Some(Color::Greyscale(Greyscale::new(0.95, None))));
        }

        let desc = if item.0.len() > 45 { format!("{}...", &item.0[..42]) } else { item.0.clone() };
        layer.use_text(desc, 9.0, x_start + Mm(2.0), y, &font);
        layer.use_text(item.1.to_string(), 9.0, Mm(120.0), y, &font);
        layer.use_text(format!("{:.0}", item.2), 9.0, Mm(140.0), y, &font);
        layer.use_text(format!("{:.0}", item.3), 9.0, Mm(170.0), y, &font);
        y -= Mm(7.0);
    }

    y -= Mm(10.0);
    draw_line(&layer, Mm(130.0), x_end, y + Mm(5.0), 0.2);
    
    // Totals
    layer.use_text("TOTAL:", 10.0, Mm(140.0), y, &font_bold);
    layer.use_text(format!("Rp{total:.0}"), 10.0, Mm(170.0), y, &font_bold);
    y -= Mm(6.0);
    layer.use_text("DIBAYAR:", 10.0, Mm(140.0), y, &font);
    layer.use_text(format!("Rp{paid:.0}"), 10.0, Mm(170.0), y, &font);
    y -= Mm(6.0);
    layer.use_text("SISA:", 10.0, Mm(140.0), y, &font_bold);
    layer.use_text(format!("Rp{:.0}", total - paid), 10.0, Mm(170.0), y, &font_bold);
    
    y -= Mm(15.0);

    // Payments section
    if !payments.is_empty() {
        layer.use_text("RIWAYAT PEMBAYARAN", 11.0, x_start, y, &font_bold);
        y -= Mm(6.0);
        draw_line(&layer, x_start, x_end, y + Mm(4.0), 0.2);
        
        for p in &payments {
            if y < Mm(20.0) { break; }
            let line = format!("Rp{:.0} via {} pada {}", p.0, p.1, &p.2[..10.min(p.2.len())]);
            layer.use_text(line, 9.0, x_start, y, &font);
            y -= Mm(5.0);
        }
    }

    let path = std::path::PathBuf::from(&file_path);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).ok();
    }
    let file = File::create(&path).map_err(|e| e.to_string())?;
    doc.save(&mut BufWriter::new(file))
        .map_err(|e| e.to_string())?;
    Ok(path.to_string_lossy().to_string())
}

#[tauri::command]
pub fn get_inventory_report(state: tauri::State<DbState>) -> Result<InventoryReport, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;

    let total_parts: i64 = conn
        .query_row("SELECT COUNT(*) FROM spare_parts", [], |r| r.get(0))
        .unwrap_or(0);
    let total_stock_in: i64 = conn
        .query_row(
            "SELECT COALESCE(SUM(qty), 0) FROM stock_transactions WHERE type='masuk'",
            [],
            |r| r.get(0),
        )
        .unwrap_or(0);
    let total_stock_out: i64 = conn
        .query_row(
            "SELECT COALESCE(SUM(qty), 0) FROM stock_transactions WHERE type='keluar'",
            [],
            |r| r.get(0),
        )
        .unwrap_or(0);

    let mut stmt = conn.prepare("SELECT id, name, sku, qty, min_qty, unit, category FROM spare_parts WHERE qty <= min_qty AND min_qty > 0").map_err(|e| e.to_string())?;
    let low_stock_parts = stmt
        .query_map([], |row| {
            Ok(Part {
                id: row.get(0)?,
                name: row.get(1)?,
                sku: row.get(2)?,
                qty: row.get(3)?,
                min_qty: row.get(4)?,
                unit: row.get(5)?,
                category: row.get(6)?,
            })
        })
        .map_err(|e| e.to_string())?
        .filter_map(std::result::Result::ok)
        .collect();

    let mut stmt = conn.prepare("SELECT st.id, st.part_id, st.qty, st.type, st.reason, st.admin_id, st.created_at, sp.name, st.supplier_id, s.name FROM stock_transactions st JOIN spare_parts sp ON st.part_id = sp.id LEFT JOIN suppliers s ON st.supplier_id = s.id ORDER BY st.id DESC LIMIT 10").map_err(|e| e.to_string())?;
    let recent_transactions = stmt
        .query_map([], |row| {
            Ok(StockTransaction {
                id: row.get(0)?,
                part_id: row.get(1)?,
                qty: row.get(2)?,
                r#type: row.get(3)?,
                reason: row.get(4)?,
                admin_id: row.get(5)?,
                created_at: row.get(6)?,
                part_name: Some(row.get(7)?),
                supplier_id: row.get(8)?,
                supplier_name: row.get(9)?,
            })
        })
        .map_err(|e| e.to_string())?
        .filter_map(std::result::Result::ok)
        .collect();

    let total_expenses: f64 = conn.query_row("SELECT COALESCE(SUM(st.qty * COALESCE((SELECT price FROM purchase_order_items WHERE part_id=st.part_id ORDER BY id DESC LIMIT 1), 0)), 0) FROM stock_transactions st WHERE st.type='masuk'", [], |r| r.get(0)).unwrap_or(0.0);

    Ok(InventoryReport {
        total_parts,
        total_stock_in,
        total_stock_out,
        low_stock_parts,
        recent_transactions,
        total_expenses,
    })
}

#[tauri::command]
pub fn get_mechanic_report(state: tauri::State<DbState>) -> Result<MechanicReport, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;

    let total_repairs: i64 = conn
        .query_row("SELECT COUNT(*) FROM repairs", [], |r| r.get(0))
        .unwrap_or(0);
    let completed_repairs: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM repairs WHERE status='completed'",
            [],
            |r| r.get(0),
        )
        .unwrap_or(0);
    let total_cost: f64 = conn
        .query_row(
            "SELECT COALESCE(SUM(total_cost), 0) FROM repairs",
            [],
            |r| r.get(0),
        )
        .unwrap_or(0.0);

    let mut stmt = conn.prepare("SELECT m.id, m.name, COUNT(r.id), SUM(r.total_cost) FROM employees m LEFT JOIN repairs r ON m.id = r.mechanic_id WHERE m.employee_type='mechanic' GROUP BY m.id").map_err(|e| e.to_string())?;
    let mechanics = stmt
        .query_map([], |row| {
            Ok(MechanicStat {
                mechanic_id: row.get(0)?,
                mechanic_name: row.get(1)?,
                repair_count: row.get(2)?,
                total_cost: row.get(3)?,
            })
        })
        .map_err(|e| e.to_string())?
        .filter_map(std::result::Result::ok)
        .collect();

    Ok(MechanicReport {
        total_repairs,
        completed_repairs,
        total_cost,
        mechanics,
    })
}

#[tauri::command]
pub fn get_cash_advance_report(state: tauri::State<DbState>) -> Result<CashAdvanceReport, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;

    let total_issued: f64 = conn.query_row("SELECT COALESCE(SUM(disbursed_amount), 0) FROM cash_advances WHERE approval_status IN ('paid', 'partial', 'settled')", [], |r| r.get(0)).unwrap_or(0.0);
    let total_repaid: f64 = conn
        .query_row(
            "SELECT COALESCE(SUM(amount), 0) FROM cash_advance_repayments",
            [],
            |r| r.get(0),
        )
        .unwrap_or(0.0);

    let mut stmt = conn.prepare("SELECT ca.id, e.name, ca.amount, COALESCE((SELECT SUM(amount) FROM cash_advance_repayments WHERE cash_advance_id=ca.id), 0), ca.request_date, ca.approval_status FROM cash_advances ca JOIN employees e ON ca.employee_id=e.id ORDER BY ca.id DESC LIMIT 100").map_err(|e| e.to_string())?;
    let advances = stmt
        .query_map([], |row| {
            let amt: f64 = row.get(2)?;
            let rep: f64 = row.get(3)?;
            Ok(CashAdvanceWithDriver {
                id: row.get(0)?,
                driver_name: row.get(1)?,
                amount: amt,
                repaid: rep,
                outstanding: amt - rep,
                request_date: row.get(4)?,
                approval_status: row.get(5)?,
            })
        })
        .map_err(|e| e.to_string())?
        .filter_map(std::result::Result::ok)
        .collect();

    Ok(CashAdvanceReport {
        total_issued,
        total_repaid,
        outstanding: total_issued - total_repaid,
        advances,
    })
}

#[tauri::command]
pub fn get_financial_report(state: tauri::State<DbState>) -> Result<FinancialReport, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;

    let total_inventory_expense: f64 = conn.query_row("SELECT COALESCE(SUM(st.qty * COALESCE((SELECT price FROM purchase_order_items WHERE part_id=st.part_id ORDER BY id DESC LIMIT 1), 0)), 0) FROM stock_transactions st WHERE st.type='masuk'", [], |r| r.get(0)).unwrap_or(0.0);
    let total_repair_expense: f64 = conn
        .query_row(
            "SELECT COALESCE(SUM(total_cost), 0) FROM repairs",
            [],
            |r| r.get(0),
        )
        .unwrap_or(0.0);
    let total_kasbon: f64 = conn
        .query_row(
            "SELECT COALESCE(SUM(amount), 0) FROM cash_advances",
            [],
            |r| r.get(0),
        )
        .unwrap_or(0.0);
    let total_operational: f64 = conn.query_row("SELECT COALESCE(SUM(amount), 0) FROM expense_requests WHERE status IN ('approved', 'paid', 'partial')", [], |r| r.get(0)).unwrap_or(0.0);

    let mut stmt = conn.prepare("
        SELECT month, SUM(inventory) as inventory, SUM(repairs) as repairs, SUM(kasbon) as kasbon FROM (
            SELECT strftime('%Y-%m', created_at) as month, qty * COALESCE((SELECT price FROM purchase_order_items WHERE part_id=st.part_id ORDER BY id DESC LIMIT 1), 0) as inventory, 0 as repairs, 0 as kasbon FROM stock_transactions st WHERE type='masuk'
            UNION ALL
            SELECT strftime('%Y-%m', created_at) as month, 0, total_cost, 0 FROM repairs
            UNION ALL
            SELECT strftime('%Y-%m', request_date) as month, 0, 0, amount FROM cash_advances WHERE approval_status IN ('paid', 'settled')
        ) GROUP BY month ORDER BY month DESC LIMIT 12
    ").map_err(|e| e.to_string())?;

    let monthly_breakdown = stmt
        .query_map([], |row| {
            Ok(MonthlyExpense {
                month: row.get(0)?,
                inventory: row.get(1)?,
                repairs: row.get(2)?,
                kasbon: row.get(3)?,
            })
        })
        .map_err(|e| e.to_string())?
        .filter_map(std::result::Result::ok)
        .collect();

    Ok(FinancialReport {
        total_inventory_expense,
        total_repair_expense,
        total_kasbon,
        total_operational,
        monthly_breakdown,
    })
}

#[tauri::command]
pub fn get_vehicle_cost_report(
    state: tauri::State<DbState>,
) -> Result<Vec<VehicleCostReport>, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let mut stmt = conn.prepare("SELECT v.id, v.plate, COALESCE(SUM(r.total_cost), 0) FROM vehicles v LEFT JOIN repairs r ON v.id = r.vehicle_id GROUP BY v.id").map_err(|e| e.to_string())?;
    let reports = stmt
        .query_map([], |row| {
            Ok(VehicleCostReport {
                vehicle_id: row.get(0)?,
                plate: row.get(1)?,
                total_repair_cost: row.get(2)?,
                total_cost: row.get(2)?,
            })
        })
        .map_err(|e| e.to_string())?
        .filter_map(std::result::Result::ok)
        .collect();
    Ok(reports)
}

#[tauri::command]
pub fn get_supplier_report(state: tauri::State<DbState>) -> Result<SupplierReport, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let total_orders: i64 = conn
        .query_row("SELECT COUNT(*) FROM purchase_orders", [], |r| r.get(0))
        .unwrap_or(0);
    let total_spent: f64 = conn
        .query_row(
            "SELECT COALESCE(SUM(qty * price), 0) FROM purchase_order_items",
            [],
            |r| r.get(0),
        )
        .unwrap_or(0.0);
    let pending_orders: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM purchase_orders WHERE status='pending'",
            [],
            |r| r.get(0),
        )
        .unwrap_or(0);

    let mut stmt = conn.prepare("SELECT s.id, s.name, COUNT(po.id), SUM(COALESCE((SELECT SUM(qty*price) FROM purchase_order_items WHERE po_id=po.id), 0)) FROM suppliers s LEFT JOIN purchase_orders po ON s.id = po.supplier_id GROUP BY s.id").map_err(|e| e.to_string())?;
    let supplier_stats = stmt
        .query_map([], |row| {
            Ok(SupplierStat {
                supplier_id: row.get(0)?,
                supplier_name: row.get(1)?,
                order_count: row.get(2)?,
                total_spent: row.get(3).unwrap_or(0.0),
            })
        })
        .map_err(|e| e.to_string())?
        .filter_map(std::result::Result::ok)
        .collect();

    Ok(SupplierReport {
        total_orders,
        total_spent,
        pending_orders,
        supplier_stats,
    })
}

#[tauri::command]
pub fn get_driver_report(state: tauri::State<DbState>) -> Result<Vec<DriverReport>, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let mut stmt = conn.prepare("SELECT e.id, e.name, e.phone, e.license_number, v.plate, COALESCE((SELECT SUM(disbursed_amount) FROM cash_advances WHERE employee_id=e.id), 0), COALESCE((SELECT SUM(r.amount) FROM cash_advance_repayments r JOIN cash_advances ca ON r.cash_advance_id=ca.id WHERE ca.employee_id=e.id), 0) FROM employees e LEFT JOIN vehicles v ON e.vehicle_id = v.id WHERE e.employee_type='driver'").map_err(|e| e.to_string())?;
    let reports = stmt
        .query_map([], |row| {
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
        })
        .map_err(|e| e.to_string())?
        .filter_map(std::result::Result::ok)
        .collect();
    Ok(reports)
}

#[tauri::command]
pub fn get_invoice_compliance(
    state: tauri::State<DbState>,
) -> Result<InvoiceComplianceReport, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let total_attached: i64 = conn.query_row("SELECT COUNT(*) FROM purchase_orders WHERE id IN (SELECT po_id FROM supplier_invoice_attachments WHERE po_id IS NOT NULL)", [], |r| r.get(0)).unwrap_or(0);
    let total_missing: i64 = conn.query_row("SELECT COUNT(*) FROM purchase_orders WHERE id NOT IN (SELECT po_id FROM supplier_invoice_attachments WHERE po_id IS NOT NULL)", [], |r| r.get(0)).unwrap_or(0);
    let compliance_pct = if (total_attached + total_missing) > 0 {
        (total_attached as f64 / (total_attached + total_missing) as f64) * 100.0
    } else {
        100.0
    };

    let mut stmt = conn.prepare("SELECT s.id, s.name, COUNT(po.id), SUM(CASE WHEN sia.id IS NOT NULL THEN 1 ELSE 0 END), SUM(CASE WHEN sia.id IS NULL THEN 1 ELSE 0 END) FROM suppliers s JOIN purchase_orders po ON s.id = po.supplier_id LEFT JOIN supplier_invoice_attachments sia ON po.id = sia.po_id GROUP BY s.id").map_err(|e| e.to_string())?;
    let by_supplier = stmt
        .query_map([], |row| {
            Ok(SupplierInvoiceStat {
                supplier_id: row.get(0)?,
                supplier_name: row.get(1)?,
                total_pos: row.get(2)?,
                with_invoice: row.get(3)?,
                without_invoice: row.get(4)?,
            })
        })
        .map_err(|e| e.to_string())?
        .filter_map(std::result::Result::ok)
        .collect();

    Ok(InvoiceComplianceReport {
        total_attached,
        total_missing,
        compliance_pct,
        by_supplier,
    })
}

#[tauri::command]
pub fn get_owner_kpi_stats(state: tauri::State<DbState>) -> Result<OwnerDashboardStats, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;

    let month = Local::now().format("%Y-%m").to_string();
    let year = Local::now().format("%Y").to_string();

    let total_expenses_this_month: f64 = conn.query_row("SELECT (SELECT COALESCE(SUM(total_cost), 0) FROM repairs WHERE strftime('%Y-%m', created_at) = ?1) + (SELECT COALESCE(SUM(total_amount), 0) FROM travel_money WHERE strftime('%Y-%m', created_at) = ?1) + (SELECT COALESCE(SUM(amount), 0) FROM salaries WHERE strftime('%Y-%m', created_at) = ?1) + (SELECT COALESCE(SUM(poi.qty * poi.price), 0) FROM purchase_order_items poi JOIN purchase_orders po ON poi.po_id = po.id WHERE po.status IN ('selesai','disetujui') AND strftime('%Y-%m', po.order_date) = ?1)", params![month], |r| r.get(0)).unwrap_or(0.0);
    let total_expenses_this_year: f64 = conn.query_row("SELECT (SELECT COALESCE(SUM(total_cost), 0) FROM repairs WHERE strftime('%Y', created_at) = ?1) + (SELECT COALESCE(SUM(total_amount), 0) FROM travel_money WHERE strftime('%Y', created_at) = ?1) + (SELECT COALESCE(SUM(amount), 0) FROM salaries WHERE strftime('%Y', created_at) = ?1) + (SELECT COALESCE(SUM(poi.qty * poi.price), 0) FROM purchase_order_items poi JOIN purchase_orders po ON poi.po_id = po.id WHERE po.status IN ('selesai','disetujui') AND strftime('%Y', po.order_date) = ?1)", params![year], |r| r.get(0)).unwrap_or(0.0);

    let total_outstanding_kasbon: f64 = conn.query_row("SELECT (SELECT COALESCE(SUM(disbursed_amount), 0) FROM cash_advances) - (SELECT COALESCE(SUM(amount), 0) FROM cash_advance_repayments)", [], |r| r.get(0)).unwrap_or(0.0);

    let mut stmt = conn.prepare("SELECT v.id, v.plate, COALESCE(SUM(r.total_cost), 0) as cost FROM vehicles v LEFT JOIN repairs r ON v.id = r.vehicle_id GROUP BY v.id ORDER BY cost DESC LIMIT 5").map_err(|e| e.to_string())?;
    let top_vehicle_costs = stmt
        .query_map([], |row| {
            Ok(TopVehicleCost {
                vehicle_id: row.get(0)?,
                plate: row.get(1)?,
                total_repair_cost: row.get(2)?,
                total_cost: row.get(2)?,
            })
        })
        .map_err(|e| e.to_string())?
        .filter_map(std::result::Result::ok)
        .collect();

    let mut stmt = conn.prepare("SELECT p.id, p.name, COUNT(rp.id) as usage FROM spare_parts p JOIN repair_parts rp ON p.id = rp.part_id GROUP BY p.id ORDER BY usage DESC LIMIT 5").map_err(|e| e.to_string())?;
    let top_spare_parts = stmt
        .query_map([], |row| {
            Ok(TopSparePart {
                part_id: row.get(0)?,
                part_name: row.get(1)?,
                usage_count: row.get(2)?,
            })
        })
        .map_err(|e| e.to_string())?
        .filter_map(std::result::Result::ok)
        .collect();

    let total_active_cash_advances: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM cash_advances WHERE approval_status IN ('paid', 'partial')",
            [],
            |r| r.get(0),
        )
        .unwrap_or(0);
    let critical_inventory_items: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM spare_parts WHERE qty <= min_qty AND min_qty > 0",
            [],
            |r| r.get(0),
        )
        .unwrap_or(0);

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

    let mut stmt = conn.prepare("SELECT r.id, r.vehicle_id, v.plate, r.description, r.status, r.total_cost, r.created_at FROM repairs r JOIN vehicles v ON r.vehicle_id = v.id ORDER BY r.id DESC LIMIT 5").map_err(|e| e.to_string())?;
    let recent_repairs = stmt
        .query_map([], |row| {
            Ok(RepairSummary {
                id: row.get(0)?,
                vehicle_id: row.get(1)?,
                plate: row.get(2)?,
                description: row.get(3)?,
                status: row.get(4)?,
                total_cost: row.get(5)?,
                created_at: row.get(6)?,
            })
        })
        .map_err(|e| e.to_string())?
        .filter_map(std::result::Result::ok)
        .collect();

    let recent_inventory_movements: i64 = conn.query_row("SELECT COUNT(*) FROM stock_transactions WHERE created_at >= datetime('now', '-7 days')", [], |r| r.get(0)).unwrap_or(0);
    let recent_payments_total: f64 = conn.query_row("SELECT COALESCE(SUM(amount), 0) FROM payments WHERE date >= datetime('now', '-7 days')", [], |r| r.get(0)).unwrap_or(0.0);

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
pub fn generate_pdf_report(
    state: tauri::State<DbState>,
    report_type: String,
    file_path: String,
) -> Result<String, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let company_name = get_company_name(&conn);

    let label = format!("LAPORAN {}", report_type.to_uppercase());
    let (doc, page_idx, layer_idx) = PdfDocument::new(&label, Mm(210.0), Mm(297.0), "Layer 1");
    let layer = doc.get_page(page_idx).get_layer(layer_idx);
    let font = doc
        .add_builtin_font(BuiltinFont::Helvetica)
        .map_err(|e| e.to_string())?;
    let font_bold = doc
        .add_builtin_font(BuiltinFont::HelveticaBold)
        .map_err(|e| e.to_string())?;

    let x_start = Mm(20.0);
    let x_end = Mm(190.0);
    let mut y = Mm(297.0 - TOP_GAP as f32);

    layer.use_text("JPP MANAGER", 18.0, x_start, y, &font_bold);
    y -= Mm(10.0);
    layer.use_text(&company_name, 11.0, x_start, y, &font);
    y -= Mm(14.0);
    layer.use_text(&label, 14.0, x_start, y, &font_bold);
    y -= Mm(10.0);

    let time_str = Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
    layer.use_text(format!("Generated at: {time_str}"), 9.0, x_start, y, &font);
    y -= Mm(15.0);

    match report_type.as_str() {
        "kasbon" => {
            // Table Header
            draw_rect(&layer, x_start, y - Mm(2.0), x_end - x_start, Mm(8.0), Some(Color::Greyscale(Greyscale::new(0.9, None))));
            layer.use_text("ID", 10.0, x_start + Mm(2.0), y, &font_bold);
            layer.use_text("NAMA KARYAWAN", 10.0, Mm(40.0), y, &font_bold);
            layer.use_text("JUMLAH", 10.0, Mm(120.0), y, &font_bold);
            layer.use_text("SISA", 10.0, Mm(160.0), y, &font_bold);
            y -= Mm(8.0);

            let mut stmt = conn.prepare("SELECT ca.id, e.name, ca.amount, COALESCE((SELECT SUM(amount) FROM cash_advance_repayments WHERE cash_advance_id=ca.id), 0) FROM cash_advances ca JOIN employees e ON ca.employee_id=e.id ORDER BY ca.id DESC LIMIT 40").map_err(|e| e.to_string())?;
            let rows = stmt
                .query_map([], |r| {
                    Ok((
                        r.get::<_, i64>(0)?,
                        r.get::<_, String>(1)?,
                        r.get::<_, f64>(2)?,
                        r.get::<_, f64>(3)?,
                    ))
                })
                .map_err(|e| e.to_string())?;

            for (i, r) in rows.filter_map(std::result::Result::ok).enumerate() {
                if y < Mm(20.0) { break; }
                if i % 2 == 1 {
                    draw_rect(&layer, x_start, y - Mm(2.0), x_end - x_start, Mm(7.0), Some(Color::Greyscale(Greyscale::new(0.95, None))));
                }
                
                layer.use_text(format!("#{}", r.0), 9.0, x_start + Mm(2.0), y, &font);
                let name = if r.1.len() > 30 { format!("{}...", &r.1[..27]) } else { r.1.clone() };
                layer.use_text(name, 9.0, Mm(40.0), y, &font);
                layer.use_text(format!("{:.0}", r.2), 9.0, Mm(120.0), y, &font);
                layer.use_text(format!("{:.0}", r.2 - r.3), 9.0, Mm(160.0), y, &font);
                y -= Mm(7.0);
            }
        }
        "inventory" => {
            layer.use_text("STOK MENIPIS (CRITICAL STOCK)", 11.0, x_start, y, &font_bold);
            y -= Mm(8.0);
            
            draw_rect(&layer, x_start, y - Mm(2.0), x_end - x_start, Mm(8.0), Some(Color::Greyscale(Greyscale::new(0.9, None))));
            layer.use_text("PART", 10.0, x_start + Mm(2.0), y, &font_bold);
            layer.use_text("SKU", 10.0, Mm(80.0), y, &font_bold);
            layer.use_text("STOK", 10.0, Mm(120.0), y, &font_bold);
            layer.use_text("MIN", 10.0, Mm(145.0), y, &font_bold);
            layer.use_text("UNIT", 10.0, Mm(170.0), y, &font_bold);
            y -= Mm(8.0);

            let mut stmt = conn.prepare("SELECT id, name, sku, qty, min_qty, unit FROM spare_parts WHERE qty <= min_qty AND min_qty > 0 ORDER BY qty ASC LIMIT 30").map_err(|e| e.to_string())?;
            let rows = stmt
                .query_map([], |r| {
                    Ok((
                        r.get::<_, i64>(0)?,
                        r.get::<_, String>(1)?,
                        r.get::<_, Option<String>>(2)?,
                        r.get::<_, i64>(3)?,
                        r.get::<_, i64>(4)?,
                        r.get::<_, String>(5)?,
                    ))
                })
                .map_err(|e| e.to_string())?;
            for (i, r) in rows.filter_map(std::result::Result::ok).enumerate() {
                if y < Mm(20.0) { break; }
                if i % 2 == 1 {
                    draw_rect(&layer, x_start, y - Mm(2.0), x_end - x_start, Mm(7.0), Some(Color::Greyscale(Greyscale::new(0.95, None))));
                }
                layer.use_text(r.1, 9.0, x_start + Mm(2.0), y, &font);
                layer.use_text(r.2.unwrap_or_default(), 9.0, Mm(80.0), y, &font);
                layer.use_text(r.3.to_string(), 9.0, Mm(120.0), y, &font);
                layer.use_text(r.4.to_string(), 9.0, Mm(145.0), y, &font);
                layer.use_text(r.5, 9.0, Mm(170.0), y, &font);
                y -= Mm(7.0);
            }
            
            y -= Mm(10.0);
            layer.use_text("TRANSAKSI TERBARU", 11.0, x_start, y, &font_bold);
            y -= Mm(8.0);
            draw_rect(&layer, x_start, y - Mm(2.0), x_end - x_start, Mm(8.0), Some(Color::Greyscale(Greyscale::new(0.9, None))));
            layer.use_text("PART", 10.0, x_start + Mm(2.0), y, &font_bold);
            layer.use_text("TIPE", 10.0, Mm(80.0), y, &font_bold);
            layer.use_text("QTY", 10.0, Mm(110.0), y, &font_bold);
            layer.use_text("TANGGAL", 10.0, Mm(140.0), y, &font_bold);
            y -= Mm(8.0);

            let mut stmt = conn.prepare("SELECT st.id, sp.name, st.qty, st.type, st.created_at FROM stock_transactions st JOIN spare_parts sp ON st.part_id = sp.id ORDER BY st.id DESC LIMIT 20").map_err(|e| e.to_string())?;
            let rows = stmt
                .query_map([], |r| {
                    Ok((
                        r.get::<_, i64>(0)?,
                        r.get::<_, String>(1)?,
                        r.get::<_, i64>(2)?,
                        r.get::<_, String>(3)?,
                        r.get::<_, String>(4)?,
                    ))
                })
                .map_err(|e| e.to_string())?;
            for (i, r) in rows.filter_map(std::result::Result::ok).enumerate() {
                if y < Mm(20.0) { break; }
                if i % 2 == 1 {
                    draw_rect(&layer, x_start, y - Mm(2.0), x_end - x_start, Mm(7.0), Some(Color::Greyscale(Greyscale::new(0.95, None))));
                }
                layer.use_text(r.1, 9.0, x_start + Mm(2.0), y, &font);
                layer.use_text(r.3, 9.0, Mm(80.0), y, &font);
                layer.use_text(r.2.to_string(), 9.0, Mm(110.0), y, &font);
                layer.use_text(&r.4[..10.min(r.4.len())], 9.0, Mm(140.0), y, &font);
                y -= Mm(7.0);
            }
        }
        "mechanic" => {
            layer.use_text("KINERJA MEKANIK", 11.0, x_start, y, &font_bold);
            y -= Mm(8.0);
            draw_rect(&layer, x_start, y - Mm(2.0), x_end - x_start, Mm(8.0), Some(Color::Greyscale(Greyscale::new(0.9, None))));
            layer.use_text("MEKANIK", 10.0, x_start + Mm(2.0), y, &font_bold);
            layer.use_text("PERBAIKAN", 10.0, Mm(100.0), y, &font_bold);
            layer.use_text("TOTAL BIAYA", 10.0, Mm(140.0), y, &font_bold);
            y -= Mm(8.0);

            let mut stmt = conn.prepare("SELECT m.id, m.name, COUNT(r.id), COALESCE(SUM(r.total_cost), 0) FROM employees m LEFT JOIN repairs r ON m.id = r.mechanic_id WHERE m.employee_type='mechanic' GROUP BY m.id ORDER BY COUNT(r.id) DESC LIMIT 30").map_err(|e| e.to_string())?;
            let rows = stmt
                .query_map([], |r| {
                    Ok((
                        r.get::<_, i64>(0)?,
                        r.get::<_, String>(1)?,
                        r.get::<_, i64>(2)?,
                        r.get::<_, f64>(3)?,
                    ))
                })
                .map_err(|e| e.to_string())?;
            for (i, r) in rows.filter_map(std::result::Result::ok).enumerate() {
                if y < Mm(20.0) { break; }
                if i % 2 == 1 {
                    draw_rect(&layer, x_start, y - Mm(2.0), x_end - x_start, Mm(7.0), Some(Color::Greyscale(Greyscale::new(0.95, None))));
                }
                layer.use_text(r.1, 9.0, x_start + Mm(2.0), y, &font);
                layer.use_text(r.2.to_string(), 9.0, Mm(100.0), y, &font);
                layer.use_text(format!("Rp{:.0}", r.3), 9.0, Mm(140.0), y, &font);
                y -= Mm(7.0);
            }
        }
        "financial" => {
            layer.use_text("RINCIAN BULANAN", 11.0, x_start, y, &font_bold);
            y -= Mm(8.0);
            draw_rect(&layer, x_start, y - Mm(2.0), x_end - x_start, Mm(8.0), Some(Color::Greyscale(Greyscale::new(0.9, None))));
            layer.use_text("BULAN", 10.0, x_start + Mm(2.0), y, &font_bold);
            layer.use_text("STOK", 10.0, Mm(60.0), y, &font_bold);
            layer.use_text("SERVIS", 10.0, Mm(100.0), y, &font_bold);
            layer.use_text("KASBON", 10.0, Mm(140.0), y, &font_bold);
            layer.use_text("TOTAL", 10.0, Mm(170.0), y, &font_bold);
            y -= Mm(8.0);

            let mut stmt = conn.prepare("SELECT month, SUM(inventory) as inventory, SUM(repairs) as repairs, SUM(kasbon) as kasbon FROM (SELECT strftime('%Y-%m', created_at) as month, qty * COALESCE((SELECT price FROM purchase_order_items WHERE part_id=st.part_id ORDER BY id DESC LIMIT 1), 0) as inventory, 0 as repairs, 0 as kasbon FROM stock_transactions st WHERE type='masuk' UNION ALL SELECT strftime('%Y-%m', created_at) as month, 0, total_cost, 0 FROM repairs UNION ALL SELECT strftime('%Y-%m', request_date) as month, 0, 0, amount FROM cash_advances WHERE approval_status IN ('paid', 'settled')) GROUP BY month ORDER BY month DESC LIMIT 12").map_err(|e| e.to_string())?;
            let rows = stmt
                .query_map([], |r| {
                    Ok((
                        r.get::<_, String>(0)?,
                        r.get::<_, f64>(1)?,
                        r.get::<_, f64>(2)?,
                        r.get::<_, f64>(3)?,
                    ))
                })
                .map_err(|e| e.to_string())?;
            for (i, r) in rows.filter_map(std::result::Result::ok).enumerate() {
                if y < Mm(20.0) { break; }
                if i % 2 == 1 {
                    draw_rect(&layer, x_start, y - Mm(2.0), x_end - x_start, Mm(7.0), Some(Color::Greyscale(Greyscale::new(0.95, None))));
                }
                layer.use_text(r.0, 9.0, x_start + Mm(2.0), y, &font);
                layer.use_text(format!("{:.0}", r.1), 9.0, Mm(60.0), y, &font);
                layer.use_text(format!("{:.0}", r.2), 9.0, Mm(100.0), y, &font);
                layer.use_text(format!("{:.0}", r.3), 9.0, Mm(140.0), y, &font);
                layer.use_text(format!("{:.0}", r.1 + r.2 + r.3), 9.0, Mm(170.0), y, &font_bold);
                y -= Mm(7.0);
            }
        }
        "vehicle_cost" => {
            layer.use_text("BIAYA PER KENDARAAN", 11.0, x_start, y, &font_bold);
            y -= Mm(8.0);
            draw_rect(&layer, x_start, y - Mm(2.0), x_end - x_start, Mm(8.0), Some(Color::Greyscale(Greyscale::new(0.9, None))));
            layer.use_text("ID", 10.0, x_start + Mm(2.0), y, &font_bold);
            layer.use_text("PLAT", 10.0, Mm(40.0), y, &font_bold);
            layer.use_text("TOTAL BIAYA PERBAIKAN", 10.0, Mm(100.0), y, &font_bold);
            y -= Mm(8.0);

            let mut stmt = conn.prepare("SELECT v.id, v.plate, COALESCE(SUM(r.total_cost), 0) FROM vehicles v LEFT JOIN repairs r ON v.id = r.vehicle_id GROUP BY v.id ORDER BY SUM(r.total_cost) DESC LIMIT 30").map_err(|e| e.to_string())?;
            let rows = stmt
                .query_map([], |r| {
                    Ok((
                        r.get::<_, i64>(0)?,
                        r.get::<_, String>(1)?,
                        r.get::<_, f64>(2)?,
                    ))
                })
                .map_err(|e| e.to_string())?;
            for (i, r) in rows.filter_map(std::result::Result::ok).enumerate() {
                if y < Mm(20.0) { break; }
                if i % 2 == 1 {
                    draw_rect(&layer, x_start, y - Mm(2.0), x_end - x_start, Mm(7.0), Some(Color::Greyscale(Greyscale::new(0.95, None))));
                }
                layer.use_text(format!("#{}", r.0), 9.0, x_start + Mm(2.0), y, &font);
                layer.use_text(r.1, 9.0, Mm(40.0), y, &font);
                layer.use_text(format!("Rp{:.0}", r.2), 9.0, Mm(100.0), y, &font_bold);
                y -= Mm(7.0);
            }
        }
        "supplier" => {
            layer.use_text("STATISTIK PENGELUARAN PER SUPPLIER", 11.0, x_start, y, &font_bold);
            y -= Mm(8.0);
            draw_rect(&layer, x_start, y - Mm(2.0), x_end - x_start, Mm(8.0), Some(Color::Greyscale(Greyscale::new(0.9, None))));
            layer.use_text("SUPPLIER", 10.0, x_start + Mm(2.0), y, &font_bold);
            layer.use_text("ORDER", 10.0, Mm(120.0), y, &font_bold);
            layer.use_text("TOTAL", 10.0, Mm(150.0), y, &font_bold);
            y -= Mm(8.0);

            let mut stmt = conn.prepare("SELECT s.id, s.name, COUNT(po.id), COALESCE(SUM(COALESCE((SELECT SUM(qty*price) FROM purchase_order_items WHERE po_id=po.id), 0)), 0) FROM suppliers s LEFT JOIN purchase_orders po ON s.id = po.supplier_id GROUP BY s.id ORDER BY SUM(COALESCE((SELECT SUM(qty*price) FROM purchase_order_items WHERE po_id=po.id), 0)) DESC LIMIT 30").map_err(|e| e.to_string())?;
            let rows = stmt
                .query_map([], |r| {
                    Ok((
                        r.get::<_, i64>(0)?,
                        r.get::<_, String>(1)?,
                        r.get::<_, i64>(2)?,
                        r.get::<_, f64>(3)?,
                    ))
                })
                .map_err(|e| e.to_string())?;
            for (i, r) in rows.filter_map(std::result::Result::ok).enumerate() {
                if y < Mm(20.0) { break; }
                if i % 2 == 1 {
                    draw_rect(&layer, x_start, y - Mm(2.0), x_end - x_start, Mm(7.0), Some(Color::Greyscale(Greyscale::new(0.95, None))));
                }
                layer.use_text(r.1, 9.0, x_start + Mm(2.0), y, &font);
                layer.use_text(r.2.to_string(), 9.0, Mm(120.0), y, &font);
                layer.use_text(format!("Rp{:.0}", r.3), 9.0, Mm(150.0), y, &font_bold);
                y -= Mm(7.0);
            }
        }
        _ => {}
    }

    let path = std::path::PathBuf::from(&file_path);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).ok();
    }
    let file = File::create(&path).map_err(|e| e.to_string())?;
    doc.save(&mut BufWriter::new(file))
        .map_err(|e| e.to_string())?;
    Ok(path.to_string_lossy().to_string())
}
