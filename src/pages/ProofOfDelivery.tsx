import { useState, useEffect, useCallback } from "react";
import { invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";
import { Plus, Trash2, Upload, Eye, Archive } from "lucide-react";
import { toast } from "sonner";
import { useAuth } from "../hooks/useAuth";
import { useConfirm } from "../hooks/useConfirm";
import { ProofOfDelivery, PodPhoto, Client, Invoice } from "../types";
import DataTable, { Column } from "../components/DataTable";
import Modal from "../components/Modal";
import ArchiveModal from "../components/ArchiveModal";

const statusColors: Record<string, string> = {
  with_driver: "badge-warning",
  received: "badge-success",
};
const statusLabels: Record<string, string> = { with_driver: "Dengan Driver", received: "Diterima" };

export default function ProofOfDeliveryPage() {
  const { admin } = useAuth();
  const [pods, setPods] = useState<ProofOfDelivery[]>([]);
  const [clients, setClients] = useState<Client[]>([]);
  const [invoices, setInvoices] = useState<Invoice[]>([]);
  const [showForm, setShowForm] = useState(false);
  const [showPhotoModal, setShowPhotoModal] = useState<number | null>(null);
  const [photos, setPhotos] = useState<PodPhoto[]>([]);
  const [preview, setPreview] = useState<{ src: string; title: string; fileName?: string } | null>(null);
  const [clientId, setClientId] = useState(0);
  const [invoiceId, setInvoiceId] = useState(0);
  const [driverName, setDriverName] = useState("");
  const [totalOrders, setTotalOrders] = useState("");
  const [notes, setNotes] = useState("");
  const [sel, setSel] = useState<Set<number>>(new Set());
  const [showArchive, setShowArchive] = useState(false);
  const [archived, setArchived] = useState<ProofOfDelivery[]>([]);
  const confirm = useConfirm();
  const emptyForm = () => {
    setClientId(0);
    setInvoiceId(0);
    setDriverName("");
    setTotalOrders("");
    setNotes("");
  };

  const loadPods = useCallback(() => {
    invoke<ProofOfDelivery[]>("get_proof_of_deliveries").then(setPods).catch(console.error);
  }, []);

  useEffect(() => {
    loadPods();
    invoke<Client[]>("get_clients").then(setClients).catch(console.error);
    invoke<Invoice[]>("get_invoices").then(setInvoices).catch(console.error);
  }, [loadPods]);

  const filteredInvoices = invoices.filter((i) => !clientId || i.clientId === clientId);

  async function handleAdd() {
    if (!clientId || !totalOrders) {
      alert("Pilih klien dan isi jumlah DO");
      return;
    }
    if (Number(totalOrders) <= 0) {
      alert("Jumlah DO harus lebih dari 0");
      return;
    }
    try {
      await invoke("add_proof_of_delivery", {
        adminId: admin?.id ?? null,
        clientId,
        invoiceId: invoiceId || null,
        driverName: driverName || null,
        totalOrders: Number(totalOrders),
        notes: notes || null,
      });
      setShowForm(false);
      emptyForm();
      loadPods();
    } catch (e) {
      alert("Gagal: " + e);
    }
  }

  async function handleDelete(id: number) {
    if (!(await confirm({ message: "Hapus POD ini?" }))) return;
    try {
      await invoke("delete_proof_of_delivery", { adminId: admin?.id ?? null, id });
      loadPods();
    } catch (e) {
      alert("Gagal: " + e);
    }
  }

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
    if (!(await confirm({ message: `Arsipkan ${sel.size} data POD?` }))) return;
    try {
      await invoke("archive_records", { table: "proof_of_deliveries", ids: Array.from(sel) });
      setSel(new Set());
      loadPods();
    } catch (e) {
      alert("Gagal mengarsip: " + e);
    }
  };

  const loadArchived = async () => {
    try {
      const r = await invoke<ProofOfDelivery[]>("get_archived_proof_of_deliveries");
      setArchived(r);
    } catch {
      setArchived([]);
    }
  };

  const canArchive = (r: ProofOfDelivery) => r.status === "received";

  async function handleUploadPhoto(podId: number, maxFiles: number) {
    if (photos.length >= maxFiles) {
      toast.error(`Maksimal ${maxFiles} file (sesuai jumlah DO)`);
      return;
    }
    const selected = await open({
      multiple: false,
      filters: [{ name: "Gambar/PDF", extensions: ["jpg", "jpeg", "png", "pdf"] }],
    });
    if (!selected) return;
    try {
      await invoke("upload_pod_photo", { adminId: admin?.id ?? null, podId, sourcePath: selected });
      loadPods();
      if (showPhotoModal === podId) loadPhotos(podId);
    } catch (e) {
      alert("Gagal upload: " + e);
    }
  }

  async function viewPhoto(photoId: number) {
    try {
      const src = await invoke<string>("get_pod_photo_file", { id: photoId });
      if (!src || src.length < 50) {
        toast.error("File foto tidak ditemukan atau rusak");
        return;
      }
      const photo = photos.find((p) => p.id === photoId);
      setPreview({ src, title: "Preview File", fileName: photo?.fileName });
    } catch {
      toast.error("Gagal memuat foto: File tidak ditemukan");
    }
  }

  async function loadPhotos(podId: number) {
    try {
      const p = await invoke<PodPhoto[]>("get_pod_photos", { podId });
      setPhotos(p);
    } catch {
      setPhotos([]);
    }
  }

  function openPhotoModal(podId: number) {
    setShowPhotoModal(podId);
    loadPhotos(podId);
  }

  const columns: Column<ProofOfDelivery>[] = [
    {
      key: "check",
      label: "",
      sortable: false,
      searchable: false,
      render: (r) => (
        <input
          type="checkbox"
          checked={sel.has(r.id)}
          disabled={!canArchive(r)}
          title={!canArchive(r) ? "Belum Diterima" : ""}
          onChange={() => toggle(r.id)}
        />
      ),
    },
    { key: "id", label: "ID", render: (r) => `#${r.id}` },
    { key: "clientName", label: "Klien", render: (r) => r.clientName },
    { key: "invoice_number", label: "Inv", render: (r) => r.invoiceNumber || "—" },
    { key: "driver_name", label: "Driver", render: (r) => r.driverName || "—" },
    { key: "totalOrders", label: "DO", render: (r) => r.totalOrders },
    {
      key: "status",
      label: "Sts",
      render: (r) => (
        <span className={`badge ${statusColors[r.status] || "badge-info"}`}>
          {statusLabels[r.status] || r.status}
        </span>
      ),
    },
    { key: "created_at", label: "Tgl", render: (r) => r.createdAt?.slice(5, 10) || "—" },
    {
      key: "actions",
      label: "Aksi",
      sortable: false,
      searchable: false,
      render: (r) => (
        <div style={{ display: "flex", gap: 2 }}>
          <button
            className="btn btn-ghost btn-sm"
            onClick={() => handleUploadPhoto(r.id, r.totalOrders)}
            title="Upload"
          >
            <Upload size={12} />
          </button>
          <button
            className="btn btn-ghost btn-sm"
            onClick={() => openPhotoModal(r.id)}
            title="Lihat"
          >
            <Eye size={12} />
          </button>
          <button
            className="btn btn-ghost btn-sm"
            style={{ color: "var(--danger)" }}
            onClick={() => handleDelete(r.id)}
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
          <h3>Proof of Delivery</h3>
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
              onClick={() => {
                setShowForm(true);
                emptyForm();
              }}
            >
              <Plus size={16} /> Tambah POD
            </button>
          </div>
        </div>
        <DataTable columns={columns} data={pods} exportFilename="proof_of_delivery" containerClass="compact-table" />
      </div>

      <Modal open={showForm} title="Tambah POD" onClose={() => setShowForm(false)}>
        <div className="form-group">
          <label>Klien *</label>
          <select
            value={clientId}
            onChange={(e) => {
              setClientId(+e.target.value);
              setInvoiceId(0);
            }}
          >
            <option value={0}>— Pilih —</option>
            {clients.map((c) => (
              <option key={c.id} value={c.id}>
                {c.name}
              </option>
            ))}
          </select>
        </div>
        {clientId ? (
          <div className="form-group">
            <label>Invoice</label>
            <select value={invoiceId} onChange={(e) => setInvoiceId(+e.target.value)}>
              <option value={0}>— Tidak ada —</option>
              {filteredInvoices.map((inv) => (
                <option key={inv.id} value={inv.id}>
                  #{inv.id} — Rp{inv.total.toLocaleString()}
                </option>
              ))}
            </select>
          </div>
        ) : null}
        <div className="form-group">
          <label>Nama Driver</label>
          <input
            value={driverName}
            onChange={(e) => setDriverName(e.target.value)}
            placeholder="Suprapto"
          />
        </div>
        <div className="form-group">
          <label>Jumlah Delivery Order *</label>
          <input
            type="number"
            value={totalOrders}
            onChange={(e) => setTotalOrders(e.target.value)}
            placeholder="0"
          />
        </div>
        <div className="form-group">
          <label>Catatan</label>
          <textarea value={notes} onChange={(e) => setNotes(e.target.value)} />
        </div>
        <div className="modal-actions">
          <button className="btn btn-outline" onClick={() => setShowForm(false)}>
            Batal
          </button>
          <button className="btn btn-primary" onClick={handleAdd}>
            Simpan
          </button>
        </div>
      </Modal>

      <Modal
        open={showPhotoModal !== null}
        title="Foto Delivery Order"
        onClose={() => setShowPhotoModal(null)}
      >
        {(() => {
          const pod = pods.find((p) => p.id === showPhotoModal);
          const max = pod?.totalOrders ?? 0;
          return max > 0 ? (
            <div style={{ fontSize: 13, color: "var(--text-muted)", marginBottom: 16 }}>
              {photos.length}/{max} file
            </div>
          ) : null;
        })()}
        {photos.length === 0 ? (
          <p style={{ color: "var(--text-muted)", textAlign: "center", padding: "20px 0" }}>
            Belum ada foto.
          </p>
        ) : (
          <div className="table-wrapper compact-table" style={{ marginBottom: 0 }}>
            <table>
              <thead>
                <tr>
                  <th>Nama File</th>
                  <th>Tanggal</th>
                  <th style={{ width: 60 }}>Aksi</th>
                </tr>
              </thead>
              <tbody>
                {photos.map((p) => (
                  <tr key={p.id}>
                    <td
                    style={{ wordBreak: "break-all", fontSize: 13, cursor: "pointer", color: "var(--primary)" }}
                    onClick={() => viewPhoto(p.id)}
                    title="Klik untuk preview"
                  >
                    {p.fileName}
                  </td>
                    <td style={{ fontSize: 13, color: "var(--text-muted)" }}>{p.uploadDate}</td>
                    <td>
                      <button
                        className="btn btn-ghost btn-sm"
                        onClick={() => viewPhoto(p.id)}
                        title="Lihat"
                      >
                        <Eye size={14} />
                      </button>
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        )}
      </Modal>

      <Modal open={!!preview} title={preview?.title || ""} onClose={() => setPreview(null)}>
        {preview?.fileName && (
          <div style={{ fontSize: 13, color: "var(--text-muted)", marginBottom: 8 }}>
            {preview.fileName}
          </div>
        )}
        {preview?.src.startsWith("data:image/") ? (
          <div style={{ textAlign: "center" }}>
            <img src={preview.src} alt="Dokumen" style={{ maxWidth: "100%", maxHeight: "75vh", borderRadius: 8 }} />
          </div>
        ) : preview?.src.startsWith("data:application/pdf") ? (
          <iframe src={preview.src} style={{ width: "100%", height: "75vh", borderRadius: 8 }} title="PDF" />
        ) : (
          <div className="empty-state" style={{ padding: 40 }}>
            <p>Format file tidak didukung untuk preview langsung.</p>
          </div>
        )}
      </Modal>

      <ArchiveModal
        open={showArchive}
        title="Tampilkan Arsip — Proof of Delivery"
        onClose={() => setShowArchive(false)}
        archived={archived}
        columns={[
          { key: "id", label: "ID", render: (r) => `#${r.id}` },
          { key: "client", label: "Klien", render: (r) => r.clientName },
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
            await invoke("unarchive_record", { table: "proof_of_deliveries", id: item.id });
            loadArchived();
            loadPods();
          } catch (e) {
            alert("Gagal: " + e);
          }
        }}
      />
    </div>
  );
}
