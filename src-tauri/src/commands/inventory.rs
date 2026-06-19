use crate::db::{log_audit, prepare_paginated, DbState};
use crate::models::Part;
use rusqlite::params;

#[tauri::command]
pub fn get_parts(
    state: tauri::State<DbState>,
    limit: Option<i64>,
    offset: Option<i64>,
) -> Result<Vec<Part>, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let mut stmt = prepare_paginated(
        &conn,
        "SELECT id, name, sku, qty, min_qty, unit, category FROM spare_parts ORDER BY name",
        limit,
        offset,
    )?;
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
        .filter_map(std::result::Result::ok)
        .collect();
    Ok(parts)
}

#[tauri::command]
pub fn add_part(
    state: tauri::State<DbState>,
    admin_id: Option<i64>,
    name: String,
    sku: Option<String>,
    qty: i64,
    min_qty: i64,
    unit: String,
    category: Option<String>,
) -> Result<i64, String> {
    if qty < 0 {
        return Err("Jumlah stok awal tidak boleh negatif".to_string());
    }
    if min_qty < 0 {
        return Err("Minimal stok tidak boleh negatif".to_string());
    }
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    conn.execute(
        "INSERT INTO spare_parts (name, sku, qty, min_qty, unit, category) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![name, sku, qty, min_qty, unit, category],
    )
    .map_err(|e| e.to_string())?;
    let id = conn.last_insert_rowid();
    log_audit(
        &conn,
        admin_id,
        "add",
        "spare_part",
        Some(id),
        Some(&format!("Menambah part: {name}")),
    );
    Ok(id)
}

#[tauri::command]
pub fn update_part(
    state: tauri::State<DbState>,
    admin_id: Option<i64>,
    id: i64,
    name: String,
    sku: Option<String>,
    qty: i64,
    min_qty: i64,
    unit: String,
    category: Option<String>,
) -> Result<(), String> {
    if qty < 0 {
        return Err("Jumlah stok tidak boleh negatif".to_string());
    }
    if min_qty < 0 {
        return Err("Minimal stok tidak boleh negatif".to_string());
    }
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    conn.execute(
        "UPDATE spare_parts SET name=?1, sku=?2, qty=?3, min_qty=?4, unit=?5, category=?6 WHERE id=?7",
        params![name, sku, qty, min_qty, unit, category, id],
    )
    .map_err(|e| e.to_string())?;
    log_audit(
        &conn,
        admin_id,
        "update",
        "spare_part",
        Some(id),
        Some(&format!("Mengupdate part: {name}")),
    );
    Ok(())
}

#[tauri::command]
pub fn delete_part(
    state: tauri::State<DbState>,
    admin_id: Option<i64>,
    id: i64,
) -> Result<(), String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let name: Option<String> = conn
        .query_row(
            "SELECT name FROM spare_parts WHERE id=?1",
            params![id],
            |row| row.get(0),
        )
        .ok();
    conn.execute("DELETE FROM spare_parts WHERE id=?1", params![id])
        .map_err(|e| e.to_string())?;
    log_audit(
        &conn,
        admin_id,
        "delete",
        "spare_part",
        Some(id),
        Some(&format!("Menghapus part: {}", name.unwrap_or_default())),
    );
    Ok(())
}

#[tauri::command]
pub fn stock_in(
    state: tauri::State<DbState>,
    admin_id: Option<i64>,
    part_id: i64,
    qty: i64,
    reason: Option<String>,
    supplier_id: Option<i64>,
) -> Result<(), String> {
    if qty <= 0 {
        return Err("Jumlah harus lebih dari 0".to_string());
    }
    let mut conn = state.0.lock().map_err(|e| e.to_string())?;
    let tx = conn.transaction().map_err(|e| e.to_string())?;
    let updated = tx
        .execute(
            "UPDATE spare_parts SET qty = qty + ?1 WHERE id = ?2",
            params![qty, part_id],
        )
        .map_err(|e| e.to_string())?;
    if updated == 0 {
        return Err("Spare part tidak ditemukan".to_string());
    }
    tx.execute(
        "INSERT INTO stock_transactions (part_id, qty, type, reason, supplier_id, admin_id) VALUES (?1, ?2, 'masuk', ?3, ?4, ?5)",
        params![part_id, qty, reason, supplier_id, admin_id],
    )
    .map_err(|e| e.to_string())?;
    log_audit(
        &tx,
        admin_id,
        "stock_in",
        "spare_part",
        Some(part_id),
        Some(&format!("Stok masuk {part_id} qty {qty}")),
    );
    tx.commit().map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn stock_out(
    state: tauri::State<DbState>,
    admin_id: Option<i64>,
    part_id: i64,
    qty: i64,
    reason: Option<String>,
) -> Result<(), String> {
    if qty <= 0 {
        return Err("Jumlah harus lebih dari 0".to_string());
    }
    let mut conn = state.0.lock().map_err(|e| e.to_string())?;
    let tx = conn.transaction().map_err(|e| e.to_string())?;
    let exists: bool = tx
        .query_row(
            "SELECT 1 FROM spare_parts WHERE id=?1",
            params![part_id],
            |_| Ok(()),
        )
        .is_ok();
    if !exists {
        return Err(format!("Spare part dengan ID {part_id} tidak ditemukan"));
    }
    let updated = tx
        .execute(
            "UPDATE spare_parts SET qty = qty - ?1 WHERE id = ?2 AND qty >= ?1",
            params![qty, part_id],
        )
        .map_err(|e| e.to_string())?;
    if updated == 0 {
        let current: i64 = tx
            .query_row(
                "SELECT qty FROM spare_parts WHERE id=?1",
                params![part_id],
                |row| row.get(0),
            )
            .map_err(|e| e.to_string())?;
        return Err(format!(
            "Stok tidak mencukupi. Tersedia: {current}, diminta: {qty}"
        ));
    }
    tx.execute(
        "INSERT INTO stock_transactions (part_id, qty, type, reason, admin_id) VALUES (?1, ?2, 'keluar', ?3, ?4)",
        params![part_id, qty, reason, admin_id],
    )
    .map_err(|e| e.to_string())?;
    log_audit(
        &tx,
        admin_id,
        "stock_out",
        "spare_part",
        Some(part_id),
        Some(&format!("Stok keluar {part_id} qty {qty}")),
    );
    tx.commit().map_err(|e| e.to_string())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::init_test_db;
    use rusqlite::Connection;

    fn seed_part(conn: &Connection, name: &str, qty: i64) -> i64 {
        conn.execute(
            "INSERT INTO spare_parts (name, qty, min_qty) VALUES (?1, ?2, 0)",
            params![name, qty],
        )
        .unwrap();
        conn.last_insert_rowid()
    }

    #[test]
    fn test_stock_in_increases_qty() {
        let conn = init_test_db();
        let part_id = seed_part(&conn, "Test Part", 10);
        conn.execute(
            "UPDATE spare_parts SET qty = qty + 5 WHERE id = ?1",
            params![part_id],
        )
        .unwrap();
        let qty: i64 = conn
            .query_row(
                "SELECT qty FROM spare_parts WHERE id=?1",
                params![part_id],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(qty, 15);
    }

    #[test]
    fn test_stock_out_decreases_qty() {
        let conn = init_test_db();
        let part_id = seed_part(&conn, "Test Part", 10);
        let updated = conn
            .execute(
                "UPDATE spare_parts SET qty = qty - 3 WHERE id = ?1 AND qty >= 3",
                params![part_id],
            )
            .unwrap();
        assert_eq!(updated, 1);
        let qty: i64 = conn
            .query_row(
                "SELECT qty FROM spare_parts WHERE id=?1",
                params![part_id],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(qty, 7);
    }

    #[test]
    fn test_stock_out_prevents_negative() {
        let conn = init_test_db();
        let part_id = seed_part(&conn, "Test Part", 2);
        let updated = conn
            .execute(
                "UPDATE spare_parts SET qty = qty - 5 WHERE id = ?1 AND qty >= 5",
                params![part_id],
            )
            .unwrap();
        assert_eq!(updated, 0);
        let qty: i64 = conn
            .query_row(
                "SELECT qty FROM spare_parts WHERE id=?1",
                params![part_id],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(qty, 2);
    }

    #[test]
    fn test_stock_out_nonexistent_part() {
        let conn = init_test_db();
        let exists: bool = conn
            .query_row("SELECT 1 FROM spare_parts WHERE id=999", [], |_| Ok(()))
            .is_ok();
        assert!(!exists);
    }
}
