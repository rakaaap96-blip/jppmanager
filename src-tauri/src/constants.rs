// Repair statuses
pub const REPAIR_IN_PROGRESS: &str = "sedang_diperbaiki";
pub const REPAIR_COMPLETED: &str = "selesai";
pub const REPAIR_CANCELLED: &str = "dibatalkan";

// Cash advance approval statuses
pub const CA_PENDING: &str = "menunggu";
pub const CA_APPROVED: &str = "disetujui";
pub const CA_REJECTED: &str = "ditolak";

// Cash advance payment statuses
pub const CA_PAID: &str = "dibayar";
pub const CA_PARTIAL: &str = "sebagian";
pub const CA_SETTLED: &str = "lunas";

// Purchase order statuses
pub const PO_PENDING: &str = "menunggu";
pub const PO_BUYING: &str = "proses_beli";
pub const PO_COMPLETED: &str = "selesai";
pub const PO_REJECTED: &str = "ditolak";

// Purchase order approval statuses
pub const PO_APPROVED: &str = "disetujui";
pub const PO_APPROVAL_PENDING: &str = "menunggu";
pub const PO_APPROVAL_REJECTED: &str = "ditolak";

// Expense request statuses
pub const ER_PENDING: &str = "menunggu";
pub const ER_APPROVED: &str = "disetujui";
pub const ER_PAID: &str = "dibayar";
pub const ER_REJECTED: &str = "ditolak";
pub const ER_PARTIAL: &str = "sebagian";

// Travel permit statuses
pub const TP_PENDING: &str = "menunggu";
pub const TP_APPROVED: &str = "disetujui";
pub const TP_REJECTED: &str = "ditolak";

// Travel money statuses
pub const TM_PENDING: &str = "menunggu";
pub const TM_PAID: &str = "dibayar";
pub const TM_PARTIAL: &str = "sebagian";

// Travel money approval statuses
pub const TM_APPROVED: &str = "disetujui";
pub const TM_APPROVAL_PENDING: &str = "menunggu";
pub const TM_APPROVAL_REJECTED: &str = "ditolak";

// Salary statuses
pub const SALARY_PENDING: &str = "menunggu";
pub const SALARY_PAID: &str = "dibayar";
pub const SALARY_PARTIAL: &str = "sebagian";

// Invoice statuses
pub const INVOICE_BELUM_LUNAS: &str = "Belum Lunas";
pub const INVOICE_ANGSURAN: &str = "Angsuran";
pub const INVOICE_LUNAS: &str = "Lunas";

// Proof of delivery statuses
pub const POD_WITH_DRIVER: &str = "di_driver";
pub const POD_RECEIVED: &str = "diterima";

// Stock transaction types
pub const STOCK_MASUK: &str = "masuk";
pub const STOCK_KELUAR: &str = "keluar";
