use rusqlite::params;
use crate::db::{DbState, DataDirState, log_audit, base64_encode, validate_source_path};
use crate::models::{Vehicle, Driver};

#[tauri::command]
pub fn get_vehicles(state: tauri::State<DbState>) -> Result<Vec<Vehicle>, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let mut stmt = conn
        .prepare("SELECT id, plate, brand, model, year, notes, stnk_path, kir_path FROM vehicles ORDER BY plate")
        .map_err(|e| e.to_string())?;
    let v = stmt
        .query_map([], |row| {
            Ok(Vehicle {
                id: row.get(0)?,
                plate: row.get(1)?,
                brand: row.get(2)?,
                model: row.get(3)?,
                year: row.get(4)?,
                notes: row.get(5)?,
                stnk_path: row.get(6)?,
                kir_path: row.get(7)?,
            })
        })
        .map_err(|e| e.to_string())?
        .filter_map(|r| r.ok())
        .collect();
    Ok(v)
}

#[tauri::command]
pub fn add_vehicle(state: tauri::State<DbState>, admin_id: Option<i64>, plate: String, brand: Option<String>, model: Option<String>, year: Option<i64>, notes: Option<String>) -> Result<i64, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    conn.execute(
        "INSERT INTO vehicles (plate, brand, model, year, notes) VALUES (?1, ?2, ?3, ?4, ?5)",
        params![plate, brand, model, year, notes],
    )
    .map_err(|e| e.to_string())?;
    let id = conn.last_insert_rowid();
    log_audit(&conn, admin_id, "add", "vehicle", Some(id), Some(&format!("Menambah kendaraan: {}", plate)));
    Ok(id)
}

#[tauri::command]
pub fn delete_vehicle(state: tauri::State<DbState>, admin_id: Option<i64>, id: i64) -> Result<(), String> {
    let mut conn = state.0.lock().map_err(|e| e.to_string())?;
    let tx = conn.transaction().map_err(|e| e.to_string())?;
    let plate: Option<String> = tx.query_row("SELECT plate FROM vehicles WHERE id=?1", params![id], |row| row.get(0)).ok();
    tx.execute("DELETE FROM repair_parts WHERE repair_id IN (SELECT id FROM repairs WHERE vehicle_id=?1)", params![id]).map_err(|e| e.to_string())?;
    tx.execute("DELETE FROM repairs WHERE vehicle_id=?1", params![id]).map_err(|e| e.to_string())?;
    tx.execute("DELETE FROM travel_permits WHERE vehicle_id=?1", params![id]).map_err(|e| e.to_string())?;
    tx.execute("DELETE FROM travel_money_installments WHERE travel_money_id IN (SELECT tm.id FROM travel_money tm JOIN travel_permits tp ON tm.travel_permit_id = tp.id WHERE tp.vehicle_id=?1)", params![id]).map_err(|e| e.to_string())?;
    tx.execute("DELETE FROM travel_money WHERE travel_permit_id IN (SELECT id FROM travel_permits WHERE vehicle_id=?1)", params![id]).map_err(|e| e.to_string())?;
    tx.execute("UPDATE drivers SET vehicle_id=NULL WHERE vehicle_id=?1", params![id]).map_err(|e| e.to_string())?;
    tx.execute("DELETE FROM vehicles WHERE id=?1", params![id]).map_err(|e| e.to_string())?;
    log_audit(&tx, admin_id, "delete", "vehicle", Some(id), Some(&format!("Menghapus kendaraan: {}", plate.unwrap_or_default())));
    tx.commit().map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn update_vehicle(state: tauri::State<DbState>, admin_id: Option<i64>, id: i64, plate: String, brand: Option<String>, model: Option<String>, year: Option<i64>, notes: Option<String>) -> Result<(), String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    conn.execute(
        "UPDATE vehicles SET plate=?1, brand=?2, model=?3, year=?4, notes=?5 WHERE id=?6",
        params![plate, brand, model, year, notes, id],
    )
    .map_err(|e| e.to_string())?;
    log_audit(&conn, admin_id, "update", "vehicle", Some(id), Some(&format!("Mengupdate kendaraan: {}", plate)));
    Ok(())
}

#[tauri::command]
pub fn upload_vehicle_document(state: tauri::State<DbState>, data_dir: tauri::State<DataDirState>, admin_id: Option<i64>, vehicle_id: i64, doc_type: String, source_path: String) -> Result<(), String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let column = match doc_type.as_str() {
        "stnk" => "stnk_path",
        "kir" => "kir_path",
        _ => return Err("Tipe dokumen harus 'stnk' atau 'kir'".to_string()),
    };
    let validated = validate_source_path(&source_path)?;
    let ext = validated.split('.').last().unwrap_or("jpg").to_lowercase();
    let filename = format!("{}_{}.{}", vehicle_id, doc_type, ext);
    let docs_dir = data_dir.0.join("vehicle_docs");
    std::fs::create_dir_all(&docs_dir).map_err(|e| e.to_string())?;
    let dest = docs_dir.join(&filename);
    let dest_str = dest.to_string_lossy().to_string();
    let bytes = std::fs::read(&validated).map_err(|e| format!("Gagal membaca file: {}", e))?;
    std::fs::write(&dest, &bytes).map_err(|e| format!("Gagal menyimpan file: {}", e))?;
    let sql = format!("UPDATE vehicles SET {}=?1 WHERE id=?2", column);
    conn.execute(&sql, params![dest_str, vehicle_id]).map_err(|e| e.to_string())?;
    log_audit(&conn, admin_id, "upload_doc", "vehicle", Some(vehicle_id), Some(&format!("Upload {} untuk kendaraan #{}", doc_type.to_uppercase(), vehicle_id)));
    Ok(())
}

#[tauri::command]
pub fn get_vehicle_document_file(state: tauri::State<DbState>, vehicle_id: i64, doc_type: String) -> Result<String, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let column = match doc_type.as_str() {
        "stnk" => "stnk_path",
        "kir" => "kir_path",
        _ => return Err("Tipe dokumen harus 'stnk' atau 'kir'".to_string()),
    };
    let sql = format!("SELECT {} FROM vehicles WHERE id=?1", column);
    let stored_path: Option<String> = conn
        .query_row(&sql, params![vehicle_id], |row| row.get(0))
        .map_err(|e| e.to_string())?;
    let path = stored_path.ok_or("Dokumen belum diupload".to_string())?;
    let bytes = std::fs::read(&path).map_err(|e| format!("Gagal membaca file: {}", e))?;
    let mime = if path.ends_with(".pdf") {
        "application/pdf"
    } else if path.ends_with(".jpg") || path.ends_with(".jpeg") {
        "image/jpeg"
    } else if path.ends_with(".png") {
        "image/png"
    } else {
        "application/octet-stream"
    };
    let b64 = base64_encode(&bytes);
    Ok(format!("data:{};base64,{}", mime, b64))
}

#[tauri::command]
pub fn get_drivers(state: tauri::State<DbState>) -> Result<Vec<Driver>, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let mut stmt = conn
        .prepare("SELECT id, name, phone, license_number, vehicle_id FROM drivers ORDER BY name")
        .map_err(|e| e.to_string())?;
    let d = stmt
        .query_map([], |row| {
            Ok(Driver {
                id: row.get(0)?,
                name: row.get(1)?,
                phone: row.get(2)?,
                license_number: row.get(3)?,
                vehicle_id: row.get(4)?,
            })
        })
        .map_err(|e| e.to_string())?
        .filter_map(|r| r.ok())
        .collect();
    Ok(d)
}

#[tauri::command]
pub fn add_driver(state: tauri::State<DbState>, admin_id: Option<i64>, name: String, phone: Option<String>, license_number: Option<String>, vehicle_id: Option<i64>) -> Result<i64, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    conn.execute(
        "INSERT INTO drivers (name, phone, license_number, vehicle_id) VALUES (?1, ?2, ?3, ?4)",
        params![name, phone, license_number, vehicle_id],
    )
    .map_err(|e| e.to_string())?;
    let id = conn.last_insert_rowid();
    log_audit(&conn, admin_id, "add", "driver", Some(id), Some(&format!("Menambah driver: {}", name)));
    Ok(id)
}

#[tauri::command]
pub fn update_driver(state: tauri::State<DbState>, admin_id: Option<i64>, id: i64, name: String, phone: Option<String>, license_number: Option<String>, vehicle_id: Option<i64>) -> Result<(), String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    conn.execute(
        "UPDATE drivers SET name=?1, phone=?2, license_number=?3, vehicle_id=?4 WHERE id=?5",
        params![name, phone, license_number, vehicle_id, id],
    )
    .map_err(|e| e.to_string())?;
    log_audit(&conn, admin_id, "update", "driver", Some(id), Some(&format!("Mengupdate driver: {}", name)));
    Ok(())
}

#[tauri::command]
pub fn delete_driver(state: tauri::State<DbState>, admin_id: Option<i64>, id: i64) -> Result<(), String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let name: Option<String> = conn.query_row("SELECT name FROM drivers WHERE id=?1", params![id], |row| row.get(0)).ok();
    conn.execute("DELETE FROM drivers WHERE id=?1", params![id]).map_err(|e| e.to_string())?;
    log_audit(&conn, admin_id, "delete", "driver", Some(id), Some(&format!("Menghapus driver: {}", name.unwrap_or_default())));
    Ok(())
}
