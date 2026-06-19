use crate::db::{base64_encode, log_audit, validate_source_path, DataDirState, DbState};
use crate::models::{Employee, Vehicle};
use rusqlite::params;

#[tauri::command]
pub fn get_vehicles(state: tauri::State<DbState>) -> Result<Vec<Vehicle>, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let mut stmt = conn
        .prepare("SELECT id, plate, brand, model, year, notes, stnk_expiry, kir_expiry, stnk_path, kir_path FROM vehicles ORDER BY plate")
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
                stnk_expiry: row.get(6)?,
                kir_expiry: row.get(7)?,
                stnk_path: row.get(8)?,
                kir_path: row.get(9)?,
            })
        })
        .map_err(|e| e.to_string())?
        .filter_map(std::result::Result::ok)
        .collect();
    Ok(v)
}

#[tauri::command]
pub fn add_vehicle(
    state: tauri::State<DbState>,
    admin_id: Option<i64>,
    plate: String,
    brand: Option<String>,
    model: Option<String>,
    year: Option<i64>,
    stnk_expiry: Option<String>,
    kir_expiry: Option<String>,
    notes: Option<String>,
) -> Result<i64, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    conn.execute(
        "INSERT INTO vehicles (plate, brand, model, year, stnk_expiry, kir_expiry, notes) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![plate, brand, model, year, stnk_expiry, kir_expiry, notes],
    )
    .map_err(|e| e.to_string())?;
    let id = conn.last_insert_rowid();
    log_audit(
        &conn,
        admin_id,
        "add",
        "vehicle",
        Some(id),
        Some(&format!("Menambah kendaraan: {plate}")),
    );
    Ok(id)
}

#[tauri::command]
pub fn delete_vehicle(
    state: tauri::State<DbState>,
    admin_id: Option<i64>,
    id: i64,
) -> Result<(), String> {
    let mut conn = state.0.lock().map_err(|e| e.to_string())?;
    let tx = conn.transaction().map_err(|e| e.to_string())?;
    let plate: Option<String> = tx
        .query_row(
            "SELECT plate FROM vehicles WHERE id=?1",
            params![id],
            |row| row.get(0),
        )
        .ok();
    tx.execute(
        "DELETE FROM repair_parts WHERE repair_id IN (SELECT id FROM repairs WHERE vehicle_id=?1)",
        params![id],
    )
    .map_err(|e| e.to_string())?;
    tx.execute("DELETE FROM repairs WHERE vehicle_id=?1", params![id])
        .map_err(|e| e.to_string())?;
    tx.execute(
        "DELETE FROM travel_permits WHERE vehicle_id=?1",
        params![id],
    )
    .map_err(|e| e.to_string())?;
    tx.execute("DELETE FROM travel_money_installments WHERE travel_money_id IN (SELECT tm.id FROM travel_money tm JOIN travel_permits tp ON tm.travel_permit_id = tp.id WHERE tp.vehicle_id=?1)", params![id]).map_err(|e| e.to_string())?;
    tx.execute("DELETE FROM travel_money WHERE travel_permit_id IN (SELECT id FROM travel_permits WHERE vehicle_id=?1)", params![id]).map_err(|e| e.to_string())?;
    tx.execute(
        "UPDATE employees SET vehicle_id=NULL WHERE vehicle_id=?1",
        params![id],
    )
    .map_err(|e| e.to_string())?;
    tx.execute("DELETE FROM vehicles WHERE id=?1", params![id])
        .map_err(|e| e.to_string())?;
    log_audit(
        &tx,
        admin_id,
        "delete",
        "vehicle",
        Some(id),
        Some(&format!(
            "Menghapus kendaraan: {}",
            plate.unwrap_or_default()
        )),
    );
    tx.commit().map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn update_vehicle(
    state: tauri::State<DbState>,
    admin_id: Option<i64>,
    id: i64,
    plate: String,
    brand: Option<String>,
    model: Option<String>,
    year: Option<i64>,
    stnk_expiry: Option<String>,
    kir_expiry: Option<String>,
    notes: Option<String>,
) -> Result<(), String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    conn.execute(
        "UPDATE vehicles SET plate=?1, brand=?2, model=?3, year=?4, stnk_expiry=?5, kir_expiry=?6, notes=?7 WHERE id=?8",
        params![plate, brand, model, year, stnk_expiry, kir_expiry, notes, id],
    )
    .map_err(|e| e.to_string())?;
    log_audit(
        &conn,
        admin_id,
        "update",
        "vehicle",
        Some(id),
        Some(&format!("Mengupdate kendaraan: {plate}")),
    );
    Ok(())
}

#[tauri::command]
pub fn upload_vehicle_document(
    state: tauri::State<DbState>,
    data_dir: tauri::State<DataDirState>,
    admin_id: Option<i64>,
    vehicle_id: i64,
    doc_type: String,
    source_path: String,
) -> Result<(), String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let column = match doc_type.as_str() {
        "stnk" => "stnk_path",
        "kir" => "kir_path",
        _ => return Err("Tipe dokumen harus 'stnk' atau 'kir'".to_string()),
    };
    let validated = validate_source_path(&source_path)?;
    let ext = validated
        .split('.')
        .next_back()
        .unwrap_or("jpg")
        .to_lowercase();
    let filename = format!("{vehicle_id}_{doc_type}.{ext}");
    let docs_dir = data_dir.0.join("vehicle_docs");
    std::fs::create_dir_all(&docs_dir).map_err(|e| e.to_string())?;
    let dest = docs_dir.join(&filename);
    let dest_str = dest.to_string_lossy().to_string();
    let bytes = std::fs::read(&validated).map_err(|e| format!("Gagal membaca file: {e}"))?;
    std::fs::write(&dest, &bytes).map_err(|e| format!("Gagal menyimpan file: {e}"))?;
    let sql = format!("UPDATE vehicles SET {column}=?1 WHERE id=?2");
    conn.execute(&sql, params![dest_str, vehicle_id])
        .map_err(|e| e.to_string())?;
    log_audit(
        &conn,
        admin_id,
        "upload_doc",
        "vehicle",
        Some(vehicle_id),
        Some(&format!(
            "Upload {} untuk kendaraan #{}",
            doc_type.to_uppercase(),
            vehicle_id
        )),
    );
    Ok(())
}

#[tauri::command]
pub fn get_vehicle_document_file(
    state: tauri::State<DbState>,
    vehicle_id: i64,
    doc_type: String,
) -> Result<String, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let column = match doc_type.as_str() {
        "stnk" => "stnk_path",
        "kir" => "kir_path",
        _ => return Err("Tipe dokumen harus 'stnk' atau 'kir'".to_string()),
    };
    let sql = format!("SELECT {column} FROM vehicles WHERE id=?1");
    let stored_path: Option<String> = conn
        .query_row(&sql, params![vehicle_id], |row| row.get(0))
        .map_err(|e| e.to_string())?;
    let path = stored_path.ok_or("Dokumen belum diupload".to_string())?;
    let bytes = std::fs::read(&path).map_err(|e| format!("Gagal membaca file: {e}"))?;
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
    Ok(format!("data:{mime};base64,{b64}"))
}

#[tauri::command]
pub fn get_drivers(state: tauri::State<DbState>) -> Result<Vec<Employee>, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let mut stmt = conn.prepare("SELECT id, name, phone, employee_type, specialization, hire_date, salary, username, license_number, vehicle_id, ktp_path, sim_path, created_at FROM employees WHERE employee_type='driver' ORDER BY name").map_err(|e| e.to_string())?;
    let d = stmt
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
    Ok(d)
}

#[tauri::command]
pub fn add_driver(
    state: tauri::State<DbState>,
    admin_id: Option<i64>,
    name: String,
    phone: Option<String>,
    license_number: Option<String>,
    vehicle_id: Option<i64>,
) -> Result<i64, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    conn.execute("INSERT INTO employees (name, phone, employee_type, license_number, vehicle_id) VALUES (?1, ?2, 'driver', ?3, ?4)", params![name, phone, license_number, vehicle_id]).map_err(|e| e.to_string())?;
    let id = conn.last_insert_rowid();
    log_audit(
        &conn,
        admin_id,
        "add",
        "driver",
        Some(id),
        Some(&format!("Tambah driver: {name}")),
    );
    Ok(id)
}

#[tauri::command]
pub fn update_driver(
    state: tauri::State<DbState>,
    admin_id: Option<i64>,
    id: i64,
    name: String,
    phone: Option<String>,
    license_number: Option<String>,
    vehicle_id: Option<i64>,
) -> Result<(), String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    conn.execute("UPDATE employees SET name=?1, phone=?2, license_number=?3, vehicle_id=?4 WHERE id=?5 AND employee_type='driver'", params![name, phone, license_number, vehicle_id, id]).map_err(|e| e.to_string())?;
    log_audit(
        &conn,
        admin_id,
        "update",
        "driver",
        Some(id),
        Some(&format!("Update driver: {name}")),
    );
    Ok(())
}

#[tauri::command]
pub fn delete_driver(
    state: tauri::State<DbState>,
    admin_id: Option<i64>,
    id: i64,
) -> Result<(), String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    conn.execute(
        "DELETE FROM employees WHERE id=?1 AND employee_type='driver'",
        params![id],
    )
    .map_err(|e| e.to_string())?;
    log_audit(
        &conn,
        admin_id,
        "delete",
        "driver",
        Some(id),
        Some(&format!("Hapus driver #{id}")),
    );
    Ok(())
}

#[tauri::command]
pub fn upload_driver_document(
    state: tauri::State<DbState>,
    data_dir: tauri::State<DataDirState>,
    admin_id: Option<i64>,
    driver_id: i64,
    doc_type: String,
    source_path: String,
) -> Result<(), String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let column = match doc_type.as_str() {
        "ktp" => "ktp_path",
        "sim" => "sim_path",
        _ => return Err("Tipe dokumen harus 'ktp' atau 'sim'".to_string()),
    };
    let validated = validate_source_path(&source_path)?;
    let ext = validated
        .split('.')
        .next_back()
        .unwrap_or("jpg")
        .to_lowercase();
    let filename = format!("driver_{driver_id}_{doc_type}.{ext}");
    let docs_dir = data_dir.0.join("driver_docs");
    std::fs::create_dir_all(&docs_dir).map_err(|e| e.to_string())?;
    let dest = docs_dir.join(&filename);
    let dest_str = dest.to_string_lossy().to_string();
    let bytes = std::fs::read(&validated).map_err(|e| format!("Gagal membaca file: {e}"))?;
    std::fs::write(&dest, &bytes).map_err(|e| format!("Gagal menyimpan file: {e}"))?;
    let sql = format!("UPDATE employees SET {column}=?1 WHERE id=?2 AND employee_type='driver'");
    conn.execute(&sql, params![dest_str, driver_id])
        .map_err(|e| e.to_string())?;
    log_audit(
        &conn,
        admin_id,
        "upload_doc",
        "driver",
        Some(driver_id),
        Some(&format!(
            "Upload {} untuk driver #{}",
            doc_type.to_uppercase(),
            driver_id
        )),
    );
    Ok(())
}

#[tauri::command]
pub fn get_driver_document_file(
    state: tauri::State<DbState>,
    driver_id: i64,
    doc_type: String,
) -> Result<String, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let column = match doc_type.as_str() {
        "ktp" => "ktp_path",
        "sim" => "sim_path",
        _ => return Err("Tipe dokumen harus 'ktp' atau 'sim'".to_string()),
    };
    let sql = format!("SELECT {column} FROM employees WHERE id=?1 AND employee_type='driver'");
    let stored_path: Option<String> = conn
        .query_row(&sql, params![driver_id], |row| row.get(0))
        .map_err(|e| e.to_string())?;
    let path = stored_path.ok_or("Dokumen belum diupload".to_string())?;
    let bytes = std::fs::read(&path).map_err(|e| format!("Gagal membaca file: {e}"))?;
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
    Ok(format!("data:{mime};base64,{b64}"))
}
