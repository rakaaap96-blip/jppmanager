use bcrypt::{hash, DEFAULT_COST};
use chrono::Local;
use rusqlite::{params, Connection};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

pub struct DbState(pub Mutex<Connection>);
pub struct DataDirState(pub PathBuf);

pub fn perform_auto_backup(data_dir: &Path) -> Result<(), String> {
    let backup_dir = data_dir.join("backups");
    if !backup_dir.exists() {
        fs::create_dir_all(&backup_dir).map_err(|e| e.to_string())?;
    }

    let db_path = data_dir.join("jpp_manager.db");
    if !db_path.exists() {
        return Ok(()); // Nothing to backup
    }

    let timestamp = Local::now().format("%Y-%m-%d_%H%M%S").to_string();
    let backup_path = backup_dir.join(format!("backup_{timestamp}.db"));

    fs::copy(&db_path, &backup_path).map_err(|e| e.to_string())?;

    // Rotation: Keep last 10
    let mut backups: Vec<_> = fs::read_dir(&backup_dir)
        .map_err(|e| e.to_string())?
        .filter_map(|entry| {
            let e = entry.ok()?;
            if e.path().extension().is_some_and(|ext| ext == "db") {
                Some(e)
            } else {
                None
            }
        })
        .collect();

    backups.sort_by_key(|a| a.metadata().and_then(|m| m.modified()).ok());

    if backups.len() > 10 {
        for backup in backups.iter().take(backups.len() - 10) {
            let _ = fs::remove_file(backup.path());
        }
    }

    Ok(())
}

pub fn init_db(conn: &Connection) {
    conn.execute_batch("PRAGMA foreign_keys = ON")
        .expect("Failed to enable foreign keys");
    conn.execute_batch("PRAGMA journal_mode = WAL").ok();
    conn.execute_batch("PRAGMA busy_timeout = 5000").ok();
    // Improve durability/performance tradeoff for a local desktop app
    conn.execute_batch("PRAGMA synchronous = NORMAL").ok();
    // Reduce checkpoint frequency for WAL (tuned for local usage)
    conn.execute_batch("PRAGMA wal_autocheckpoint = 1000").ok();

    conn.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS spare_parts (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            name TEXT NOT NULL,
            sku TEXT,
            qty INTEGER DEFAULT 0,
            min_qty INTEGER DEFAULT 0,
            unit TEXT DEFAULT 'pcs',
            created_at TEXT DEFAULT (datetime('now'))
        );
        CREATE TABLE IF NOT EXISTS suppliers (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            name TEXT NOT NULL,
            contact TEXT,
            address TEXT,
            created_at TEXT DEFAULT (datetime('now'))
        );
        CREATE TABLE IF NOT EXISTS vehicles (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            plate TEXT NOT NULL,
            brand TEXT,
            model TEXT,
            year INTEGER,
            notes TEXT,
            created_at TEXT DEFAULT (datetime('now'))
        );
        CREATE TABLE IF NOT EXISTS admins (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            username TEXT NOT NULL UNIQUE,
            pin TEXT NOT NULL,
            role TEXT DEFAULT 'admin'
        );
        CREATE TABLE IF NOT EXISTS clients (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            name TEXT NOT NULL,
            contact TEXT,
            address TEXT,
            created_at TEXT DEFAULT (datetime('now'))
        );
        CREATE TABLE IF NOT EXISTS invoices (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            client_id INTEGER NOT NULL,
            total REAL DEFAULT 0,
            paid REAL DEFAULT 0,
            status TEXT DEFAULT 'Belum Lunas',
            due_date TEXT,
            created_at TEXT DEFAULT (datetime('now')),
            FOREIGN KEY (client_id) REFERENCES clients(id) ON DELETE CASCADE
        );
        CREATE TABLE IF NOT EXISTS invoice_items (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            invoice_id INTEGER NOT NULL,
            description TEXT NOT NULL,
            qty INTEGER DEFAULT 1,
            price REAL DEFAULT 0,
            FOREIGN KEY (invoice_id) REFERENCES invoices(id) ON DELETE CASCADE
        );
        CREATE TABLE IF NOT EXISTS payments (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            invoice_id INTEGER NOT NULL,
            amount REAL NOT NULL,
            date TEXT DEFAULT (datetime('now')),
            method TEXT DEFAULT 'Tunai',
            FOREIGN KEY (invoice_id) REFERENCES invoices(id) ON DELETE CASCADE
        );
        CREATE TABLE IF NOT EXISTS todos (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            title TEXT NOT NULL,
            description TEXT,
            done INTEGER DEFAULT 0,
            due_date TEXT,
            created_at TEXT DEFAULT (datetime('now'))
        );
        CREATE TABLE IF NOT EXISTS stock_transactions (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            part_id INTEGER NOT NULL,
            qty INTEGER NOT NULL,
            type TEXT NOT NULL,
            reason TEXT,
            admin_id INTEGER,
            created_at TEXT DEFAULT (datetime('now')),
            FOREIGN KEY (part_id) REFERENCES spare_parts(id) ON DELETE CASCADE
        );
        CREATE TABLE IF NOT EXISTS drivers (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            name TEXT NOT NULL,
            phone TEXT,
            license_number TEXT,
            vehicle_id INTEGER,
            created_at TEXT DEFAULT (datetime('now')),
            FOREIGN KEY (vehicle_id) REFERENCES vehicles(id) ON DELETE SET NULL
        );
        CREATE TABLE IF NOT EXISTS repairs (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            vehicle_id INTEGER NOT NULL,
            mechanic_id INTEGER,
            description TEXT NOT NULL,
            damage_report TEXT,
            actions_taken TEXT,
            start_date TEXT,
            end_date TEXT,
            status TEXT DEFAULT 'in_progress',
            total_cost REAL DEFAULT 0,
            created_at TEXT DEFAULT (datetime('now')),
            FOREIGN KEY (vehicle_id) REFERENCES vehicles(id) ON DELETE CASCADE,
            FOREIGN KEY (mechanic_id) REFERENCES employees(id)
        );
        CREATE TABLE IF NOT EXISTS repair_parts (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            repair_id INTEGER NOT NULL,
            part_id INTEGER NOT NULL,
            qty INTEGER DEFAULT 1,
            price REAL DEFAULT 0,
            FOREIGN KEY (repair_id) REFERENCES repairs(id) ON DELETE CASCADE,
            FOREIGN KEY (part_id) REFERENCES spare_parts(id)
        );
        CREATE TABLE IF NOT EXISTS cash_advances (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            driver_id INTEGER NOT NULL,
            amount REAL NOT NULL,
            request_date TEXT DEFAULT (datetime('now')),
            approval_status TEXT DEFAULT 'pending',
            approved_by INTEGER,
            notes TEXT,
            created_at TEXT DEFAULT (datetime('now')),
            FOREIGN KEY (driver_id) REFERENCES drivers(id) ON DELETE CASCADE,
            FOREIGN KEY (approved_by) REFERENCES admins(id)
        );
        CREATE TABLE IF NOT EXISTS cash_advance_repayments (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            cash_advance_id INTEGER NOT NULL,
            amount REAL NOT NULL,
            date TEXT DEFAULT (datetime('now')),
            notes TEXT,
            FOREIGN KEY (cash_advance_id) REFERENCES cash_advances(id) ON DELETE CASCADE
        );
        CREATE TABLE IF NOT EXISTS audit_logs (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            admin_id INTEGER,
            action TEXT NOT NULL,
            entity_type TEXT NOT NULL,
            entity_id INTEGER,
            description TEXT,
            created_at TEXT DEFAULT (datetime('now')),
            FOREIGN KEY (admin_id) REFERENCES admins(id) ON DELETE SET NULL
        );
    
    
        CREATE TABLE IF NOT EXISTS purchase_orders (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            supplier_id INTEGER NOT NULL,
            order_date TEXT NOT NULL,
            expected_date TEXT,
            status TEXT DEFAULT 'pending',
            notes TEXT,
            admin_id INTEGER,
            created_at TEXT DEFAULT (datetime('now')),
            FOREIGN KEY (supplier_id) REFERENCES suppliers(id) ON DELETE CASCADE,
            FOREIGN KEY (admin_id) REFERENCES admins(id) ON DELETE SET NULL
        );
        CREATE TABLE IF NOT EXISTS purchase_order_items (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            po_id INTEGER NOT NULL,
            part_id INTEGER NOT NULL,
            qty INTEGER NOT NULL,
            price REAL NOT NULL,
            FOREIGN KEY (po_id) REFERENCES purchase_orders(id) ON DELETE CASCADE,
            FOREIGN KEY (part_id) REFERENCES spare_parts(id)
        );
        CREATE TABLE IF NOT EXISTS reminders (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            title TEXT NOT NULL,
            description TEXT,
            remind_at TEXT NOT NULL,
            remind_type TEXT DEFAULT 'general',
            related_entity TEXT,
            related_id INTEGER,
            done INTEGER DEFAULT 0,
            created_at TEXT DEFAULT (datetime('now'))
        );
        CREATE TABLE IF NOT EXISTS expense_requests (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            title TEXT NOT NULL,
            description TEXT,
            amount REAL NOT NULL,
            expense_type TEXT NOT NULL,
            status TEXT DEFAULT 'pending',
            requester_id INTEGER,
            requester_name TEXT,
            request_date TEXT DEFAULT (datetime('now')),
            approval_date TEXT,
            approved_by INTEGER,
            notes TEXT,
            created_at TEXT DEFAULT (datetime('now')),
            FOREIGN KEY (requester_id) REFERENCES admins(id) ON DELETE SET NULL,
            FOREIGN KEY (approved_by) REFERENCES admins(id) ON DELETE SET NULL
        );
        CREATE TABLE IF NOT EXISTS expense_payments (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            expense_id INTEGER NOT NULL,
            amount REAL NOT NULL,
            payment_date TEXT DEFAULT (datetime('now')),
            notes TEXT,
            created_at TEXT DEFAULT (datetime('now')),
            FOREIGN KEY (expense_id) REFERENCES expense_requests(id) ON DELETE CASCADE
        );
        CREATE TABLE IF NOT EXISTS supplier_invoice_attachments (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            invoice_number TEXT NOT NULL,
            supplier_id INTEGER NOT NULL,
            invoice_date TEXT,
            total_amount REAL DEFAULT 0,
            file_name TEXT NOT NULL,
            stored_path TEXT NOT NULL,
            file_type TEXT NOT NULL,
            file_size INTEGER DEFAULT 0,
            po_id INTEGER,
            expense_id INTEGER,
            stock_transaction_id INTEGER,
            uploaded_by INTEGER NOT NULL,
            upload_date TEXT DEFAULT (datetime('now')),
            is_active INTEGER DEFAULT 1,
            replaced_by INTEGER,
            FOREIGN KEY (supplier_id) REFERENCES suppliers(id) ON DELETE CASCADE,
            FOREIGN KEY (po_id) REFERENCES purchase_orders(id) ON DELETE SET NULL,
            FOREIGN KEY (expense_id) REFERENCES expense_requests(id) ON DELETE SET NULL,
            FOREIGN KEY (stock_transaction_id) REFERENCES stock_transactions(id) ON DELETE SET NULL,
            FOREIGN KEY (uploaded_by) REFERENCES admins(id) ON DELETE SET NULL,
            FOREIGN KEY (replaced_by) REFERENCES supplier_invoice_attachments(id) ON DELETE SET NULL
        );
        CREATE TABLE IF NOT EXISTS travel_permits (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            driver_id INTEGER NOT NULL,
            vehicle_id INTEGER,
            destination TEXT NOT NULL,
            purpose TEXT,
            start_date TEXT NOT NULL,
            end_date TEXT NOT NULL,
            status TEXT DEFAULT 'pending',
            approved_by INTEGER,
            approval_date TEXT,
            notes TEXT,
            created_at TEXT DEFAULT (datetime('now')),
            FOREIGN KEY (driver_id) REFERENCES drivers(id) ON DELETE CASCADE,
            FOREIGN KEY (vehicle_id) REFERENCES vehicles(id) ON DELETE CASCADE,
            FOREIGN KEY (approved_by) REFERENCES admins(id) ON DELETE SET NULL
        );
        CREATE TABLE IF NOT EXISTS travel_money (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            travel_permit_id INTEGER,
            driver_id INTEGER NOT NULL,
            total_amount REAL NOT NULL,
            paid_amount REAL DEFAULT 0,
            installment_count INTEGER DEFAULT 0,
            description TEXT,
            status TEXT DEFAULT 'pending',
            request_date TEXT DEFAULT (datetime('now')),
            approval_status TEXT DEFAULT 'pending',
            approved_by INTEGER,
            approval_date TEXT,
            created_at TEXT DEFAULT (datetime('now')),
            FOREIGN KEY (travel_permit_id) REFERENCES travel_permits(id) ON DELETE CASCADE,
            FOREIGN KEY (driver_id) REFERENCES drivers(id) ON DELETE CASCADE,
            FOREIGN KEY (approved_by) REFERENCES admins(id) ON DELETE SET NULL
        );
        CREATE TABLE IF NOT EXISTS travel_money_installments (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            travel_money_id INTEGER NOT NULL,
            installment_number INTEGER NOT NULL,
            amount REAL NOT NULL,
            paid_date TEXT DEFAULT (datetime('now')),
            notes TEXT,
            created_at TEXT DEFAULT (datetime('now')),
            FOREIGN KEY (travel_money_id) REFERENCES travel_money(id) ON DELETE CASCADE
        );
        CREATE TABLE IF NOT EXISTS supplier_payments (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            invoice_id INTEGER NOT NULL,
            amount REAL NOT NULL,
            method TEXT NOT NULL,
            payment_date TEXT DEFAULT (datetime('now')),
            proof_path TEXT,
            notes TEXT,
            created_at TEXT DEFAULT (datetime('now')),
            FOREIGN KEY (invoice_id) REFERENCES supplier_invoice_attachments(id) ON DELETE CASCADE
        );
        ",
    )
    .expect("Failed to initialize database");

    // Create useful indexes to speed up common queries on moderate datasets
    conn.execute_batch(
        "
        CREATE INDEX IF NOT EXISTS idx_audit_admin ON audit_logs(admin_id);
        CREATE INDEX IF NOT EXISTS idx_audit_created_at ON audit_logs(created_at);
        CREATE INDEX IF NOT EXISTS idx_spareparts_name ON spare_parts(name);
        CREATE INDEX IF NOT EXISTS idx_vehicles_plate ON vehicles(plate);
        CREATE INDEX IF NOT EXISTS idx_stock_part ON stock_transactions(part_id);
        CREATE INDEX IF NOT EXISTS idx_invoices_status ON invoices(status);
        CREATE INDEX IF NOT EXISTS idx_admins_username ON admins(username);
        ",
    )
    .ok();

    // Migration: Fix Repairs mechanic_id Foreign Key to point to employees table
    conn.execute_batch(
        "PRAGMA foreign_keys = OFF;
         CREATE TABLE repairs_new (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            vehicle_id INTEGER NOT NULL,
            mechanic_id INTEGER,
            description TEXT NOT NULL,
            damage_report TEXT,
            actions_taken TEXT,
            start_date TEXT,
            end_date TEXT,
            status TEXT DEFAULT 'in_progress',
            total_cost REAL DEFAULT 0,
            created_at TEXT DEFAULT (datetime('now')),
            archived INTEGER DEFAULT 0,
            archived_at TEXT,
            FOREIGN KEY (vehicle_id) REFERENCES vehicles(id),
            FOREIGN KEY (mechanic_id) REFERENCES employees(id)
         );
         INSERT INTO repairs_new SELECT id, vehicle_id, mechanic_id, description, damage_report, actions_taken, start_date, end_date, status, total_cost, created_at, archived, archived_at FROM repairs;
         DROP TABLE repairs;
         ALTER TABLE repairs_new RENAME TO repairs;
         PRAGMA foreign_keys = ON;"
    ).ok();
    conn.execute_batch("ALTER TABLE spare_parts ADD COLUMN category TEXT DEFAULT 'sparepart'")
        .ok();
    conn.execute_batch(
        "ALTER TABLE stock_transactions ADD COLUMN supplier_id INTEGER REFERENCES suppliers(id)",
    )
    .ok();
    conn.execute_batch("ALTER TABLE vehicles ADD COLUMN stnk_expiry TEXT")
        .ok();
    conn.execute_batch("ALTER TABLE vehicles ADD COLUMN kir_expiry TEXT")
        .ok();
    conn.execute_batch("ALTER TABLE cash_advances ADD COLUMN approval_date TEXT")
        .ok();
    conn.execute_batch(
        "ALTER TABLE purchase_orders ADD COLUMN approval_status TEXT DEFAULT 'pending'",
    )
    .ok();
    conn.execute_batch(
        "ALTER TABLE purchase_orders ADD COLUMN approved_by INTEGER REFERENCES admins(id)",
    )
    .ok();
    conn.execute_batch("ALTER TABLE purchase_orders ADD COLUMN approval_date TEXT")
        .ok();
    conn.execute_batch("ALTER TABLE expense_requests ADD COLUMN requester_name TEXT")
        .ok();
    conn.execute_batch("ALTER TABLE vehicles ADD COLUMN stnk_path TEXT")
        .ok();
    conn.execute_batch("ALTER TABLE vehicles ADD COLUMN kir_path TEXT")
        .ok();
    conn.execute_batch("ALTER TABLE drivers ADD COLUMN ktp_path TEXT")
        .ok();
    conn.execute_batch("ALTER TABLE drivers ADD COLUMN sim_path TEXT")
        .ok();
    conn.execute_batch(
        "ALTER TABLE invoices ADD COLUMN attached_delivery_orders INTEGER DEFAULT 0",
    )
    .ok();
    conn.execute_batch(
        "ALTER TABLE cash_advance_repayments ADD COLUMN source TEXT DEFAULT 'manual'",
    )
    .ok();
    conn.execute_batch("ALTER TABLE cash_advance_repayments ADD COLUMN travel_money_id INTEGER REFERENCES travel_money(id)").ok();
    conn.execute_batch(
        "ALTER TABLE travel_money ADD COLUMN cash_advance_id INTEGER REFERENCES cash_advances(id)",
    )
    .ok();
    conn.execute_batch("ALTER TABLE travel_money ADD COLUMN kasbon_deduction REAL DEFAULT 0")
        .ok();
    // Archive migration columns
    conn.execute_batch("ALTER TABLE invoices ADD COLUMN archived INTEGER DEFAULT 0")
        .ok();
    conn.execute_batch("ALTER TABLE invoices ADD COLUMN archived_at TEXT")
        .ok();
    conn.execute_batch(
        "ALTER TABLE supplier_invoice_attachments ADD COLUMN archived INTEGER DEFAULT 0",
    )
    .ok();
    conn.execute_batch("ALTER TABLE supplier_invoice_attachments ADD COLUMN archived_at TEXT")
        .ok();
    conn.execute_batch("ALTER TABLE expense_requests ADD COLUMN archived INTEGER DEFAULT 0")
        .ok();
    conn.execute_batch("ALTER TABLE expense_requests ADD COLUMN archived_at TEXT")
        .ok();
    conn.execute_batch("ALTER TABLE travel_money ADD COLUMN archived INTEGER DEFAULT 0")
        .ok();
    conn.execute_batch("ALTER TABLE travel_money ADD COLUMN archived_at TEXT")
        .ok();
    conn.execute_batch("ALTER TABLE cash_advances ADD COLUMN archived INTEGER DEFAULT 0")
        .ok();
    conn.execute_batch("ALTER TABLE cash_advances ADD COLUMN archived_at TEXT")
        .ok();
    conn.execute_batch("ALTER TABLE admin_cash_advances ADD COLUMN archived INTEGER DEFAULT 0")
        .ok();
    conn.execute_batch("ALTER TABLE admin_cash_advances ADD COLUMN archived_at TEXT")
        .ok();
    conn.execute_batch("ALTER TABLE mechanic_cash_advances ADD COLUMN archived INTEGER DEFAULT 0")
        .ok();
    conn.execute_batch("ALTER TABLE mechanic_cash_advances ADD COLUMN archived_at TEXT")
        .ok();
    conn.execute_batch("ALTER TABLE admin_salaries ADD COLUMN archived INTEGER DEFAULT 0")
        .ok();
    conn.execute_batch("ALTER TABLE admin_salaries ADD COLUMN archived_at TEXT")
        .ok();
    conn.execute_batch("ALTER TABLE mechanic_salaries ADD COLUMN archived INTEGER DEFAULT 0")
        .ok();
    conn.execute_batch("ALTER TABLE mechanic_salaries ADD COLUMN archived_at TEXT")
        .ok();
    conn.execute_batch("ALTER TABLE repairs ADD COLUMN archived INTEGER DEFAULT 0")
        .ok();
    conn.execute_batch("ALTER TABLE repairs ADD COLUMN archived_at TEXT")
        .ok();
    conn.execute_batch("ALTER TABLE purchase_orders ADD COLUMN archived INTEGER DEFAULT 0")
        .ok();
    conn.execute_batch("ALTER TABLE purchase_orders ADD COLUMN archived_at TEXT")
        .ok();
    conn.execute_batch("ALTER TABLE travel_permits ADD COLUMN archived INTEGER DEFAULT 0")
        .ok();
    conn.execute_batch("ALTER TABLE travel_permits ADD COLUMN archived_at TEXT")
        .ok();

    conn.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS proof_of_deliveries (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            client_id INTEGER NOT NULL,
            invoice_id INTEGER,
            driver_name TEXT,
            total_orders INTEGER DEFAULT 0,
            status TEXT DEFAULT 'with_driver',
            notes TEXT,
            created_at TEXT DEFAULT (datetime('now')),
            received_at TEXT,
            archived INTEGER DEFAULT 0,
            archived_at TEXT,
            FOREIGN KEY (client_id) REFERENCES clients(id) ON DELETE CASCADE,
            FOREIGN KEY (invoice_id) REFERENCES invoices(id) ON DELETE SET NULL
        );
        CREATE TABLE IF NOT EXISTS pod_photos (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            pod_id INTEGER NOT NULL,
            file_name TEXT NOT NULL,
            stored_path TEXT NOT NULL,
            file_size INTEGER DEFAULT 0,
            uploaded_by INTEGER,
            upload_date TEXT DEFAULT (datetime('now')),
            FOREIGN KEY (pod_id) REFERENCES proof_of_deliveries(id) ON DELETE CASCADE,
            FOREIGN KEY (uploaded_by) REFERENCES admins(id) ON DELETE SET NULL
        );
        ",
    )
    .expect("Failed to create POD tables");

    // Migration: add archive columns for existing databases
    conn.execute_batch("ALTER TABLE proof_of_deliveries ADD COLUMN archived INTEGER DEFAULT 0")
        .ok();
    conn.execute_batch("ALTER TABLE proof_of_deliveries ADD COLUMN archived_at TEXT")
        .ok();

    // Consolidate Drivers into Employees
    conn.execute_batch("
        PRAGMA foreign_keys = OFF;
        -- 1. Add driver columns to employees
        ALTER TABLE employees ADD COLUMN license_number TEXT;
        ALTER TABLE employees ADD COLUMN vehicle_id INTEGER REFERENCES vehicles(id);
        ALTER TABLE employees ADD COLUMN ktp_path TEXT;
        ALTER TABLE employees ADD COLUMN sim_path TEXT;

        -- 2. Migrate drivers to employees (avoid duplicates if re-run)
        INSERT INTO employees (name, phone, employee_type, license_number, vehicle_id, ktp_path, sim_path, created_at)
        SELECT name, phone, 'driver', license_number, vehicle_id, ktp_path, sim_path, created_at FROM drivers
        WHERE NOT EXISTS (SELECT 1 FROM employees e WHERE e.name = drivers.name AND e.employee_type = 'driver');

        -- 3. Create unified cash_advances table
        CREATE TABLE IF NOT EXISTS cash_advances_new (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            employee_id INTEGER NOT NULL REFERENCES employees(id),
            amount REAL NOT NULL,
            disbursed_amount REAL DEFAULT 0,
            request_date TEXT DEFAULT (datetime('now')),
            approval_status TEXT DEFAULT 'pending',
            approved_by INTEGER REFERENCES admins(id),
            approval_date TEXT,
            notes TEXT,
            created_at TEXT DEFAULT (datetime('now')),
            archived INTEGER DEFAULT 0,
            archived_at TEXT
        );

        -- Migrate old driver cash advances
        INSERT INTO cash_advances_new (employee_id, amount, disbursed_amount, request_date, approval_status, approved_by, approval_date, notes, created_at, archived, archived_at)
        SELECT e.id, ca.amount, ca.disbursed_amount, ca.request_date, ca.approval_status, ca.approved_by, ca.approval_date, ca.notes, ca.created_at, ca.archived, ca.archived_at
        FROM cash_advances ca JOIN drivers d ON ca.driver_id = d.id JOIN employees e ON e.name = d.name AND e.employee_type = 'driver'
        WHERE NOT EXISTS (SELECT 1 FROM cash_advances_new WHERE created_at = ca.created_at AND employee_id = e.id);

        -- Migrate admin cash advances
        INSERT INTO cash_advances_new (employee_id, amount, disbursed_amount, request_date, approval_status, approved_by, approval_date, notes, created_at, archived, archived_at)
        SELECT employee_id, amount, disbursed_amount, request_date, approval_status, approved_by, approval_date, notes, created_at, archived, archived_at FROM admin_cash_advances
        WHERE NOT EXISTS (SELECT 1 FROM cash_advances_new WHERE created_at = admin_cash_advances.created_at AND employee_id = admin_cash_advances.employee_id);

        -- Migrate mechanic cash advances
        INSERT INTO cash_advances_new (employee_id, amount, disbursed_amount, request_date, approval_status, approved_by, approval_date, notes, created_at, archived, archived_at)
        SELECT employee_id, amount, disbursed_amount, request_date, approval_status, approved_by, approval_date, notes, created_at, archived, archived_at FROM mechanic_cash_advances
        WHERE NOT EXISTS (SELECT 1 FROM cash_advances_new WHERE created_at = mechanic_cash_advances.created_at AND employee_id = mechanic_cash_advances.employee_id);

        -- 4. Create unified cash_advance_repayments table
        CREATE TABLE IF NOT EXISTS cash_advance_repayments_new (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            cash_advance_id INTEGER NOT NULL REFERENCES cash_advances_new(id),
            amount REAL NOT NULL,
            date TEXT DEFAULT (datetime('now')),
            notes TEXT,
            source TEXT DEFAULT 'manual',
            travel_money_id INTEGER,
            salary_id INTEGER,
            created_at TEXT DEFAULT (datetime('now'))
        );

        -- 5. Create unified salaries table
        CREATE TABLE IF NOT EXISTS salaries (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            employee_id INTEGER NOT NULL REFERENCES employees(id),
            amount REAL NOT NULL,
            paid_amount REAL DEFAULT 0,
            period TEXT,
            status TEXT DEFAULT 'pending',
            payment_date TEXT,
            notes TEXT,
            created_at TEXT DEFAULT (datetime('now')),
            archived INTEGER DEFAULT 0,
            archived_at TEXT
        );

        -- Migrate admin salaries
        INSERT INTO salaries (employee_id, amount, paid_amount, period, status, payment_date, notes, created_at, archived, archived_at)
        SELECT employee_id, amount, paid_amount, period, status, payment_date, notes, created_at, archived, archived_at FROM admin_salaries;

        -- Migrate mechanic salaries
        INSERT INTO salaries (employee_id, amount, paid_amount, period, status, payment_date, notes, created_at, archived, archived_at)
        SELECT employee_id, amount, paid_amount, period, status, payment_date, notes, created_at, archived, archived_at FROM mechanic_salaries;

        -- 7. Swap tables
        DROP TABLE cash_advances;
        ALTER TABLE cash_advances_new RENAME TO cash_advances;
        DROP TABLE cash_advance_repayments;
        ALTER TABLE cash_advance_repayments_new RENAME TO cash_advance_repayments;

        -- 8. Clean up old tables
        DROP TABLE admin_cash_advances;
        DROP TABLE admin_cash_advance_repayments;
        DROP TABLE mechanic_cash_advances;
        DROP TABLE mechanic_cash_advance_repayments;
        DROP TABLE admin_salaries;
        DROP TABLE mechanic_salaries;
        DROP TABLE drivers;

        PRAGMA foreign_keys = ON;
    ").ok();

    // Seed default admin if none exist, or fix plaintext PINs from old versions
    let admin_count: i64 = conn
        .query_row("SELECT COUNT(*) FROM admins", [], |r| r.get(0))
        .unwrap_or(0);

    if admin_count == 0 {
        let default_pin = hash("123456", DEFAULT_COST).expect("Failed to hash default admin PIN");
        conn.execute(
            "INSERT INTO admins (username, pin, role) VALUES (?1, ?2, 'admin')",
            params!["admin", default_pin],
        )
        .expect("Failed to seed default admin");
    } else {
        // Re-hash any plaintext PINs individually
        let mut stmt = conn
            .prepare("SELECT id, pin FROM admins WHERE pin NOT LIKE '$2%'")
            .expect("Failed to prepare plaintext check");
        let plaintext_admins: Vec<(i64, String)> = stmt
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
            .expect("Failed to query plaintext admins")
            .filter_map(std::result::Result::ok)
            .collect();
        drop(stmt);
        for (aid, _plain_pin) in plaintext_admins {
            let new_pin = hash("123456", DEFAULT_COST).expect("Failed to hash PIN for migration");
            conn.execute(
                "UPDATE admins SET pin=?1 WHERE id=?2",
                params![new_pin, aid],
            )
            .expect("Failed to update plaintext admin PIN");
        }
    }

    // Settings table for configurable values
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS settings (
            key TEXT PRIMARY KEY,
            value TEXT NOT NULL
        );
        INSERT OR IGNORE INTO settings (key, value) VALUES ('company_name', 'PT Jaya Pasifik Permana');
        "
    ).ok();

    // Indexes for performance
    conn.execute_batch(
        "
        CREATE INDEX IF NOT EXISTS idx_invoices_status ON invoices(status);
        CREATE INDEX IF NOT EXISTS idx_invoices_client ON invoices(client_id);
        CREATE INDEX IF NOT EXISTS idx_invoices_archived ON invoices(archived);
        CREATE INDEX IF NOT EXISTS idx_repairs_vehicle ON repairs(vehicle_id);
        CREATE INDEX IF NOT EXISTS idx_repairs_status ON repairs(status);
        CREATE INDEX IF NOT EXISTS idx_repairs_archived ON repairs(archived);
        CREATE INDEX IF NOT EXISTS idx_cash_advances_employee ON cash_advances(employee_id);
        CREATE INDEX IF NOT EXISTS idx_cash_advances_status ON cash_advances(approval_status);
        CREATE INDEX IF NOT EXISTS idx_cash_advances_archived ON cash_advances(archived);
        CREATE INDEX IF NOT EXISTS idx_po_status ON purchase_orders(status);
        CREATE INDEX IF NOT EXISTS idx_po_archived ON purchase_orders(archived);
        CREATE INDEX IF NOT EXISTS idx_expense_status ON expense_requests(status);
        CREATE INDEX IF NOT EXISTS idx_expense_archived ON expense_requests(archived);
        CREATE INDEX IF NOT EXISTS idx_travel_permits_driver ON travel_permits(driver_id);
        CREATE INDEX IF NOT EXISTS idx_travel_permits_vehicle ON travel_permits(vehicle_id);
        CREATE INDEX IF NOT EXISTS idx_travel_permits_status ON travel_permits(status);
        CREATE INDEX IF NOT EXISTS idx_travel_permits_archived ON travel_permits(archived);
        CREATE INDEX IF NOT EXISTS idx_travel_money_driver ON travel_money(driver_id);
        CREATE INDEX IF NOT EXISTS idx_travel_money_status ON travel_money(status);
        CREATE INDEX IF NOT EXISTS idx_travel_money_archived ON travel_money(archived);
        CREATE INDEX IF NOT EXISTS idx_employees_type ON employees(employee_type);
        CREATE INDEX IF NOT EXISTS idx_audit_logs_created ON audit_logs(created_at);
        CREATE INDEX IF NOT EXISTS idx_proof_of_deliveries_client ON proof_of_deliveries(client_id);
        CREATE INDEX IF NOT EXISTS idx_proof_of_deliveries_status ON proof_of_deliveries(status);
        CREATE INDEX IF NOT EXISTS idx_proof_of_deliveries_archived ON proof_of_deliveries(archived);
        CREATE INDEX IF NOT EXISTS idx_supplier_invoices_supplier ON supplier_invoice_attachments(supplier_id);
        CREATE INDEX IF NOT EXISTS idx_supplier_invoices_active ON supplier_invoice_attachments(is_active);
        CREATE INDEX IF NOT EXISTS idx_supplier_invoices_archived ON supplier_invoice_attachments(archived);
        CREATE INDEX IF NOT EXISTS idx_reminders_done ON reminders(done);
        CREATE INDEX IF NOT EXISTS idx_reminders_remind_at ON reminders(remind_at);
        CREATE INDEX IF NOT EXISTS idx_stock_transactions_part ON stock_transactions(part_id);
        CREATE INDEX IF NOT EXISTS idx_stock_transactions_created ON stock_transactions(created_at);
        CREATE INDEX IF NOT EXISTS idx_repair_parts_repair ON repair_parts(repair_id);
        CREATE INDEX IF NOT EXISTS idx_payments_invoice ON payments(invoice_id);
        CREATE INDEX IF NOT EXISTS idx_purchase_order_items_po ON purchase_order_items(po_id);
        CREATE INDEX IF NOT EXISTS idx_expense_payments_expense ON expense_payments(expense_id);
        CREATE INDEX IF NOT EXISTS idx_travel_money_installments_tm ON travel_money_installments(travel_money_id);
        CREATE INDEX IF NOT EXISTS idx_supplier_payments_invoice ON supplier_payments(invoice_id);
        CREATE INDEX IF NOT EXISTS idx_pod_photos_pod ON pod_photos(pod_id);
        "
    ).ok();

    // Migration v1: add item_name to purchase_order_items
    let version: i64 = conn
        .query_row("PRAGMA user_version", [], |r| r.get(0))
        .unwrap_or(0);
    if version < 1 {
        conn.execute_batch(
            "ALTER TABLE purchase_order_items ADD COLUMN item_name TEXT; PRAGMA user_version = 1;",
        )
        .ok();
    }
    if version < 3 {
        let _ = conn.execute_batch("
            -- Repairs
            UPDATE repairs SET status = 'sedang_diperbaiki' WHERE status = 'in_progress';
            UPDATE repairs SET status = 'selesai' WHERE status = 'completed';
            UPDATE repairs SET status = 'dibatalkan' WHERE status = 'cancelled';
            -- Cash Advances
            UPDATE cash_advances SET approval_status = 'menunggu' WHERE approval_status = 'pending';
            UPDATE cash_advances SET approval_status = 'disetujui' WHERE approval_status = 'approved';
            UPDATE cash_advances SET approval_status = 'ditolak' WHERE approval_status = 'rejected';
            UPDATE cash_advances SET approval_status = 'dibayar' WHERE approval_status = 'paid';
            UPDATE cash_advances SET approval_status = 'sebagian' WHERE approval_status = 'partial';
            UPDATE cash_advances SET approval_status = 'lunas' WHERE approval_status = 'settled';
            -- Purchase Orders
            UPDATE purchase_orders SET status = 'menunggu' WHERE status = 'pending';
            UPDATE purchase_orders SET status = 'proses_beli' WHERE status = 'buying';
            UPDATE purchase_orders SET status = 'selesai' WHERE status = 'completed';
            UPDATE purchase_orders SET status = 'ditolak' WHERE status = 'rejected';
            UPDATE purchase_orders SET approval_status = 'menunggu' WHERE approval_status = 'pending';
            UPDATE purchase_orders SET approval_status = 'disetujui' WHERE approval_status = 'approved';
            UPDATE purchase_orders SET approval_status = 'ditolak' WHERE approval_status = 'rejected';
            -- Expense Requests
            UPDATE expense_requests SET status = 'menunggu' WHERE status = 'pending';
            UPDATE expense_requests SET status = 'disetujui' WHERE status = 'approved';
            UPDATE expense_requests SET status = 'dibayar' WHERE status = 'paid';
            UPDATE expense_requests SET status = 'ditolak' WHERE status = 'rejected';
            UPDATE expense_requests SET status = 'sebagian' WHERE status = 'partial';
            -- Travel Permits
            UPDATE travel_permits SET status = 'menunggu' WHERE status = 'pending';
            UPDATE travel_permits SET status = 'disetujui' WHERE status = 'approved';
            UPDATE travel_permits SET status = 'ditolak' WHERE status = 'rejected';
            -- Travel Money
            UPDATE travel_money SET status = 'menunggu' WHERE status = 'pending';
            UPDATE travel_money SET status = 'dibayar' WHERE status = 'paid';
            UPDATE travel_money SET status = 'sebagian' WHERE status = 'partial';
            UPDATE travel_money SET approval_status = 'menunggu' WHERE approval_status = 'pending';
            UPDATE travel_money SET approval_status = 'disetujui' WHERE approval_status = 'approved';
            UPDATE travel_money SET approval_status = 'ditolak' WHERE approval_status = 'rejected';
            -- Salaries
            UPDATE salaries SET status = 'menunggu' WHERE status = 'pending';
            UPDATE salaries SET status = 'dibayar' WHERE status = 'paid';
            UPDATE salaries SET status = 'sebagian' WHERE status = 'partial';
            -- POD
            UPDATE proof_of_deliveries SET status = 'di_driver' WHERE status = 'with_driver';
            UPDATE proof_of_deliveries SET status = 'diterima' WHERE status = 'received';
            -- Update user version
            PRAGMA user_version = 3;
        ");
    }
}

pub fn get_company_name(conn: &Connection) -> String {
    conn.query_row(
        "SELECT value FROM settings WHERE key='company_name'",
        [],
        |row| row.get::<_, String>(0),
    )
    .unwrap_or_else(|_| "PT Jaya Pasifik Permana".to_string())
}

pub fn prepare_paginated<'a>(
    conn: &'a Connection,
    sql: &str,
    limit: Option<i64>,
    offset: Option<i64>,
) -> Result<rusqlite::Statement<'a>, String> {
    let mut final_sql = sql.to_string();
    let l = limit.unwrap_or(100);
    let o = offset.unwrap_or(0);
    final_sql.push_str(&format!(" LIMIT {l} OFFSET {o}"));
    conn.prepare(&final_sql).map_err(|e| e.to_string())
}

pub fn log_audit(
    conn: &Connection,
    admin_id: Option<i64>,
    action: &str,
    entity_type: &str,
    entity_id: Option<i64>,
    description: Option<&str>,
) {
    if let Err(e) = conn.execute("INSERT INTO audit_logs (admin_id, action, entity_type, entity_id, description) VALUES (?1, ?2, ?3, ?4, ?5)",
        params![admin_id, action, entity_type, entity_id, description]) {
        log::error!("Audit log insert failed: {e}");
    }
}

pub fn verify_admin_exists(conn: &Connection, admin_id: i64) -> Result<(), String> {
    conn.query_row(
        "SELECT 1 FROM admins WHERE id=?1",
        params![admin_id],
        |_| Ok(()),
    )
    .map_err(|_| "Sesi admin tidak valid".to_string())?;
    Ok(())
}

pub fn validate_source_path(source_path: &str) -> Result<String, String> {
    let path = std::path::Path::new(source_path);
    let canonical = path
        .canonicalize()
        .map_err(|_| format!("File tidak ditemukan: {source_path}"))?;
    if !canonical.is_file() {
        return Err(format!("Path bukan file: {source_path}"));
    }
    Ok(canonical.to_string_lossy().to_string())
}

#[cfg(test)]
pub fn init_test_db() -> Connection {
    let conn = Connection::open_in_memory().expect("Failed to create in-memory DB");
    init_db(&conn);
    conn.execute("DELETE FROM admins", []).ok();
    conn
}

pub fn base64_encode(bytes: &[u8]) -> String {
    use base64::{engine::general_purpose, Engine as _};
    general_purpose::STANDARD.encode(bytes)
}

/// Archive audit logs older than `months` months into `audit_logs_archive` table.
pub fn archive_audit_logs(conn: &Connection, months: i64) -> Result<i64, String> {
    conn.execute_batch("BEGIN IMMEDIATE")
        .map_err(|e| e.to_string())?;

    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS audit_logs_archive (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            admin_id INTEGER,
            action TEXT NOT NULL,
            entity_type TEXT NOT NULL,
            entity_id INTEGER,
            description TEXT,
            created_at TEXT,
            FOREIGN KEY (admin_id) REFERENCES admins(id) ON DELETE SET NULL
        );",
    )
    .map_err(|e| e.to_string())?;

    let cutoff = (Local::now() - chrono::Duration::days(30 * months))
        .format("%Y-%m-%d %H:%M:%S")
        .to_string();

    let moved = conn.execute(
        "INSERT INTO audit_logs_archive (admin_id, action, entity_type, entity_id, description, created_at)
         SELECT admin_id, action, entity_type, entity_id, description, created_at FROM audit_logs WHERE created_at < ?1",
        params![cutoff],
    ).map_err(|e| e.to_string())?;

    conn.execute(
        "DELETE FROM audit_logs WHERE created_at < ?1",
        params![cutoff],
    )
    .map_err(|e| e.to_string())?;

    conn.execute_batch("COMMIT").map_err(|e| e.to_string())?;
    Ok(moved as i64)
}

/// Run VACUUM on the database. Use sparingly; VACUUM requires exclusive access.
pub fn run_vacuum(conn: &Connection) -> Result<(), String> {
    conn.execute_batch("VACUUM").map_err(|e| e.to_string())?;
    Ok(())
}

/// Run ANALYZE to update `SQLite` statistics for query planner.
pub fn run_analyze(conn: &Connection) -> Result<(), String> {
    conn.execute_batch("ANALYZE").map_err(|e| e.to_string())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_base64_encode() {
        let b64 = base64_encode(b"hello");
        assert_eq!(b64, "aGVsbG8=");
    }

    #[test]
    fn test_base64_encode_empty() {
        assert_eq!(base64_encode(b""), "");
    }

    #[test]
    fn test_prepare_paginated_defaults() {
        let conn = init_test_db();
        let mut stmt = prepare_paginated(&conn, "SELECT 1", None, None).unwrap();
        let val: i64 = stmt.query_row([], |r| r.get(0)).unwrap();
        assert_eq!(val, 1);
    }

    #[test]
    fn test_prepare_paginated_with_limit() {
        let conn = init_test_db();
        let mut stmt =
            prepare_paginated(&conn, "SELECT 1 UNION ALL SELECT 2", Some(1), None).unwrap();
        let rows = stmt.query_map([], |_| Ok(())).expect("query_map failed");
        let count = rows.count();
        assert_eq!(count, 1);
    }

    #[test]
    fn test_verify_admin_exists_success() {
        let conn = init_test_db();
        let hash = bcrypt::hash("123456", DEFAULT_COST).unwrap();
        conn.execute(
            "INSERT INTO admins (username, pin, role) VALUES ('test', ?1, 'admin')",
            params![hash],
        )
        .unwrap();
        let id = conn.last_insert_rowid();
        assert!(verify_admin_exists(&conn, id).is_ok());
    }

    #[test]
    fn test_verify_admin_exists_failure() {
        let conn = init_test_db();
        assert!(verify_admin_exists(&conn, 999).is_err());
    }

    #[test]
    fn test_validate_source_path_invalid() {
        assert!(validate_source_path("C:\\nonexistent_file_xyz").is_err());
    }

    #[test]
    fn test_log_audit() {
        let conn = init_test_db();
        log_audit(
            &conn,
            Some(1),
            "test_action",
            "test_entity",
            Some(42),
            Some("Test description"),
        );
        let (action, entity_type, entity_id, description): (
            String,
            String,
            Option<i64>,
            Option<String>,
        ) = conn
            .query_row(
                "SELECT action, entity_type, entity_id, description FROM audit_logs WHERE id=1",
                [],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
            )
            .unwrap();
        assert_eq!(action, "test_action");
        assert_eq!(entity_type, "test_entity");
        assert_eq!(entity_id, Some(42));
        assert_eq!(description, Some("Test description".to_string()));
    }

    #[test]
    fn test_log_audit_null_fields() {
        let conn = init_test_db();
        log_audit(&conn, None, "action", "entity", None, None);
        let (admin_id, entity_id, description): (Option<i64>, Option<i64>, Option<String>) = conn
            .query_row(
                "SELECT admin_id, entity_id, description FROM audit_logs WHERE id=1",
                [],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .unwrap();
        assert!(admin_id.is_none());
        assert!(entity_id.is_none());
        assert!(description.is_none());
    }
}
