import { invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";
import { useEffect, useState } from "react";
import { Plus, Pencil, Trash2, Upload } from "lucide-react";
import Modal from "../components/Modal";
import DataTable from "../components/DataTable";
import type { Column } from "../components/DataTable";
import type { Vehicle } from "../types";
import { useConfirm } from "../hooks/useConfirm";

const emptyForm = {
  plate: "",
  brand: "",
  model: "",
  year: "",
  stnk_expiry: "",
  kir_expiry: "",
  notes: "",
};

export default function Vehicles() {
  const [data, setData] = useState<Vehicle[]>([]);
  const [show, setShow] = useState(false);
  const [edit, setEdit] = useState<Vehicle | null>(null);
  const [form, setForm] = useState(emptyForm);
  const confirm = useConfirm();

  const load = () => {
    invoke<Vehicle[]>("get_vehicles").then(setData).catch(console.error);
  };
  useEffect(load, []);

  const openAdd = () => {
    setEdit(null);
    setForm(emptyForm);
    setShow(true);
  };
  const openEdit = (v: Vehicle) => {
    setEdit(v);
    setForm({
      plate: v.plate,
      brand: v.brand || "",
      model: v.model || "",
      year: v.year?.toString() || "",
      stnk_expiry: v.stnkExpiry || "",
      kir_expiry: v.kirExpiry || "",
      notes: v.notes || "",
    });
    setShow(true);
  };

  const save = async () => {
    try {
      if (edit) {
        await invoke("update_vehicle", {
          id: edit.id,
          plate: form.plate,
          brand: form.brand || null,
          model: form.model || null,
          year: form.year ? +form.year : null,
          stnkExpiry: form.stnk_expiry || null,
          kirExpiry: form.kir_expiry || null,
          notes: form.notes || null,
        });
      } else {
        await invoke("add_vehicle", {
          plate: form.plate,
          brand: form.brand || null,
          model: form.model || null,
          year: form.year ? +form.year : null,
          stnkExpiry: form.stnk_expiry || null,
          kirExpiry: form.kir_expiry || null,
          notes: form.notes || null,
        });
      }
      setShow(false);
      setForm(emptyForm);
      load();
    } catch (e) {
      alert("Gagal menyimpan: " + e);
    }
  };

  const remove = async (id: number) => {
    if (!(await confirm({ message: "Hapus kendaraan ini?" }))) return;
    try {
      await invoke("delete_vehicle", { id });
      load();
    } catch (e) {
      alert("Gagal menghapus: " + e);
    }
  };

  const [preview, setPreview] = useState<{ src: string; title: string } | null>(null);

  const uploadDoc = async (vehicleId: number, docType: "stnk" | "kir") => {
    const result = await open({
      multiple: false,
      filters: [{ name: "Gambar/PDF", extensions: ["jpg", "jpeg", "png", "pdf"] }],
    });
    if (!result) return;
    try {
      await invoke("upload_vehicle_document", { vehicleId, docType, sourcePath: result });
      load();
    } catch (e) {
      alert("Gagal upload: " + e);
    }
  };

  const viewDoc = async (vehicleId: number, docType: "stnk" | "kir") => {
    try {
      const src = await invoke<string>("get_vehicle_document_file", { vehicleId, docType });
      setPreview({ src, title: docType.toUpperCase() });
    } catch (e) {
      alert("Gagal memuat dokumen: " + e);
    }
  };

  const columns: Column<Vehicle>[] = [
    { key: "plate", label: "Plat" },
    { key: "brand", label: "Merek", render: (r) => r.brand || "—" },
    { key: "model", label: "Model", render: (r) => r.model || "—" },
    { key: "year", label: "Thn", render: (r) => r.year?.toString() || "—" },
    { key: "stnkExpiry", label: "STNK Mati", render: (r) => (r.stnkExpiry ? r.stnkExpiry : "—") },
    { key: "kirExpiry", label: "KIR Mati", render: (r) => (r.kirExpiry ? r.kirExpiry : "—") },
    {
      key: "stnk_path",
      label: "STNK",
      render: (r) =>
        r.stnkPath ? (
          <button className="btn btn-ghost btn-sm" onClick={() => viewDoc(r.id, "stnk")}>
            <span className="badge badge-success">Ada</span>
          </button>
        ) : (
          <span className="badge badge-danger">—</span>
        ),
    },
    {
      key: "kir_path",
      label: "KIR",
      render: (r) =>
        r.kirPath ? (
          <button className="btn btn-ghost btn-sm" onClick={() => viewDoc(r.id, "kir")}>
            <span className="badge badge-success">Ada</span>
          </button>
        ) : (
          <span className="badge badge-danger">—</span>
        ),
    },
    { key: "notes", label: "Catatan", render: (r) => r.notes || "—" },
    {
      key: "actions",
      label: "Aksi",
      sortable: false,
      searchable: false,
      render: (r) => (
        <div style={{ display: "flex", gap: 2 }}>
          <button
            className="btn btn-ghost btn-sm"
            onClick={() => uploadDoc(r.id, "stnk")}
            title="STNK"
          >
            <Upload size={12} />
          </button>
          <button
            className="btn btn-ghost btn-sm"
            onClick={() => uploadDoc(r.id, "kir")}
            title="KIR"
          >
            <Upload size={12} />
          </button>
          <button className="btn btn-ghost btn-sm" onClick={() => openEdit(r)}>
            <Pencil size={12} />
          </button>
          <button
            className="btn btn-ghost btn-sm"
            style={{ color: "var(--danger)" }}
            onClick={() => remove(r.id)}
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
          <h3>Kendaraan (Dump Truck)</h3>
          <button className="btn btn-primary" onClick={openAdd}>
            <Plus size={16} /> Tambah
          </button>
        </div>
        <DataTable
          columns={columns}
          data={data}
          exportFilename="kendaraan"
          containerClass="compact-table"
        />
      </div>

      <Modal open={!!preview} title={preview?.title || ""} onClose={() => setPreview(null)}>
        {preview?.src.startsWith("data:image/") ? (
          <img src={preview.src} alt="Dokumen" style={{ maxWidth: "100%", maxHeight: "80vh" }} />
        ) : preview?.src.startsWith("data:application/pdf") ? (
          <iframe src={preview.src} style={{ width: "100%", height: "80vh" }} title="PDF" />
        ) : (
          <p>Format file tidak didukung untuk preview langsung.</p>
        )}
      </Modal>

      <Modal
        open={show}
        title={edit ? "Edit Kendaraan" : "Tambah Kendaraan"}
        onClose={() => setShow(false)}
      >
        <div className="form-row">
          <div className="form-group">
            <label>Plat Nomor *</label>
            <input
              value={form.plate}
              onChange={(e) => setForm({ ...form, plate: e.target.value })}
              placeholder="B 1234 XYZ"
            />
          </div>
          <div className="form-group">
            <label>Merek</label>
            <input
              value={form.brand}
              onChange={(e) => setForm({ ...form, brand: e.target.value })}
              placeholder="Hino"
            />
          </div>
        </div>
        <div className="form-row">
          <div className="form-group">
            <label>Model</label>
            <input
              value={form.model}
              onChange={(e) => setForm({ ...form, model: e.target.value })}
              placeholder="Dutro"
            />
          </div>
          <div className="form-group">
            <label>Tahun</label>
            <input
              type="number"
              value={form.year}
              onChange={(e) => setForm({ ...form, year: e.target.value })}
              placeholder="Kosongkan jika tidak tahu"
            />
          </div>
        </div>
        <div className="form-row">
          <div className="form-group">
            <label>STNK Expiry</label>
            <input
              type="date"
              value={form.stnk_expiry}
              onChange={(e) => setForm({ ...form, stnk_expiry: e.target.value })}
            />
          </div>
          <div className="form-group">
            <label>KIR Expiry</label>
            <input
              type="date"
              value={form.kir_expiry}
              onChange={(e) => setForm({ ...form, kir_expiry: e.target.value })}
            />
          </div>
        </div>
        <div className="form-group">
          <label>Catatan</label>
          <textarea
            value={form.notes}
            onChange={(e) => setForm({ ...form, notes: e.target.value })}
            placeholder="Catatan..."
          />
        </div>
        <div className="modal-actions">
          <button className="btn btn-outline" onClick={() => setShow(false)}>
            Batal
          </button>
          <button className="btn btn-primary" onClick={save}>
            {edit ? "Simpan" : "Tambah"}
          </button>
        </div>
      </Modal>
    </div>
  );
}
