import { invoke } from "@tauri-apps/api/core";
import { useEffect, useState } from "react";
import { Plus, Trash2, Pencil, Archive } from "lucide-react";
import Modal from "../components/Modal";
import ArchiveModal from "../components/ArchiveModal";
import DataTable from "../components/DataTable";
import type { Column } from "../components/DataTable";
import type { Salary, Employee, MechanicKasbonBalance } from "../types";
import { useAuth } from "../hooks/useAuth";
import { useConfirm } from "../hooks/useConfirm";

const statusColors: Record<string, string> = { pending: "badge-warning", partial: "badge-info", paid: "badge-success" };
const statusLabels: Record<string, string> = { pending: "Pending", partial: "Angsuran", paid: "Lunas" };

export default function MechanicSalaries() {
  const { admin } = useAuth();
  const [data, setData] = useState<Salary[]>([]);
  const [mechanics, setMechanics] = useState<Employee[]>([]);
  const [kasbonBalances, setKasbonBalances] = useState<MechanicKasbonBalance[]>([]);
  const [show, setShow] = useState(false);
  const [edit, setEdit] = useState<Salary | null>(null);
  const [form, setForm] = useState({ employee_id: 0, amount: "", period: "", paid_amount: "", payment_date: "", notes: "", status: "pending", kasbon_deduction: "" });
  const [sel, setSel] = useState<Set<number>>(new Set());
  const [showArchive, setShowArchive] = useState(false);
  const [archived, setArchived] = useState<Salary[]>([]);
  const confirm = useConfirm();

  const load = () => {
    Promise.all([
      invoke<Salary[]>("get_mechanic_salaries"),
      invoke<Employee[]>("get_employees"),
      invoke<MechanicKasbonBalance[]>("get_mechanic_kasbon_balances"),
    ]).then(([s, e, b]) => {
      setMechanics(e.filter((x) => x.employee_type === "mechanic"));
      setData(s);
      setKasbonBalances(b);
    }).catch(console.error);
  };
  useEffect(load, []);

  const openAdd = () => {
    setEdit(null);
    setForm({ employee_id: 0, amount: "", period: "", paid_amount: "", payment_date: "", notes: "", status: "pending", kasbon_deduction: "" });
    setShow(true);
  };

  const openEdit = (s: Salary) => {
    setEdit(s);
    const balance = kasbonBalances.find((b) => b.employee_id === s.employee_id);
    setForm({
      employee_id: s.employee_id,
      amount: String(s.amount),
      period: s.period || "",
      paid_amount: String(s.paid_amount),
      payment_date: s.payment_date || "",
      notes: s.notes || "",
      status: s.status,
      kasbon_deduction: balance && balance.outstanding_balance > 0 ? String(balance.outstanding_balance) : "",
    });
    setShow(true);
  };

  const save = async () => {
    if (!form.employee_id || +form.amount <= 0) { alert("Pilih mekanik dan isi jumlah"); return; }
    try {
      if (edit) {
        await invoke("update_mechanic_salary", { adminId: admin?.id || null, id: edit.id, amount: +form.amount || 0, paidAmount: +form.paid_amount || 0, status: form.status, paymentDate: form.payment_date || null, notes: form.notes || null, kasbonDeduction: form.kasbon_deduction ? +form.kasbon_deduction : null });
      } else {
        await invoke("add_mechanic_salary", { adminId: admin?.id || null, employeeId: form.employee_id, amount: +form.amount || 0, period: form.period || null, notes: form.notes || null });
      }
      setShow(false);
      load();
    } catch (e) { alert("Gagal: " + e); }
  };

  const remove = async (id: number) => {
    if (!(await confirm({ message: "Hapus gajih ini?" }))) return;
    try { await invoke("delete_mechanic_salary", { adminId: admin?.id || null, id }); load(); } catch (e) { alert("Gagal: " + e); }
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
    if (!(await confirm({ message: `Arsipkan ${sel.size} data gajih?` }))) return;
    try {
      await invoke("archive_records", { table: "mechanic_salaries", ids: Array.from(sel) });
      setSel(new Set());
      load();
    } catch (e) { alert("Gagal mengarsip: " + e); }
  };

  const loadArchived = async () => {
    try {
      const r = await invoke<Salary[]>("get_archived_mechanic_salaries");
      setArchived(r);
    } catch { setArchived([]); }
  };

  const canArchive = (r: Salary) => r.status === "paid";

  const fmt = (n: number) => "Rp " + (n || 0).toLocaleString("id-ID");

  const columns: Column<Salary>[] = [
    {
      key: "check", label: "", sortable: false, searchable: false,
      render: (r) => (
        <input type="checkbox" checked={sel.has(r.id)} disabled={!canArchive(r)} title={!canArchive(r) ? "Belum Lunas" : ""} onChange={() => toggle(r.id)} />
      ),
    },
    { key: "id", label: "ID", render: (r) => `#${r.id}` },
    { key: "employee_name", label: "Mekanik" },
    { key: "amount", label: "Total", render: (r) => (r.amount || 0).toLocaleString("id-ID") },
    { key: "paid_amount", label: "Dibyr", render: (r) => (r.paid_amount || 0).toLocaleString("id-ID") },
    { key: "remaining", label: "Pot", render: (r) => (r.remaining || 0).toLocaleString("id-ID") },
    { key: "period", label: "Prd", render: (r) => r.period || "—" },
    { key: "status", label: "Sts", render: (r) => <span className={`badge ${statusColors[r.status] || "badge-info"}`}>{statusLabels[r.status] || r.status}</span> },
    { key: "payment_date", label: "Tgl", render: (r) => r.payment_date?.slice(5, 10) || "—" },
    { key: "notes", label: "Ket", render: (r) => r.notes || "—" },
    {
      key: "actions", label: "Aksi", sortable: false, searchable: false,
      render: (r) => (
        <div style={{ display: "flex", gap: 2 }}>
          <button className="btn btn-ghost btn-sm" onClick={() => openEdit(r)}><Pencil size={12} /></button>
          <button className="btn btn-ghost btn-sm" style={{ color: "var(--danger)" }} onClick={() => remove(r.id)}><Trash2 size={12} /></button>
        </div>
      ),
    },
  ];

  return (
    <div>
      <div className="card">
        <div className="card-header">
          <h3>Gajih Mekanik</h3>
          <div style={{ display: "flex", gap: 8 }}>
            <button className="btn btn-outline" onClick={() => { setShowArchive(true); loadArchived(); }}>
              <Archive size={16} /> Tampilkan Arsip
            </button>
            <button className="btn btn-primary" disabled={sel.size === 0} onClick={archiveSelected}>
              Arsipkan {sel.size > 0 && `(${sel.size})`}
            </button>
            <button className="btn btn-primary" onClick={openAdd}><Plus size={16} /> Tambah</button>
          </div>
        </div>
        <DataTable columns={columns} data={data} exportFilename="gajih_mekanik" containerClass="compact-table" />
      </div>

      <Modal open={show} title={edit ? "Edit Gajih Mekanik" : "Tambah Gajih Mekanik"} onClose={() => setShow(false)}>
        <div className="form-group">
          <label>Mekanik *</label>
          <select value={form.employee_id} onChange={(e) => setForm({ ...form, employee_id: +e.target.value })} disabled={!!edit}>
            <option value={0}>— Pilih —</option>
            {mechanics.map((e) => <option key={e.id} value={e.id}>{e.name}</option>)}
          </select>
        </div>
        <div className="form-row">
          <div className="form-group">
            <label>Jumlah (Rp) *</label>
            <input type="number" value={form.amount} onChange={(e) => setForm({ ...form, amount: e.target.value })} />
          </div>
          <div className="form-group">
            <label>Periode</label>
            <input type="month" value={form.period} onChange={(e) => setForm({ ...form, period: e.target.value })} />
          </div>
        </div>

        {form.employee_id > 0 && (() => {
          const balance = kasbonBalances.find((b) => b.employee_id === form.employee_id);
          const deduction = +form.kasbon_deduction || 0;
          const netSalary = (+form.amount || 0) - deduction;
          const willDeduct = form.status === "paid" && balance && balance.outstanding_balance > 0;
          return (
            <>
              {balance && balance.outstanding_balance > 0 && (
                <div style={{ padding: "10px 12px", marginBottom: 10, background: "#fff3cd", border: "1px solid #ffc107", borderRadius: 6, fontSize: 13 }}>
                  <div style={{ fontWeight: 600, marginBottom: 4 }}>🏦 Mekanik ini memiliki hutang kasbon</div>
                  <div>Outstanding: <strong>{fmt(balance.outstanding_balance)}</strong></div>
                  {willDeduct && deduction > 0 && (
                    <div style={{ marginTop: 4, color: "#856404" }}>
                      Saat disimpan status <strong>Lunas</strong>, kasbon akan <strong>otomatis dipotong</strong> Rp{(deduction).toLocaleString("id-ID")}.
                      {netSalary > 0 && <div>Gaji bersih diterima: <strong>{fmt(netSalary)}</strong></div>}
                      {netSalary <= 0 && <div style={{ color: "var(--danger)" }}>Gaji bersih: <strong>{fmt(0)}</strong> (potongan melebihi gaji!)</div>}
                    </div>
                  )}
                  {!willDeduct && <div style={{ marginTop: 4, color: "#856404" }}>Ubah status ke <strong>Lunas</strong> untuk memotong kasbon dari gaji ini.</div>}
                </div>
              )}
              {edit && (
                <div className="form-group">
                  <label>Potong Kasbon (Rp) — otomatis terpotong saat status <strong>Lunas</strong></label>
                  <input type="number" value={form.kasbon_deduction} onChange={(e) => setForm({ ...form, kasbon_deduction: e.target.value })} placeholder="Kosongkan = potong semua sisa hutang" />
                </div>
              )}
            </>
          );
        })()}

        {edit && (
          <div className="form-row">
            <div className="form-group">
              <label>Sudah Dibayar (Rp)</label>
              <input type="number" value={form.paid_amount} onChange={(e) => setForm({ ...form, paid_amount: e.target.value })} />
            </div>
            <div className="form-group">
              <label>Status</label>
              <select value={form.status} onChange={(e) => setForm({ ...form, status: e.target.value })}>
                <option value="pending">Pending</option>
                <option value="partial">Angsuran</option>
                <option value="paid">Lunas</option>
              </select>
            </div>
          </div>
        )}
        {edit && (
          <div className="form-group">
            <label>Tgl Pembayaran</label>
            <input type="date" value={form.payment_date} onChange={(e) => setForm({ ...form, payment_date: e.target.value })} />
          </div>
        )}
        <div className="form-group">
          <label>Catatan</label>
          <textarea value={form.notes} onChange={(e) => setForm({ ...form, notes: e.target.value })} placeholder="Opsional" />
        </div>
        <div className="modal-actions">
          <button className="btn btn-outline" onClick={() => setShow(false)}>Batal</button>
          <button className="btn btn-primary" onClick={save}>{edit ? "Simpan" : "Tambah"}</button>
        </div>
      </Modal>

      <ArchiveModal
        open={showArchive}
        title="Tampilkan Arsip — Gajih Mekanik"
        onClose={() => setShowArchive(false)}
        archived={archived}
        columns={[
          { key: "id", label: "ID", render: (r: any) => `#${r.id}` },
          { key: "employee", label: "Mekanik", render: (r: any) => r.employee_name },
          { key: "amount", label: "Jumlah", render: (r: any) => fmt(r.amount) },
          { key: "status", label: "Status", render: (r: any) => statusLabels[r.status] || r.status },
        ]}
        onRestore={async (item) => { try { await invoke("unarchive_record", { table: "mechanic_salaries", id: item.id }); loadArchived(); load(); } catch (e) { alert("Gagal: " + e); } }}
      />
    </div>
  );
}