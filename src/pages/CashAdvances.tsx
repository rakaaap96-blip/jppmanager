import { invoke } from "@tauri-apps/api/core";
import { useEffect, useState } from "react";
import { Plus, Trash2, CheckCircle, XCircle, HandCoins, Archive } from "lucide-react";
import Modal from "../components/Modal";
import ArchiveModal from "../components/ArchiveModal";
import DataTable from "../components/DataTable";
import type { Column } from "../components/DataTable";
import type { CashAdvance } from "../types";
import { useAuth } from "../hooks/useAuth";
import { useConfirm } from "../hooks/useConfirm";

const statusColors: Record<string, string> = { pending: "badge-warning", approved: "badge-success", rejected: "badge-danger", paid: "badge-info", settled: "badge-success" };
const statusLabels: Record<string, string> = { pending: "Pending", approved: "Disetujui", rejected: "Ditolak", paid: "Dicairkan", settled: "Lunas" };

export default function CashAdvances() {
  const { admin } = useAuth();
  const [data, setData] = useState<(CashAdvance & { driver_name?: string })[]>([]);
  const [drivers, setDrivers] = useState<{ id: number; name: string }[]>([]);
  const [show, setShow] = useState(false);
  const [form, setForm] = useState({ driver_id: 0, amount: "", notes: "" });
  const [disburseTarget, setDisburseTarget] = useState<(CashAdvance & { driver_name?: string }) | null>(null);
  const [disburseAmount, setDisburseAmount] = useState("");
  const [sel, setSel] = useState<Set<number>>(new Set());
  const [showArchive, setShowArchive] = useState(false);
  const [archived, setArchived] = useState<CashAdvance[]>([]);
  const confirm = useConfirm();

  const load = () => {
    Promise.all([
      invoke<CashAdvance[]>("get_cash_advances"),
      invoke<{ id: number; name: string }[]>("get_drivers"),
    ]).then(([adv, d]) => {
      setDrivers(d);
      setData(adv.map((a) => ({ ...a, driver_name: d.find((x) => x.id === a.driver_id)?.name || `#${a.driver_id}` })));
    }).catch(console.error);
  };
  useEffect(load, []);

  const save = async () => {
    try {
      await invoke("add_cash_advance", { adminId: admin?.id || null, driverId: form.driver_id, amount: +form.amount || 0, notes: form.notes || null });
      setShow(false);
      setForm({ driver_id: 0, amount: "", notes: "" });
      load();
    } catch (e) { alert("Gagal: " + e); }
  };

  const approve = async (id: number, status: string) => {
    try { await invoke("update_cash_advance", { adminId: admin?.id || null, id, approvalStatus: status, approvedBy: admin?.id || null, notes: null }); load(); } catch (e) { alert("Gagal: " + e); }
  };

  const openDisburse = (r: CashAdvance & { driver_name?: string }) => {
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
      await invoke("disburse_cash_advance", { adminId: admin?.id || null, id: disburseTarget.id, amount: +disburseAmount || 0 });
      setDisburseTarget(null);
      load();
    } catch (e) { alert("Gagal: " + e); }
  };

  const remove = async (id: number) => {
    if (!(await confirm({ message: "Hapus kasbon ini?" }))) return;
    try { await invoke("delete_cash_advance", { adminId: admin?.id || null, id }); load(); } catch (e) { alert("Gagal: " + e); }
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
      await invoke("archive_records", { table: "cash_advances", ids: Array.from(sel) });
      setSel(new Set());
      load();
    } catch (e) { alert("Gagal mengarsip: " + e); }
  };

  const loadArchived = async () => {
    try {
      const r = await invoke<CashAdvance[]>("get_archived_cash_advances");
      setArchived(r);
    } catch { setArchived([]); }
  };

  const canArchive = (r: CashAdvance) => r.approval_status === "settled";

  const columns: Column<CashAdvance & { driver_name?: string }>[] = [
    {
      key: "check", label: "☐", sortable: false, searchable: false,
      render: (r) => (
        <input type="checkbox" checked={sel.has(r.id)} disabled={!canArchive(r)} title={!canArchive(r) ? "Belum Lunas" : ""} onChange={() => toggle(r.id)} />
      ),
    },
    { key: "id", label: "ID", render: (r) => `#${r.id}` },
    { key: "driver_name", label: "Driver", render: (r) => r.driver_name || `#${r.driver_id}` },
    { key: "amount", label: "Jumlah", render: (r) => (r.amount || 0).toLocaleString("id-ID") },
    { key: "disbursed_amount", label: "Cair", render: (r) => (r.disbursed_amount || 0).toLocaleString("id-ID") },
    { key: "remaining", label: "Sisa", render: (r) => ((r.amount - r.disbursed_amount) || 0).toLocaleString("id-ID") },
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
          <h3>Kasbon Driver</h3>
          <div style={{ display: "flex", gap: 8 }}>
            <button className="btn btn-outline" onClick={() => { setShowArchive(true); loadArchived(); }}>
              <Archive size={16} /> Tampilkan Arsip
            </button>
            <button className="btn btn-primary" disabled={sel.size === 0} onClick={archiveSelected}>
              Arsipkan {sel.size > 0 && `(${sel.size})`}
            </button>
            <button className="btn btn-primary" onClick={() => { setShow(true); setForm({ driver_id: 0, amount: "", notes: "" }); }}>
              <Plus size={16} /> Ajukan
            </button>
          </div>
        </div>
        <DataTable columns={columns} data={data} exportFilename="kasbon" containerClass="compact-table" />
      </div>

      <Modal open={show} title="Pengajuan Kasbon Baru" onClose={() => setShow(false)}>
        <div className="form-group">
          <label>Driver *</label>
          <select value={form.driver_id} onChange={(e) => setForm({ ...form, driver_id: +e.target.value })}>
            <option value={0}>— Pilih —</option>
            {drivers.map((d) => <option key={d.id} value={d.id}>{d.name}</option>)}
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

      <Modal open={!!disburseTarget} title="Cairkan Kasbon Driver" onClose={() => setDisburseTarget(null)}>
        {disburseTarget && (
          <>
            <p style={{ marginBottom: 8, fontSize: 13, color: "var(--text-muted)" }}>
              {disburseTarget.driver_name} — Jumlah: {"Rp " + (disburseTarget.amount || 0).toLocaleString("id-ID")}
              , Sudah dicairkan: {"Rp " + (disburseTarget.disbursed_amount || 0).toLocaleString("id-ID")}
              , Sisa cair: {"Rp " + ((disburseTarget.amount - disburseTarget.disbursed_amount) || 0).toLocaleString("id-ID")}
            </p>
            <div className="form-group">
              <label>Jumlah Pencairan</label>
              <input type="number" min={1} value={disburseAmount} onChange={(e) => setDisburseAmount(e.target.value)}
                max={disburseTarget.approval_status === "paid" ? disburseTarget.amount - disburseTarget.disbursed_amount : disburseTarget.amount} />
            </div>
            <div className="modal-actions">
              <button className="btn btn-outline" onClick={() => setDisburseTarget(null)}>Batal</button>
              <button className="btn btn-primary" onClick={doDisburse} disabled={+disburseAmount <= 0}>Cairkan</button>
            </div>
          </>
        )}
      </Modal>

      <ArchiveModal
        open={showArchive}
        title="Tampilkan Arsip — Kasbon Supir"
        onClose={() => setShowArchive(false)}
        archived={archived}
        columns={[
          { key: "id", label: "ID", render: (r: any) => `#${r.id}` },
          { key: "driver", label: "Driver", render: (r: any) => r.driver_name || `#${r.driver_id}` },
          { key: "amount", label: "Jumlah", render: (r: any) => "Rp " + (r.amount || 0).toLocaleString("id-ID") },
        ]}
        onRestore={async (item) => { try { await invoke("unarchive_record", { table: "cash_advances", id: item.id }); loadArchived(); load(); } catch (e) { alert("Gagal: " + e); } }}
      />
    </div>
  );
}