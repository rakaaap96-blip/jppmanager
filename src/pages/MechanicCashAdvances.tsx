import { invoke } from "@tauri-apps/api/core";
import { useEffect, useState } from "react";
import { Plus, Trash2, CheckCircle, XCircle, HandCoins, Archive } from "lucide-react";
import Modal from "../components/Modal";
import ArchiveModal from "../components/ArchiveModal";
import DataTable from "../components/DataTable";
import type { Column } from "../components/DataTable";
import type { MechanicCashAdvance, Employee } from "../types";
import { useAuth } from "../hooks/useAuth";
import { useConfirm } from "../hooks/useConfirm";

const statusColors: Record<string, string> = { pending: "badge-warning", approved: "badge-success", rejected: "badge-danger", paid: "badge-info", settled: "badge-success" };
const statusLabels: Record<string, string> = { pending: "Pending", approved: "Disetujui", rejected: "Ditolak", paid: "Dicairkan", settled: "Lunas" };

export default function MechanicCashAdvances() {
  const { admin } = useAuth();
  const [data, setData] = useState<MechanicCashAdvance[]>([]);
  const [mechanics, setMechanics] = useState<Employee[]>([]);
  const [show, setShow] = useState(false);
  const [form, setForm] = useState({ employee_id: 0, amount: "", notes: "" });
  const [disburseTarget, setDisburseTarget] = useState<MechanicCashAdvance | null>(null);
  const [disburseAmount, setDisburseAmount] = useState("");
  const [sel, setSel] = useState<Set<number>>(new Set());
  const [showArchive, setShowArchive] = useState(false);
  const [archived, setArchived] = useState<MechanicCashAdvance[]>([]);
  const confirm = useConfirm();

  const load = () => {
    Promise.all([
      invoke<MechanicCashAdvance[]>("get_mechanic_cash_advances"),
      invoke<Employee[]>("get_employees"),
    ]).then(([adv, e]) => {
      setMechanics(e.filter((x) => x.employee_type === "mechanic"));
      setData(adv);
    }).catch(console.error);
  };
  useEffect(load, []);

  const save = async () => {
    if (!form.employee_id || +form.amount <= 0) { alert("Pilih mekanik dan isi jumlah"); return; }
    try {
      await invoke("add_mechanic_cash_advance", { adminId: admin?.id || null, employeeId: form.employee_id, amount: +form.amount || 0, notes: form.notes || null });
      setShow(false);
      setForm({ employee_id: 0, amount: "", notes: "" });
      load();
    } catch (e) { alert("Gagal: " + e); }
  };

  const approve = async (id: number, sts: string) => {
    try { await invoke("update_mechanic_cash_advance", { adminId: admin?.id || null, id, approvalStatus: sts, approvedBy: admin?.id || null, notes: null }); load(); } catch (e) { alert("Gagal: " + e); }
  };

  const openDisburse = (r: MechanicCashAdvance) => {
    if (r.approval_status === "approved") {
      setDisburseTarget(r);
      setDisburseAmount(String(r.amount));
    } else if (r.approval_status === "paid") {
      setDisburseTarget(r);
      setDisburseAmount(String(r.amount - r.disbursed_amount));
    }
  };

  const doDisburse = async () => {
    if (!disburseTarget || +disburseAmount <= 0) return;
    const max = disburseTarget.approval_status === "paid"
      ? disburseTarget.amount - disburseTarget.disbursed_amount
      : disburseTarget.amount;
    if (+disburseAmount > max) { alert("Jumlah melebihi sisa pencairan"); return; }
    try {
      await invoke("disburse_mechanic_cash_advance", { adminId: admin?.id || null, id: disburseTarget.id, amount: +disburseAmount || 0 });
      setDisburseTarget(null);
      load();
    } catch (e) { alert("Gagal: " + e); }
  };

  const remove = async (id: number) => {
    if (!(await confirm({ message: "Hapus kasbon mekanik ini?" }))) return;
    try { await invoke("delete_mechanic_cash_advance", { adminId: admin?.id || null, id }); load(); } catch (e) { alert("Gagal: " + e); }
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
    if (!(await confirm({ message: `Arsipkan ${sel.size} data kasbon?` }))) return;
    try {
      await invoke("archive_records", { table: "mechanic_cash_advances", ids: Array.from(sel) });
      setSel(new Set());
      load();
    } catch (e) { alert("Gagal mengarsip: " + e); }
  };

  const loadArchived = async () => {
    try {
      const r = await invoke<MechanicCashAdvance[]>("get_archived_mechanic_cash_advances");
      setArchived(r);
    } catch { setArchived([]); }
  };

  const canArchive = (r: MechanicCashAdvance) => r.approval_status === "settled";

  const fmt = (n: number) => "Rp " + (n || 0).toLocaleString("id-ID");

  const columns: Column<MechanicCashAdvance>[] = [
    {
      key: "check", label: "☐", sortable: false, searchable: false,
      render: (r) => (
        <input type="checkbox" checked={sel.has(r.id)} disabled={!canArchive(r)} title={!canArchive(r) ? "Belum Lunas" : ""} onChange={() => toggle(r.id)} />
      ),
    },
    { key: "id", label: "ID", render: (r) => `#${r.id}` },
    { key: "employee_name", label: "Mekanik" },
    { key: "amount", label: "Jumlah", render: (r) => (r.amount || 0).toLocaleString("id-ID") },
    { key: "disbursed_amount", label: "Cair", render: (r) => (r.disbursed_amount || 0).toLocaleString("id-ID") },
    { key: "remaining", label: "Sisa", render: (r) => (r.amount - r.disbursed_amount).toLocaleString("id-ID") },
    { key: "request_date", label: "Tgl", render: (r) => r.request_date?.slice(5, 10) || "—" },
    { key: "approval_status", label: "Sts", render: (r) => <span className={`badge ${statusColors[r.approval_status] || "badge-info"}`}>{statusLabels[r.approval_status] || r.approval_status}</span> },
    { key: "notes", label: "Ket", render: (r) => r.notes || "—" },
    {
      key: "actions", label: "Aksi", sortable: false, searchable: false,
      render: (r) => (
        <div style={{ display: "flex", gap: 2 }}>
          {(r.approval_status === "approved" || r.approval_status === "paid") && r.disbursed_amount < r.amount && (
            <button className="btn btn-ghost btn-sm" style={{ color: "var(--primary)" }} onClick={() => openDisburse(r)} title="Cairkan"><HandCoins size={12} /></button>
          )}
          {r.approval_status === "pending" && (
            <>
              <button className="btn btn-ghost btn-sm" style={{ color: "var(--success)" }} onClick={() => approve(r.id, "approved")} title="Setujui"><CheckCircle size={12} /></button>
              <button className="btn btn-ghost btn-sm" style={{ color: "var(--danger)" }} onClick={() => approve(r.id, "rejected")} title="Tolak"><XCircle size={12} /></button>
            </>
          )}
          {(r.approval_status === "pending" || r.approval_status === "approved") && (
            <button className="btn btn-ghost btn-sm" style={{ color: "var(--danger)" }} onClick={() => remove(r.id)}><Trash2 size={12} /></button>
          )}
        </div>
      ),
    },
  ];

  return (
    <div>
      <div className="card">
        <div className="card-header">
          <h3>Kasbon Mekanik</h3>
          <div style={{ display: "flex", gap: 8 }}>
            <button className="btn btn-outline" onClick={() => { setShowArchive(true); loadArchived(); }}>
              <Archive size={16} /> Tampilkan Arsip
            </button>
            <button className="btn btn-primary" disabled={sel.size === 0} onClick={archiveSelected}>
              Arsipkan {sel.size > 0 && `(${sel.size})`}
            </button>
            <button className="btn btn-primary" onClick={() => { setShow(true); setForm({ employee_id: 0, amount: "", notes: "" }); }}>
              <Plus size={16} /> Kasbon Baru
            </button>
          </div>
        </div>
        <DataTable columns={columns} data={data} exportFilename="kasbon_mekanik" containerClass="compact-table" />
      </div>

      <Modal open={show} title="Pengajuan Kasbon Mekanik Baru" onClose={() => setShow(false)}>
        <div className="form-group">
          <label>Mekanik *</label>
          <select value={form.employee_id} onChange={(e) => setForm({ ...form, employee_id: +e.target.value })}>
            <option value={0}>— Pilih —</option>
            {mechanics.map((e) => <option key={e.id} value={e.id}>{e.name}</option>)}
          </select>
        </div>
        <div className="form-group">
          <label>Jumlah (Rp) *</label>
          <input type="number" value={form.amount} onChange={(e) => setForm({ ...form, amount: e.target.value })} />
        </div>
        <div className="form-group">
          <label>Catatan</label>
          <textarea value={form.notes} onChange={(e) => setForm({ ...form, notes: e.target.value })} placeholder="Alasan pengajuan" />
        </div>
        <div className="modal-actions">
          <button className="btn btn-outline" onClick={() => setShow(false)}>Batal</button>
          <button className="btn btn-primary" onClick={save}>Ajukan</button>
        </div>
      </Modal>

      <Modal open={!!disburseTarget} title="Cairkan Kasbon Mekanik" onClose={() => setDisburseTarget(null)}>
        {disburseTarget && (
          <>
            <p style={{ marginBottom: 8, fontSize: 13, color: "var(--text-muted)" }}>
              {disburseTarget.employee_name} — Total: {fmt(disburseTarget.amount)} — Sudah Dicairkan: {fmt(disburseTarget.disbursed_amount)} — Sisa Cair: {fmt(disburseTarget.amount - disburseTarget.disbursed_amount)}
            </p>
            <div className="form-group">
              <label>Jumlah Pencairan (Rp)</label>
              <input type="number" min={1} value={disburseAmount} onChange={(e) => setDisburseAmount(e.target.value)}
                max={disburseTarget.amount - disburseTarget.disbursed_amount} />
            </div>
            <div className="modal-actions">
              <button className="btn btn-outline" onClick={() => setDisburseTarget(null)}>Batal</button>
              <button className="btn btn-primary" onClick={doDisburse}
                disabled={+disburseAmount <= 0 || +disburseAmount > (disburseTarget.amount - disburseTarget.disbursed_amount)}>
                Cairkan Rp{(+disburseAmount || 0).toLocaleString("id-ID")}
              </button>
            </div>
          </>
        )}
      </Modal>

      <ArchiveModal
        open={showArchive}
        title="Tampilkan Arsip — Kasbon Mekanik"
        onClose={() => setShowArchive(false)}
        archived={archived}
        columns={[
          { key: "id", label: "ID", render: (r: any) => `#${r.id}` },
          { key: "mechanic", label: "Mekanik", render: (r: any) => r.employee_name },
          { key: "amount", label: "Jumlah", render: (r: any) => fmt(r.amount) },
        ]}
        onRestore={async (item) => { try { await invoke("unarchive_record", { table: "mechanic_cash_advances", id: item.id }); loadArchived(); load(); } catch (e) { alert("Gagal: " + e); } }}
      />
    </div>
  );
}
