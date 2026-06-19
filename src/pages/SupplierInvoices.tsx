import { invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";
import { useEffect, useState, useRef } from "react";
import {
  Plus,
  Trash2,
  Download,
  Eye,
  Upload,
  RefreshCw,
  FileSearch,
  DollarSign,
  Archive,
} from "lucide-react";
import Modal from "../components/Modal";
import ArchiveModal from "../components/ArchiveModal";
import DataTable from "../components/DataTable";
import type { Column } from "../components/DataTable";
import type {
  SupplierInvoiceAttachment,
  InvoiceComplianceReport,
  Supplier,
  SupplierPayment,
} from "../types";
import { useAuth } from "../hooks/useAuth";
import { useConfirm } from "../hooks/useConfirm";

export default function SupplierInvoices() {
  const { admin } = useAuth();
  const role = admin?.role || "admin";
  const [data, setData] = useState<SupplierInvoiceAttachment[]>([]);
  const [suppliers, setSuppliers] = useState<Supplier[]>([]);
  const [compliance, setCompliance] = useState<InvoiceComplianceReport | null>(null);
  const [showUpload, setShowUpload] = useState(false);
  const [showPreview, setShowPreview] = useState<{ dataUrl: string; name: string } | null>(null);
  const [replaceTarget, setReplaceTarget] = useState<SupplierInvoiceAttachment | null>(null);
  const [filterSupplier, setFilterSupplier] = useState("");
  const [filterHasInvoice, setFilterHasInvoice] = useState("all");
  const [sel, setSel] = useState<Set<number>>(new Set());
  const [showArchive, setShowArchive] = useState(false);
  const [archived, setArchived] = useState<SupplierInvoiceAttachment[]>([]);

  const [showPay, setShowPay] = useState<SupplierInvoiceAttachment | null>(null);
  const [payments, setPayments] = useState<SupplierPayment[]>([]);
  const payRef = useRef<number | null>(null);
  const [payForm, setPayForm] = useState({ amount: "", method: "Tunai", proofPath: "", notes: "" });

  const [form, setForm] = useState({
    invoice_number: "",
    supplier_id: 0,
    invoice_date: new Date().toISOString().slice(0, 10),
    total_amount: "",
    po_id: "" as string | number,
    expense_id: "" as string | number,
    filePath: "",
  });
  const [uploading, setUploading] = useState(false);
  const confirm = useConfirm();

  const load = () => {
    invoke<SupplierInvoiceAttachment[]>("get_supplier_invoices", {})
      .then(setData)
      .catch(console.error);
    invoke<Supplier[]>("get_suppliers").then(setSuppliers).catch(console.error);
    invoke<InvoiceComplianceReport>("get_invoice_compliance")
      .then(setCompliance)
      .catch(console.error);
  };
  useEffect(load, []);

  const pickFile = async () => {
    const result = await open({
      multiple: false,
      filters: [{ name: "Invoice", extensions: ["pdf", "jpg", "jpeg", "png"] }],
    });
    if (result) {
      setForm({ ...form, filePath: result });
    }
  };

  const handleUpload = async () => {
    if (!form.invoice_number || !form.supplier_id || !form.filePath) {
      alert("Isi nomor invoice, pilih supplier, dan pilih file.");
      return;
    }
    setUploading(true);
    try {
      await invoke("upload_supplier_invoice", {
        invoiceNumber: form.invoice_number,
        supplierId: form.supplier_id,
        invoiceDate: form.invoice_date || null,
        totalAmount: +form.total_amount || 0,
        sourcePath: form.filePath,
        poId: form.po_id ? +form.po_id : null,
        expenseId: form.expense_id ? +form.expense_id : null,
        stockTransactionId: null,
        adminId: admin?.id || null,
      });
      setShowUpload(false);
      setForm({
        invoice_number: "",
        supplier_id: 0,
        invoice_date: new Date().toISOString().slice(0, 10),
        total_amount: "",
        po_id: "",
        expense_id: "",
        filePath: "",
      });
      load();
    } catch (e) {
      alert("Gagal upload: " + e);
    }
    setUploading(false);
  };

  const handleReplace = async () => {
    if (!replaceTarget) return;
    const result = await open({
      multiple: false,
      filters: [{ name: "Invoice", extensions: ["pdf", "jpg", "jpeg", "png"] }],
    });
    if (!result) return;
    try {
      await invoke("replace_supplier_invoice", {
        id: replaceTarget.id,
        sourcePath: result,
        adminId: admin?.id || null,
      });
      setReplaceTarget(null);
      load();
    } catch (e) {
      alert("Gagal replace: " + e);
    }
  };

  const handleDelete = async (id: number) => {
    if (!(await confirm({ message: "Hapus invoice attachment ini?" }))) return;
    try {
      await invoke("delete_supplier_invoice", { id, adminId: admin?.id ?? null });
      load();
    } catch (e) {
      alert("Gagal menghapus: " + e);
    }
  };

  const handlePreview = async (item: SupplierInvoiceAttachment) => {
    try {
      const dataUrl = await invoke<string>("get_supplier_invoice_file", { id: item.id });
      setShowPreview({ dataUrl, name: item.fileName ?? "" });
    } catch (e) {
      alert("Gagal preview: " + e);
    }
  };

  const handleDownload = async (item: SupplierInvoiceAttachment) => {
    try {
      const dataUrl = await invoke<string>("get_supplier_invoice_file", { id: item.id });
      const a = document.createElement("a");
      a.href = dataUrl;
      a.download = item.fileName ?? "";
      document.body.appendChild(a);
      a.click();
      document.body.removeChild(a);
    } catch (e) {
      alert("Gagal download: " + e);
    }
  };

  const openPay = async (inv: SupplierInvoiceAttachment) => {
    payRef.current = inv.id;
    setShowPay(inv);
    setPayForm({ amount: "", method: "Tunai", proofPath: "", notes: "" });
    try {
      const p = await invoke<SupplierPayment[]>("get_supplier_payments", { invoiceId: inv.id });
      if (payRef.current === inv.id) setPayments(p);
    } catch {
      setPayments([]);
    }
  };

  const addPayment = async () => {
    if (!showPay || +payForm.amount <= 0) return;
    try {
      await invoke("add_supplier_payment", {
        adminId: admin?.id || null,
        invoiceId: showPay.id,
        amount: +payForm.amount || 0,
        method: payForm.method,
        notes: payForm.notes || null,
        proofPath: payForm.proofPath || null,
      });
      setPayForm({ amount: "", method: "Tunai", proofPath: "", notes: "" });
      openPay(showPay);
      load();
    } catch (e) {
      alert("Gagal: " + e);
    }
  };

  const pickProof = async () => {
    const result = await open({
      multiple: false,
      filters: [{ name: "Bukti Bayar", extensions: ["jpg", "jpeg", "png", "pdf"] }],
    });
    if (result) setPayForm({ ...payForm, proofPath: result });
  };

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
    if (!(await confirm({ message: `Arsipkan ${sel.size} data invoice supplier?` }))) return;
    try {
      await invoke("archive_records", {
        table: "supplier_invoice_attachments",
        ids: Array.from(sel),
      });
      setSel(new Set());
      load();
    } catch (e) {
      alert("Gagal mengarsip: " + e);
    }
  };

  const loadArchived = async () => {
    try {
      const r = await invoke<SupplierInvoiceAttachment[]>("get_archived_supplier_invoices");
      setArchived(r);
    } catch {
      setArchived([]);
    }
  };

  const canArchive = (r: SupplierInvoiceAttachment) => r.paidAmount >= r.totalAmount;

  const filtered = data.filter((d) => {
    if (filterSupplier && d.supplierId !== +filterSupplier) return false;
    if (filterHasInvoice === "active" && !d.isActive) return false;
    if (filterHasInvoice === "inactive" && d.isActive) return false;
    return true;
  });

  const columns: Column<SupplierInvoiceAttachment>[] = [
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
    { key: "id", label: "ID" },
    { key: "invoiceNumber", label: "No Inv" },
    {
      key: "supplier_name",
      label: "Supplier",
      render: (r) => r.supplierName || `#${r.supplierId}`,
    },
    { key: "invoice_date", label: "Tgl Inv", render: (r) => r.invoiceDate?.slice(5, 10) || "—" },
    { key: "total_amount", label: "Total", render: (r) => r.totalAmount.toLocaleString("id-ID") },
    {
      key: "file_name",
      label: "File",
      render: (r) => (
        <span className={`badge ${r.isActive ? "badge-success" : "badge-danger"}`}>
          {r.fileName && r.fileName.length > 10
            ? r.fileName.slice(0, 10) + ".."
            : (r.fileName ?? "—")}
        </span>
      ),
    },
    {
      key: "actions",
      label: "Aksi",
      sortable: false,
      searchable: false,
      render: (r) => (
        <div style={{ display: "flex", gap: 2 }}>
          <button className="btn btn-ghost btn-sm" onClick={() => handlePreview(r)} title="Preview">
            <Eye size={12} />
          </button>
          <button className="btn btn-ghost btn-sm" onClick={() => handleDownload(r)} title="Downld">
            <Download size={12} />
          </button>
          <button
            className="btn btn-ghost btn-sm"
            onClick={() => setReplaceTarget(r)}
            title="Ganti"
          >
            <Upload size={12} />
          </button>
          <button
            className="btn btn-ghost btn-sm"
            style={{ color: r.paidAmount >= r.totalAmount ? "var(--success)" : "var(--primary)" }}
            onClick={() => openPay(r)}
            title={r.paidAmount >= r.totalAmount ? "Lunas (Lihat Riwayat)" : "Bayar"}
          >
            <DollarSign size={12} />
          </button>
          <button
            className="btn btn-ghost btn-sm"
            style={{ color: "var(--danger)" }}
            onClick={() => handleDelete(r.id)}
            title="Hapus"
          >
            <Trash2 size={12} />
          </button>
        </div>
      ),
    },
  ];

  return (
    <div>
      <div className="card">
        <div className="card-header">
          <h3>
            <FileSearch size={18} /> Invoice Supplier
          </h3>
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
            <button
              className="btn btn-primary"
              onClick={() => setShowUpload(true)}
              disabled={role !== "admin" && role !== "owner"}
            >
              <Plus size={16} /> Upload Invoice
            </button>
          </div>
        </div>

        {compliance && (
          <div
            style={{
              display: "flex",
              gap: 16,
              padding: "12px 16px",
              borderBottom: "1px solid var(--border)",
            }}
          >
            <div className="stat-mini">
              <span className="stat-value" style={{ color: "var(--success)" }}>
                {compliance.totalAttached}
              </span>
              Dengan Invoice
            </div>
            <div className="stat-mini">
              <span className="stat-value" style={{ color: "var(--danger)" }}>
                {compliance.totalMissing}
              </span>
              Tanpa Invoice
            </div>
            <div className="stat-mini">
              <span
                className="stat-value"
                style={{
                  color: compliance.compliancePct >= 80 ? "var(--success)" : "var(--danger)",
                }}
              >
                {(compliance.compliancePct ?? 0).toFixed(1)}%
              </span>
              Kepatuhan
            </div>
          </div>
        )}

        <div style={{ display: "flex", gap: 8, padding: "12px 16px", alignItems: "center" }}>
          <select
            value={filterSupplier}
            onChange={(e) => setFilterSupplier(e.target.value)}
            style={{ maxWidth: 200 }}
          >
            <option value="">Semua Supplier</option>
            {suppliers.map((s) => (
              <option key={s.id} value={s.id}>
                {s.name}
              </option>
            ))}
          </select>
          <select value={filterHasInvoice} onChange={(e) => setFilterHasInvoice(e.target.value)}>
            <option value="all">Semua Status</option>
            <option value="active">Aktif</option>
            <option value="inactive">Tidak Aktif</option>
          </select>
          <button className="btn btn-ghost btn-sm" onClick={load}>
            <RefreshCw size={14} />
          </button>
        </div>

        <DataTable
          columns={columns}
          data={filtered}
          exportFilename="supplier_invoices"
          containerClass="compact-table"
        />
      </div>

      <Modal
        open={showUpload}
        title="Upload Invoice Supplier"
        onClose={() => {
          setShowUpload(false);
          setForm({
            invoice_number: "",
            supplier_id: 0,
            invoice_date: new Date().toISOString().slice(0, 10),
            total_amount: "",
            po_id: "",
            expense_id: "",
            filePath: "",
          });
        }}
      >
        <div className="form-row">
          <div className="form-group">
            <label>No. Invoice *</label>
            <input
              value={form.invoice_number}
              onChange={(e) => setForm({ ...form, invoice_number: e.target.value })}
              placeholder="INV-001"
            />
          </div>
          <div className="form-group">
            <label>Supplier *</label>
            <select
              value={form.supplier_id}
              onChange={(e) => setForm({ ...form, supplier_id: +e.target.value })}
            >
              <option value={0}>— Pilih —</option>
              {suppliers.map((s) => (
                <option key={s.id} value={s.id}>
                  {s.name}
                </option>
              ))}
            </select>
          </div>
        </div>
        <div className="form-row">
          <div className="form-group">
            <label>Tgl Invoice</label>
            <input
              type="date"
              value={form.invoice_date}
              onChange={(e) => setForm({ ...form, invoice_date: e.target.value })}
            />
          </div>
          <div className="form-group">
            <label>Total (Rp)</label>
            <input
              type="number"
              value={form.total_amount}
              onChange={(e) => setForm({ ...form, total_amount: e.target.value })}
            />
          </div>
        </div>
        <div className="form-row">
          <div className="form-group">
            <label>Purchase Order ID</label>
            <input
              type="number"
              value={form.po_id}
              onChange={(e) => setForm({ ...form, po_id: e.target.value })}
              placeholder="Opsional"
            />
          </div>
          <div className="form-group">
            <label>Expense ID</label>
            <input
              type="number"
              value={form.expense_id}
              onChange={(e) => setForm({ ...form, expense_id: e.target.value })}
              placeholder="Opsional"
            />
          </div>
        </div>
        <div className="form-group">
          <label>File * (PDF, JPG, JPEG, PNG)</label>
          <div style={{ display: "flex", gap: 8 }}>
            <input value={form.filePath} readOnly placeholder="Pilih file..." style={{ flex: 1 }} />
            <button className="btn btn-outline" onClick={pickFile}>
              Cari File
            </button>
          </div>
          {form.filePath && (
            <small style={{ color: "var(--text-muted)" }}>
              Selected: {form.filePath.split("\\").pop()?.split("/").pop()}
            </small>
          )}
        </div>
        <div className="modal-actions">
          <button className="btn btn-outline" onClick={() => setShowUpload(false)}>
            Batal
          </button>
          <button className="btn btn-primary" onClick={handleUpload} disabled={uploading}>
            {uploading ? "Uploading..." : "Upload"}
          </button>
        </div>
      </Modal>

      <Modal
        open={replaceTarget !== null}
        title="Ganti File Invoice"
        onClose={() => setReplaceTarget(null)}
      >
        <p>
          Mengganti file untuk invoice #{replaceTarget?.invoiceNumber}. Invoice lama akan
          dinonaktifkan.
        </p>
        <div className="modal-actions">
          <button className="btn btn-outline" onClick={() => setReplaceTarget(null)}>
            Batal
          </button>
          <button className="btn btn-primary" onClick={handleReplace}>
            Pilih & Ganti File
          </button>
        </div>
      </Modal>

      <Modal
        open={showPreview !== null}
        title={showPreview?.name || "Preview"}
        onClose={() => setShowPreview(null)}
      >
        {showPreview?.dataUrl.startsWith("data:image/") ? (
          <img
            src={showPreview.dataUrl}
            alt="Invoice"
            style={{ maxWidth: "100%", maxHeight: "70vh" }}
          />
        ) : showPreview?.dataUrl.startsWith("data:application/pdf") ? (
          <iframe
            src={showPreview.dataUrl}
            style={{ width: "100%", height: "70vh", border: "none" }}
            title="PDF Preview"
          />
        ) : (
          <p>
            Preview tidak tersedia.{" "}
            <a href={showPreview?.dataUrl} download={showPreview?.name}>
              Download
            </a>
          </p>
        )}
      </Modal>

      <Modal open={!!showPay} title="Pembayaran Invoice" onClose={() => setShowPay(null)}>
        {showPay && (
          <>
            <p style={{ marginBottom: 8, fontSize: 13, color: "var(--text-muted)" }}>
              {showPay.invoiceNumber} — Rp {showPay.totalAmount.toLocaleString("id-ID")}
            </p>
            <table className="table" style={{ marginBottom: 12 }}>
              <thead>
                <tr>
                  <th>#</th>
                  <th>Jumlah</th>
                  <th>Metode</th>
                  <th>Tgl</th>
                  <th>Bukti</th>
                  <th>Catatan</th>
                </tr>
              </thead>
              <tbody>
                {payments.length === 0 && (
                  <tr>
                    <td colSpan={6} style={{ textAlign: "center", color: "var(--text-muted)" }}>
                      Belum ada pembayaran
                    </td>
                  </tr>
                )}
                {payments.map((p) => (
                  <tr key={p.id}>
                    <td>{p.id}</td>
                    <td>Rp {p.amount.toLocaleString("id-ID")}</td>
                    <td>
                      <span
                        className={`badge ${p.method === "Transfer" ? "badge-info" : "badge-warning"}`}
                      >
                        {p.method}
                      </span>
                    </td>
                    <td>{p.paymentDate?.slice(0, 10)}</td>
                    <td>{p.proofPath ? <span className="badge badge-success">Ada</span> : "—"}</td>
                    <td>{p.notes || "—"}</td>
                  </tr>
                ))}
              </tbody>
            </table>
            <div style={{ borderTop: "1px solid var(--border)", paddingTop: 12 }}>
              <h4 style={{ fontSize: 14, marginBottom: 8 }}>Tambah Pembayaran</h4>
              <div className="form-row">
                <div className="form-group">
                  <label>Jumlah (Rp)</label>
                  <input
                    type="number"
                    value={payForm.amount}
                    onChange={(e) => setPayForm({ ...payForm, amount: e.target.value })}
                  />
                </div>
                <div className="form-group">
                  <label>Metode</label>
                  <select
                    value={payForm.method}
                    onChange={(e) => setPayForm({ ...payForm, method: e.target.value })}
                  >
                    <option>Tunai</option>
                    <option>Transfer</option>
                  </select>
                </div>
              </div>
              <div className="form-group">
                <label>Catatan</label>
                <input
                  value={payForm.notes}
                  onChange={(e) => setPayForm({ ...payForm, notes: e.target.value })}
                  placeholder="Opsional"
                />
              </div>
              <div className="form-group">
                <label>Bukti Bayar (Gambar/PDF)</label>
                <div style={{ display: "flex", gap: 8 }}>
                  <input
                    value={payForm.proofPath}
                    readOnly
                    placeholder="Pilih file..."
                    style={{ flex: 1 }}
                  />
                  <button className="btn btn-outline" onClick={pickProof}>
                    Cari File
                  </button>
                </div>
                {payForm.proofPath && (
                  <small style={{ color: "var(--text-muted)" }}>
                    Selected: {payForm.proofPath.split("\\").pop()?.split("/").pop()}
                  </small>
                )}
              </div>
              <button
                className="btn btn-success"
                onClick={addPayment}
                disabled={+payForm.amount <= 0}
              >
                Simpan Bayar
              </button>
            </div>
          </>
        )}
      </Modal>

      <ArchiveModal
        open={showArchive}
        title="Tampilkan Arsip — Invoice Supplier"
        onClose={() => setShowArchive(false)}
        archived={archived}
        columns={[
          { key: "id", label: "ID", render: (r) => `#${r.id}` },
          {
            key: "supplier",
            label: "Supplier",
            render: (r) =>
              suppliers?.find((s) => s.id === r.supplierId)?.name || `#${r.supplierId}`,
          },
          {
            key: "total",
            label: "Total",
            render: (r) => "Rp " + (r.totalAmount || 0).toLocaleString("id-ID"),
          },
          {
            key: "paid",
            label: "Terbayar",
            render: (r) => "Rp " + (r.paidAmount || 0).toLocaleString("id-ID"),
          },
        ]}
        onRestore={async (item) => {
          try {
            await invoke("unarchive_record", {
              table: "supplier_invoice_attachments",
              id: item.id,
            });
            loadArchived();
            load();
          } catch (e) {
            alert("Gagal: " + e);
          }
        }}
      />
    </div>
  );
}
