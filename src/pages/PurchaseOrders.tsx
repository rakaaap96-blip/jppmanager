import { invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";
import { useEffect, useState } from "react";
import { Plus, Trash2, X, Package, FileText, Upload, Archive } from "lucide-react";
import Modal from "../components/Modal";
import ArchiveModal from "../components/ArchiveModal";
import DataTable from "../components/DataTable";
import type { Column } from "../components/DataTable";
import type { PurchaseOrder, PurchaseOrderItem, Supplier, Part, SupplierInvoiceAttachment } from "../types";
import { useAuth } from "../hooks/useAuth";
import { useConfirm } from "../hooks/useConfirm";

const emptyForm = { supplier_id: 0, order_date: "", expected_date: "", notes: "" };

export default function PurchaseOrders() {
  const { admin } = useAuth();
  const [data, setData] = useState<PurchaseOrder[]>([]);
  const [suppliers, setSuppliers] = useState<Supplier[]>([]);
  const [parts, setParts] = useState<Part[]>([]);
  const [show, setShow] = useState(false);
  const [form, setForm] = useState(emptyForm);
  const [items, setItems] = useState<{ part_id: number; qty: number; price: number | string }[]>([]);
  const [selectedPO, setSelectedPO] = useState<PurchaseOrder | null>(null);
  const [poItems, setPoItems] = useState<PurchaseOrderItem[]>([]);
  const [invoiceMap, setInvoiceMap] = useState<Record<number, SupplierInvoiceAttachment>>({});
  const [showInvoicePreview, setShowInvoicePreview] = useState<string | null>(null);
  const [sel, setSel] = useState<Set<number>>(new Set());
  const [showArchive, setShowArchive] = useState(false);
  const [archived, setArchived] = useState<PurchaseOrder[]>([]);
  const confirm = useConfirm();

  const load = () => {
    invoke<PurchaseOrder[]>("get_purchase_orders").then(setData).catch(console.error);
    invoke<SupplierInvoiceAttachment[]>("get_supplier_invoices", {}).then((inv) => {
      const map: Record<number, SupplierInvoiceAttachment> = {};
      inv.forEach((i) => { if (i.po_id && i.is_active) map[i.po_id] = i; });
      setInvoiceMap(map);
    }).catch(console.error);
  };
  useEffect(() => { load(); invoke<Supplier[]>("get_suppliers").then(setSuppliers).catch(console.error); invoke<Part[]>("get_parts").then(setParts).catch(console.error); }, []);

  const openAdd = () => { setForm(emptyForm); setItems([]); setShow(true); };

  const save = async () => {
    try {
      const poId = await invoke<number>("add_purchase_order", { supplierId: form.supplier_id, orderDate: form.order_date, expectedDate: form.expected_date || null, notes: form.notes || null, adminId: admin?.id ?? null });
      for (const it of items) {
        await invoke("add_po_item", { poId, partId: it.part_id, qty: it.qty, price: +it.price || 0 });
      }
      setShow(false);
      setForm(emptyForm);
      setItems([]);
      load();
    } catch (e) { alert("Gagal menyimpan: " + e); }
  };

  const remove = async (id: number) => {
    if (!(await confirm({ message: "Hapus PO ini?" }))) return;
    try { await invoke("delete_purchase_order", { id }); load(); } catch (e) { alert("Gagal menghapus: " + e); }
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
    if (!(await confirm({ message: `Arsipkan ${sel.size} data PO?` }))) return;
    try {
      await invoke("archive_records", { table: "purchase_orders", ids: Array.from(sel) });
      setSel(new Set());
      load();
    } catch (e) { alert("Gagal mengarsip: " + e); }
  };

  const loadArchived = async () => {
    try {
      const r = await invoke<PurchaseOrder[]>("get_archived_purchase_orders");
      setArchived(r);
    } catch { setArchived([]); }
  };

  const canArchive = (r: PurchaseOrder) => r.status === "received";

  const updateStatus = async (id: number, status: string) => {
    try { await invoke("update_purchase_order", { id, status, adminId: admin?.id || null }); load(); } catch (e) { alert("Gagal: " + e); }
  };

  const [uploadPO, setUploadPO] = useState<{ poId: number; supplierId: number } | null>(null);
  const [uploadFile, setUploadFile] = useState("");
  const [uploadInvoiceDate, setUploadInvoiceDate] = useState("");

  const pickInvoiceFile = async () => {
    const result = await open({
      multiple: false,
      filters: [{ name: "Invoice", extensions: ["pdf", "jpg", "jpeg", "png"] }],
    });
    if (result) setUploadFile(result);
  };

  const handleUploadInvoice = async () => {
    if (!uploadPO || !uploadFile) return;
    try {
      await invoke("upload_supplier_invoice", {
        invoiceNumber: `PO#${uploadPO.poId}`,
        supplierId: uploadPO.supplierId,
        invoiceDate: uploadInvoiceDate || null,
        totalAmount: 0,
        sourcePath: uploadFile,
        poId: uploadPO.poId,
        expenseId: null,
        stockTransactionId: null,
        adminId: admin?.id || null,
      });
      setUploadPO(null);
      setUploadFile("");
      load();
    } catch (e) {
      alert("Gagal upload: " + e);
    }
  };

  const previewInvoice = async (inv: SupplierInvoiceAttachment) => {
    try {
      const dataUrl = await invoke<string>("get_supplier_invoice_file", { id: inv.id });
      setShowInvoicePreview(dataUrl);
    } catch (e) {
      alert("Gagal preview: " + e);
    }
  };

  const viewItems = async (po: PurchaseOrder) => {
    setSelectedPO(po);
    try {
      const its = await invoke<PurchaseOrderItem[]>("get_po_items", { poId: po.id });
      setPoItems(its);
    } catch (e) { alert("Gagal muat item: " + e); }
  };

  const addItem = () => {
    const last = items[items.length - 1];
    if (!items.length || (last && last.part_id)) {
      setItems([...items, { part_id: 0, qty: 1, price: "" }]);
    }
  };

  const updateItem = (i: number, field: string, val: number | string) => {
    const copy = [...items];
    (copy[i] as any)[field] = val;
    setItems(copy);
  };

  const removeItem = (i: number) => {
    setItems(items.filter((_, idx) => idx !== i));
  };

  const statusBadge = (s: string) => {
    const cls = s === "received" ? "badge-success" : s === "pending" ? "badge-warning" : "badge-info";
    return <span className={`badge ${cls}`}>{s}</span>;
  };

  const statusActions = (r: PurchaseOrder) => {
    if (r.approval_status === "rejected") {
      return <span className="badge badge-danger">PO Ditolak</span>;
    }
    if (r.approval_status !== "approved") {
      return <span className="badge badge-warning" title="Menunggu persetujuan owner">Menunggu Approval</span>;
    }

    if (r.status === "pending") {
      return <button className="btn btn-ghost btn-sm" style={{ color: "var(--primary)" }} onClick={() => updateStatus(r.id, "ordered")}>Order</button>;
    }
    if (r.status === "ordered") {
      return <button className="btn btn-ghost btn-sm" style={{ color: "var(--success)" }} onClick={() => updateStatus(r.id, "received")}>Tandai Terima</button>;
    }
    return <span className="badge badge-success">Selesai</span>;
  };

  const columns: Column<PurchaseOrder>[] = [
    {
      key: "check", label: "", sortable: false, searchable: false,
      render: (r) => (
        <input type="checkbox" checked={sel.has(r.id)} disabled={!canArchive(r)} title={!canArchive(r) ? "Belum Selesai" : ""} onChange={() => toggle(r.id)} />
      ),
    },
    { key: "id", label: "#", render: (r) => `#${r.id}` },
    { key: "supplier_id", label: "Supplier", render: (r) => suppliers.find((s) => s.id === r.supplier_id)?.name || `#${r.supplier_id}` },
    { key: "order_date", label: "Tgl Order" },
    { key: "expected_date", label: "Estimasi", render: (r) => r.expected_date || "—" },
    { key: "status", label: "Status", render: (r) => statusBadge(r.status) },
    {
      key: "invoice", label: "Invoice", sortable: false, searchable: false,
      render: (r) => {
        const inv = invoiceMap[r.id];
        return inv ? (
          <span className="badge badge-success" style={{ cursor: "pointer" }} onClick={() => previewInvoice(inv)}>
            <FileText size={12} /> {inv.invoice_number}
          </span>
        ) : (
          <span className="badge badge-danger">
            <button className="btn btn-ghost btn-sm" onClick={() => { setUploadPO({ poId: r.id, supplierId: r.supplier_id }); setUploadInvoiceDate(new Date().toISOString().slice(0, 10)); }} title="Upload Invoice"><Upload size={12} /></button> Belum Ada
          </span>
        );
      },
    },
    { key: "notes", label: "Catatan", render: (r) => r.notes || "—" },
    {
      key: "actions", label: "Aksi", sortable: false, searchable: false,
      render: (r) => (
        <div style={{ display: "flex", gap: 4, alignItems: "center" }}>
          <button className="btn btn-ghost btn-sm" onClick={() => viewItems(r)} title="Lihat Item"><Package size={14} /></button>
          {statusActions(r)}
          <button className="btn btn-ghost btn-sm" style={{ color: "var(--danger)" }} onClick={() => remove(r.id)}><Trash2 size={14} /></button>
        </div>
      ),
    },
  ];

  return (
    <div>
      <div className="card">
        <div className="card-header">
          <h3>Purchase Order</h3>
          <div style={{ display: "flex", gap: 8 }}>
            <button className="btn btn-outline" onClick={() => { setShowArchive(true); loadArchived(); }}>
              <Archive size={16} /> Tampilkan Arsip
            </button>
            <button className="btn btn-primary" disabled={sel.size === 0} onClick={archiveSelected}>
              Arsipkan {sel.size > 0 && `(${sel.size})`}
            </button>
            <button className="btn btn-primary" onClick={openAdd}><Plus size={16} /> Tambah PO</button>
          </div>
        </div>
        <DataTable columns={columns} data={data} exportFilename="purchase_orders" containerClass="compact-table" />
      </div>

      <Modal open={show} title="Tambah Purchase Order" onClose={() => setShow(false)}>
        <div className="form-row">
          <div className="form-group">
            <label>Supplier *</label>
            <select value={form.supplier_id} onChange={(e) => setForm({ ...form, supplier_id: +e.target.value })}>
              <option value={0}>— Pilih —</option>
              {suppliers.map((s) => <option key={s.id} value={s.id}>{s.name}</option>)}
            </select>
          </div>
          <div className="form-group">
            <label>Tanggal Order *</label>
            <input type="date" value={form.order_date} onChange={(e) => setForm({ ...form, order_date: e.target.value })} />
          </div>
        </div>
        <div className="form-row">
          <div className="form-group">
            <label>Estimasi Datang</label>
            <input type="date" value={form.expected_date} onChange={(e) => setForm({ ...form, expected_date: e.target.value })} />
          </div>
          <div className="form-group">
            <label>Catatan</label>
            <input value={form.notes} onChange={(e) => setForm({ ...form, notes: e.target.value })} placeholder="Catatan PO" />
          </div>
        </div>

        <div className="card" style={{ marginTop: 12 }}>
          <div className="card-header">
            <h3>Item Pesanan</h3>
            <button className="btn btn-ghost btn-sm" onClick={addItem}><Plus size={14} /> Tambah Item</button>
          </div>
          {items.length === 0 ? <div className="empty-state"><p>Belum ada item</p></div> : items.map((it, i) => (
            <div key={i} className="form-row" style={{ alignItems: "end", marginBottom: 8 }}>
              <div className="form-group" style={{ flex: 2 }}>
                <label>Part</label>
                <select value={it.part_id} onChange={(e) => updateItem(i, "part_id", +e.target.value)}>
                  <option value={0}>— Pilih —</option>
                  {parts.map((p) => <option key={p.id} value={p.id}>{p.name} ({p.sku || p.unit})</option>)}
                </select>
              </div>
              <div className="form-group" style={{ flex: 1 }}>
                <label>Qty</label>
                <input type="number" value={it.qty} onChange={(e) => updateItem(i, "qty", +e.target.value)} />
              </div>
              <div className="form-group" style={{ flex: 1 }}>
                <label>Harga</label>
                <input type="number" value={it.price} onChange={(e) => updateItem(i, "price", e.target.value)} />
              </div>
              <button className="btn btn-ghost btn-sm" style={{ color: "var(--danger)", marginBottom: 4 }} onClick={() => removeItem(i)}><X size={14} /></button>
            </div>
          ))}
        </div>

        <div className="modal-actions">
          <button className="btn btn-outline" onClick={() => setShow(false)}>Batal</button>
          <button className="btn btn-primary" onClick={save}>Tambah PO</button>
        </div>
      </Modal>

      <Modal open={uploadPO !== null} title="Upload Invoice untuk PO" onClose={() => { setUploadPO(null); setUploadFile(""); setUploadInvoiceDate(""); }}>
        <p>Upload invoice supplier untuk PO #{uploadPO?.poId}</p>
        <div className="form-group">
          <label>Tanggal Invoice</label>
          <input type="date" value={uploadInvoiceDate} onChange={(e) => setUploadInvoiceDate(e.target.value)} />
        </div>
        <div className="form-group">
          <label>File Invoice (PDF/JPG/PNG)</label>
          <div style={{ display: "flex", gap: 8 }}>
            <input value={uploadFile} readOnly placeholder="Pilih file..." style={{ flex: 1 }} />
            <button className="btn btn-outline" onClick={pickInvoiceFile}>Cari</button>
          </div>
        </div>
        <div className="modal-actions">
          <button className="btn btn-outline" onClick={() => { setUploadPO(null); setUploadFile(""); setUploadInvoiceDate(""); }}>Batal</button>
          <button className="btn btn-primary" onClick={handleUploadInvoice} disabled={!uploadFile}>Upload</button>
        </div>
      </Modal>

      <Modal open={showInvoicePreview !== null} title="Preview Invoice" onClose={() => setShowInvoicePreview(null)}>
        {showInvoicePreview?.startsWith("data:image/") ? (
          <img src={showInvoicePreview} alt="Invoice" style={{ maxWidth: "100%", maxHeight: "70vh" }} />
        ) : showInvoicePreview?.startsWith("data:application/pdf") ? (
          <iframe src={showInvoicePreview} style={{ width: "100%", height: "70vh", border: "none" }} title="PDF" />
        ) : (
          <p>Preview tidak tersedia</p>
        )}
      </Modal>

      <Modal open={!!selectedPO} title={`Item PO #${selectedPO?.id}`} onClose={() => setSelectedPO(null)}>
        {poItems.length === 0 ? <div className="empty-state"><p>Belum ada item</p></div> : (
          <table>
            <thead><tr><th>Part</th><th>Qty</th><th>Harga</th><th>Subtotal</th></tr></thead>
            <tbody>
              {poItems.map((it) => {
                const part = parts.find((p) => p.id === it.part_id);
                return (
                  <tr key={it.id}>
                    <td>{part?.name || `#${it.part_id}`}</td>
                    <td>{it.qty}</td>
                    <td>{"Rp " + new Intl.NumberFormat("id-ID").format(it.price)}</td>
                    <td>{"Rp " + new Intl.NumberFormat("id-ID").format(it.qty * it.price)}</td>
                  </tr>
                );
              })}
            </tbody>
          </table>
        )}
        <div className="modal-actions">
          <button className="btn btn-outline" onClick={() => setSelectedPO(null)}>Tutup</button>
        </div>
      </Modal>

      <ArchiveModal
        open={showArchive}
        title="Tampilkan Arsip — Purchase Order"
        onClose={() => setShowArchive(false)}
        archived={archived}
        columns={[
          { key: "id", label: "ID", render: (r: any) => `#${r.id}` },
          { key: "supplier", label: "Supplier", render: (r: any) => suppliers.find((s: any) => s.id === r.supplier_id)?.name || `#${r.supplier_id}` },
          { key: "status", label: "Status", render: (r: any) => statusBadge(r.status) },
        ]}
        onRestore={async (item) => { try { await invoke("unarchive_record", { table: "purchase_orders", id: item.id }); loadArchived(); load(); } catch (e) { alert("Gagal: " + e); } }}
      />
    </div>
  );
}
