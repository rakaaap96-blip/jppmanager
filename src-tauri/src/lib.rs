use rusqlite::Connection;
use std::fs;
use std::sync::Mutex;
use tauri::Manager;


mod models;
mod db;
mod commands;

use crate::db::{DbState, DataDirState, init_db, perform_auto_backup};
use crate::commands::*;

pub fn run() {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("warn")).init();

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .setup(|app| {
            let data_dir = app.path().app_data_dir()
                .expect("Failed to get app data dir");
            
            // Auto Backup
            if let Err(e) = perform_auto_backup(&data_dir) {
                log::error!("Auto backup failed: {}", e);
            }

            let db_path = data_dir.join("jpp_manager.db");
            if let Some(parent) = db_path.parent() {
                fs::create_dir_all(parent).expect("Failed to create app data directory");
            }
            let conn = Connection::open(&db_path).expect("Failed to open database");
            init_db(&conn);
            app.manage(DbState(Mutex::new(conn)));
            app.manage(DataDirState(data_dir));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            // Inventory
            inventory::get_parts,
            inventory::add_part,
            inventory::update_part,
            inventory::delete_part,
            inventory::stock_in,
            inventory::stock_out,

            // Fleet
            fleet::get_vehicles,
            fleet::add_vehicle,
            fleet::update_vehicle,
            fleet::delete_vehicle,
            fleet::upload_vehicle_document,
            fleet::get_vehicle_document_file,
            fleet::get_drivers,
            fleet::add_driver,
            fleet::update_driver,
            fleet::delete_driver,

            // Finance
            finance::get_suppliers,
            finance::add_supplier,
            finance::update_supplier,
            finance::delete_supplier,
            finance::get_clients,
            finance::add_client,
            finance::update_client,
            finance::delete_client,
            finance::get_invoices,
            finance::get_archived_invoices,
            finance::add_invoice,
            finance::add_payment,
            finance::get_cash_advances,
            finance::get_archived_cash_advances,
            finance::add_cash_advance,
            finance::update_cash_advance,
            finance::disburse_cash_advance,
            finance::delete_cash_advance,
            finance::add_cash_advance_repayment,
            finance::get_cash_advance_repayments,
            finance::get_driver_kasbon_balances,
            finance::get_admin_cash_advances,
            finance::get_archived_admin_cash_advances,
            finance::add_admin_cash_advance,
            finance::update_admin_cash_advance,
            finance::disburse_admin_cash_advance,
            finance::delete_admin_cash_advance,
            finance::add_admin_cash_advance_repayment,
            finance::get_admin_cash_advance_repayments,
            finance::get_admin_kasbon_balances,
            finance::get_mechanic_cash_advances,
            finance::get_archived_mechanic_cash_advances,
            finance::add_mechanic_cash_advance,
            finance::update_mechanic_cash_advance,
            finance::disburse_mechanic_cash_advance,
            finance::delete_mechanic_cash_advance,
            finance::add_mechanic_cash_advance_repayment,
            finance::get_mechanic_cash_advance_repayments,
            finance::get_mechanic_kasbon_balances,
            finance::get_admin_salaries,
            finance::get_archived_admin_salaries,
            finance::add_admin_salary,
            finance::update_admin_salary,
            finance::delete_admin_salary,
            finance::get_mechanic_salaries,
            finance::get_archived_mechanic_salaries,
            finance::add_mechanic_salary,
            finance::update_mechanic_salary,
            finance::delete_mechanic_salary,
            finance::get_expense_requests,
            finance::get_archived_expense_requests,
            finance::add_expense_request,
            finance::update_expense_request,
            finance::delete_expense_request,
            finance::add_expense_payment,
            finance::get_expense_payments,
            finance::get_supplier_invoices,
            finance::get_archived_supplier_invoices,
            finance::upload_supplier_invoice,
            finance::replace_supplier_invoice,
            finance::delete_supplier_invoice,
            finance::get_supplier_invoice_file,
            finance::add_supplier_payment,
            finance::get_supplier_payments,
            finance::add_purchase_order,
            finance::get_purchase_orders,
            finance::get_archived_purchase_orders,
            finance::add_po_item,
            finance::get_po_items,
            finance::update_purchase_order,
            finance::delete_purchase_order,

            // Ops
            ops::get_repairs,
            ops::get_archived_repairs,
            ops::add_repair,
            ops::update_repair,
            ops::delete_repair,
            ops::add_repair_part,
            ops::delete_repair_part,
            ops::get_repair_parts,
            ops::get_travel_permits,
            ops::get_archived_travel_permits,
            ops::add_travel_permit,
            ops::update_travel_permit,
            ops::delete_travel_permit,
            ops::print_travel_permit,
            ops::get_travel_money,
            ops::get_archived_travel_money,
            ops::add_travel_money,
            ops::update_travel_money,
            ops::delete_travel_money,
            ops::add_travel_money_installment,
            ops::get_travel_money_installments,
            ops::settle_travel_money,
            ops::get_proof_of_deliveries,
            ops::add_proof_of_delivery,
            ops::delete_proof_of_delivery,
            ops::get_archived_proof_of_deliveries,
            ops::upload_pod_photo,
            ops::get_pod_photos,
            ops::get_pod_photo_file,

            // Admin
            admin::verify_admin,
            admin::get_enhanced_dashboard_stats,
            admin::get_todos,
            admin::toggle_todo,
            admin::delete_todo,
            admin::add_todo,
            admin::get_admins,
            admin::save_admin,
            admin::clear_all_data,
            admin::get_audit_logs,
            admin::get_reminders,
            admin::add_reminder,
            admin::delete_reminder,
            admin::toggle_reminder,
            admin::get_mechanics,
            admin::get_employees,
            admin::add_employee,
            admin::update_employee,
            admin::delete_employee,
            admin::archive_records,
            admin::unarchive_record,
            admin::get_approvals,
            admin::approve_entity,
            admin::reject_entity,

            // Reports
            reports::generate_invoice_pdf,
            reports::get_inventory_report,
            reports::get_mechanic_report,
            reports::get_cash_advance_report,
            reports::get_financial_report,
            reports::get_vehicle_cost_report,
            reports::get_supplier_report,
            reports::get_driver_report,
            reports::get_invoice_compliance,
            reports::get_owner_kpi_stats,
            reports::generate_pdf_report,
        ])

        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
