import { invoke } from "@tauri-apps/api/core";
import { useEffect, useState } from "react";
import { Plus, Pencil, Trash2 } from "lucide-react";
import Modal from "../components/Modal";
import DataTable from "../components/DataTable";
import type { Column } from "../components/DataTable";
import type { Driver, Vehicle } from "../types";
import { useConfirm } from "../hooks/useConfirm";

const emptyForm = { name: "", phone: "", license_number: "", vehicle_id: 0 };

export default function Drivers() {
  const [data, setData] = useState<Driver[]>([]);
  const [vehicles, setVehicles] = useState<Vehicle[]>([]);
  const [show, setShow] = useState(false);
  const [edit, setEdit] = useState<Driver | null>(null);
  const [form, setForm] = useState(emptyForm);
  const confirm = useConfirm();

  const load = () => {
    invoke<Driver[]>("get_drivers").then(setData).catch(console.error);
    invoke<Vehicle[]>("get_vehicles").then(setVehicles).catch(console.error);
  };
  useEffect(load, []);

  const openAdd = () => { setEdit(null); setForm(emptyForm); setShow(true); };
  const openEdit = (d: Driver) => { setEdit(d); setForm({ name: d.name, phone: d.phone || "", license_number: d.license_number || "", vehicle_id: d.vehicle_id || 0 }); setShow(true); };

  const save = async () => {
    try {
      if (edit) {
        await invoke("update_driver", { id: edit.id, name: form.name, phone: form.phone || null, licenseNumber: form.license_number || null, vehicleId: form.vehicle_id || null });
      } else {
        await invoke("add_driver", { name: form.name, phone: form.phone || null, licenseNumber: form.license_number || null, vehicleId: form.vehicle_id || null });
      }
      setShow(false);
      load();
    } catch (e) { alert("Gagal menyimpan: " + e); }
  };

  const remove = async (id: number) => {
    if (!(await confirm({ message: "Hapus driver ini?" }))) return;
    try { await invoke("delete_driver", { id }); load(); } catch (e) { alert("Gagal menghapus: " + e); }
  };

  const columns: Column<Driver>[] = [
    { key: "name", label: "Nama" },
    { key: "phone", label: "Telepon", render: (r) => r.phone || "—" },
    { key: "license_number", label: "SIM", render: (r) => r.license_number || "—" },
    { key: "vehicle_id", label: "Kendaraan", render: (r) => vehicles.find((v) => v.id === r.vehicle_id)?.plate || "—" },
    {
      key: "actions", label: "Aksi", sortable: false, searchable: false,
      render: (r) => (
        <div style={{ display: "flex", gap: 4 }}>
          <button className="btn btn-ghost btn-sm" onClick={() => openEdit(r)}><Pencil size={14} /></button>
          <button className="btn btn-ghost btn-sm" style={{ color: "var(--danger)" }} onClick={() => remove(r.id)}><Trash2 size={14} /></button>
        </div>
      ),
    },
  ];

  return (
    <div>
      <div className="card">
        <div className="card-header">
          <h3>Driver</h3>
          <button className="btn btn-primary" onClick={openAdd}><Plus size={16} /> Tambah</button>
        </div>
        <DataTable columns={columns} data={data} exportFilename="drivers" containerClass="compact-table" />
      </div>
      <Modal open={show} title={edit ? "Edit Driver" : "Tambah Driver"} onClose={() => setShow(false)}>
        <div className="form-row">
          <div className="form-group">
            <label>Nama *</label>
            <input value={form.name} onChange={(e) => setForm({ ...form, name: e.target.value })} placeholder="Nama driver" />
          </div>
          <div className="form-group">
            <label>Telepon</label>
            <input value={form.phone} onChange={(e) => setForm({ ...form, phone: e.target.value })} placeholder="0812-xxxx" />
          </div>
        </div>
        <div className="form-row">
          <div className="form-group">
            <label>Nomor SIM</label>
            <input value={form.license_number} onChange={(e) => setForm({ ...form, license_number: e.target.value })} placeholder="SIM B1" />
          </div>
          <div className="form-group">
            <label>Kendaraan</label>
            <select value={form.vehicle_id} onChange={(e) => setForm({ ...form, vehicle_id: +e.target.value })}>
              <option value={0}>— Pilih —</option>
              {vehicles.map((v) => <option key={v.id} value={v.id}>{v.plate}</option>)}
            </select>
          </div>
        </div>
        <div className="modal-actions">
          <button className="btn btn-outline" onClick={() => setShow(false)}>Batal</button>
          <button className="btn btn-primary" onClick={save}>{edit ? "Simpan" : "Tambah"}</button>
        </div>
      </Modal>
    </div>
  );
}
