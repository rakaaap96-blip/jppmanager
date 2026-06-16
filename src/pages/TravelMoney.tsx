import { invoke } from "@tauri-apps/api/core";
import { useEffect, useState, useRef } from "react";
import { Plus, Trash2, DollarSign, CheckCircle, XCircle, AlertCircle, Archive } from "lucide-react";
import Modal from "../components/Modal";
import ArchiveModal from "../components/ArchiveModal";
import DataTable from "../components/DataTable";
import type { Column } from "../components/DataTable";
import type { TravelMoney, TravelMoneyInstallment, CashAdvance, Driver, MechanicKasbonBalance } from "../types";
import { useAuth } from "../hooks/useAuth";
import { useConfirm } from "../hooks/useConfirm";

const statusColors: Record<string, string> = { partial: "badge-warning", paid: "badge-success" };
const statusLabels: Record<string, string> = { partial: "Sebagian", paid: "Lunas" };
const aprColors: Record<string, string> = { pending: "badge-warning", approved: "badge-success", rejected: "badge-danger" };
const aprLabels: Record<string, string> = { pending: "Pending", approved: "Disetujui", rejected: "Ditolak" };
const MAX_INSTALLMENTS = 3;

export default function TravelMoneyPage() {
  const { admin } = useAuth();
  const [data, setData] = useState<TravelMoney[]>([]);
  const [drivers, setDrivers] = useState<Driver[]>([]);
  const [balances, setBalances] = useState<MechanicKasbonBalance[]>([]);
  const [cashAdvances, setCashAdvances] = useState<CashAdvance[]>([]);
  const [showAdd, setShowAdd] = useState(false);
  const [showInstall, setShowInstall] = useState<TravelMoney | null>(null);
  const [installments, setInstallments] = useState<TravelMoneyInstallment[]>([]);
  const [form, setForm] = useState({ driver_id: 0, total_amount: "", description: "", cash_advance_id: 0, kasbon_deduction: "" });
  const [instForm, setInstForm] = useState({ amount: "", notes: "" });
  const installRef = useRef<number | null>(null);
  const [sel, setSel] = useState<Set<number>>(new Set());
  const [showArchive, setShowArchive] = useState(false);
  const [archived, setArchived] = useState<TravelMoney[]>([]);
  const confirm = useConfirm();

  const load = () => {
    invoke<TravelMoney[]>("get_travel_money").then(setData).catch(console.error);
    invoke<Driver[]>("get_drivers").then(setDrivers).catch(console.error);
    invoke<MechanicKasbonBalance[]>("get_driver_kasbon_balances").then(setBalances).catch(console.error);
    invoke<CashAdvance[]>("get_cash_advances").then((all) => setCashAdvances(all.filter((c) => (c.approval_status === "approved" || c.approval_status === "paid") && c.remaining > 0))).catch(console.error);
  };
  useEffect(load, []);

  const loadInstallments = async (tm: TravelMoney) => {
    installRef.current = tm.id;
    setShowInstall(tm);
    try {
      const r = await invoke<TravelMoneyInstallment[]>("get_travel_money_installments", { travelMoneyId: tm.id });
      if (installRef.current === tm.id) setInstallments(r);
    } catch { setInstallments([]); }
  };

  const currentBalance = balances.find((b) => b.employee_id === form.driver_id);
  const filteredCashAdvances = cashAdvances.filter((c) => form.driver_id ? c.driver_id === form.driver_id : true);

  const save = async () => {
    if (!form.driver_id || +form.total_amount <= 0) { alert("Lengkapi semua field"); return; }
    try {
      await invoke("add_travel_money", {
        adminId: admin?.id || null,
        driverId: form.driver_id,
        totalAmount: +form.total_amount || 0,
        description: form.description || null,
        cashAdvanceId: form.cash_advance_id || null,
        kasbonDeduction: form.kasbon_deduction ? +form.kasbon_deduction : null,
      });
      setShowAdd(false);
      setForm({ driver_id: 0, total_amount: "", description: "", cash_advance_id: 0, kasbon_deduction: "" });
      load();
    } catch (e) { alert("Gagal: " + e); }
  };

  const addInstallment = async () => {
    if (!showInstall) return;
    const amount = +instForm.amount;
    if (amount <= 0) return;

    if (amount > showInstall.remaining + 0.01) {
      alert("Nominal pembayaran melebihi jumlah yang harus dibayar.");
      return;
    }

    try {
      await invoke("add_travel_money_installment", { adminId: admin?.id || null, travelMoneyId: showInstall.id, amount, notes: instForm.notes || null });
      setInstForm({ amount: "", notes: "" });
      loadInstallments(showInstall);
      load();
    } catch (e) { alert("Gagal: " + e); }
  };

  const handleSettle = async () => {
    if (!showInstall) return;
    const amount = +instForm.amount;

    if (amount > 0) {
      if (amount > showInstall.remaining + 0.01) {
        alert("Nominal pembayaran melebihi jumlah yang harus dibayar.");
        return;
      }
      if (amount < showInstall.remaining - 0.01) {
        alert("Nominal pembayaran lebih kecil dari jumlah tagihan. Gunakan fitur Tambah Cicilan jika pembayaran belum lunas.");
        return;
      }
    }

    try {
      await invoke("settle_travel_money", { adminId: admin?.id || null, travelMoneyId: showInstall.id });
      setInstForm({ amount: "", notes: "" });
      loadInstallments(showInstall);
      load();
    } catch (e) { alert("Gagal: " + e); }
  };

  const updateApproval = async (id: number, status: string) => {
    try {
      await invoke("update_travel_money", { adminId: admin?.id || null, id, approvalStatus: status, approvedBy: admin?.id || null });
      load();
    } catch (e) { alert("Gagal: " + e); }
  };

  const remove = async (id: number) => {
    if (!(await confirm({ message: "Hapus data uang jalan ini?" }))) return;
    try { await invoke("delete_travel_money", { adminId: admin?.id || null, id }); load(); } catch (e) { alert("Gagal: " + e); }
  };

  const toggle = (id: number) => {
    setSel((prev) => {
      const next = new Set(prev);
      if (next.has(id)) next.delete(id); else next.add(id);
      return next;
    });
  };

  const archiveSelected = async () => {
    if (sel.size === 0) return;
    if (!(await confirm({ message: `Arsipkan ${sel.size} data uang jalan?` }))) return;
    try {
      await invoke("archive_records", { table: "travel_money", ids: Array.from(sel) });
      setSel(new Set());
      load();
    } catch (e) { alert("Gagal mengarsip: " + e); }
  };

  const loadArchived = async () => {
    try {
      const r = await invoke<TravelMoney[]>("get_archived_travel_money");
      setArchived(r);
    } catch { setArchived([]); }
  };

  const canArchive = (r: TravelMoney) => r.status === "paid";

  const fmt = (n: number) => n.toLocaleString("id-ID", { style: "currency", currency: "IDR" });

  const columns: Column<TravelMoney>[] = [
    {
      key: "check", label: "☐", sortable: false, searchable: false,
      render: (r) => (
        <input type="checkbox" checked={sel.has(r.id)} disabled={!canArchive(r)} title={!canArchive(r) ? "Belum Lunas" : ""} onChange={() => toggle(r.id)} />
      ),
    },
    { key: "id", label: "ID", render: (r) => `#${r.id}` },
    { key: "driver_name", label: "Driver" },
    { key: "total_amount", label: "Total", render: (r) => r.total_amount.toLocaleString("id-ID") },
    { key: "paid_amount", label: "Dibyr", render: (r) => r.paid_amount.toLocaleString("id-ID") },
    { key: "kasbon_deduction", label: "Pot.", render: (r) => r.kasbon_deduction.toLocaleString("id-ID") },
    { key: "remaining", label: "Sisa", render: (r) => r.remaining.toLocaleString("id-ID") },
    { key: "installment_count", label: "Ccl", render: (r) => `${r.installment_count}/${MAX_INSTALLMENTS}` },
    { key: "status", label: "Sts", render: (r) => <span className={`badge ${statusColors[r.status] || "badge-info"}`}>{statusLabels[r.status] || r.status}</span> },
    { key: "approval_status", label: "Appr", render: (r) => <span className={`badge ${aprColors[r.approval_status] || "badge-info"}`}>{aprLabels[r.approval_status] || r.approval_status}</span> },
    { key: "description", label: "Ket", render: (r) => r.description || "—" },
    {
      key: "actions", label: "Aksi", sortable: false, searchable: false,
      render: (r) => (
        <div style={{ display: "flex", gap: 2 }}>
          <button 
            className="btn btn-ghost btn-sm" 
            style={{ 
              color: r.approval_status === "approved" ? "var(--primary)" : "var(--text-muted)",
              opacity: r.approval_status === "approved" ? 1 : 0.5,
              cursor: r.approval_status === "approved" ? "pointer" : "not-allowed"
            }} 
            onClick={() => r.approval_status === "approved" && loadInstallments(r)} 
            title={r.approval_status === "approved" ? "Bayar / Cicilan" : "Menunggu Approval"}
            disabled={r.approval_status !== "approved"}
          >
            <DollarSign size={12} />
          </button>
          {r.approval_status === "pending" && (
            <>
              <button className="btn btn-ghost btn-sm" style={{ color: "var(--success)" }} onClick={() => updateApproval(r.id, "approved")} title="Setujui"><CheckCircle size={12} /></button>
              <button className="btn btn-ghost btn-sm" style={{ color: "var(--danger)" }} onClick={() => updateApproval(r.id, "rejected")} title="Tolak"><XCircle size={12} /></button>
            </>
          )}
          <button className="btn btn-ghost btn-sm" style={{ color: "var(--danger)" }} onClick={() => remove(r.id)}><Trash2 size={12} /></button>
        </div>
      ),
    },
  ];

  return (
    <div>
      <div className="card">
        <div className="card-header">
          <h3>Uang Jalan</h3>
          <div style={{ display: "flex", gap: 8 }}>
            <button className="btn btn-outline" onClick={() => { setShowArchive(true); loadArchived(); }}>
              <Archive size={16} /> Tampilkan Arsip
            </button>
            <button className="btn btn-primary" disabled={sel.size === 0} onClick={archiveSelected}>
              Arsipkan {sel.size > 0 && `(${sel.size})`}
            </button>
            <button className="btn btn-primary" onClick={() => setShowAdd(true)}>
              <Plus size={16} /> Tambah
            </button>
          </div>
        </div>
        <DataTable columns={columns} data={data} exportFilename="uang_jalan" containerClass="compact-table" />
      </div>

      <Modal open={showAdd} title="Tambah Uang Jalan" onClose={() => setShowAdd(false)}>
        <div className="form-group">
          <label>Driver *</label>
          <select value={form.driver_id} onChange={(e) => { setForm({ ...form, driver_id: +e.target.value, cash_advance_id: 0, kasbon_deduction: "" }); }}>
            <option value={0}>— Pilih —</option>
            {drivers.map((d) => <option key={d.id} value={d.id}>{d.name}</option>)}
          </select>
        </div>

        {currentBalance && currentBalance.outstanding_balance > 0 && (
          <div className="alert alert-warning" style={{ display: "flex", alignItems: "center", gap: 8, padding: "8px 12px", marginBottom: 16, fontSize: 13 }}>
            <AlertCircle size={16} />
            <span>Driver ini memiliki sisa kasbon: <strong>{fmt(currentBalance.outstanding_balance)}</strong></span>
          </div>
        )}

        <div className="form-group">
          <label>Total Uang Jalan *</label>
          <input type="number" min={1} value={form.total_amount} onChange={(e) => setForm({ ...form, total_amount: e.target.value })} />
        </div>
        <div className="form-group">
          <label>Potong dari Kasbon</label>
          <select value={form.cash_advance_id} onChange={(e) => setForm({ ...form, cash_advance_id: +e.target.value, kasbon_deduction: "" })}>
            <option value={0}>— Tidak ada potongan —</option>
            {filteredCashAdvances.map((ca) => <option key={ca.id} value={ca.id}>#{ca.id} — Sisa {fmt(ca.remaining)}</option>)}
          </select>
        </div>
        {form.cash_advance_id ? (
          <div className="form-group">
            <label>Jumlah Potongan</label>
            <input type="number" min={1} value={form.kasbon_deduction} onChange={(e) => setForm({ ...form, kasbon_deduction: e.target.value })} placeholder="0" />
            <div style={{ fontSize: 11, color: "var(--text-muted)", marginTop: 4 }}>
              Sisa uang jalan yang akan dibayarkan: {fmt((+form.total_amount || 0) - (+form.kasbon_deduction || 0))}
            </div>
          </div>
        ) : null}
        <div className="form-group">
          <label>Keterangan</label>
          <textarea value={form.description} onChange={(e) => setForm({ ...form, description: e.target.value })} />
        </div>
        <div className="modal-actions">
          <button className="btn btn-outline" onClick={() => setShowAdd(false)}>Batal</button>
          <button className="btn btn-primary" onClick={save}>Simpan</button>
        </div>
      </Modal>

      <Modal open={!!showInstall} title="Cicilan Uang Jalan" onClose={() => { setShowInstall(null); setInstallments([]); }}>
        {showInstall && (
          <>
            <p style={{ marginBottom: 8, fontSize: 13, color: "var(--text-muted)" }}>
              {showInstall.driver_name} — Total: {fmt(showInstall.total_amount)}
              , Dibayar: {fmt(showInstall.paid_amount)}
              , Pot. Kasbon: {fmt(showInstall.kasbon_deduction)}
              , Sisa: {fmt(showInstall.remaining)}
            </p>
            <table className="table" style={{ marginBottom: 12 }}>
              <thead><tr><th>#</th><th>Jumlah</th><th>Tgl Bayar</th><th>Catatan</th></tr></thead>
              <tbody>
                {installments.length === 0 && <tr><td colSpan={4} style={{ textAlign: "center", color: "var(--text-muted)" }}>Belum ada cicilan</td></tr>}
                {installments.map((i) => (
                  <tr key={i.id}>
                    <td>{i.installment_number}</td>
                    <td>{fmt(i.amount)}</td>
                    <td>{i.paid_date?.slice(0, 10) || "—"}</td>
                    <td>{i.notes || "—"}</td>
                  </tr>
                ))}
              </tbody>
            </table>
            {(showInstall.installment_count < MAX_INSTALLMENTS && showInstall.remaining > 0) && (
              <div>
                <div className="form-row">
                  <div className="form-group">
                    <label>Jumlah</label>
                    <input type="number" min={1} value={instForm.amount} onChange={(e) => setInstForm({ ...instForm, amount: e.target.value })} max={showInstall.remaining} />
                  </div>
                  <div className="form-group">
                    <label>Catatan</label>
                    <input value={instForm.notes} onChange={(e) => setInstForm({ ...instForm, notes: e.target.value })} placeholder="Cicilan ke-..." />
                  </div>
                </div>
                <button className="btn btn-primary" onClick={addInstallment} disabled={+instForm.amount <= 0 || +instForm.amount > showInstall.remaining}>
                  Tambah Cicilan
                </button>
              </div>
            )}
            {showInstall.remaining > 0.01 && (
              <button className="btn btn-success" style={{ marginTop: 8 }} onClick={handleSettle}>
                Lunaskan
              </button>
            )}
          </>
        )}
      </Modal>

      <ArchiveModal
        open={showArchive}
        title="Tampilkan Arsip — Uang Jalan"
        onClose={() => setShowArchive(false)}
        archived={archived}
        columns={[
          { key: "id", label: "ID", render: (r: any) => `#${r.id}` },
          { key: "driver", label: "Driver", render: (r: any) => r.driver_name },
          { key: "amount", label: "Total", render: (r: any) => fmt(r.total_amount) },
          { key: "status", label: "Status", render: (r: any) => <span className={`badge ${statusColors[r.status] || "badge-info"}`}>{statusLabels[r.status] || r.status}</span> },
        ]}
        onRestore={async (item) => { try { await invoke("unarchive_record", { table: "travel_money", id: item.id }); loadArchived(); load(); } catch (e) { alert("Gagal: " + e); } }}
      />
    </div>
  );
}
