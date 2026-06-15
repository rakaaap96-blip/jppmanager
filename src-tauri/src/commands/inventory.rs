use rusqlite::params;
use crate::db::{DbState, prepare_paginated, log_audit};
use crate::models::Part;

#[tauri::command]
pub fn get_parts(state: tauri::State<DbState>, limit: Option<i64>, offset: Option<i64>) -> Result<Vec<Part>, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let mut stmt = prepare_paginated(&conn, "SELECT id, name, sku, qty, min_qty, unit, category FROM spare_parts ORDER BY name", limit, offset)?;
    let parts = stmt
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
        .filter_map(|r| r.ok())
        .collect();
    Ok(parts)
}

#[tauri::command]
pub fn add_part(state: tauri::State<DbState>, admin_id: Option<i64>, name: String, sku: Option<String>, qty: i64, min_qty: i64, unit: String, category: Option<String>) -> Result<i64, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    conn.execute(
        "INSERT INTO spare_parts (name, sku, qty, min_qty, unit, category) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![name, sku, qty, min_qty, unit, category],
    )
    .map_err(|e| e.to_string())?;
    let id = conn.last_insert_rowid();
    log_audit(&conn, admin_id, "add", "spare_part", Some(id), Some(&format!("Menambah part: {}", name)));
    Ok(id)
}

#[tauri::command]
pub fn update_part(state: tauri::State<DbState>, admin_id: Option<i64>, id: i64, name: String, sku: Option<String>, qty: i64, min_qty: i64, unit: String, category: Option<String>) -> Result<(), String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    conn.execute(
        "UPDATE spare_parts SET name=?1, sku=?2, qty=?3, min_qty=?4, unit=?5, category=?6 WHERE id=?7",
        params![name, sku, qty, min_qty, unit, category, id],
    )
    .map_err(|e| e.to_string())?;
    log_audit(&conn, admin_id, "update", "spare_part", Some(id), Some(&format!("Mengupdate part: {}", name)));
    Ok(())
}

#[tauri::command]
pub fn delete_part(state: tauri::State<DbState>, admin_id: Option<i64>, id: i64) -> Result<(), String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let name: Option<String> = conn.query_row("SELECT name FROM spare_parts WHERE id=?1", params![id], |row| row.get(0)).ok();
    conn.execute("DELETE FROM spare_parts WHERE id=?1", params![id])
        .map_err(|e| e.to_string())?;
    log_audit(&conn, admin_id, "delete", "spare_part", Some(id), Some(&format!("Menghapus part: {}", name.unwrap_or_default())));
    Ok(())
}

#[tauri::command]
pub fn stock_in(state: tauri::State<DbState>, admin_id: Option<i64>, part_id: i64, qty: i64, reason: Option<String>, supplier_id: Option<i64>) -> Result<(), String> {
    if qty <= 0 { return Err("Jumlah harus lebih dari 0".to_string()); }
    let mut conn = state.0.lock().map_err(|e| e.to_string())?;
    let tx = conn.transaction().map_err(|e| e.to_string())?;
    tx.execute("UPDATE spare_parts SET qty = qty + ?1 WHERE id = ?2", params![qty, part_id])
        .map_err(|e| e.to_string())?;
    tx.execute(
        "INSERT INTO stock_transactions (part_id, qty, type, reason, supplier_id) VALUES (?1, ?2, 'masuk', ?3, ?4)",
        params![part_id, qty, reason, supplier_id],
    )
    .map_err(|e| e.to_string())?;
    log_audit(&tx, admin_id, "stock_in", "spare_part", Some(part_id), Some(&format!("Stok masuk {} qty {}", part_id, qty)));
    tx.commit().map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn stock_out(state: tauri::State<DbState>, admin_id: Option<i64>, part_id: i64, qty: i64, reason: Option<String>) -> Result<(), String> {
    if qty <= 0 { return Err("Jumlah harus lebih dari 0".to_string()); }
    let mut conn = state.0.lock().map_err(|e| e.to_string())?;
    let tx = conn.transaction().map_err(|e| e.to_string())?;
    let updated = tx.execute(
        "UPDATE spare_parts SET qty = qty - ?1 WHERE id = ?2 AND qty >= ?1",
        params![qty, part_id],
    )
    .map_err(|e| e.to_string())?;
    if updated == 0 {
        let current: i64 = tx
            .query_row("SELECT qty FROM spare_parts WHERE id=?1", params![part_id], |row| row.get(0))
            .unwrap_or(-1);
        return Err(format!("Stok tidak mencukupi. Tersedia: {}, diminta: {}", current.max(0), qty));
    }
    tx.execute(
        "INSERT INTO stock_transactions (part_id, qty, type, reason) VALUES (?1, ?2, 'keluar', ?3)",
        params![part_id, qty, reason],
    )
    .map_err(|e| e.to_string())?;
    log_audit(&tx, admin_id, "stock_out", "spare_part", Some(part_id), Some(&format!("Stok keluar {} qty {}", part_id, qty)));
    tx.commit().map_err(|e| e.to_string())?;
    Ok(())
}
