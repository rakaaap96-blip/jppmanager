export interface Part {
  id: number;
  name: string;
  sku: string | null;
  qty: number;
  min_qty: number;
  unit: string;
  category: string | null;
}

export interface Vehicle {
  id: number;
  plate: string;
  brand: string | null;
  model: string | null;
  year: number | null;
  notes: string | null;
  stnk_path: string | null;
  kir_path: string | null;
}

export interface Supplier {
  id: number;
  name: string;
  contact: string | null;
  address: string | null;
}

export interface Client {
  id: number;
  name: string;
  contact: string | null;
  address: string | null;
}

export interface Invoice {
  id: number;
  client_id: number;
  client_name?: string;
  total: number;
  paid: number;
  status: string;
  due_date: string | null;
  attached_delivery_orders: number;
  created_at: string;
  items?: InvoiceItem[];
  archived?: number;
  archived_at?: string | null;
}

export interface InvoiceItem {
  id: number;
  invoice_id: number;
  description: string;
  qty: number;
  price: number;
}

export interface Payment {
  id: number;
  invoice_id: number;
  amount: number;
  date: string;
  method: string;
}

export interface Todo {
  id: number;
  title: string;
  description: string | null;
  done: boolean;
  due_date: string | null;
  created_at: string;
}

export interface StockTransaction {
  id: number;
  part_id: number;
  qty: number;
  type: string;
  reason: string | null;
  admin_id: number | null;
  created_at: string;
  part_name: string | null;
  supplier_id: number | null;
  supplier_name: string | null;
}

// ── NEW TYPES FOR REPORTING ──

export interface Mechanic {
  id: number;
  name: string;
  phone: string | null;
  specialization: string | null;
  hire_date: string | null;
  salary: number;
}

export interface Driver {
  id: number;
  name: string;
  phone: string | null;
  license_number: string | null;
  vehicle_id: number | null;
}

export interface Repair {
  id: number;
  vehicle_id: number;
  mechanic_id: number | null;
  description: string;
  damage_report: string | null;
  actions_taken: string | null;
  start_date: string | null;
  end_date: string | null;
  status: string;
  total_cost: number;
  created_at: string;
  archived?: number;
  archived_at?: string | null;
}

export interface RepairPart {
  id: number;
  repair_id: number;
  part_id: number;
  qty: number;
  price: number;
}

export interface CashAdvance {
  id: number;
  driver_id: number;
  amount: number;
  paid_amount: number;
  remaining: number;
  disbursed_amount: number;
  request_date: string;
  approval_status: string;
  approved_by: number | null;
  notes: string | null;
  created_at: string;
  requester_name?: string;
  approver_name?: string;
  approval_date?: string | null;
  archived?: number;
  archived_at?: string | null;
}

export interface CashAdvanceRepayment {
  id: number;
  cash_advance_id: number;
  amount: number;
  date: string;
  notes: string | null;
  source: string | null;
  travel_money_id: number | null;
}

export interface AuditLog {
  id: number;
  admin_id: number | null;
  action: string;
  entity_type: string;
  entity_id: number | null;
  description: string | null;
  created_at: string;
}

// ── REPORT TYPES ──

export interface InventoryReport {
  total_parts: number;
  total_stock_in: number;
  total_stock_out: number;
  low_stock_parts: Part[];
  recent_transactions: StockTransaction[];
  total_expenses: number;
}

export interface MechanicStat {
  mechanic_id: number;
  mechanic_name: string;
  repair_count: number;
  total_cost: number;
}

export interface MechanicReport {
  total_repairs: number;
  completed_repairs: number;
  total_cost: number;
  mechanics: MechanicStat[];
}

export interface CashAdvanceWithDriver {
  id: number;
  driver_name: string;
  amount: number;
  repaid: number;
  outstanding: number;
  request_date: string;
  approval_status: string;
}

export interface CashAdvanceReport {
  total_issued: number;
  total_repaid: number;
  outstanding: number;
  advances: CashAdvanceWithDriver[];
}

export interface MonthlyExpense {
  month: string;
  inventory: number;
  repairs: number;
  kasbon: number;
}

export interface FinancialReport {
  total_inventory_expense: number;
  total_repair_expense: number;
  total_kasbon: number;
  total_operational: number;
  monthly_breakdown: MonthlyExpense[];
}

export interface StockTrend {
  month: string;
  stock_in: number;
  stock_out: number;
}

export interface EnhancedDashboardStats {
  total_parts: number;
  total_vehicles: number;
  unpaid_invoices: number;
  low_stock_parts: number;
  total_mechanics: number;
  total_drivers: number;
  active_repairs: number;
  pending_kasbon: number;
  total_admins: number;
  recent_activities: AuditLog[];
  stock_trend: StockTrend[];
}

export interface PurchaseOrder {
  id: number;
  supplier_id: number;
  order_date: string;
  expected_date: string | null;
  status: string;
  notes: string | null;
  admin_id: number | null;
  created_at: string;
  approval_status: string;
  approved_by: number | null;
  approval_date: string | null;
  archived?: number;
  archived_at?: string | null;
}

export interface PurchaseOrderItem {
  id: number;
  po_id: number;
  part_id: number;
  qty: number;
  price: number;
}

export interface Reminder {
  id: number;
  title: string;
  description: string | null;
  remind_at: string;
  remind_type: string;
  related_entity: string | null;
  related_id: number | null;
  done: boolean;
  created_at: string;
}

// ── NEW REPORT TYPES ──

export interface VehicleCostReport {
  vehicle_id: number;
  plate: string;
  total_repair_cost: number;
  total_cost: number;
}

export interface SupplierStat {
  supplier_id: number;
  supplier_name: string;
  order_count: number;
  total_spent: number;
}

export interface SupplierReport {
  total_orders: number;
  total_spent: number;
  pending_orders: number;
  supplier_stats: SupplierStat[];
}

// ── AUTH TYPES ──

export interface AdminInfo {
  id: number;
  username: string;
  role: string;
}

// ── APPROVAL TYPES ──

export interface Approval {
  id: number;
  entity_type: string;
  entity_id: number;
  requester_name: string | null;
  approver_name: string | null;
  status: string;
  request_date: string;
  approval_date: string | null;
  notes: string | null;
  description: string;
}

export interface ExpenseRequest {
  id: number;
  title: string;
  description: string | null;
  amount: number;
  paid_amount: number;
  remaining: number;
  expense_type: string;
  status: string;
  requester_id: number | null;
  requester_name: string | null;
  request_date: string;
  approval_date: string | null;
  approved_by: number | null;
  notes: string | null;
  created_at: string;
  archived?: number;
  archived_at?: string | null;
}

export interface ExpensePayment {
  id: number;
  expense_id: number;
  amount: number;
  payment_date: string;
  notes: string | null;
  created_at: string;
}

// ── OWNER KPI DASHBOARD TYPES ──

export interface TopVehicleCost {
  vehicle_id: number;
  plate: string;
  total_repair_cost: number;
  total_cost: number;
}

export interface TopSparePart {
  part_id: number;
  part_name: string;
  usage_count: number;
}

export interface VehicleExpiry {
  vehicle_id: number;
  plate: string;
  expiry_date: string | null;
  expiry_type: string;
}

export interface RepairSummary {
  id: number;
  vehicle_id: number;
  plate: string;
  description: string;
  status: string;
  total_cost: number;
  created_at: string;
}

export interface OwnerDashboardStats {
  total_expenses_this_month: number;
  total_expenses_this_year: number;
  top_vehicle_costs: TopVehicleCost[];
  top_spare_parts: TopSparePart[];
  total_active_cash_advances: number;
  total_outstanding_kasbon: number;
  critical_inventory_items: number;
  upcoming_stnk: VehicleExpiry[];
  upcoming_kir: VehicleExpiry[];
  recent_repairs: RepairSummary[];
  recent_inventory_movements: number;
  recent_payments_total: number;
}

export interface DriverReport {
  driver_id: number;
  driver_name: string;
  phone: string | null;
  license_number: string | null;
  assigned_vehicle_plate: string | null;
  total_kasbon: number;
  total_repaid: number;
  outstanding_balance: number;
}

// ── SUPPLIER INVOICE ATTACHMENT TYPES ──

export interface SupplierInvoiceAttachment {
  id: number;
  invoice_number: string;
  supplier_id: number;
  supplier_name: string | null;
  invoice_date: string | null;
  total_amount: number;
  paid_amount: number;
  file_name: string;
  stored_path: string;
  file_type: string;
  file_size: number;
  po_id: number | null;
  expense_id: number | null;
  stock_transaction_id: number | null;
  uploaded_by: number;
  uploader_name: string | null;
  upload_date: string;
  is_active: boolean;
  replaced_by: number | null;
  archived?: number;
  archived_at?: string | null;
}

export interface SupplierInvoiceStat {
  supplier_id: number;
  supplier_name: string;
  total_pos: number;
  with_invoice: number;
  without_invoice: number;
}

export interface InvoiceComplianceReport {
  total_attached: number;
  total_missing: number;
  compliance_pct: number;
  by_supplier: SupplierInvoiceStat[];
}

// ── SUPPLIER PAYMENT ──

export interface SupplierPayment {
  id: number;
  invoice_id: number;
  amount: number;
  method: string;
  payment_date: string;
  proof_path: string | null;
  notes: string | null;
  created_at: string;
}

// ── TRAVEL PERMIT & TRAVEL MONEY TYPES ──

export interface TravelPermit {
  id: number;
  driver_id: number;
  driver_name: string;
  vehicle_id: number | null;
  vehicle_plate: string | null;
  destination: string;
  purpose: string | null;
  start_date: string;
  end_date: string;
  status: string;
  approved_by: number | null;
  approval_date: string | null;
  notes: string | null;
  created_at: string;
  archived?: number;
  archived_at?: string | null;
}

export interface TravelMoney {
  id: number;
  travel_permit_id: number | null;
  driver_id: number;
  driver_name: string;
  total_amount: number;
  paid_amount: number;
  kasbon_deduction: number;
  remaining: number;
  installment_count: number;
  description: string | null;
  status: string;
  request_date: string;
  approval_status: string;
  approved_by: number | null;
  approval_date: string | null;
  created_at: string;
  cash_advance_id: number | null;
  archived?: number;
  archived_at?: string | null;
}

export interface TravelMoneyInstallment {
  id: number;
  travel_money_id: number;
  installment_number: number;
  amount: number;
  paid_date: string;
  notes: string | null;
  created_at: string;
}

// ── PROOF OF DELIVERY TYPES ──

export interface ProofOfDelivery {
  id: number;
  client_id: number;
  client_name: string;
  invoice_id: number | null;
  invoice_number: string | null;
  driver_name: string | null;
  total_orders: number;
  status: string;
  notes: string | null;
  created_at: string;
  received_at: string | null;
  archived?: number;
  archived_at?: string | null;
}

export interface PodPhoto {
  id: number;
  pod_id: number;
  file_name: string;
  upload_date: string;
}

// ── ADMIN CASH ADVANCE TYPES ──

export interface Employee {
  id: number;
  name: string;
  phone: string | null;
  employee_type: string;
  specialization: string | null;
  hire_date: string | null;
  salary: number;
  username: string | null;
  created_at: string;
}

export interface AdminCashAdvance {
  id: number;
  employee_id: number;
  employee_name: string;
  amount: number;
  paid_amount: number;
  remaining: number;
  disbursed_amount: number;
  request_date: string;
  approval_status: string;
  approved_by: number | null;
  approval_date: string | null;
  notes: string | null;
  created_at: string;
  approver_name: string | null;
  archived?: number;
  archived_at?: string | null;
}

export interface AdminCashAdvanceRepayment {
  id: number;
  admin_cash_advance_id: number;
  amount: number;
  date: string;
  notes: string | null;
  source: string | null;
  salary_id: number | null;
}

export interface MechanicCashAdvance {
  id: number;
  employee_id: number;
  employee_name: string;
  amount: number;
  paid_amount: number;
  remaining: number;
  disbursed_amount: number;
  request_date: string;
  approval_status: string;
  approved_by: number | null;
  approval_date: string | null;
  notes: string | null;
  created_at: string;
  approver_name: string | null;
  archived?: number;
  archived_at?: string | null;
}

export interface MechanicCashAdvanceRepayment {
  id: number;
  mechanic_cash_advance_id: number;
  amount: number;
  date: string;
  notes: string | null;
  source: string | null;
  salary_id: number | null;
}

export interface MechanicKasbonBalance {
  employee_id: number;
  employee_name: string;
  phone: string | null;
  total_kasbon: number;
  total_repaid: number;
  outstanding_balance: number;
}

export interface Salary {
  id: number;
  employee_id: number;
  employee_name: string;
  amount: number;
  paid_amount: number;
  remaining: number;
  period: string | null;
  status: string;
  payment_date: string | null;
  notes: string | null;
  created_at: string;
  archived?: number;
  archived_at?: string | null;
}
