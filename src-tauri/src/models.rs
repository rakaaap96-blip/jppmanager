use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct Part {
    pub id: i64,
    pub name: String,
    pub sku: Option<String>,
    pub qty: i64,
    pub min_qty: i64,
    pub unit: String,
    pub category: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Vehicle {
    pub id: i64,
    pub plate: String,
    pub brand: Option<String>,
    pub model: Option<String>,
    pub year: Option<i64>,
    pub notes: Option<String>,
    pub stnk_path: Option<String>,
    pub kir_path: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Supplier {
    pub id: i64,
    pub name: String,
    pub contact: Option<String>,
    pub address: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Client {
    pub id: i64,
    pub name: String,
    pub contact: Option<String>,
    pub address: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Invoice {
    pub id: i64,
    pub client_id: i64,
    pub total: f64,
    pub paid: f64,
    pub status: String,
    pub due_date: Option<String>,
    pub attached_delivery_orders: i64,
    pub created_at: String,
    pub archived: Option<i64>,
    pub archived_at: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ProofOfDelivery {
    pub id: i64,
    pub client_id: i64,
    pub client_name: String,
    pub invoice_id: Option<i64>,
    pub invoice_number: Option<String>,
    pub driver_name: Option<String>,
    pub total_orders: i64,
    pub status: String,
    pub notes: Option<String>,
    pub created_at: String,
    pub received_at: Option<String>,
    pub archived: Option<i64>,
    pub archived_at: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct PodPhotoUpload {
    pub id: i64,
    pub pod_id: i64,
    pub file_name: String,
    pub upload_date: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Todo {
    pub id: i64,
    pub title: String,
    pub description: Option<String>,
    pub done: bool,
    pub due_date: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct StockTransaction {
    pub id: i64,
    pub part_id: i64,
    pub qty: i64,
    pub r#type: String,
    pub reason: Option<String>,
    pub admin_id: Option<i64>,
    pub created_at: String,
    pub part_name: Option<String>,
    pub supplier_id: Option<i64>,
    pub supplier_name: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Mechanic {
    pub id: i64,
    pub name: String,
    pub phone: Option<String>,
    pub specialization: Option<String>,
    pub hire_date: Option<String>,
    pub salary: f64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Driver {
    pub id: i64,
    pub name: String,
    pub phone: Option<String>,
    pub license_number: Option<String>,
    pub vehicle_id: Option<i64>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Repair {
    pub id: i64,
    pub vehicle_id: i64,
    pub mechanic_id: Option<i64>,
    pub description: String,
    pub damage_report: Option<String>,
    pub actions_taken: Option<String>,
    pub start_date: Option<String>,
    pub end_date: Option<String>,
    pub status: String,
    pub total_cost: f64,
    pub created_at: String,
    pub archived: Option<i64>,
    pub archived_at: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct RepairPart {
    pub id: i64,
    pub repair_id: i64,
    pub part_id: i64,
    pub qty: i64,
    pub price: f64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CashAdvance {
    pub id: i64,
    pub driver_id: i64,
    pub amount: f64,
    pub paid_amount: f64,
    pub remaining: f64,
    pub disbursed_amount: f64,
    pub request_date: String,
    pub approval_status: String,
    pub approved_by: Option<i64>,
    pub notes: Option<String>,
    pub created_at: String,
    pub archived: Option<i64>,
    pub archived_at: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CashAdvanceRepayment {
    pub id: i64,
    pub cash_advance_id: i64,
    pub amount: f64,
    pub date: String,
    pub notes: Option<String>,
    pub source: Option<String>,
    pub travel_money_id: Option<i64>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AdminCashAdvance {
    pub id: i64,
    pub employee_id: i64,
    pub employee_name: String,
    pub amount: f64,
    pub paid_amount: f64,
    pub remaining: f64,
    pub disbursed_amount: f64,
    pub request_date: String,
    pub approval_status: String,
    pub approved_by: Option<i64>,
    pub approval_date: Option<String>,
    pub notes: Option<String>,
    pub created_at: String,
    pub approver_name: Option<String>,
    pub archived: Option<i64>,
    pub archived_at: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AdminCashAdvanceRepayment {
    pub id: i64,
    pub admin_cash_advance_id: i64,
    pub amount: f64,
    pub date: String,
    pub notes: Option<String>,
    pub source: Option<String>,
    pub salary_id: Option<i64>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Employee {
    pub id: i64,
    pub name: String,
    pub phone: Option<String>,
    pub employee_type: String,
    pub specialization: Option<String>,
    pub hire_date: Option<String>,
    pub salary: f64,
    pub username: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct MechanicCashAdvance {
    pub id: i64,
    pub employee_id: i64,
    pub employee_name: String,
    pub amount: f64,
    pub paid_amount: f64,
    pub remaining: f64,
    pub disbursed_amount: f64,
    pub request_date: String,
    pub approval_status: String,
    pub approved_by: Option<i64>,
    pub approval_date: Option<String>,
    pub notes: Option<String>,
    pub created_at: String,
    pub approver_name: Option<String>,
    pub archived: Option<i64>,
    pub archived_at: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct MechanicCashAdvanceRepayment {
    pub id: i64,
    pub mechanic_cash_advance_id: i64,
    pub amount: f64,
    pub date: String,
    pub notes: Option<String>,
    pub source: Option<String>,
    pub salary_id: Option<i64>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct MechanicKasbonBalance {
    pub employee_id: i64,
    pub employee_name: String,
    pub phone: Option<String>,
    pub total_kasbon: f64,
    pub total_repaid: f64,
    pub outstanding_balance: f64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AdminSalary {
    pub id: i64,
    pub employee_id: i64,
    pub employee_name: String,
    pub amount: f64,
    pub paid_amount: f64,
    pub remaining: f64,
    pub period: Option<String>,
    pub status: String,
    pub payment_date: Option<String>,
    pub notes: Option<String>,
    pub created_at: String,
    pub archived: Option<i64>,
    pub archived_at: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct MechanicSalary {
    pub id: i64,
    pub employee_id: i64,
    pub employee_name: String,
    pub amount: f64,
    pub paid_amount: f64,
    pub remaining: f64,
    pub period: Option<String>,
    pub status: String,
    pub payment_date: Option<String>,
    pub notes: Option<String>,
    pub created_at: String,
    pub archived: Option<i64>,
    pub archived_at: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AuditLog {
    pub id: i64,
    pub admin_id: Option<i64>,
    pub action: String,
    pub entity_type: String,
    pub entity_id: Option<i64>,
    pub description: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct InventoryReport {
    pub total_parts: i64,
    pub total_stock_in: i64,
    pub total_stock_out: i64,
    pub low_stock_parts: Vec<Part>,
    pub recent_transactions: Vec<StockTransaction>,
    pub total_expenses: f64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct MechanicReport {
    pub total_repairs: i64,
    pub completed_repairs: i64,
    pub total_cost: f64,
    pub mechanics: Vec<MechanicStat>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct MechanicStat {
    pub mechanic_id: i64,
    pub mechanic_name: String,
    pub repair_count: i64,
    pub total_cost: f64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CashAdvanceReport {
    pub total_issued: f64,
    pub total_repaid: f64,
    pub outstanding: f64,
    pub advances: Vec<CashAdvanceWithDriver>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CashAdvanceWithDriver {
    pub id: i64,
    pub driver_name: String,
    pub amount: f64,
    pub repaid: f64,
    pub outstanding: f64,
    pub request_date: String,
    pub approval_status: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct FinancialReport {
    pub total_inventory_expense: f64,
    pub total_repair_expense: f64,
    pub total_kasbon: f64,
    pub total_operational: f64,
    pub monthly_breakdown: Vec<MonthlyExpense>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct MonthlyExpense {
    pub month: String,
    pub inventory: f64,
    pub repairs: f64,
    pub kasbon: f64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct EnhancedDashboardStats {
    pub total_parts: i64,
    pub total_vehicles: i64,
    pub unpaid_invoices: i64,
    pub low_stock_parts: i64,
    pub total_mechanics: i64,
    pub total_drivers: i64,
    pub active_repairs: i64,
    pub pending_kasbon: i64,
    pub total_admins: i64,
    pub recent_activities: Vec<AuditLog>,
    pub stock_trend: Vec<StockTrend>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct StockTrend {
    pub month: String,
    pub stock_in: i64,
    pub stock_out: i64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct PurchaseOrder {
    pub id: i64,
    pub supplier_id: i64,
    pub order_date: String,
    pub expected_date: Option<String>,
    pub status: String,
    pub notes: Option<String>,
    pub admin_id: Option<i64>,
    pub created_at: String,
    pub approval_status: String,
    pub approved_by: Option<i64>,
    pub approval_date: Option<String>,
    pub archived: Option<i64>,
    pub archived_at: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct PurchaseOrderItem {
    pub id: i64,
    pub po_id: i64,
    pub part_id: i64,
    pub qty: i64,
    pub price: f64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Reminder {
    pub id: i64,
    pub title: String,
    pub description: Option<String>,
    pub remind_at: String,
    pub remind_type: String,
    pub related_entity: Option<String>,
    pub related_id: Option<i64>,
    pub done: bool,
    pub created_at: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct AdminInfo {
    pub id: i64,
    pub username: String,
    pub role: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Approval {
    pub id: i64,
    pub entity_type: String,
    pub entity_id: i64,
    pub requester_name: Option<String>,
    pub approver_name: Option<String>,
    pub status: String,
    pub request_date: String,
    pub approval_date: Option<String>,
    pub notes: Option<String>,
    pub description: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ExpenseRequest {
    pub id: i64,
    pub title: String,
    pub description: Option<String>,
    pub amount: f64,
    pub paid_amount: f64,
    pub remaining: f64,
    pub expense_type: String,
    pub status: String,
    pub requester_id: Option<i64>,
    pub requester_name: Option<String>,
    pub request_date: String,
    pub approval_date: Option<String>,
    pub approved_by: Option<i64>,
    pub notes: Option<String>,
    pub created_at: String,
    pub archived: Option<i64>,
    pub archived_at: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ExpensePayment {
    pub id: i64,
    pub expense_id: i64,
    pub amount: f64,
    pub payment_date: String,
    pub notes: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SupplierInvoiceAttachment {
    pub id: i64,
    pub invoice_number: String,
    pub supplier_id: i64,
    pub supplier_name: Option<String>,
    pub invoice_date: Option<String>,
    pub total_amount: f64,
    pub paid_amount: f64,
    pub file_name: String,
    pub stored_path: String,
    pub file_type: String,
    pub file_size: i64,
    pub po_id: Option<i64>,
    pub expense_id: Option<i64>,
    pub stock_transaction_id: Option<i64>,
    pub uploaded_by: i64,
    pub uploader_name: Option<String>,
    pub upload_date: String,
    pub is_active: bool,
    pub replaced_by: Option<i64>,
    pub archived: Option<i64>,
    pub archived_at: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SupplierPayment {
    pub id: i64,
    pub invoice_id: i64,
    pub amount: f64,
    pub method: String,
    pub payment_date: String,
    pub proof_path: Option<String>,
    pub notes: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct InvoiceComplianceReport {
    pub total_attached: i64,
    pub total_missing: i64,
    pub compliance_pct: f64,
    pub by_supplier: Vec<SupplierInvoiceStat>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SupplierInvoiceStat {
    pub supplier_id: i64,
    pub supplier_name: String,
    pub total_pos: i64,
    pub with_invoice: i64,
    pub without_invoice: i64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct OwnerDashboardStats {
    pub total_expenses_this_month: f64,
    pub total_expenses_this_year: f64,
    pub top_vehicle_costs: Vec<TopVehicleCost>,
    pub top_spare_parts: Vec<TopSparePart>,
    pub total_active_cash_advances: i64,
    pub total_outstanding_kasbon: f64,
    pub critical_inventory_items: i64,
    pub upcoming_stnk: Vec<VehicleExpiry>,
    pub upcoming_kir: Vec<VehicleExpiry>,
    pub recent_repairs: Vec<RepairSummary>,
    pub recent_inventory_movements: i64,
    pub recent_payments_total: f64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TopVehicleCost {
    pub vehicle_id: i64,
    pub plate: String,
    pub total_repair_cost: f64,
    pub total_cost: f64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TopSparePart {
    pub part_id: i64,
    pub part_name: String,
    pub usage_count: i64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct VehicleExpiry {
    pub vehicle_id: i64,
    pub plate: String,
    pub expiry_date: Option<String>,
    pub expiry_type: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct RepairSummary {
    pub id: i64,
    pub vehicle_id: i64,
    pub plate: String,
    pub description: String,
    pub status: String,
    pub total_cost: f64,
    pub created_at: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct VehicleCostReport {
    pub vehicle_id: i64,
    pub plate: String,
    pub total_repair_cost: f64,
    pub total_cost: f64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SupplierReport {
    pub total_orders: i64,
    pub total_spent: f64,
    pub pending_orders: i64,
    pub supplier_stats: Vec<SupplierStat>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SupplierStat {
    pub supplier_id: i64,
    pub supplier_name: String,
    pub order_count: i64,
    pub total_spent: f64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct DriverReport {
    pub driver_id: i64,
    pub driver_name: String,
    pub phone: Option<String>,
    pub license_number: Option<String>,
    pub assigned_vehicle_plate: Option<String>,
    pub total_kasbon: f64,
    pub total_repaid: f64,
    pub outstanding_balance: f64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TravelPermitWithDriver {
    pub id: i64,
    pub driver_id: i64,
    pub driver_name: String,
    pub vehicle_id: Option<i64>,
    pub vehicle_plate: Option<String>,
    pub destination: String,
    pub purpose: Option<String>,
    pub start_date: String,
    pub end_date: String,
    pub status: String,
    pub approved_by: Option<i64>,
    pub approval_date: Option<String>,
    pub notes: Option<String>,
    pub created_at: String,
    pub archived: Option<i64>,
    pub archived_at: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TravelMoneyWithDetails {
    pub id: i64,
    pub travel_permit_id: Option<i64>,
    pub driver_id: i64,
    pub driver_name: String,
    pub total_amount: f64,
    pub paid_amount: f64,
    pub kasbon_deduction: f64,
    pub remaining: f64,
    pub installment_count: i64,
    pub description: Option<String>,
    pub status: String,
    pub request_date: String,
    pub approval_status: String,
    pub approved_by: Option<i64>,
    pub approval_date: Option<String>,
    pub created_at: String,
    pub cash_advance_id: Option<i64>,
    pub archived: Option<i64>,
    pub archived_at: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TravelMoneyInstallment {
    pub id: i64,
    pub travel_money_id: i64,
    pub installment_number: i64,
    pub amount: f64,
    pub paid_date: String,
    pub notes: Option<String>,
    pub created_at: String,
}
