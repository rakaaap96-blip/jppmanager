import { invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";
import { useEffect, useState } from "react";
import {
  Plus,
  Trash2,
  FileText,
  Upload,
  Archive,
  DollarSign,
  Image,
  CheckCircle,
} from "lucide-react";
import Modal from "../components/Modal";
import ArchiveModal from "../components/ArchiveModal";
import DataTable from "../components/DataTable";
import type { Column } from "../components/DataTable";
import type { Part, PurchaseOrder, PurchaseOrderItem, SupplierInvoiceAttachment } from "../types";
import { useAuth } from "../hooks/useAuth";
import { useConfirm } from "../hooks/useConfirm";

const emptyForm = { description: "", date: new Date().toISOString().slice(0, 10) };

const statusColors: Record<string, string> = {
  menunggu: "badge-warning",
  disetujui: "badge-info",
  proses_beli: "badge-primary",
  selesai: "badge-success",
};
const statusLabels: Record<string, string> = {
  menunggu: "Menunggu Persetujuan",
  disetujui: "Disetujui",
  proses_beli: "Sedang Membeli",
  selesai: "Selesai",
};

export default function PurchaseOrders() {
  const { admin } = useAuth();
  const [data, setData] = useState<PurchaseOrder[]>([]);
  const [parts, setParts] = useState<Part[]>([]);
  const [show, setShow] = useState(false);
  const [form, setForm] = useState(emptyForm);
  const [items, setItems] = useState<{ partId: number; itemName: string; qty: number }[]>([]);
  const [search, setSearch] = useState("");
  const [selPart, setSelPart] = useState<Part | null>(null);
  const [inputQty, setInputQty] = useState(1);
  const [showDropdown, setShowDropdown] = useState(false);
  const [sel, setSel] = useState<Set<number>>(new Set());
  const [showArchive, setShowArchive] = useState(false);
  const [archived, setArchived] = useState<PurchaseOrder[]>([]);
  const confirm = useConfirm();

  // Invoice
  const [invoiceMap, setInvoiceMap] = useState<Record<number, SupplierInvoiceAttachment>>({});
  const [showInvoicePreview, setShowInvoicePreview] = useState<string | null>(null);
  const [uploadInvoicePO, setUploadInvoicePO] = useState<number | null>(null);
  const [uploadFile, setUploadFile] = useState("");

  // Transfer proof
  const [showTfPreview, setShowTfPreview] = useState<string | null>(null);

  // Price Form
  const [showPriceForm, setShowPriceForm] = useState<PurchaseOrder | null>(null);
  const [priceStoreName, setPriceStoreName] = useState("");
  const [priceItems, setPriceItems] = useState<{ name: string; qty: number; price: string }[]>([]);

  // Detail modal
  const [showDetail, setShowDetail] = useState<PurchaseOrder | null>(null);
  const [detailItems, setDetailItems] = useState<PurchaseOrderItem[]>([]);

  const load = () => {
    invoke<PurchaseOrder[]>("get_purchase_orders").then(setData).catch(console.error);
    invoke<Part[]>("get_parts").then(setParts).catch(console.error);
    invoke<SupplierInvoiceAttachment[]>("get_supplier_invoices", {})
      .then((inv) => {
        const map: Record<number, SupplierInvoiceAttachment> = {};
        inv.forEach((i) => {
          if (i.poId && i.isActive) map[i.poId] = i;
        });
        setInvoiceMap(map);
      })
      .catch(console.error);
  };
  useEffect(() => {
    load();
  }, []);

  const openAdd = () => {
    setForm(emptyForm);
    setItems([]);
    setSearch("");
    setSelPart(null);
    setInputQty(1);
    setShow(true);
  };

  const save = async () => {
    if (items.length === 0) {
      alert("Minimal 1 barang");
      return;
    }
    try {
      const poId = await invoke<number>("add_purchase_order", {
        supplierId: 0,
        orderDate: form.date,
        expectedDate: null,
        notes: form.description || null,
        adminId: admin?.id ?? null,
      });
      for (const it of items) {
        await invoke("add_po_item", {
          poId,
          partId: it.partId,
          qty: it.qty,
          price: 0,
          itemName: it.itemName,
        });
      }
      setShow(false);
      setForm(emptyForm);
      setItems([]);
      setSearch("");
      setSelPart(null);
      setInputQty(1);
      load();
    } catch (e) {
      alert("Gagal: " + e);
    }
  };

  const remove = async (id: number) => {
    if (!(await confirm({ message: "Hapus pengajuan ini?" }))) return;
    try {
      await invoke("delete_purchase_order", { id });
      load();
    } catch (e) {
      alert("Gagal: " + e);
    }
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
    if (!(await confirm({ message: `Arsipkan ${sel.size} data?` }))) return;
    try {
      await invoke("archive_records", { table: "purchase_orders", ids: Array.from(sel) });
      setSel(new Set());
      load();
    } catch (e) {
      alert("Gagal: " + e);
    }
  };

  const loadArchived = async () => {
    try {
      setArchived(await invoke<PurchaseOrder[]>("get_archived_purchase_orders"));
    } catch {
      setArchived([]);
    }
  };

  const updateStatus = async (id: number, status: string) => {
    try {
      await invoke("update_purchase_order", { id, status, adminId: admin?.id || null });
      load();
    } catch (e) {
      alert("Gagal: " + e);
    }
  };

  // Invoice upload
  const pickInvoiceFile = async () => {
    const result = await open({
      multiple: false,
      filters: [{ name: "Faktur", extensions: ["pdf", "jpg", "jpeg", "png"] }],
    });
    if (result) setUploadFile(result);
  };

  const handleUploadInvoice = async () => {
    if (!uploadInvoicePO || !uploadFile) return;
    const po = data.find((d) => d.id === uploadInvoicePO);
    try {
      await invoke("upload_supplier_invoice", {
        invoiceNumber: `PO#${uploadInvoicePO}`,
        supplierId: po?.supplierId || 0,
        invoiceDate: null,
        totalAmount: 0,
        sourcePath: uploadFile,
        poId: uploadInvoicePO,
        expenseId: null,
        stockTransactionId: null,
        adminId: admin?.id || null,
      });
      setUploadInvoicePO(null);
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
      alert("Gagal: " + e);
    }
  };

  // Transfer proof
  const pickTfFile = async (poId: number) => {
    const result = await open({
      multiple: false,
      filters: [{ name: "Bukti TF", extensions: ["jpg", "jpeg", "png", "pdf"] }],
    });
    if (!result) return;
    try {
      await invoke("upload_transfer_proof", {
        poId,
        sourcePath: result,
        adminId: admin?.id || null,
      });
      load();
    } catch (e) {
      alert("Gagal: " + e);
    }
  };

  const previewTf = async (poId: number) => {
    try {
      const dataUrl = await invoke<string>("get_transfer_proof_file", { poId });
      setShowTfPreview(dataUrl);
    } catch (e) {
      alert("Gagal: " + e);
    }
  };

  // Price form
  const openPriceForm = async (po: PurchaseOrder) => {
    setShowPriceForm(po);
    setPriceStoreName(po.storeName || "");
    try {
      const its = await invoke<PurchaseOrderItem[]>("get_po_items", { poId: po.id });
      setPriceItems(
        its.map((it) => ({ name: it.itemName || "", qty: it.qty, price: String(it.price || "") })),
      );
    } catch {
      setPriceItems([]);
    }
  };

  const updatePriceItem = (
    i: number,
    field: keyof (typeof priceItems)[number],
    val: string | number,
  ) => {
    const copy = [...priceItems];
    copy[i] = { ...copy[i], [field]: val };
    setPriceItems(copy);
  };

  const savePrices = async () => {
    if (!showPriceForm) return;
    if (!priceStoreName.trim()) {
      alert("Isi nama toko");
      return;
    }
    try {
      await invoke("update_po_store", {
        id: showPriceForm.id,
        storeName: priceStoreName.trim(),
        adminId: admin?.id || null,
      });
      const its = await invoke<PurchaseOrderItem[]>("get_po_items", { poId: showPriceForm.id });
      for (const o of its) {
        await invoke("delete_po_item", { id: o.id });
      }
      for (const it of priceItems) {
        if (!it.name.trim() || +it.qty <= 0) continue;
        await invoke("add_po_item", {
          poId: showPriceForm.id,
          partId: 0,
          qty: +it.qty,
          price: +it.price || 0,
          itemName: it.name.trim(),
        });
      }
      setShowPriceForm(null);
      setPriceItems([]);
      setPriceStoreName("");
      load();
    } catch (e) {
      alert("Gagal: " + e);
    }
  };

  // Detail
  const openDetail = async (po: PurchaseOrder) => {
    setShowDetail(po);
    try {
      const its = await invoke<PurchaseOrderItem[]>("get_po_items", { poId: po.id });
      setDetailItems(its);
    } catch {
      setDetailItems([]);
    }
  };

  // Actions renderer
  const renderActions = (r: PurchaseOrder) => {
    if (r.status === "ditolak") {
      return <span className="badge badge-danger">Ditolak</span>;
    }
    if (r.approvalStatus === "ditolak") {
      return <span className="badge badge-danger">Ditolak</span>;
    }
    if (r.approvalStatus !== "disetujui" && r.status === "menunggu") {
      return <span className="badge badge-warning">Menunggu Approval</span>;
    }
    if (r.status === "menunggu" || r.status === "disetujui") {
      return (
        <button
          className="btn btn-ghost btn-sm"
          style={{ color: "var(--primary)" }}
          onClick={() => updateStatus(r.id, "proses_beli")}
        >
          Beli
        </button>
      );
    }
    if (r.status === "proses_beli" || r.status === "disetujui") {
      const inv = invoiceMap[r.id];
      return (
        <div style={{ display: "flex", gap: 4, flexWrap: "wrap" }}>
          <button
            className="btn btn-ghost btn-sm"
            style={{ color: "var(--accent)" }}
            onClick={() => {
              setUploadInvoicePO(r.id);
              setUploadFile("");
            }}
          >
            <Upload size={12} /> Faktur
          </button>
          <button
            className="btn btn-ghost btn-sm"
            style={{ color: "var(--primary)" }}
            onClick={() => pickTfFile(r.id)}
          >
            <Image size={12} /> Bukti TF
          </button>
          <button
            className="btn btn-ghost btn-sm"
            style={{ color: "var(--info)" }}
            onClick={() => openPriceForm(r)}
          >
            <DollarSign size={12} /> Harga
          </button>
          {inv && (
            <button
              className="btn btn-ghost btn-sm"
              style={{ color: "var(--success)" }}
              onClick={() => updateStatus(r.id, "selesai")}
            >
              <CheckCircle size={12} /> Selesai
            </button>
          )}
        </div>
      );
    }
    if (r.status === "selesai") {
      return (
        <button
          className="btn btn-ghost btn-sm"
          style={{ color: "var(--info)" }}
          onClick={() => openDetail(r)}
        >
          <FileText size={12} /> Detail
        </button>
      );
    }
    return null;
  };

  const columns: Column<PurchaseOrder>[] = [
    {
      key: "check",
      label: "",
      sortable: false,
      searchable: false,
      render: (r) => (
        <input
          type="checkbox"
          checked={sel.has(r.id)}
          disabled={r.status !== "selesai"}
          onChange={() => toggle(r.id)}
        />
      ),
    },
    { key: "id", label: "ID", render: (r) => `#${r.id}` },
    { key: "itemName", label: "Barang", render: (r) => r.itemName || "—" },
    { key: "qty", label: "Qty", render: (r) => r.totalQty ?? "—" },
    { key: "notes", label: "Keterangan", render: (r) => r.notes || "—" },
    { key: "orderDate", label: "Tgl" },
    { key: "storeName", label: "Toko", render: (r) => r.storeName || "—" },
    {
      key: "status",
      label: "Status",
      render: (r) => (
        <span className={`badge ${statusColors[r.status] || "badge-info"}`}>
          {statusLabels[r.status] || r.status}
        </span>
      ),
    },
    {
      key: "actions",
      label: "Aksi",
      sortable: false,
      searchable: false,
      render: (r) => (
        <div style={{ display: "flex", gap: 4, alignItems: "center" }}>
          {renderActions(r)}
          <button
            className="btn btn-ghost btn-sm"
            style={{ color: "var(--danger)" }}
            onClick={() => remove(r.id)}
          >
            <Trash2 size={14} />
          </button>
        </div>
      ),
    },
  ];

  const fmt = (n: number) => "Rp " + new Intl.NumberFormat("id-ID").format(n);

  return (
    <div>
      <div className="card">
        <div className="card-header">
          <h3>Purchase Order & Invoice</h3>
          <div style={{ display: "flex", gap: 8 }}>
            <button
              className="btn btn-outline"
              onClick={() => {
                setShowArchive(true);
                loadArchived();
              }}
            >
              <Archive size={16} /> Arsip
            </button>
            <button className="btn btn-primary" disabled={sel.size === 0} onClick={archiveSelected}>
              Arsipkan {sel.size > 0 && `(${sel.size})`}
            </button>
            <button className="btn btn-primary" onClick={openAdd}>
              <Plus size={16} /> Ajukan
            </button>
          </div>
        </div>
        <DataTable
          columns={columns}
          data={data}
          exportFilename="purchase_orders"
          containerClass="compact-table"
        />
      </div>

      {/* Create Form */}
      <Modal
        open={show}
        title="Pengajuan Pembelian"
        onClose={() => {
          setShow(false);
          setShowDropdown(false);
        }}
      >
        <div style={{ display: "flex", gap: 8, alignItems: "flex-end", marginBottom: 12 }}>
          <div className="form-group" style={{ flex: 1, position: "relative", marginBottom: 0 }}>
            <label>Nama Barang</label>
            <input
              value={selPart ? `${selPart.name} (${selPart.sku || "—"})` : search}
              onChange={(e) => {
                setSearch(e.target.value);
                setSelPart(null);
                setShowDropdown(true);
              }}
              onFocus={() => {
                if (search && !selPart) setShowDropdown(true);
              }}
              onBlur={() => setTimeout(() => setShowDropdown(false), 200)}
              placeholder="Cari barang..."
            />
            {showDropdown && !selPart && search && (
              <div
                style={{
                  position: "absolute",
                  top: "100%",
                  left: 0,
                  right: 0,
                  maxHeight: 200,
                  overflowY: "auto",
                  background: "var(--bg-card)",
                  border: "1px solid var(--border)",
                  borderRadius: 4,
                  boxShadow: "0 4px 12px rgba(0,0,0,0.15)",
                  zIndex: 100,
                }}
              >
                {parts
                  .filter((p) => p.name.toLowerCase().includes(search.toLowerCase()))
                  .slice(0, 50)
                  .map((p) => (
                    <div
                      key={p.id}
                      style={{
                        padding: "8px 10px",
                        cursor: "pointer",
                        borderBottom: "1px solid var(--border)",
                        display: "flex",
                        justifyContent: "space-between",
                        alignItems: "center",
                      }}
                      onMouseDown={() => {
                        setSelPart(p);
                        setSearch("");
                        setShowDropdown(false);
                        setInputQty(1);
                      }}
                    >
                      <span>{p.name}</span>
                      <span style={{ color: "var(--text-muted)", fontSize: "0.85em" }}>
                        {p.sku || "—"}
                      </span>
                    </div>
                  ))}
                {parts.filter((p) => p.name.toLowerCase().includes(search.toLowerCase())).length ===
                  0 && (
                  <div style={{ padding: 10, color: "var(--text-muted)" }}>
                    Barang tidak ditemukan
                  </div>
                )}
              </div>
            )}
          </div>
          <div className="form-group" style={{ width: 100, marginBottom: 0 }}>
            <label>Qty</label>
            <input
              type="number"
              value={inputQty}
              onChange={(e) => setInputQty(+e.target.value || 1)}
              min={1}
            />
          </div>
          <button
            className="btn btn-primary"
            style={{ marginBottom: 1, whiteSpace: "nowrap" }}
            disabled={!selPart}
            onClick={() => {
              if (!selPart) return;
              setItems([...items, { partId: selPart.id, itemName: selPart.name, qty: inputQty }]);
              setSelPart(null);
              setInputQty(1);
              setSearch("");
            }}
          >
            + Tambah
          </button>
        </div>

        {items.length > 0 && (
          <div className="card" style={{ marginBottom: 12 }}>
            <table style={{ width: "100%" }}>
              <thead>
                <tr>
                  <th>Barang</th>
                  <th>Qty</th>
                  <th></th>
                </tr>
              </thead>
              <tbody>
                {items.map((it, i) => (
                  <tr key={i}>
                    <td>{it.itemName}</td>
                    <td>{it.qty}</td>
                    <td>
                      <button
                        className="btn btn-ghost btn-sm"
                        style={{ color: "var(--danger)" }}
                        onClick={() => setItems(items.filter((_, j) => j !== i))}
                      >
                        ×
                      </button>
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        )}

        <div className="form-row">
          <div className="form-group">
            <label>Tanggal</label>
            <input
              type="date"
              value={form.date}
              onChange={(e) => setForm({ ...form, date: e.target.value })}
            />
          </div>
        </div>
        <div className="form-group">
          <label>Keterangan</label>
          <textarea
            value={form.description}
            onChange={(e) => setForm({ ...form, description: e.target.value })}
            placeholder="Alasan pembelian, dll"
            rows={3}
          />
        </div>
        <div className="modal-actions">
          <button className="btn btn-outline" onClick={() => setShow(false)}>
            Batal
          </button>
          <button className="btn btn-primary" onClick={save} disabled={items.length === 0}>
            Ajukan ({items.length} item)
          </button>
        </div>
      </Modal>

      {/* Upload Invoice */}
      <Modal
        open={uploadInvoicePO !== null}
        title="Upload Faktur Pembelian"
        onClose={() => {
          setUploadInvoicePO(null);
          setUploadFile("");
        }}
      >
        <p>Upload foto/scan faktur dari toko</p>
        <div className="form-group">
          <label>File Faktur (PDF/JPG/PNG)</label>
          <div style={{ display: "flex", gap: 8 }}>
            <input value={uploadFile} readOnly placeholder="Pilih file..." style={{ flex: 1 }} />
            <button className="btn btn-outline" onClick={pickInvoiceFile}>
              Cari
            </button>
          </div>
        </div>
        <div className="modal-actions">
          <button
            className="btn btn-outline"
            onClick={() => {
              setUploadInvoicePO(null);
              setUploadFile("");
            }}
          >
            Batal
          </button>
          <button className="btn btn-primary" onClick={handleUploadInvoice} disabled={!uploadFile}>
            Upload
          </button>
        </div>
      </Modal>

      {/* Price Form */}
      <Modal
        open={showPriceForm !== null}
        title={`Isi Harga & Toko - PO #${showPriceForm?.id}`}
        onClose={() => {
          setShowPriceForm(null);
          setPriceItems([]);
          setPriceStoreName("");
        }}
      >
        <div className="form-group">
          <label>Nama Toko *</label>
          <input
            value={priceStoreName}
            onChange={(e) => setPriceStoreName(e.target.value)}
            placeholder="Contoh: Toko Sinar Jaya"
          />
        </div>
        <div className="card" style={{ marginTop: 12 }}>
          <div className="card-header">
            <h3>Item</h3>
          </div>
          {priceItems.length === 0 ? (
            <div className="empty-state">
              <p>Tidak ada item</p>
            </div>
          ) : (
            <table style={{ width: "100%" }}>
              <thead>
                <tr>
                  <th>Nama Barang</th>
                  <th>Qty</th>
                  <th>Harga Satuan</th>
                </tr>
              </thead>
              <tbody>
                {priceItems.map((it, i) => (
                  <tr key={i}>
                    <td>{it.name}</td>
                    <td>{it.qty}</td>
                    <td>
                      <input
                        type="number"
                        min={0}
                        value={it.price}
                        onChange={(e) => updatePriceItem(i, "price", e.target.value)}
                        placeholder="0"
                        style={{ width: 120 }}
                      />
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          )}
        </div>
        <div className="modal-actions">
          <button
            className="btn btn-outline"
            onClick={() => {
              setShowPriceForm(null);
              setPriceItems([]);
              setPriceStoreName("");
            }}
          >
            Batal
          </button>
          <button className="btn btn-primary" onClick={savePrices}>
            Simpan
          </button>
        </div>
      </Modal>

      {/* Detail Modal */}
      <Modal
        open={showDetail !== null}
        title={`Detail PO #${showDetail?.id}`}
        onClose={() => setShowDetail(null)}
      >
        {showDetail && (
          <>
            <div style={{ marginBottom: 12 }}>
              <p>
                <strong>Toko:</strong> {showDetail.storeName || "—"}
              </p>
              <p>
                <strong>Tanggal:</strong> {showDetail.orderDate?.slice(0, 10) || "—"}
              </p>
              <p>
                <strong>Status:</strong>{" "}
                <span className={`badge ${statusColors[showDetail.status]}`}>
                  {statusLabels[showDetail.status]}
                </span>
              </p>
            </div>
            {detailItems.length > 0 ? (
              <table style={{ width: "100%" }}>
                <thead>
                  <tr>
                    <th>Barang</th>
                    <th>Qty</th>
                    <th>Harga</th>
                    <th>Subtotal</th>
                  </tr>
                </thead>
                <tbody>
                  {detailItems.map((it) => (
                    <tr key={it.id}>
                      <td>{it.itemName || `#${it.partId}`}</td>
                      <td>{it.qty}</td>
                      <td>{fmt(it.price)}</td>
                      <td>{fmt(it.qty * it.price)}</td>
                    </tr>
                  ))}
                </tbody>
              </table>
            ) : (
              <p>Tidak ada item</p>
            )}
            <div style={{ display: "flex", gap: 8, marginTop: 16 }}>
              {invoiceMap[showDetail.id] && (
                <button
                  className="btn btn-outline"
                  onClick={() => previewInvoice(invoiceMap[showDetail.id])}
                >
                  <FileText size={14} /> Lihat Faktur
                </button>
              )}
              {showDetail.transferProofPath && (
                <button className="btn btn-outline" onClick={() => previewTf(showDetail.id)}>
                  <Image size={14} /> Lihat Bukti TF
                </button>
              )}
            </div>
            <div className="modal-actions">
              <button className="btn btn-outline" onClick={() => setShowDetail(null)}>
                Tutup
              </button>
            </div>
          </>
        )}
      </Modal>

      {/* Preview Invoice */}
      <Modal
        open={showInvoicePreview !== null}
        title="Faktur"
        onClose={() => setShowInvoicePreview(null)}
      >
        {showInvoicePreview?.startsWith("data:image/") ? (
          <img
            src={showInvoicePreview}
            alt="Faktur"
            style={{ maxWidth: "100%", maxHeight: "70vh" }}
          />
        ) : showInvoicePreview?.startsWith("data:application/pdf") ? (
          <iframe
            src={showInvoicePreview}
            style={{ width: "100%", height: "70vh", border: "none" }}
            title="PDF"
          />
        ) : (
          <p>Preview tidak tersedia</p>
        )}
      </Modal>

      {/* Preview TF */}
      <Modal
        open={showTfPreview !== null}
        title="Bukti Transfer"
        onClose={() => setShowTfPreview(null)}
      >
        {showTfPreview?.startsWith("data:image/") ? (
          <img src={showTfPreview} alt="Bukti TF" style={{ maxWidth: "100%", maxHeight: "70vh" }} />
        ) : (
          <p>Preview tidak tersedia</p>
        )}
      </Modal>

      <ArchiveModal
        open={showArchive}
        title="Arsip — Purchase Order"
        onClose={() => setShowArchive(false)}
        archived={archived}
        columns={[
          { key: "id", label: "ID", render: (r) => `#${r.id}` },
          { key: "notes", label: "Keterangan", render: (r) => r.notes || "—" },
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
            await invoke("unarchive_record", { table: "purchase_orders", id: item.id });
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
