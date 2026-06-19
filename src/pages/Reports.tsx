import { invoke } from "@tauri-apps/api/core";
import { save } from "@tauri-apps/plugin-dialog";
import { useEffect, useState } from "react";
import {
  Printer,
  TrendingUp,
  Wrench,
  DollarSign,
  BarChart3,
  Package,
  Truck,
  Store,
  RefreshCw,
  AlertCircle,
  CheckCircle,
} from "lucide-react";
import DateRangePicker from "../components/DateRangePicker";
import { BarChart, StatCard } from "../components/Charts";
import type {
  InventoryReport,
  MechanicReport,
  CashAdvanceReport,
  FinancialReport,
  Part,
  VehicleCostReport,
  SupplierReport,
} from "../types";

type Tab = "inventory" | "mechanic" | "kasbon" | "financial" | "vehicle_cost" | "supplier";

interface TabGroup {
  groupLabel?: string;
  tabs: { id: Tab; label: string; icon: React.ReactNode }[];
}

const TAB_GROUPS: TabGroup[] = [
  {
    groupLabel: "OPERASIONAL",
    tabs: [{ id: "vehicle_cost", label: "Biaya Kendaraan", icon: <Truck size={16} /> }],
  },
  {
    groupLabel: "INVENTARIS",
    tabs: [
      { id: "inventory", label: "Stok & Inventaris", icon: <Package size={16} /> },
      { id: "supplier", label: "Supplier", icon: <Store size={16} /> },
    ],
  },
  {
    groupLabel: "SDM & KASBON",
    tabs: [
      { id: "mechanic", label: "Kinerja Mekanik", icon: <Wrench size={16} /> },
      { id: "kasbon", label: "Kasbon Karyawan", icon: <DollarSign size={16} /> },
    ],
  },
  {
    groupLabel: "KEUANGAN",
    tabs: [{ id: "financial", label: "Laporan Keuangan", icon: <BarChart3 size={16} /> }],
  },
];

function fmt(n: number) {
  return "Rp " + new Intl.NumberFormat("id-ID").format(n);
}

export default function Reports() {
  const [tab, setTab] = useState<Tab>("vehicle_cost");
  const [startDate, setStartDate] = useState("");
  const [endDate, setEndDate] = useState("");
  const [loading, setLoading] = useState(false);

  const [invReport, setInvReport] = useState<InventoryReport | null>(null);
  const [mechReport, setMechReport] = useState<MechanicReport | null>(null);
  const [kasbonReport, setKasbonReport] = useState<CashAdvanceReport | null>(null);
  const [finReport, setFinReport] = useState<FinancialReport | null>(null);
  const [vehicleCostReport, setVehicleCostReport] = useState<VehicleCostReport[] | null>(null);
  const [supplierReport, setSupplierReport] = useState<SupplierReport | null>(null);

  const [invoices, setInvoices] = useState<
    { id: number; total: number; status: string; client_id: number }[]
  >([]);
  const [selectedInvoice, setSelectedInvoice] = useState<number | "">("");

  useEffect(() => {
    invoke<{ id: number; total: number; status: string; client_id: number }[]>("get_invoices")
      .then(setInvoices)
      .catch(console.error);
  }, []);

  useEffect(() => {
    // eslint-disable-next-line react-hooks/set-state-in-effect
    setLoading(true);
    const p = (() => {
      switch (tab) {
        case "inventory":
          return invoke<InventoryReport>("get_inventory_report", {
            startDate: startDate || null,
            endDate: endDate || null,
          }).then(setInvReport);
        case "mechanic":
          return invoke<MechanicReport>("get_mechanic_report", {
            startDate: startDate || null,
            endDate: endDate || null,
          }).then(setMechReport);
        case "kasbon":
          return invoke<CashAdvanceReport>("get_cash_advance_report").then(setKasbonReport);
        case "financial":
          return invoke<FinancialReport>("get_financial_report").then(setFinReport);
        case "vehicle_cost":
          return invoke<VehicleCostReport[]>("get_vehicle_cost_report").then(setVehicleCostReport);
        case "supplier":
          return invoke<SupplierReport>("get_supplier_report").then(setSupplierReport);
        default:
          return Promise.resolve();
      }
    })();
    p.finally(() => setLoading(false)).catch(console.error);
  }, [tab, startDate, endDate]);

  const handlePDF = async (type: string) => {
    try {
      const now = new Date();
      const dateStr = `${now.getFullYear()}${(now.getMonth() + 1).toString().padStart(2, "0")}${now.getDate().toString().padStart(2, "0")}_${now.getHours().toString().padStart(2, "0")}${now.getMinutes().toString().padStart(2, "0")}`;
      const filePath = await save({
        defaultPath: `laporan_${type}_${dateStr}.pdf`,
        filters: [{ name: "PDF", extensions: ["pdf"] }],
      });
      if (!filePath) return;
      await invoke<string>("generate_pdf_report", {
        reportType: type,
        filePath,
        startDate: startDate || null,
        endDate: endDate || null,
      });
      alert(`PDF tersimpan di:\n${filePath}`);
    } catch (e) {
      alert("Gagal: " + e);
    }
  };

  const handlePrintInvoice = async () => {
    if (!selectedInvoice) {
      alert("Pilih invoice terlebih dahulu.");
      return;
    }
    try {
      const now = new Date();
      const dateStr = `${now.getFullYear()}${(now.getMonth() + 1).toString().padStart(2, "0")}${now.getDate().toString().padStart(2, "0")}_${now.getHours().toString().padStart(2, "0")}${now.getMinutes().toString().padStart(2, "0")}`;
      const filePath = await save({
        defaultPath: `invoice_${selectedInvoice}_${dateStr}.pdf`,
        filters: [{ name: "PDF", extensions: ["pdf"] }],
      });
      if (!filePath) return;
      await invoke<string>("generate_invoice_pdf", { invoiceId: selectedInvoice, filePath });
      alert(`Invoice PDF tersimpan di:\n${filePath}`);
    } catch (e) {
      alert("Gagal: " + e);
    }
  };

  const needsDateRange = tab === "inventory" || tab === "mechanic";

  return (
    <div className="report-container">
      <aside className="report-sidebar">
        {TAB_GROUPS.map((group, gi) => (
          <div key={gi} className="report-tab-group">
            <h4>{group.groupLabel}</h4>
            {group.tabs.map((t) => (
              <button
                key={t.id}
                className={`report-tab-btn ${tab === t.id ? "active" : ""}`}
                onClick={() => setTab(t.id)}
              >
                {t.icon} <span>{t.label}</span>
              </button>
            ))}
          </div>
        ))}
      </aside>

      <main className="report-content">
        <div className="card" style={{ marginBottom: 32 }}>
          <div className="card-header" style={{ marginBottom: 0 }}>
            <div>
              <h2 style={{ fontSize: 24, fontWeight: 800, letterSpacing: -1 }}>
                {TAB_GROUPS.flatMap((g) => g.tabs).find((t) => t.id === tab)?.label}
              </h2>
              <p style={{ fontSize: 13, color: "var(--text-muted)", marginTop: 4 }}>
                Laporan detail operasional dan keuangan
              </p>
            </div>
            <div style={{ display: "flex", gap: 12, alignItems: "center" }}>
              {needsDateRange && (
                <DateRangePicker
                  startDate={startDate}
                  endDate={endDate}
                  onChange={(s, e) => {
                    setStartDate(s);
                    setEndDate(e);
                  }}
                />
              )}
              <button className="btn btn-primary" onClick={() => handlePDF(tab)} disabled={loading}>
                <Printer size={16} /> PDF
              </button>
            </div>
          </div>
        </div>

        {loading ? (
          <div className="empty-state" style={{ padding: 100 }}>
            <RefreshCw className="animate-spin" size={48} />
            <p>Memuat data laporan...</p>
          </div>
        ) : (
          <>
            {tab === "inventory" && invReport && (
              <>
                <div className="stats-grid">
                  <StatCard
                    label="Total Part"
                    value={invReport.totalParts}
                    icon={<Package size={24} />}
                    color="indigo"
                    suffix="part terdaftar"
                  />
                  <StatCard
                    label="Stok Masuk"
                    value={invReport.totalStockIn}
                    icon={<TrendingUp size={24} />}
                    color="emerald"
                    suffix="item masuk"
                  />
                  <StatCard
                    label="Stok Keluar"
                    value={invReport.totalStockOut}
                    icon={<TrendingUp size={24} />}
                    color="orange"
                    suffix="item keluar"
                  />
                  <StatCard
                    label="Stok Kritis"
                    value={invReport.lowStockParts.length}
                    icon={<AlertCircle size={24} />}
                    color="red"
                    suffix="perlu order"
                  />
                </div>

                <div className="dashboard-grid">
                  <div className="card">
                    <div className="card-header">
                      <h3>Stok Menipis</h3>
                    </div>
                    {invReport.lowStockParts.length > 0 ? (
                      <div className="compact-table">
                        <table>
                          <thead>
                            <tr>
                              <th>Nama</th>
                              <th>SKU</th>
                              <th>Stok</th>
                              <th>Min</th>
                            </tr>
                          </thead>
                          <tbody>
                            {invReport.lowStockParts.map((p: Part) => (
                              <tr key={p.id}>
                                <td>
                                  <strong>{p.name}</strong>
                                </td>
                                <td>{p.sku || "—"}</td>
                                <td>
                                  <span className="badge badge-danger">{p.qty}</span>
                                </td>
                                <td>{p.minQty}</td>
                              </tr>
                            ))}
                          </tbody>
                        </table>
                      </div>
                    ) : (
                      <div className="empty-state" style={{ padding: 40 }}>
                        <Package size={48} />
                        <p>Tidak ada stok menipis</p>
                      </div>
                    )}
                  </div>
                  <div className="card">
                    <div className="card-header">
                      <h3>Transaksi Terbaru</h3>
                    </div>
                    {invReport.recentTransactions.length > 0 ? (
                      <div className="compact-table">
                        <table>
                          <thead>
                            <tr>
                              <th>Part</th>
                              <th>Qty</th>
                              <th>Tipe</th>
                              <th>Tanggal</th>
                            </tr>
                          </thead>
                          <tbody>
                            {invReport.recentTransactions.slice(0, 10).map((t) => (
                              <tr key={t.id}>
                                <td>
                                  <strong>{t.partName || `#${t.partId}`}</strong>
                                </td>
                                <td>{t.qty}</td>
                                <td>
                                  <span
                                    className={`badge ${t.type === "masuk" ? "badge-success" : "badge-danger"}`}
                                  >
                                    {t.type === "masuk" ? "Masuk" : "Keluar"}
                                  </span>
                                </td>
                                <td style={{ fontSize: 11, color: "var(--text-muted)" }}>
                                  {t.createdAt?.slice(0, 10)}
                                </td>
                              </tr>
                            ))}
                          </tbody>
                        </table>
                      </div>
                    ) : (
                      <div className="empty-state" style={{ padding: 40 }}>
                        <BarChart3 size={48} />
                        <p>Belum ada transaksi</p>
                      </div>
                    )}
                  </div>
                </div>
              </>
            )}

            {tab === "mechanic" && mechReport && (
              <>
                <div className="stats-grid">
                  <StatCard
                    label="Total Perbaikan"
                    value={mechReport.totalRepairs}
                    icon={<Wrench size={24} />}
                    color="indigo"
                    suffix="pekerjaan"
                  />
                  <StatCard
                    label="Status Selesai"
                    value={mechReport.completedRepairs}
                    icon={<CheckCircle size={24} />}
                    color="emerald"
                    suffix="telah tuntas"
                  />
                  <StatCard
                    label="Total Biaya"
                    value={fmt(mechReport.totalCost)}
                    icon={<DollarSign size={24} />}
                    color="orange"
                    suffix="pengeluaran servis"
                  />
                </div>
                <div className="card">
                  <div className="card-header">
                    <h3>Peringkat Kinerja Mekanik</h3>
                  </div>
                  {mechReport.mechanics.length > 0 ? (
                    <div className="compact-table">
                      <table>
                        <thead>
                          <tr>
                            <th>Nama Mekanik</th>
                            <th>Jumlah Perbaikan</th>
                            <th>Akumulasi Biaya</th>
                          </tr>
                        </thead>
                        <tbody>
                          {mechReport.mechanics.map((m) => (
                            <tr key={m.mechanicId}>
                              <td>
                                <strong>{m.mechanicName}</strong>
                              </td>
                              <td>
                                <span className="badge badge-info">{m.repairCount} Pekerjaan</span>
                              </td>
                              <td>
                                <strong>{fmt(m.totalCost)}</strong>
                              </td>
                            </tr>
                          ))}
                        </tbody>
                      </table>
                    </div>
                  ) : (
                    <div className="empty-state" style={{ padding: 60 }}>
                      <Wrench size={48} />
                      <p>Belum ada data mekanik</p>
                    </div>
                  )}
                </div>
              </>
            )}

            {tab === "kasbon" && kasbonReport && (
              <>
                <div className="stats-grid">
                  <StatCard
                    label="Total Dikeluarkan"
                    value={fmt(kasbonReport.totalIssued)}
                    icon={<DollarSign size={24} />}
                    color="indigo"
                  />
                  <StatCard
                    label="Total Dibayar"
                    value={fmt(kasbonReport.totalRepaid)}
                    icon={<TrendingUp size={24} />}
                    color="emerald"
                  />
                  <StatCard
                    label="Outstanding"
                    value={fmt(kasbonReport.outstanding)}
                    icon={<AlertCircle size={24} />}
                    color="red"
                  />
                </div>
                <div className="card">
                  <div className="card-header">
                    <h3>Daftar Saldo Kasbon Karyawan</h3>
                  </div>
                  {kasbonReport.advances.length > 0 ? (
                    <div className="compact-table">
                      <table>
                        <thead>
                          <tr>
                            <th># ID</th>
                            <th>Nama Karyawan</th>
                            <th>Total Pinjaman</th>
                            <th>Telah Dibayar</th>
                            <th>Sisa Hutang</th>
                            <th>Status</th>
                          </tr>
                        </thead>
                        <tbody>
                          {kasbonReport.advances.map((a) => (
                            <tr key={a.id}>
                              <td>#{a.id}</td>
                              <td>
                                <strong>{a.driverName}</strong>
                              </td>
                              <td>{fmt(a.amount)}</td>
                              <td>{fmt(a.repaid)}</td>
                              <td
                                style={{
                                  fontWeight: 700,
                                  color: a.outstanding > 0 ? "var(--danger)" : "var(--success)",
                                }}
                              >
                                {fmt(a.outstanding)}
                              </td>
                              <td>
                                <span
                                  className={`badge ${a.approvalStatus === "approved" ? "badge-success" : a.approvalStatus === "pending" ? "badge-warning" : "badge-danger"}`}
                                >
                                  {a.approvalStatus}
                                </span>
                              </td>
                            </tr>
                          ))}
                        </tbody>
                      </table>
                    </div>
                  ) : (
                    <div className="empty-state" style={{ padding: 60 }}>
                      <DollarSign size={48} />
                      <p>Belum ada data kasbon</p>
                    </div>
                  )}
                </div>
              </>
            )}

            {tab === "financial" && finReport && (
              <>
                <div className="stats-grid">
                  <StatCard
                    label="Total Operasional"
                    value={fmt(finReport.totalOperational)}
                    icon={<TrendingUp size={24} />}
                    color="indigo"
                  />
                  <StatCard
                    label="Biaya Inventaris"
                    value={fmt(finReport.totalInventoryExpense)}
                    icon={<Package size={24} />}
                    color="emerald"
                  />
                  <StatCard
                    label="Biaya Servis"
                    value={fmt(finReport.totalRepairExpense)}
                    icon={<Wrench size={24} />}
                    color="red"
                  />
                  <StatCard
                    label="Total Kasbon"
                    value={fmt(finReport.totalKasbon)}
                    icon={<DollarSign size={24} />}
                    color="purple"
                  />
                </div>
                <div className="dashboard-grid">
                  <div className="card">
                    <div className="card-header">
                      <h3>Trend Pengeluaran</h3>
                    </div>
                    {finReport.monthlyBreakdown.length > 0 ? (
                      <BarChart
                        data={finReport.monthlyBreakdown.map((m) => ({
                          label: m.month,
                          value: m.inventory + m.repairs + m.kasbon,
                        }))}
                        height={260}
                      />
                    ) : (
                      <div className="empty-state" style={{ padding: 40 }}>
                        <BarChart3 size={48} />
                        <p>Belum ada data trend</p>
                      </div>
                    )}
                  </div>
                  <div className="card">
                    <div className="card-header">
                      <h3>Rincian Per Bulan</h3>
                    </div>
                    <div className="compact-table">
                      <table>
                        <thead>
                          <tr>
                            <th>Bulan</th>
                            <th>Stok</th>
                            <th>Servis</th>
                            <th>Kasbon</th>
                            <th>Total</th>
                          </tr>
                        </thead>
                        <tbody>
                          {finReport.monthlyBreakdown.map((m) => (
                            <tr key={m.month}>
                              <td>
                                <strong>{m.month}</strong>
                              </td>
                              <td>{fmt(m.inventory)}</td>
                              <td>{fmt(m.repairs)}</td>
                              <td>{fmt(m.kasbon)}</td>
                              <td style={{ fontWeight: 700 }}>
                                {fmt(m.inventory + m.repairs + m.kasbon)}
                              </td>
                            </tr>
                          ))}
                        </tbody>
                      </table>
                    </div>
                  </div>
                </div>
              </>
            )}

            {tab === "vehicle_cost" && vehicleCostReport && (
              <>
                <div className="stats-grid">
                  <StatCard
                    label="Total Armada"
                    value={vehicleCostReport.length}
                    icon={<Truck size={24} />}
                    color="indigo"
                    suffix="unit kendaraan"
                  />
                  <StatCard
                    label="Akumulasi Biaya"
                    value={fmt(vehicleCostReport.reduce((s, v) => s + v.totalCost, 0))}
                    icon={<DollarSign size={24} />}
                    color="orange"
                  />
                </div>
                <div className="card">
                  <div className="card-header">
                    <h3>Detail Biaya per Kendaraan</h3>
                  </div>
                  <div className="compact-table">
                    <table>
                      <thead>
                        <tr>
                          <th>No. Plat</th>
                          <th>Biaya Perbaikan</th>
                          <th>Total Pengeluaran</th>
                        </tr>
                      </thead>
                      <tbody>
                        {vehicleCostReport.map((v) => (
                          <tr key={v.vehicleId}>
                            <td>
                              <strong>{v.plate}</strong>
                            </td>
                            <td>{fmt(v.totalRepairCost)}</td>
                            <td style={{ fontWeight: 700, fontSize: 15 }}>{fmt(v.totalCost)}</td>
                          </tr>
                        ))}
                      </tbody>
                    </table>
                  </div>
                </div>
              </>
            )}

            {tab === "supplier" && supplierReport && (
              <>
                <div className="stats-grid">
                  <StatCard
                    label="Total PO"
                    value={supplierReport.totalOrders}
                    icon={<Store size={24} />}
                    color="indigo"
                    suffix="transaksi"
                  />
                  <StatCard
                    label="Total Belanja"
                    value={fmt(supplierReport.totalSpent)}
                    icon={<DollarSign size={24} />}
                    color="emerald"
                  />
                  <StatCard
                    label="PO Pending"
                    value={supplierReport.pendingOrders}
                    icon={<AlertCircle size={24} />}
                    color="red"
                    suffix="perlu tindak lanjut"
                  />
                </div>
                <div className="card">
                  <div className="card-header">
                    <h3>Statistik Pengeluaran per Supplier</h3>
                  </div>
                  <div className="compact-table">
                    <table>
                      <thead>
                        <tr>
                          <th>Nama Supplier</th>
                          <th>Frekuensi PO</th>
                          <th>Total Volume Belanja</th>
                        </tr>
                      </thead>
                      <tbody>
                        {supplierReport.supplierStats.map((s) => (
                          <tr key={s.supplierId}>
                            <td>
                              <strong>{s.supplierName}</strong>
                            </td>
                            <td>
                              <span className="badge badge-info">{s.orderCount} Order</span>
                            </td>
                            <td>
                              <strong>{fmt(s.totalSpent)}</strong>
                            </td>
                          </tr>
                        ))}
                      </tbody>
                    </table>
                  </div>
                </div>
              </>
            )}
          </>
        )}

        <div className="card" style={{ marginTop: 40, background: "var(--bg)" }}>
          <div className="card-header">
            <h3>
              <Printer size={18} /> Cetak Invoice
            </h3>
          </div>
          <div style={{ display: "flex", gap: 12, alignItems: "center", flexWrap: "wrap" }}>
            <select
              style={{ maxWidth: 400, flex: 1 }}
              value={selectedInvoice}
              onChange={(e) => setSelectedInvoice(e.target.value ? +e.target.value : "")}
            >
              <option value="">— Pilih Invoice untuk Dicetak —</option>
              {invoices.map((inv) => (
                <option key={inv.id} value={inv.id}>
                  #{inv.id} — {fmt(inv.total)} — [{inv.status}]
                </option>
              ))}
            </select>
            <button className="btn btn-primary" onClick={handlePrintInvoice}>
              <Printer size={16} /> Cetak Sekarang
            </button>
          </div>
        </div>
      </main>
    </div>
  );
}
