import { invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";
import { useEffect, useState } from "react";
import { Plus, Pencil, Trash2, Upload } from "lucide-react";
import Modal from "../components/Modal";
import DataTable from "../components/DataTable";
import type { Column } from "../components/DataTable";
import type { Employee, Vehicle } from "../types";
import { useConfirm } from "../hooks/useConfirm";

const emptyForm = { name: "", phone: "", licenseNumber: "", vehicleId: 0 };

export default function Drivers() {
  const [data, setData] = useState<Employee[]>([]);
  const [vehicles, setVehicles] = useState<Vehicle[]>([]);
  const [show, setShow] = useState(false);
  const [edit, setEdit] = useState<Employee | null>(null);
  const [form, setForm] = useState(emptyForm);
  const [preview, setPreview] = useState<{ src: string; title: string } | null>(null);
  const confirm = useConfirm();

  const load = () => {
    invoke<Employee[]>("get_drivers").then(setData).catch(console.error);
    invoke<Vehicle[]>("get_vehicles").then(setVehicles).catch(console.error);
  };
  useEffect(load, []);

  const openAdd = () => {
    setEdit(null);
    setForm(emptyForm);
    setShow(true);
  };
  const openEdit = (d: Employee) => {
    setEdit(d);
    setForm({
      name: d.name,
      phone: d.phone || "",
      licenseNumber: d.licenseNumber || "",
      vehicleId: d.vehicleId || 0,
    });
    setShow(true);
  };

  const save = async () => {
    try {
      if (edit) {
        await invoke("update_driver", {
          id: edit.id,
          name: form.name,
          phone: form.phone || null,
          licenseNumber: form.licenseNumber || null,
          vehicleId: form.vehicleId || null,
        });
      } else {
        await invoke("add_driver", {
          name: form.name,
          phone: form.phone || null,
          licenseNumber: form.licenseNumber || null,
          vehicleId: form.vehicleId || null,
        });
      }
      setShow(false);
      load();
    } catch (e) {
      alert("Gagal menyimpan: " + e);
    }
  };

  const remove = async (id: number) => {
    if (!(await confirm({ message: "Hapus driver ini?" }))) return;
    try {
      await invoke("delete_driver", { id });
      load();
    } catch (e) {
      alert("Gagal menghapus: " + e);
    }
  };

  const uploadDoc = async (driverId: number, docType: "ktp" | "sim") => {
    const result = await open({
      multiple: false,
      filters: [{ name: "Gambar/PDF", extensions: ["jpg", "jpeg", "png", "pdf"] }],
    });
    if (!result) return;
    try {
      await invoke("upload_driver_document", { driverId, docType, sourcePath: result });
      load();
    } catch (e) {
      alert("Gagal upload: " + e);
    }
  };

  const viewDoc = async (driverId: number, docType: "ktp" | "sim") => {
    try {
      const src = await invoke<string>("get_driver_document_file", { driverId, docType });
      setPreview({ src, title: docType.toUpperCase() });
    } catch (e) {
      alert("Gagal memuat dokumen: " + e);
    }
  };

  const columns: Column<Employee>[] = [
    { key: "name", label: "Nama" },
    { key: "phone", label: "Telepon", render: (r) => r.phone || "—" },
    { key: "licenseNumber", label: "SIM", render: (r) => r.licenseNumber || "—" },
    {
      key: "ktpPath",
      label: "KTP",
      render: (r) =>
        r.ktpPath ? (
          <button className="btn btn-ghost btn-sm" onClick={() => viewDoc(r.id, "ktp")}>
            <span className="badge badge-success">Ada</span>
          </button>
        ) : (
          <span className="badge badge-danger">—</span>
        ),
    },
    {
      key: "simPath",
      label: "SIM Doc",
      render: (r) =>
        r.simPath ? (
          <button className="btn btn-ghost btn-sm" onClick={() => viewDoc(r.id, "sim")}>
            <span className="badge badge-success">Ada</span>
          </button>
        ) : (
          <span className="badge badge-danger">—</span>
        ),
    },
    {
      key: "vehicleId",
      label: "Kendaraan",
      render: (r) => vehicles.find((v) => v.id === r.vehicleId)?.plate || "—",
    },
    {
      key: "actions",
      label: "Aksi",
      sortable: false,
      searchable: false,
      render: (r) => (
        <div style={{ display: "flex", gap: 4, flexWrap: "wrap" }}>
          <button
            className="btn btn-ghost btn-sm"
            onClick={() => uploadDoc(r.id, "ktp")}
            title="Upload KTP"
          >
            <Upload size={12} />
          </button>
          <button
            className="btn btn-ghost btn-sm"
            onClick={() => uploadDoc(r.id, "sim")}
            title="Upload SIM"
          >
            <Upload size={12} />
          </button>
          <button className="btn btn-ghost btn-sm" onClick={() => openEdit(r)}>
            <Pencil size={14} />
          </button>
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

  return (
    <div className="page-container">
      <div className="card">
        <div className="card-header">
          <h3>Driver</h3>
          <button className="btn btn-primary" onClick={openAdd}>
            <Plus size={16} /> Tambah
          </button>
        </div>
        <DataTable
          columns={columns}
          data={data}
          exportFilename="drivers"
          containerClass="compact-table"
        />
      </div>
      <Modal
        open={show}
        title={edit ? "Edit Driver" : "Tambah Driver"}
        onClose={() => setShow(false)}
      >
        <div className="form-row">
          <div className="form-group">
            <label>Nama *</label>
            <input
              value={form.name}
              onChange={(e) => setForm({ ...form, name: e.target.value })}
              placeholder="Nama driver"
            />
          </div>
          <div className="form-group">
            <label>Telepon</label>
            <input
              value={form.phone}
              onChange={(e) => setForm({ ...form, phone: e.target.value })}
              placeholder="0812-xxxx"
            />
          </div>
        </div>
        <div className="form-row">
          <div className="form-group">
            <label>Nomor SIM</label>
            <input
              value={form.licenseNumber}
              onChange={(e) => setForm({ ...form, licenseNumber: e.target.value })}
              placeholder="SIM B1"
            />
          </div>
          <div className="form-group">
            <label>Kendaraan</label>
            <select
              value={form.vehicleId}
              onChange={(e) => setForm({ ...form, vehicleId: +e.target.value })}
            >
              <option value={0}>— Pilih —</option>
              {vehicles.map((v) => (
                <option key={v.id} value={v.id}>
                  {v.plate}
                </option>
              ))}
            </select>
          </div>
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
      <Modal open={!!preview} title={preview?.title || ""} onClose={() => setPreview(null)}>
        {preview?.src?.startsWith("data:image/") ? (
          <img src={preview.src} alt="Dokumen" style={{ maxWidth: "100%", maxHeight: "80vh" }} />
        ) : preview?.src?.startsWith("data:application/pdf") ? (
          <iframe src={preview.src} style={{ width: "100%", height: "80vh" }} title="PDF" />
        ) : (
          <p>Format file tidak didukung untuk preview langsung.</p>
        )}
      </Modal>
    </div>
  );
}
