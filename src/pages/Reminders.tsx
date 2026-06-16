import { invoke } from "@tauri-apps/api/core";
import { useEffect, useState } from "react";
import { Plus, Trash2, CheckCircle, Bell, AlertTriangle, ScrollText, CalendarCheck } from "lucide-react";
import Modal from "../components/Modal";
import DataTable from "../components/DataTable";
import type { Column } from "../components/DataTable";
import type { Reminder } from "../types";
import { useConfirm } from "../hooks/useConfirm";

const REMINDER_TYPES = ["general", "stnk", "kir", "insurance", "service", "tax"];

const typeConfig: Record<string, { icon: React.ReactNode; label: string }> = {
  general: { icon: <Bell size={14} />, label: "Umum" },
  stnk: { icon: <ScrollText size={14} />, label: "STNK" },
  kir: { icon: <AlertTriangle size={14} />, label: "KIR" },
  insurance: { icon: <CheckCircle size={14} />, label: "Asuransi" },
  service: { icon: <CalendarCheck size={14} />, label: "Servis" },
  tax: { icon: <AlertTriangle size={14} />, label: "Pajak" },
};

const emptyForm = { title: "", description: "", remind_at: "", remind_type: "general", related_entity: "", related_id: "" };

export default function Reminders() {
  const [data, setData] = useState<Reminder[]>([]);
  const [show, setShow] = useState(false);
  const [form, setForm] = useState(emptyForm);
  const confirm = useConfirm();

  const load = () => { invoke<Reminder[]>("get_reminders").then(setData).catch(console.error); };
  useEffect(load, []);

  const openAdd = () => { setForm(emptyForm); setShow(true); };

  const save = async () => {
    try {
      await invoke("add_reminder", {
        title: form.title,
        description: form.description || null,
        remindAt: form.remind_at,
        remindType: form.remind_type,
        relatedEntity: form.related_entity || null,
        relatedId: form.related_id ? +form.related_id : null,
      });
      setShow(false);
      setForm(emptyForm);
      load();
    } catch (e) { alert("Gagal menyimpan: " + e); }
  };

  const remove = async (id: number) => {
    if (!(await confirm({ message: "Hapus pengingat ini?" }))) return;
    try { await invoke("delete_reminder", { id }); load(); } catch (e) { alert("Gagal menghapus: " + e); }
  };

  const toggleDone = async (id: number, done: boolean) => {
    try { await invoke("toggle_reminder", { id, done: !done }); load(); } catch (e) { alert("Gagal: " + e); }
  };

  const columns: Column<Reminder>[] = [
    {
      key: "done", label: "", sortable: false, searchable: false,
      render: (r) => (
        <input type="checkbox" checked={r.done} onChange={() => toggleDone(r.id, r.done)} style={{ cursor: "pointer", width: 18, height: 18 }} />
      ),
    },
    { key: "title", label: "Judul" },
    {
      key: "remind_type", label: "Tipe",
      render: (r) => {
        const cfg = typeConfig[r.remind_type] || typeConfig.general;
        return <span className="badge badge-info">{cfg.icon} {cfg.label}</span>;
      },
    },
    {
      key: "remind_at", label: "Waktu",
      render: (r) => {
        const isOverdue = !r.done && r.remind_at && !isNaN(new Date(r.remind_at).getTime()) && new Date(r.remind_at).getTime() < Date.now();
        return <span style={{ color: isOverdue ? "var(--danger)" : "inherit", fontWeight: isOverdue ? 600 : 400 }}>{r.remind_at?.slice(0, 16).replace("T", " ") || "—"}</span>;
      },
    },
    { key: "description", label: "Deskripsi", render: (r) => r.description || "—" },
    {
      key: "actions", label: "Aksi", sortable: false, searchable: false,
      render: (r) => (
        <div style={{ display: "flex", gap: 4 }}>
          <button className="btn btn-ghost btn-sm" style={{ color: "var(--danger)" }} onClick={() => remove(r.id)}><Trash2 size={14} /></button>
        </div>
      ),
    },
  ];

  const activeCount = data.filter((r) => !r.done).length;
  // eslint-disable-next-line react-hooks/purity
  const now = Date.now();
  const overdueCount = data.filter((r) => !r.done && new Date(r.remind_at).getTime() < now).length;

  return (
    <div>
      <div className="card">
        <div className="card-header">
          <h3>Pengingat & Masa Berlaku</h3>
          <button className="btn btn-primary" onClick={openAdd}><Plus size={16} /> Tambah</button>
        </div>
        <div style={{ display: "flex", gap: 16, padding: "12px 0" }}>
          <div className="stat-mini"><span className="stat-value">{data.length}</span> Total</div>
          <div className="stat-mini"><span className="stat-value" style={{ color: "var(--warning)" }}>{activeCount}</span> Aktif</div>
          {overdueCount > 0 && <div className="stat-mini"><span className="stat-value" style={{ color: "var(--danger)" }}>{overdueCount}</span> Terlewat</div>}
        </div>
        <DataTable columns={columns} data={data} exportFilename="pengingat" containerClass="compact-table" />
      </div>

      <Modal open={show} title="Tambah Pengingat" onClose={() => setShow(false)}>
        <div className="form-row">
          <div className="form-group">
            <label>Judul *</label>
            <input value={form.title} onChange={(e) => setForm({ ...form, title: e.target.value })} placeholder="STNK Expired" />
          </div>
          <div className="form-group">
            <label>Tipe</label>
            <select value={form.remind_type} onChange={(e) => setForm({ ...form, remind_type: e.target.value })}>
              {REMINDER_TYPES.map((t) => <option key={t} value={t}>{(typeConfig[t] || typeConfig.general).label}</option>)}
            </select>
          </div>
        </div>
        <div className="form-group">
          <label>Tanggal/Waktu *</label>
          <input type="datetime-local" value={form.remind_at} onChange={(e) => setForm({ ...form, remind_at: e.target.value })} />
        </div>
        <div className="form-group">
          <label>Deskripsi</label>
          <textarea value={form.description} onChange={(e) => setForm({ ...form, description: e.target.value })} placeholder="Detail pengingat..." />
        </div>
        <div className="form-row">
          <div className="form-group">
            <label>Entity Terkait</label>
            <input value={form.related_entity} onChange={(e) => setForm({ ...form, related_entity: e.target.value })} placeholder="vehicle, supplier, dll" />
          </div>
          <div className="form-group">
            <label>ID Entity</label>
            <input type="number" value={form.related_id} onChange={(e) => setForm({ ...form, related_id: e.target.value })} />
          </div>
        </div>
        <div className="modal-actions">
          <button className="btn btn-outline" onClick={() => setShow(false)}>Batal</button>
          <button className="btn btn-primary" onClick={save}>Tambah</button>
        </div>
      </Modal>
    </div>
  );
}
