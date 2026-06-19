use crate::db::{
    base64_encode, get_company_name, log_audit, prepare_paginated, validate_source_path,
    DataDirState, DbState,
};
use crate::models::{
    PodPhotoUpload, ProofOfDelivery, Repair, RepairPart, TravelMoneyInstallment,
    TravelMoneyWithDetails, TravelPermitWithDriver,
};
use printpdf::{BuiltinFont, Mm, PdfDocument};
use rusqlite::params;
use std::fs::File;
use std::io::BufWriter;

// --- REPAIRS ---
#[tauri::command]
pub fn get_repairs(state: tauri::State<DbState>) -> Result<Vec<Repair>, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let mut stmt = conn.prepare("SELECT id, vehicle_id, mechanic_id, description, damage_report, actions_taken, start_date, end_date, status, total_cost, created_at, archived, archived_at FROM repairs WHERE COALESCE(archived, 0) = 0 ORDER BY id DESC").map_err(|e| e.to_string())?;
    let r = stmt
        .query_map([], |row| {
            Ok(Repair {
                id: row.get(0)?,
                vehicle_id: row.get(1)?,
                mechanic_id: row.get(2)?,
                description: row.get(3)?,
                damage_report: row.get(4)?,
                actions_taken: row.get(5)?,
                start_date: row.get(6)?,
                end_date: row.get(7)?,
                status: row.get(8)?,
                total_cost: row.get(9)?,
                created_at: row.get(10)?,
                archived: row.get(11)?,
                archived_at: row.get(12)?,
            })
        })
        .map_err(|e| e.to_string())?
        .filter_map(std::result::Result::ok)
        .collect();
    Ok(r)
}

#[tauri::command]
pub fn get_archived_repairs(state: tauri::State<DbState>) -> Result<Vec<Repair>, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let mut stmt = conn.prepare("SELECT id, vehicle_id, mechanic_id, description, damage_report, actions_taken, start_date, end_date, status, total_cost, created_at, archived, archived_at FROM repairs WHERE COALESCE(archived, 0) = 1 ORDER BY id DESC").map_err(|e| e.to_string())?;
    let r = stmt
        .query_map([], |row| {
            Ok(Repair {
                id: row.get(0)?,
                vehicle_id: row.get(1)?,
                mechanic_id: row.get(2)?,
                description: row.get(3)?,
                damage_report: row.get(4)?,
                actions_taken: row.get(5)?,
                start_date: row.get(6)?,
                end_date: row.get(7)?,
                status: row.get(8)?,
                total_cost: row.get(9)?,
                created_at: row.get(10)?,
                archived: row.get(11)?,
                archived_at: row.get(12)?,
            })
        })
        .map_err(|e| e.to_string())?
        .filter_map(std::result::Result::ok)
        .collect();
    Ok(r)
}

#[tauri::command]
pub fn add_repair(
    state: tauri::State<DbState>,
    admin_id: Option<i64>,
    vehicle_id: i64,
    mechanic_id: Option<i64>,
    description: String,
    damage_report: Option<String>,
    actions_taken: Option<String>,
    start_date: Option<String>,
    end_date: Option<String>,
    status: String,
    total_cost: f64,
) -> Result<i64, String> {
    if total_cost < 0.0 {
        return Err("Total biaya tidak boleh negatif".to_string());
    }
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    conn.execute("INSERT INTO repairs (vehicle_id, mechanic_id, description, damage_report, actions_taken, start_date, end_date, status, total_cost) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)", params![vehicle_id, mechanic_id, description, damage_report, actions_taken, start_date, end_date, status, total_cost]).map_err(|e| e.to_string())?;
    let id = conn.last_insert_rowid();
    log_audit(
        &conn,
        admin_id,
        "add",
        "repair",
        Some(id),
        Some(&format!("Menambah perbaikan: {description}")),
    );
    Ok(id)
}

#[tauri::command]
pub fn update_repair(
    state: tauri::State<DbState>,
    admin_id: Option<i64>,
    id: i64,
    vehicle_id: i64,
    mechanic_id: Option<i64>,
    description: String,
    damage_report: Option<String>,
    actions_taken: Option<String>,
    start_date: Option<String>,
    end_date: Option<String>,
    status: String,
    total_cost: f64,
) -> Result<(), String> {
    if total_cost < 0.0 {
        return Err("Total biaya tidak boleh negatif".to_string());
    }
    let mut conn = state.0.lock().map_err(|e| e.to_string())?;
    let tx = conn.transaction().map_err(|e| e.to_string())?;

    // Ambil status lama
    let old_status: String = tx
        .query_row(
            "SELECT status FROM repairs WHERE id=?1",
            params![id],
            |r| r.get(0),
        )
        .map_err(|e| e.to_string())?;

    tx.execute("UPDATE repairs SET vehicle_id=?1, mechanic_id=?2, description=?3, damage_report=?4, actions_taken=?5, start_date=?6, end_date=?7, status=?8, total_cost=?9 WHERE id=?10",
        params![vehicle_id, mechanic_id, description, damage_report, actions_taken, start_date, end_date, status, total_cost, id]
    ).map_err(|e| e.to_string())?;

    // Kelola stok berdasarkan perubahan status
    if old_status != status {
        if status == "selesai" {
            // Status berubah MENJADI selesai: kurangi stok untuk semua part
            let mut stmt = tx
                .prepare("SELECT part_id, qty FROM repair_parts WHERE repair_id=?1")
                .map_err(|e| e.to_string())?;
            let parts: Vec<(i64, i64)> = stmt
                .query_map(params![id], |r| Ok((r.get(0)?, r.get(1)?)))
                .map_err(|e| e.to_string())?
                .filter_map(std::result::Result::ok)
                .collect();
            drop(stmt);
            for (part_id, qty) in parts {
                let updated = tx
                    .execute(
                        "UPDATE spare_parts SET qty = qty - ?1 WHERE id = ?2 AND qty >= ?1",
                        params![qty, part_id],
                    )
                    .map_err(|e| e.to_string())?;
                if updated == 0 {
                    return Err(format!("Stok spare part #{} tidak cukup untuk menyelesaikan perbaikan", part_id));
                }
                tx.execute("INSERT INTO stock_transactions (part_id, qty, type, reason) VALUES (?1, ?2, 'keluar', 'Dipakai perbaikan')", params![part_id, qty]).map_err(|e| e.to_string())?;
            }
        } else if old_status == "selesai" {
            // Status berubah DARI selesai: kembalikan stok untuk semua part
            let mut stmt = tx
                .prepare("SELECT part_id, qty FROM repair_parts WHERE repair_id=?1")
                .map_err(|e| e.to_string())?;
            let parts: Vec<(i64, i64)> = stmt
                .query_map(params![id], |r| Ok((r.get(0)?, r.get(1)?)))
                .map_err(|e| e.to_string())?
                .filter_map(std::result::Result::ok)
                .collect();
            drop(stmt);
            for (part_id, qty) in parts {
                tx.execute(
                    "UPDATE spare_parts SET qty = qty + ?1 WHERE id = ?2",
                    params![qty, part_id],
                )
                .map_err(|e| e.to_string())?;
                tx.execute("INSERT INTO stock_transactions (part_id, qty, type, reason) VALUES (?1, ?2, 'masuk', 'Batal selesai perbaikan')", params![part_id, qty]).map_err(|e| e.to_string())?;
            }
        }
    }

    log_audit(
        &tx,
        admin_id,
        "update",
        "repair",
        Some(id),
        Some(&format!("Mengupdate perbaikan: {description}")),
    );
    tx.commit().map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn delete_repair(
    state: tauri::State<DbState>,
    admin_id: Option<i64>,
    id: i64,
) -> Result<(), String> {
    let mut conn = state.0.lock().map_err(|e| e.to_string())?;
    let tx = conn.transaction().map_err(|e| e.to_string())?;

    // Cek status perbaikan
    let status: String = tx
        .query_row(
            "SELECT status FROM repairs WHERE id=?1",
            params![id],
            |r| r.get(0),
        )
        .map_err(|e| e.to_string())?;

    // Jika sudah selesai, kembalikan stok untuk semua part
    if status == "selesai" {
        let mut stmt = tx
            .prepare("SELECT part_id, qty FROM repair_parts WHERE repair_id=?1")
            .map_err(|e| e.to_string())?;
        let parts: Vec<(i64, i64)> = stmt
            .query_map(params![id], |r| Ok((r.get(0)?, r.get(1)?)))
            .map_err(|e| e.to_string())?
            .filter_map(std::result::Result::ok)
            .collect();
        drop(stmt);
        for (part_id, qty) in parts {
            tx.execute(
                "UPDATE spare_parts SET qty = qty + ?1 WHERE id = ?2",
                params![qty, part_id],
            )
            .map_err(|e| e.to_string())?;
            tx.execute("INSERT INTO stock_transactions (part_id, qty, type, reason) VALUES (?1, ?2, 'masuk', 'Batal hapus perbaikan')", params![part_id, qty]).map_err(|e| e.to_string())?;
        }
    }

    tx.execute("DELETE FROM repair_parts WHERE repair_id=?1", params![id])
        .map_err(|e| e.to_string())?;
    tx.execute("DELETE FROM repairs WHERE id=?1", params![id])
        .map_err(|e| e.to_string())?;
    log_audit(
        &tx,
        admin_id,
        "delete",
        "repair",
        Some(id),
        Some(&format!("Menghapus perbaikan #{id}")),
    );
    tx.commit().map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn add_repair_part(
    state: tauri::State<DbState>,
    admin_id: Option<i64>,
    repair_id: i64,
    part_id: i64,
    qty: i64,
    price: f64,
) -> Result<(), String> {
    if qty <= 0 {
        return Err("Jumlah harus lebih dari 0".to_string());
    }
    let mut conn = state.0.lock().map_err(|e| e.to_string())?;
    let tx = conn.transaction().map_err(|e| e.to_string())?;

    // Cek status perbaikan saat ini
    let status: String = tx
        .query_row(
            "SELECT status FROM repairs WHERE id=?1",
            params![repair_id],
            |r| r.get(0),
        )
        .map_err(|e| e.to_string())?;

    // Add repair part
    tx.execute(
        "INSERT INTO repair_parts (repair_id, part_id, qty, price) VALUES (?1, ?2, ?3, ?4)",
        params![repair_id, part_id, qty, price],
    )
    .map_err(|e| e.to_string())?;

    // Jika perbaikan sudah selesai, langsung kurangi stok
    if status == "selesai" {
        let updated = tx
            .execute(
                "UPDATE spare_parts SET qty = qty - ?1 WHERE id = ?2 AND qty >= ?1",
                params![qty, part_id],
            )
            .map_err(|e| e.to_string())?;
        if updated == 0 {
            return Err("Stok spare part tidak cukup".to_string());
        }
        tx.execute("INSERT INTO stock_transactions (part_id, qty, type, reason) VALUES (?1, ?2, 'keluar', 'Dipakai perbaikan')", params![part_id, qty]).map_err(|e| e.to_string())?;
    }

    // Recalculate total cost in repairs table
    tx.execute("UPDATE repairs SET total_cost = (SELECT SUM(qty * price) FROM repair_parts WHERE repair_id = ?1) WHERE id = ?1", params![repair_id]).map_err(|e| e.to_string())?;

    log_audit(
        &tx,
        admin_id,
        "add_part",
        "repair",
        Some(repair_id),
        Some(&format!(
            "Tambah part #{part_id} qty {qty} ke perbaikan #{repair_id}"
        )),
    );
    tx.commit().map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn delete_repair_part(
    state: tauri::State<DbState>,
    admin_id: Option<i64>,
    id: i64,
) -> Result<(), String> {
    let mut conn = state.0.lock().map_err(|e| e.to_string())?;
    let tx = conn.transaction().map_err(|e| e.to_string())?;
    let (repair_id, part_id, qty): (i64, i64, i64) = tx
        .query_row(
            "SELECT repair_id, part_id, qty FROM repair_parts WHERE id=?1",
            params![id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .map_err(|e| e.to_string())?;

    let status: String = tx
        .query_row(
            "SELECT status FROM repairs WHERE id=?1",
            params![repair_id],
            |r| r.get(0),
        )
        .map_err(|e| e.to_string())?;

    // Hanya kembalikan stok jika perbaikan sudah selesai
    if status == "selesai" {
        tx.execute(
            "UPDATE spare_parts SET qty = qty + ?1 WHERE id = ?2",
            params![qty, part_id],
        )
        .map_err(|e| e.to_string())?;
        tx.execute("INSERT INTO stock_transactions (part_id, qty, type, reason) VALUES (?1, ?2, 'masuk', 'Batal pakai perbaikan')", params![part_id, qty]).map_err(|e| e.to_string())?;
    }

    tx.execute("DELETE FROM repair_parts WHERE id=?1", params![id])
        .map_err(|e| e.to_string())?;

    // Recalculate total cost
    tx.execute("UPDATE repairs SET total_cost = COALESCE((SELECT SUM(qty * price) FROM repair_parts WHERE repair_id = ?1), 0) WHERE id = ?1", params![repair_id]).map_err(|e| e.to_string())?;

    log_audit(
        &tx,
        admin_id,
        "delete_part",
        "repair",
        Some(repair_id),
        Some(&format!("Hapus part perbaikan #{id}")),
    );
    tx.commit().map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn get_repair_parts(
    state: tauri::State<DbState>,
    repair_id: i64,
) -> Result<Vec<RepairPart>, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let mut stmt = conn
        .prepare("SELECT id, repair_id, part_id, qty, price FROM repair_parts WHERE repair_id=?1")
        .map_err(|e| e.to_string())?;
    let items = stmt
        .query_map(params![repair_id], |row| {
            Ok(RepairPart {
                id: row.get(0)?,
                repair_id: row.get(1)?,
                part_id: row.get(2)?,
                qty: row.get(3)?,
                price: row.get(4)?,
            })
        })
        .map_err(|e| e.to_string())?
        .filter_map(std::result::Result::ok)
        .collect();
    Ok(items)
}

// --- TRAVEL PERMITS ---
#[tauri::command]
pub fn get_travel_permits(
    state: tauri::State<DbState>,
    limit: Option<i64>,
    offset: Option<i64>,
) -> Result<Vec<TravelPermitWithDriver>, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let mut stmt = prepare_paginated(&conn, "SELECT tp.id, tp.driver_id, COALESCE(d.name,''), tp.vehicle_id, COALESCE(v.plate,''), tp.destination, tp.purpose, tp.start_date, tp.end_date, tp.status, tp.approved_by, tp.approval_date, tp.notes, tp.created_at, tp.archived, tp.archived_at FROM travel_permits tp LEFT JOIN employees d ON tp.driver_id = d.id AND d.employee_type='driver' LEFT JOIN vehicles v ON tp.vehicle_id = v.id WHERE COALESCE(tp.archived, 0) = 0 ORDER BY tp.id DESC", limit, offset)?;
    let items = stmt
        .query_map([], |row| {
            Ok(TravelPermitWithDriver {
                id: row.get(0)?,
                driver_id: row.get(1)?,
                driver_name: row.get(2)?,
                vehicle_id: row.get(3)?,
                vehicle_plate: row.get(4)?,
                destination: row.get(5)?,
                purpose: row.get(6)?,
                start_date: row.get(7)?,
                end_date: row.get(8)?,
                status: row.get(9)?,
                approved_by: row.get(10)?,
                approval_date: row.get(11)?,
                notes: row.get(12)?,
                created_at: row.get(13)?,
                archived: row.get(14)?,
                archived_at: row.get(15)?,
            })
        })
        .map_err(|e| e.to_string())?
        .filter_map(std::result::Result::ok)
        .collect();
    Ok(items)
}

#[tauri::command]
pub fn get_archived_travel_permits(
    state: tauri::State<DbState>,
) -> Result<Vec<TravelPermitWithDriver>, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let mut stmt = conn.prepare("SELECT tp.id, tp.driver_id, COALESCE(d.name,''), tp.vehicle_id, COALESCE(v.plate,''), tp.destination, tp.purpose, tp.start_date, tp.end_date, tp.status, tp.approved_by, tp.approval_date, tp.notes, tp.created_at, tp.archived, tp.archived_at FROM travel_permits tp LEFT JOIN employees d ON tp.driver_id = d.id AND d.employee_type='driver' LEFT JOIN vehicles v ON tp.vehicle_id = v.id WHERE COALESCE(tp.archived, 0) = 1 ORDER BY tp.id DESC").map_err(|e| e.to_string())?;
    let items = stmt
        .query_map([], |row| {
            Ok(TravelPermitWithDriver {
                id: row.get(0)?,
                driver_id: row.get(1)?,
                driver_name: row.get(2)?,
                vehicle_id: row.get(3)?,
                vehicle_plate: row.get(4)?,
                destination: row.get(5)?,
                purpose: row.get(6)?,
                start_date: row.get(7)?,
                end_date: row.get(8)?,
                status: row.get(9)?,
                approved_by: row.get(10)?,
                approval_date: row.get(11)?,
                notes: row.get(12)?,
                created_at: row.get(13)?,
                archived: row.get(14)?,
                archived_at: row.get(15)?,
            })
        })
        .map_err(|e| e.to_string())?
        .filter_map(std::result::Result::ok)
        .collect();
    Ok(items)
}

#[tauri::command]
pub fn add_travel_permit(
    state: tauri::State<DbState>,
    admin_id: Option<i64>,
    driver_id: i64,
    vehicle_id: Option<i64>,
    destination: String,
    purpose: Option<String>,
    start_date: String,
    end_date: String,
    notes: Option<String>,
) -> Result<i64, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    conn.execute("INSERT INTO travel_permits (driver_id, vehicle_id, destination, purpose, start_date, end_date, status, notes) VALUES (?1, ?2, ?3, ?4, ?5, ?6, 'menunggu', ?7)",
        params![driver_id, vehicle_id, destination, purpose, start_date, end_date, notes]
    ).map_err(|e| e.to_string())?;
    let id = conn.last_insert_rowid();
    log_audit(
        &conn,
        admin_id,
        "add",
        "travel_permit",
        Some(id),
        Some(&format!("Menambah izin jalan ke {destination}")),
    );
    Ok(id)
}

#[tauri::command]
pub fn update_travel_permit(
    state: tauri::State<DbState>,
    admin_id: Option<i64>,
    id: i64,
    status: String,
    approved_by: Option<i64>,
    notes: Option<String>,
) -> Result<(), String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    conn.execute("UPDATE travel_permits SET status=?1, approved_by=COALESCE(?2, approved_by), approval_date=CASE WHEN ?2 IS NOT NULL THEN datetime('now') ELSE approval_date END, notes=COALESCE(?3, notes) WHERE id=?4", params![status, approved_by, notes, id]).map_err(|e| e.to_string())?;
    log_audit(
        &conn,
        admin_id,
        "update",
        "travel_permit",
        Some(id),
        Some(&format!("Update izin jalan #{id} status={status}")),
    );
    Ok(())
}

#[tauri::command]
pub fn delete_travel_permit(
    state: tauri::State<DbState>,
    admin_id: Option<i64>,
    id: i64,
) -> Result<(), String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    conn.execute("DELETE FROM travel_permits WHERE id=?1", params![id])
        .map_err(|e| e.to_string())?;
    log_audit(
        &conn,
        admin_id,
        "delete",
        "travel_permit",
        Some(id),
        Some(&format!("Hapus izin jalan #{id}")),
    );
    Ok(())
}

#[tauri::command]
pub fn print_travel_permit(
    state: tauri::State<DbState>,
    id: i64,
    file_path: String,
) -> Result<String, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let company_name = get_company_name(&conn);
    let (driver_name, vehicle_plate, destination, purpose, start_date, end_date, status, notes): (String, Option<String>, String, Option<String>, String, String, String, Option<String>) = conn
        .query_row("SELECT COALESCE(d.name,''), v.plate, tp.destination, tp.purpose, tp.start_date, tp.end_date, tp.status, tp.notes FROM travel_permits tp LEFT JOIN employees d ON tp.driver_id = d.id AND d.employee_type='driver' LEFT JOIN vehicles v ON tp.vehicle_id = v.id WHERE tp.id=?1", params![id], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?, row.get(4)?, row.get(5)?, row.get(6)?, row.get(7)?)))
        .map_err(|_| format!("Surat izin #{id} tidak ditemukan"))?;

    let label = format!("SURAT IZIN JALAN #{id}");
    let (doc, page_idx, layer_idx) = PdfDocument::new(&label, Mm(210.0), Mm(297.0), "Layer 1");
    let layer = doc.get_page(page_idx).get_layer(layer_idx);
    let font = doc
        .add_builtin_font(BuiltinFont::Courier)
        .map_err(|e| e.to_string())?;

    let x = Mm(20.0);
    let mut y = Mm(270.0);
    layer.use_text("E-Manager", 18.0, x, y, &font);
    y -= Mm(10.0);
    layer.use_text(&company_name, 11.0, x, y, &font);
    y -= Mm(14.0);
    layer.use_text(&label, 14.0, x, y, &font);
    y -= Mm(14.0);

    // Draw all the details
    layer.use_text(
        format!("Nama Driver     : {driver_name}"),
        11.0,
        x,
        y,
        &font,
    );
    y -= Mm(8.0);
    layer.use_text(
        format!(
            "Plat Nomor      : {}",
            vehicle_plate.unwrap_or_else(|| "—".to_string())
        ),
        11.0,
        x,
        y,
        &font,
    );
    y -= Mm(8.0);
    layer.use_text(
        format!("Tujuan          : {destination}"),
        11.0,
        x,
        y,
        &font,
    );
    y -= Mm(8.0);
    layer.use_text(
        format!(
            "Keperluan       : {}",
            purpose.unwrap_or_else(|| "—".to_string())
        ),
        11.0,
        x,
        y,
        &font,
    );
    y -= Mm(8.0);
    layer.use_text(format!("Tgl Mulai       : {start_date}"), 11.0, x, y, &font);
    y -= Mm(8.0);
    layer.use_text(format!("Tgl Selesai     : {end_date}"), 11.0, x, y, &font);
    y -= Mm(8.0);
    layer.use_text(format!("Status          : {status}"), 11.0, x, y, &font);
    y -= Mm(8.0);
    layer.use_text(
        format!(
            "Catatan         : {}",
            notes.unwrap_or_else(|| "—".to_string())
        ),
        11.0,
        x,
        y,
        &font,
    );

    let path = std::path::PathBuf::from(&file_path);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).ok();
    }
    let file = File::create(&path).map_err(|e| e.to_string())?;
    doc.save(&mut BufWriter::new(file))
        .map_err(|e| e.to_string())?;
    Ok(path.to_string_lossy().to_string())
}

// --- TRAVEL MONEY ---
#[tauri::command]
pub fn get_travel_money(
    state: tauri::State<DbState>,
) -> Result<Vec<TravelMoneyWithDetails>, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let mut stmt = conn.prepare("SELECT tm.id, tm.travel_permit_id, tm.driver_id, d.name, tm.total_amount, tm.paid_amount, tm.kasbon_deduction, tm.installment_count, tm.description, tm.status, tm.request_date, tm.approval_status, tm.approved_by, tm.approval_date, tm.created_at, tm.cash_advance_id, tm.archived, tm.archived_at FROM travel_money tm JOIN employees d ON tm.driver_id = d.id AND d.employee_type='driver' WHERE COALESCE(tm.archived, 0) = 0 ORDER BY tm.id DESC").map_err(|e| e.to_string())?;
    let items = stmt
        .query_map([], |row| {
            let tot: f64 = row.get(4)?;
            let paid: f64 = row.get(5)?;
            let ded: f64 = row.get(6)?;
            Ok(TravelMoneyWithDetails {
                id: row.get(0)?,
                travel_permit_id: row.get(1)?,
                driver_id: row.get(2)?,
                driver_name: row.get(3)?,
                total_amount: tot,
                paid_amount: paid,
                kasbon_deduction: ded,
                remaining: tot - paid - ded,
                installment_count: row.get(7)?,
                description: row.get(8)?,
                status: row.get(9)?,
                request_date: row.get(10)?,
                approval_status: row.get(11)?,
                approved_by: row.get(12)?,
                approval_date: row.get(13)?,
                created_at: row.get(14)?,
                cash_advance_id: row.get(15)?,
                archived: row.get(16)?,
                archived_at: row.get(17)?,
            })
        })
        .map_err(|e| e.to_string())?
        .filter_map(std::result::Result::ok)
        .collect();
    Ok(items)
}

#[tauri::command]
pub fn get_archived_travel_money(
    state: tauri::State<DbState>,
) -> Result<Vec<TravelMoneyWithDetails>, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let mut stmt = conn.prepare("SELECT tm.id, tm.travel_permit_id, tm.driver_id, d.name, tm.total_amount, tm.paid_amount, tm.kasbon_deduction, tm.installment_count, tm.description, tm.status, tm.request_date, tm.approval_status, tm.approved_by, tm.approval_date, tm.created_at, tm.cash_advance_id, tm.archived, tm.archived_at FROM travel_money tm JOIN employees d ON tm.driver_id = d.id AND d.employee_type='driver' WHERE COALESCE(tm.archived, 0) = 1 ORDER BY tm.id DESC").map_err(|e| e.to_string())?;
    let items = stmt
        .query_map([], |row| {
            let tot: f64 = row.get(4)?;
            let paid: f64 = row.get(5)?;
            let ded: f64 = row.get(6)?;
            Ok(TravelMoneyWithDetails {
                id: row.get(0)?,
                travel_permit_id: row.get(1)?,
                driver_id: row.get(2)?,
                driver_name: row.get(3)?,
                total_amount: tot,
                paid_amount: paid,
                kasbon_deduction: ded,
                remaining: tot - paid - ded,
                installment_count: row.get(7)?,
                description: row.get(8)?,
                status: row.get(9)?,
                request_date: row.get(10)?,
                approval_status: row.get(11)?,
                approved_by: row.get(12)?,
                approval_date: row.get(13)?,
                created_at: row.get(14)?,
                cash_advance_id: row.get(15)?,
                archived: row.get(16)?,
                archived_at: row.get(17)?,
            })
        })
        .map_err(|e| e.to_string())?
        .filter_map(std::result::Result::ok)
        .collect();
    Ok(items)
}

#[tauri::command]
pub fn add_travel_money(
    state: tauri::State<DbState>,
    admin_id: Option<i64>,
    travel_permit_id: Option<i64>,
    driver_id: i64,
    total_amount: f64,
    description: Option<String>,
    kasbon_deduction: Option<f64>,
    cash_advance_id: Option<i64>,
) -> Result<i64, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let ded = kasbon_deduction.unwrap_or(0.0);
    conn.execute("INSERT INTO travel_money (travel_permit_id, driver_id, total_amount, paid_amount, installment_count, description, status, approval_status, kasbon_deduction, cash_advance_id) VALUES (?1, ?2, ?3, 0, 0, ?4, 'pending', 'menunggu', ?5, ?6)",
        params![travel_permit_id, driver_id, total_amount, description, ded, cash_advance_id]
    ).map_err(|e| e.to_string())?;
    let id = conn.last_insert_rowid();
    log_audit(
        &conn,
        admin_id,
        "add",
        "travel_money",
        Some(id),
        Some(&format!(
            "Tambah uang jalan driver #{driver_id} Rp{total_amount}"
        )),
    );
    Ok(id)
}

#[tauri::command]
pub fn update_travel_money(
    state: tauri::State<DbState>,
    admin_id: Option<i64>,
    id: i64,
    approval_status: String,
    approved_by: Option<i64>,
) -> Result<(), String> {
    let mut conn = state.0.lock().map_err(|e| e.to_string())?;
    let tx = conn.transaction().map_err(|e| e.to_string())?;
    tx.execute("UPDATE travel_money SET approval_status=?1, approved_by=?2, approval_date=datetime('now') WHERE id=?3", params![approval_status, approved_by, id]).map_err(|e| e.to_string())?;

    // If approved, handle kasbon deduction!
    if approval_status == "disetujui" {
        let (ca_id, ded): (Option<i64>, f64) = tx
            .query_row(
                "SELECT cash_advance_id, kasbon_deduction FROM travel_money WHERE id=?1",
                params![id],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .map_err(|e| e.to_string())?;
        if let Some(c_id) = ca_id {
            if ded > 0.0 {
                // Insert repayment record for kasbon
                tx.execute("INSERT INTO cash_advance_repayments (cash_advance_id, amount, notes, source, travel_money_id) VALUES (?1, ?2, 'Potongan uang jalan', 'travel_money', ?3)", params![c_id, ded, id]).map_err(|e| e.to_string())?;

                // check if settled
                let total_repaid: f64 = tx
                    .query_row(
                        "SELECT SUM(amount) FROM cash_advance_repayments WHERE cash_advance_id=?1",
                        params![c_id],
                        |r| r.get(0),
                    )
                    .unwrap_or(0.0);
                let disbursed: f64 = tx
                    .query_row(
                        "SELECT disbursed_amount FROM cash_advances WHERE id=?1",
                        params![c_id],
                        |r| r.get(0),
                    )
                    .unwrap_or(0.0);
                if total_repaid >= disbursed {
                    tx.execute(
                        "UPDATE cash_advances SET approval_status='settled' WHERE id=?1",
                        params![c_id],
                    )
                    .ok();
                }
            }
        }
    }

    log_audit(
        &tx,
        admin_id,
        "update",
        "travel_money",
        Some(id),
        Some(&format!("Update uang jalan #{id} status={approval_status}")),
    );
    tx.commit().map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn delete_travel_money(
    state: tauri::State<DbState>,
    admin_id: Option<i64>,
    id: i64,
) -> Result<(), String> {
    let mut conn = state.0.lock().map_err(|e| e.to_string())?;
    let tx = conn.transaction().map_err(|e| e.to_string())?;

    // delete automatic repayments generated
    tx.execute(
        "DELETE FROM cash_advance_repayments WHERE travel_money_id=?1",
        params![id],
    )
    .ok();
    tx.execute(
        "DELETE FROM travel_money_installments WHERE travel_money_id=?1",
        params![id],
    )
    .ok();
    tx.execute("DELETE FROM travel_money WHERE id=?1", params![id])
        .map_err(|e| e.to_string())?;

    log_audit(
        &tx,
        admin_id,
        "delete",
        "travel_money",
        Some(id),
        Some(&format!("Hapus uang jalan #{id}")),
    );
    tx.commit().map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn add_travel_money_installment(
    state: tauri::State<DbState>,
    admin_id: Option<i64>,
    travel_money_id: i64,
    amount: f64,
    notes: Option<String>,
) -> Result<(), String> {
    let mut conn = state.0.lock().map_err(|e| e.to_string())?;
    let tx = conn.transaction().map_err(|e| e.to_string())?;

    // Get next installment number
    let inst_num: i64 = tx
        .query_row(
            "SELECT COUNT(*) + 1 FROM travel_money_installments WHERE travel_money_id=?1",
            params![travel_money_id],
            |r| r.get(0),
        )
        .unwrap_or(1);
    tx.execute("INSERT INTO travel_money_installments (travel_money_id, installment_number, amount, notes) VALUES (?1, ?2, ?3, ?4)", params![travel_money_id, inst_num, amount, notes]).map_err(|e| e.to_string())?;

    // Update paid_amount & installment_count
    tx.execute("UPDATE travel_money SET paid_amount = paid_amount + ?1, installment_count = installment_count + 1 WHERE id = ?2", params![amount, travel_money_id]).map_err(|e| e.to_string())?;

    // Update status to paid if fully paid
    let (total, paid, ded): (f64, f64, f64) = tx
        .query_row(
            "SELECT total_amount, paid_amount, kasbon_deduction FROM travel_money WHERE id=?1",
            params![travel_money_id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .map_err(|e| e.to_string())?;
    if (paid + ded) >= total {
        tx.execute(
            "UPDATE travel_money SET status = 'paid' WHERE id = ?1",
            params![travel_money_id],
        )
        .ok();
    } else {
        tx.execute(
            "UPDATE travel_money SET status = 'partial' WHERE id = ?1",
            params![travel_money_id],
        )
        .ok();
    }

    log_audit(
        &tx,
        admin_id,
        "add_installment",
        "travel_money",
        Some(travel_money_id),
        Some(&format!(
            "Tambah angsuran uang jalan #{travel_money_id} Rp{amount}"
        )),
    );
    tx.commit().map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn get_travel_money_installments(
    state: tauri::State<DbState>,
    travel_money_id: i64,
) -> Result<Vec<TravelMoneyInstallment>, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let mut stmt = conn.prepare("SELECT id, travel_money_id, installment_number, amount, paid_date, notes, created_at FROM travel_money_installments WHERE travel_money_id=?1 ORDER BY installment_number DESC").map_err(|e| e.to_string())?;
    let items = stmt
        .query_map(params![travel_money_id], |row| {
            Ok(TravelMoneyInstallment {
                id: row.get(0)?,
                travel_money_id: row.get(1)?,
                installment_number: row.get(2)?,
                amount: row.get(3)?,
                paid_date: row.get(4)?,
                notes: row.get(5)?,
                created_at: row.get(6)?,
            })
        })
        .map_err(|e| e.to_string())?
        .filter_map(std::result::Result::ok)
        .collect();
    Ok(items)
}

#[tauri::command]
pub fn settle_travel_money(
    state: tauri::State<DbState>,
    admin_id: Option<i64>,
    travel_money_id: i64,
) -> Result<(), String> {
    let mut conn = state.0.lock().map_err(|e| e.to_string())?;
    let tx = conn.transaction().map_err(|e| e.to_string())?;
    let (total, paid, ded): (f64, f64, f64) = tx
        .query_row(
            "SELECT total_amount, paid_amount, kasbon_deduction FROM travel_money WHERE id=?1",
            params![travel_money_id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .map_err(|e| e.to_string())?;
    let remaining = total - paid - ded;
    if remaining > 0.0 {
        let inst_num: i64 = tx
            .query_row(
                "SELECT COUNT(*) + 1 FROM travel_money_installments WHERE travel_money_id=?1",
                params![travel_money_id],
                |r| r.get(0),
            )
            .map_err(|e| e.to_string())?;
        tx.execute("INSERT INTO travel_money_installments (travel_money_id, installment_number, amount, notes) VALUES (?1, ?2, ?3, 'Pelunasan langsung')", params![travel_money_id, inst_num, remaining]).map_err(|e| e.to_string())?;
        tx.execute("UPDATE travel_money SET paid_amount = paid_amount + ?1, installment_count = installment_count + 1, status = 'paid' WHERE id = ?2", params![remaining, travel_money_id]).map_err(|e| e.to_string())?;
        log_audit(
            &tx,
            admin_id,
            "settle",
            "travel_money",
            Some(travel_money_id),
            Some(&format!("Settle travel money #{travel_money_id}")),
        );
    }
    tx.commit().map_err(|e| e.to_string())?;
    Ok(())
}

// --- POD ---
#[tauri::command]
pub fn add_proof_of_delivery(
    state: tauri::State<DbState>,
    admin_id: Option<i64>,
    client_id: i64,
    invoice_id: Option<i64>,
    driver_name: Option<String>,
    total_orders: i64,
    notes: Option<String>,
) -> Result<i64, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    conn.execute("INSERT INTO proof_of_deliveries (client_id, invoice_id, driver_name, total_orders, status, notes) VALUES (?1, ?2, ?3, ?4, 'with_driver', ?5)",
        params![client_id, invoice_id, driver_name, total_orders, notes]
    ).map_err(|e| e.to_string())?;
    let id = conn.last_insert_rowid();
    log_audit(
        &conn,
        admin_id,
        "add",
        "proof_of_delivery",
        Some(id),
        Some(&format!("Tambah POD #{id} untuk klien #{client_id}")),
    );
    Ok(id)
}

#[tauri::command]
pub fn delete_proof_of_delivery(
    state: tauri::State<DbState>,
    admin_id: Option<i64>,
    id: i64,
) -> Result<(), String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    conn.execute("DELETE FROM pod_photos WHERE pod_id=?1", params![id])
        .ok();
    conn.execute("DELETE FROM proof_of_deliveries WHERE id=?1", params![id])
        .map_err(|e| e.to_string())?;
    log_audit(
        &conn,
        admin_id,
        "delete",
        "proof_of_delivery",
        Some(id),
        Some(&format!("Delete POD #{id}")),
    );
    Ok(())
}

#[tauri::command]
pub fn get_proof_of_deliveries(
    state: tauri::State<DbState>,
    _limit: Option<i64>,
    _offset: Option<i64>,
) -> Result<Vec<ProofOfDelivery>, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let mut stmt = conn.prepare("SELECT p.id, p.client_id, c.name, p.invoice_id, i.id, p.driver_name, p.total_orders, p.status, p.notes, p.created_at, p.received_at, p.archived, p.archived_at FROM proof_of_deliveries p JOIN clients c ON p.client_id = c.id LEFT JOIN invoices i ON p.invoice_id = i.id WHERE COALESCE(p.archived, 0) = 0 ORDER BY p.id DESC").map_err(|e| e.to_string())?;
    let items = stmt
        .query_map([], |row| {
            Ok(ProofOfDelivery {
                id: row.get(0)?,
                client_id: row.get(1)?,
                client_name: row.get(2)?,
                invoice_id: row.get(3)?,
                invoice_number: row
                    .get::<_, Option<i64>>(4)?
                    .map(|id: i64| format!("INV-{id}")),
                driver_name: row.get(5)?,
                total_orders: row.get(6)?,
                status: row.get(7)?,
                notes: row.get(8)?,
                created_at: row.get(9)?,
                received_at: row.get(10)?,
                archived: row.get(11)?,
                archived_at: row.get(12)?,
            })
        })
        .map_err(|e| e.to_string())?
        .filter_map(std::result::Result::ok)
        .collect();
    Ok(items)
}

#[tauri::command]
pub fn get_archived_proof_of_deliveries(
    state: tauri::State<DbState>,
) -> Result<Vec<ProofOfDelivery>, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let mut stmt = conn.prepare("SELECT p.id, p.client_id, c.name, p.invoice_id, i.id, p.driver_name, p.total_orders, p.status, p.notes, p.created_at, p.received_at, p.archived, p.archived_at FROM proof_of_deliveries p JOIN clients c ON p.client_id = c.id LEFT JOIN invoices i ON p.invoice_id = i.id WHERE COALESCE(p.archived, 0) = 1 ORDER BY p.id DESC").map_err(|e| e.to_string())?;
    let items = stmt
        .query_map([], |row| {
            Ok(ProofOfDelivery {
                id: row.get(0)?,
                client_id: row.get(1)?,
                client_name: row.get(2)?,
                invoice_id: row.get(3)?,
                invoice_number: row
                    .get::<_, Option<i64>>(4)?
                    .map(|id: i64| format!("INV-{id}")),
                driver_name: row.get(5)?,
                total_orders: row.get(6)?,
                status: row.get(7)?,
                notes: row.get(8)?,
                created_at: row.get(9)?,
                received_at: row.get(10)?,
                archived: row.get(11)?,
                archived_at: row.get(12)?,
            })
        })
        .map_err(|e| e.to_string())?
        .filter_map(std::result::Result::ok)
        .collect();
    Ok(items)
}

#[tauri::command]
pub fn upload_pod_photo(
    state: tauri::State<DbState>,
    data_dir: tauri::State<DataDirState>,
    admin_id: Option<i64>,
    pod_id: i64,
    source_path: String,
) -> Result<(), String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;

    // cek jumlah foto vs total_orders (DO)
    let (photo_count, max_orders): (i64, i64) = conn
        .query_row(
            "SELECT (SELECT COUNT(*) FROM pod_photos WHERE pod_id=?1), total_orders FROM proof_of_deliveries WHERE id=?1",
            params![pod_id],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .map_err(|e| e.to_string())?;
    if photo_count >= max_orders {
        return Err(format!("Maksimal {} file (sesuai jumlah DO)", max_orders));
    }

    let validated = validate_source_path(&source_path)?;
    let ext = validated
        .split('.')
        .next_back()
        .unwrap_or("jpg")
        .to_lowercase();
    let filename = format!(
        "pod_{}_{}.{}",
        pod_id,
        chrono::Local::now().format("%Y%m%d_%H%M%S"),
        ext
    );
    let pod_dir = data_dir.0.join("pod_photos");
    std::fs::create_dir_all(&pod_dir).map_err(|e| e.to_string())?;
    let dest = pod_dir.join(&filename);
    let dest_str = dest.to_string_lossy().to_string();

    let bytes = std::fs::read(&validated).map_err(|e| format!("Gagal membaca file: {e}"))?;
    let file_size = bytes.len() as i64;
    std::fs::write(&dest, &bytes).map_err(|e| format!("Gagal menyimpan file: {e}"))?;

    conn.execute("INSERT INTO pod_photos (pod_id, file_name, stored_path, file_size, uploaded_by) VALUES (?1, ?2, ?3, ?4, ?5)",
        params![pod_id, filename, dest_str, file_size, admin_id]
    ).map_err(|e| e.to_string())?;

    // update status to received
    conn.execute(
        "UPDATE proof_of_deliveries SET status='received', received_at=datetime('now') WHERE id=?1",
        params![pod_id],
    )
    .ok();

    log_audit(
        &conn,
        admin_id,
        "upload_photo",
        "proof_of_delivery",
        Some(pod_id),
        Some(&format!("Upload foto untuk POD #{pod_id}")),
    );
    Ok(())
}

#[tauri::command]
pub fn get_pod_photos(
    state: tauri::State<DbState>,
    pod_id: i64,
) -> Result<Vec<PodPhotoUpload>, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let mut stmt = conn.prepare("SELECT id, pod_id, file_name, upload_date FROM pod_photos WHERE pod_id=?1 ORDER BY id DESC").map_err(|e| e.to_string())?;
    let items = stmt
        .query_map(params![pod_id], |row| {
            Ok(PodPhotoUpload {
                id: row.get(0)?,
                pod_id: row.get(1)?,
                file_name: row.get(2)?,
                upload_date: row.get(3)?,
            })
        })
        .map_err(|e| e.to_string())?
        .filter_map(std::result::Result::ok)
        .collect();
    Ok(items)
}

#[tauri::command]
pub fn get_pod_photo_file(state: tauri::State<DbState>, id: i64) -> Result<String, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let (stored_path, file_name): (String, String) = conn
        .query_row(
            "SELECT stored_path, file_name FROM pod_photos WHERE id=?1",
            params![id],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .map_err(|e| e.to_string())?;
    let bytes = std::fs::read(&stored_path).map_err(|e| format!("Gagal membaca file: {e}"))?;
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
    Ok(format!("data:{mime};base64,{b64}"))
}
