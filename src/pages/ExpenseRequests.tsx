import { invoke } from "@tauri-apps/api/core";
import { useEffect, useState, useRef } from "react";
import { toast } from "sonner";
import { Plus, FileEdit, Trash2, DollarSign, Archive } from "lucide-react";
import Modal from "../components/Modal";
import ArchiveModal from "../components/ArchiveModal";
import DataTable from "../components/DataTable";
import type { Column } from "../components/DataTable";
import type { ExpenseRequest, ExpensePayment, AdminInfo } from "../types";
import { useAuth } from "../hooks/useAuth";
import { useConfirm } from "../hooks/useConfirm";

const statusColors: Record<string, string> = {
  menunggu: "badge-warning",
  disetujui: "badge-success",
  dibayar: "badge-success",
  sebagian: "badge-info",
  ditolak: "badge-danger",
};
const statusLabels: Record<string, string> = {
  menunggu: "Menunggu",
  disetujui: "Disetujui",
  dibayar: "Lunas",
  sebagian: "Sebagian",
  ditolak: "Ditolak",
};

const EXPENSE_TYPES = ["operational", "utility", "travel", "other"];
const EXPENSE_TYPE_LABELS: Record<string, string> = {
  operational: "Operasional",
  utility: "Utilitas",
  travel: "Perjalanan",
  other: "Lainnya",
};

export default function ExpenseRequests() {
  const { admin } = useAuth();
  const [data, setData] = useState<
    (ExpenseRequest & { requester_name?: string; approver_name?: string })[]
  >([]);
  const [show, setShow] = useState(false);
  const [editing, setEditing] = useState<ExpenseRequest | null>(null);
  const [form, setForm] = useState({
    title: "",
    description: "",
    amount: "",
    expense_type: "operational",
    notes: "",
    requester_name: "",
  });

  const [showPay, setShowPay] = useState<ExpenseRequest | null>(null);
  const [payments, setPayments] = useState<ExpensePayment[]>([]);
  const payRef = useRef<number | null>(null);
  const [payForm, setPayForm] = useState({ amount: "", notes: "" });
  const [sel, setSel] = useState<Set<number>>(new Set());
  const [showArchive, setShowArchive] = useState(false);
  const [archived, setArchived] = useState<ExpenseRequest[]>([]);
  const confirm = useConfirm();

  const load = async () => {
    try {
      const list = await invoke<ExpenseRequest[]>("get_expense_requests");
      const admins = await invoke<AdminInfo[]>("get_admins");
      setData(
        list.map((er) => ({
          ...er,
          requester_name:
            er.requesterName ||
            admins.find((x) => x.id === er.requesterId)?.username ||
            `#${er.requesterId}`,
          approver_name: admins.find((x) => x.id === er.approvedBy)?.username,
        })),
      );
    } catch (e) {
      console.error(e);
    }
  };
  useEffect(() => {
    // eslint-disable-next-line react-hooks/set-state-in-effect
    load();
  }, []);

  const loadPayments = async (er: ExpenseRequest) => {
    payRef.current = er.id;
    setShowPay(er);
    setPayForm({ amount: "", notes: "" });
    try {
      const r = await invoke<ExpensePayment[]>("get_expense_payments", { expenseId: er.id });
      if (payRef.current === er.id) setPayments(r);
    } catch {
      setPayments([]);
    }
  };

  const resetForm = () =>
    setForm({
      title: "",
      description: "",
      amount: "",
      expense_type: "operational",
      notes: "",
      requester_name: "",
    });

  const openCreate = () => {
    setEditing(null);
    resetForm();
    setShow(true);
  };

  const openEdit = (er: ExpenseRequest) => {
    setEditing(er);
    setForm({
      title: er.title,
      description: er.description || "",
      amount: String(er.amount),
      expense_type: er.expenseType,
      notes: er.notes || "",
      requester_name: er.requesterName || "",
    });
    setShow(true);
  };

  const save = async () => {
    if (!form.title) {
      alert("Judul harus diisi.");
      return;
    }
    try {
      if (editing) {
        await invoke("update_expense_request", {
          id: editing.id,
          title: form.title,
          description: form.description || null,
          amount: +form.amount || 0,
          expenseType: form.expense_type,
          requesterName: form.requester_name || null,
          adminId: admin?.id ?? null,
        });
      } else {
        await invoke("add_expense_request", {
          title: form.title,
          description: form.description || null,
          amount: +form.amount || 0,
          expenseType: form.expense_type,
          requesterName: form.requester_name || null,
          notes: form.notes || null,
          adminId: admin?.id ?? null,
        });
      }
      setShow(false);
      resetForm();
      setEditing(null);
      load();
    } catch (e) {
      alert("Gagal: " + e);
    }
  };

  const remove = async (id: number) => {
    if (!(await confirm({ message: "Hapus pengajuan ini?" }))) return;
    try {
      await invoke("delete_expense_request", { id });
      load();
    } catch (e) {
      alert("Gagal: " + e);
    }
  };

  const addPayment = async () => {
    if (!showPay || +payForm.amount <= 0) return;
    try {
      const list = await invoke<ExpenseRequest[]>("get_expense_requests");
      const refreshed = list.find((e) => e.id === showPay.id);
      if (!refreshed) {
        toast.error("Data tidak ditemukan");
        return;
      }
      if (refreshed.remaining <= 0) {
        toast.error("Saldo sudah habis");
        return;
      }
      if (+payForm.amount > refreshed.remaining) {
        toast.error("Jumlah disbursement melebihi sisa yang tersedia!");
        return;
      }
      await invoke("add_expense_payment", {
        adminId: admin?.id || null,
        expenseId: showPay.id,
        amount: +payForm.amount || 0,
        notes: payForm.notes || null,
      });
      setPayForm({ amount: "", notes: "" });
      setShowPay(refreshed);
      loadPayments(refreshed);
      load();
      if (+payForm.amount >= refreshed.remaining) {
        setShowPay(null);
        setPayments([]);
      }
    } catch (e) {
      alert("Gagal: " + e);
    }
  };

  const canEdit = (er: ExpenseRequest) =>
    er.status === "menunggu" && (admin?.role === "admin" || admin?.role === "owner");

  const toggle = (id: number) => {
    setSel((prev) => {
      const next = new Set(prev);
      if (next.has(id)) next.delete(id);
      else next.add(id);
      return next;
    });
  };

  const archiveSelected = async () => {
    if (sel.size === 0) return;
    if (!(await confirm({ message: `Arsipkan ${sel.size} data pengajuan biaya?` }))) return;
    try {
      await invoke("archive_records", { table: "expense_requests", ids: Array.from(sel) });
      setSel(new Set());
      load();
    } catch (e) {
      alert("Gagal mengarsip: " + e);
    }
  };

  const loadArchived = async () => {
    try {
      const r = await invoke<ExpenseRequest[]>("get_archived_expense_requests");
      setArchived(r);
    } catch {
      setArchived([]);
    }
  };

  const canArchive = (r: ExpenseRequest) => r.remaining <= 0;

  const columns: Column<ExpenseRequest & { requester_name?: string; approver_name?: string }>[] = [
    {
      key: "check",
      label: "☐",
      sortable: false,
      searchable: false,
      render: (r) => (
        <input
          type="checkbox"
          checked={sel.has(r.id)}
          disabled={!canArchive(r)}
          title={!canArchive(r) ? "Belum Lunas" : ""}
          onChange={() => toggle(r.id)}
        />
      ),
    },
    { key: "id", label: "ID", render: (r) => `#${r.id}` },
    { key: "title", label: "Judul" },
    {
      key: "expense_type",
      label: "Tipe",
      render: (r) => EXPENSE_TYPE_LABELS[r.expenseType] || r.expenseType,
    },
    { key: "amount", label: "Total", render: (r) => (r.amount || 0).toLocaleString("id-ID") },
    {
      key: "paid_amount",
      label: "Dibyr",
      render: (r) => (r.paidAmount || 0).toLocaleString("id-ID"),
    },
    { key: "remaining", label: "Sisa", render: (r) => (r.remaining || 0).toLocaleString("id-ID") },
    { key: "requester_name", label: "Oleh", render: (r) => r.requester_name || "—" },
    {
      key: "status",
      label: "Sts",
      render: (r) => (
        <span className={`badge ${statusColors[r.status] || "badge-info"}`}>
          {statusLabels[r.status] || r.status}
        </span>
      ),
    },
    { key: "request_date", label: "Tgl", render: (r) => r.requestDate?.slice(5, 10) || "—" },
    {
      key: "actions",
      label: "Aksi",
      sortable: false,
      searchable: false,
      render: (r) => (
        <div style={{ display: "flex", gap: 2 }}>
          <button
            className="btn btn-ghost btn-sm"
            style={{
              color:
                r.status === "disetujui" || r.status === "dibayar" || r.status === "sebagian"
                  ? "var(--success)"
                  : "var(--text-muted)",
              opacity:
                r.status === "disetujui" || r.status === "dibayar" || r.status === "sebagian"
                  ? 1
                  : 0.5,
              cursor:
                r.status === "disetujui" || r.status === "dibayar" || r.status === "sebagian"
                  ? "pointer"
                  : "not-allowed",
            }}
            onClick={() =>
              (r.status === "disetujui" || r.status === "dibayar" || r.status === "sebagian") &&
              loadPayments(r)
            }
            title={
              r.status === "disetujui"
                ? "Bayar"
                : r.status === "dibayar"
                  ? "Lihat pembayaran"
                  : r.status === "sebagian"
                    ? "Lihat pembayaran"
                    : "Harus disetujui dahulu"
            }
            disabled={
              r.status !== "disetujui" && r.status !== "dibayar" && r.status !== "sebagian"
            }
          >
            <DollarSign size={12} />
          </button>
          {canEdit(r) && (
            <>
              <button className="btn btn-ghost btn-sm" onClick={() => openEdit(r)}>
                <FileEdit size={12} />
              </button>
              <button
                className="btn btn-ghost btn-sm"
                style={{ color: "var(--danger)" }}
                onClick={() => remove(r.id)}
              >
                <Trash2 size={12} />
              </button>
            </>
          )}
        </div>
      ),
    },
  ];

  return (
    <div>
      <div className="card">
        <div className="card-header">
          <h3>Pengajuan Biaya</h3>
          <div style={{ display: "flex", gap: 8 }}>
            <button
              className="btn btn-outline"
              onClick={() => {
                setShowArchive(true);
                loadArchived();
              }}
            >
              <Archive size={16} /> Tampilkan Arsip
            </button>
            <button className="btn btn-primary" disabled={sel.size === 0} onClick={archiveSelected}>
              Arsipkan {sel.size > 0 && `(${sel.size})`}
            </button>
            <button className="btn btn-primary" onClick={openCreate}>
              <Plus size={16} /> Ajukan
            </button>
          </div>
        </div>
        <DataTable
          columns={columns}
          data={data}
          exportFilename="pengajuan-biaya"
          containerClass="compact-table"
        />
      </div>

      <ArchiveModal
        open={showArchive}
        title="Tampilkan Arsip — Pengajuan Biaya"
        onClose={() => setShowArchive(false)}
        archived={archived}
        columns={[
          { key: "id", label: "ID", render: (r) => `#${r.id}` },
          { key: "title", label: "Judul", render: (r) => r.title },
          {
            key: "amount",
            label: "Jumlah",
            render: (r) => "Rp " + (r.amount || 0).toLocaleString("id-ID"),
          },
          {
            key: "status",
            label: "Status",
            render: (r) => (
              <span className={`badge ${statusColors[r.status] || "badge-info"}`}>
                {statusLabels[r.status] || r.status}
              </span>
            ),
          },
        ]}
        onRestore={async (item) => {
          try {
            await invoke("unarchive_record", { table: "expense_requests", id: item.id });
            loadArchived();
            load();
          } catch (e) {
            alert("Gagal: " + e);
          }
        }}
      />

      <Modal
        open={show}
        title={editing ? "Edit Pengajuan Biaya" : "Pengajuan Biaya Baru"}
        onClose={() => {
          setShow(false);
          setEditing(null);
          resetForm();
        }}
      >
        <div className="form-group">
          <label>Judul *</label>
          <input
            value={form.title}
            onChange={(e) => setForm({ ...form, title: e.target.value })}
            placeholder="Mis: Tambal ban, biaya tol, dll"
          />
        </div>
        <div className="form-group">
          <label>Pemohon *</label>
          <input
            value={form.requester_name}
            onChange={(e) => setForm({ ...form, requester_name: e.target.value })}
            placeholder="Nama pemohon (mis: Supir A)"
          />
        </div>
        <div className="form-group">
          <label>Deskripsi</label>
          <textarea
            value={form.description}
            onChange={(e) => setForm({ ...form, description: e.target.value })}
            placeholder="Penjelasan detail pengajuan"
          />
        </div>
        <div className="form-group">
          <label>Tipe Biaya *</label>
          <select
            value={form.expense_type}
            onChange={(e) => setForm({ ...form, expense_type: e.target.value })}
          >
            {EXPENSE_TYPES.map((t) => (
              <option key={t} value={t}>
                {EXPENSE_TYPE_LABELS[t] || t}
              </option>
            ))}
          </select>
        </div>
        <div className="form-group">
          <label>Jumlah (Rp) *</label>
          <input
            type="number"
            min={0}
            value={form.amount}
            onChange={(e) => setForm({ ...form, amount: e.target.value })}
          />
        </div>
        <div className="form-group">
          <label>Catatan</label>
          <textarea
            value={form.notes}
            onChange={(e) => setForm({ ...form, notes: e.target.value })}
            placeholder="Catatan tambahan"
          />
        </div>
        <div className="modal-actions">
          <button
            className="btn btn-outline"
            onClick={() => {
              setShow(false);
              setEditing(null);
              resetForm();
            }}
          >
            Batal
          </button>
          <button className="btn btn-primary" onClick={save}>
            {editing ? "Simpan" : "Ajukan"}
          </button>
        </div>
      </Modal>

      <Modal
        open={!!showPay}
        title={
          showPay?.status === "dibayar" || showPay?.status === "sebagian"
            ? "Riwayat Pembayaran"
            : "Pembayaran Pengajuan Biaya"
        }
        onClose={() => {
          setShowPay(null);
          setPayments([]);
        }}
      >
        {showPay && (
          <>
            <div
              style={{
                display: "flex",
                alignItems: "center",
                gap: 8,
                marginBottom: 8,
                fontSize: 13,
                color: "var(--text-muted)",
              }}
            >
              <span>{showPay.title}</span>
              {showPay.status === "dibayar" && (
                <span className="badge badge-success">LUNAS</span>
              )}
            </div>
            <p style={{ marginBottom: 8, fontSize: 13, color: "var(--text-muted)" }}>
              Total:{" "}
              {showPay.amount.toLocaleString("id-ID", { style: "currency", currency: "IDR" })},
              Dibayar:{" "}
              {showPay.paidAmount.toLocaleString("id-ID", { style: "currency", currency: "IDR" })},
              Sisa:{" "}
              {showPay.remaining.toLocaleString("id-ID", { style: "currency", currency: "IDR" })}
            </p>
            <table className="table" style={{ marginBottom: 12 }}>
              <thead>
                <tr>
                  <th>Tanggal</th>
                  <th>Jumlah</th>
                  <th>Catatan</th>
                </tr>
              </thead>
              <tbody>
                {payments.length === 0 && (
                  <tr>
                    <td colSpan={3} style={{ textAlign: "center", color: "var(--text-muted)" }}>
                      Belum ada pembayaran
                    </td>
                  </tr>
                )}
                {payments.map((p) => (
                  <tr key={p.id}>
                    <td>{p.paymentDate?.slice(0, 10)}</td>
                    <td>Rp {p.amount.toLocaleString("id-ID")}</td>
                    <td>{p.notes || "—"}</td>
                  </tr>
                ))}
              </tbody>
            </table>
            {showPay.remaining > 0 &&
              showPay.status !== "dibayar" && (
                <div>
                  <div className="form-row">
                    <div className="form-group">
                      <label>Jumlah</label>
                      <input
                        type="number"
                        min={0}
                        value={payForm.amount}
                        onChange={(e) => setPayForm({ ...payForm, amount: e.target.value })}
                        max={showPay.remaining}
                      />
                    </div>
                    <div className="form-group">
                      <label>Catatan</label>
                      <input
                        value={payForm.notes}
                        onChange={(e) => setPayForm({ ...payForm, notes: e.target.value })}
                        placeholder="Opsional"
                      />
                    </div>
                  </div>
                  <button
                    className="btn btn-primary"
                    onClick={addPayment}
                    disabled={
                      +payForm.amount <= 0 ||
                      +payForm.amount > showPay.remaining ||
                      showPay.remaining <= 0
                    }
                  >
                    Bayar
                  </button>
                </div>
              )}
          </>
        )}
      </Modal>
    </div>
  );
}
