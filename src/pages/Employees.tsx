import { invoke } from "@tauri-apps/api/core";
import { useEffect, useState } from "react";
import { Plus, Pencil, Trash2 } from "lucide-react";
import { useAuth } from "../hooks/useAuth";
import Modal from "../components/Modal";
import DataTable from "../components/DataTable";
import type { Column } from "../components/DataTable";
import type { Employee } from "../types";
import { useConfirm } from "../hooks/useConfirm";

const emptyForm = {
  name: "",
  phone: "",
  employeeType: "mechanic",
  specialization: "",
  hireDate: "",
  salary: "",
};

const typeLabels: Record<string, string> = {
  mechanic: "Mekanik",
  admin: "Admin",
  driver: "Driver",
};

export default function Employees() {
  const { admin } = useAuth();
  const [data, setData] = useState<Employee[]>([]);
  const [show, setShow] = useState(false);
  const [edit, setEdit] = useState<Employee | null>(null);
  const [form, setForm] = useState(emptyForm);
  const confirm = useConfirm();

  const load = () => {
    invoke<Employee[]>("get_employees").then(setData).catch(console.error);
  };
  useEffect(load, []);

  const openAdd = () => {
    setEdit(null);
    setForm(emptyForm);
    setShow(true);
  };
  const openEdit = (e: Employee) => {
    setEdit(e);
    setForm({
      name: e.name,
      phone: e.phone || "",
      employeeType: e.employeeType,
      specialization: e.specialization || "",
      hireDate: e.hireDate || "",
      salary: String(e.salary),
    });
    setShow(true);
  };

  const save = async () => {
    try {
      if (edit) {
        await invoke("update_employee", {
          adminId: admin?.id ?? null,
          id: edit.id,
          name: form.name,
          phone: form.phone || null,
          employeeType: form.employeeType,
          specialization: form.specialization || null,
          hireDate: form.hireDate || null,
          salary: +form.salary || 0,
        });
      } else {
        await invoke("add_employee", {
          adminId: admin?.id ?? null,
          name: form.name,
          phone: form.phone || null,
          employeeType: form.employeeType,
          specialization: form.specialization || null,
          hireDate: form.hireDate || null,
          salary: +form.salary || 0,
        });
      }
      setShow(false);
      load();
    } catch (e) {
      alert("Gagal menyimpan: " + e);
    }
  };

  const remove = async (id: number) => {
    if (!(await confirm({ message: "Hapus karyawan ini?" }))) return;
    try {
      await invoke("delete_employee", { adminId: admin?.id ?? null, id });
      load();
    } catch (e) {
      alert("Gagal menghapus: " + e);
    }
  };

  const columns: Column<Employee>[] = [
    { key: "name", label: "Nama" },
    {
      key: "employeeType",
      label: "Tipe",
      render: (r) => typeLabels[r.employeeType] || r.employeeType,
    },
    { key: "phone", label: "Telepon", render: (r) => r.phone || "—" },
    { key: "specialization", label: "Spesialisasi", render: (r) => r.specialization || "—" },
    { key: "hireDate", label: "Tgl Masuk", render: (r) => r.hireDate || "—" },
    {
      key: "salary",
      label: "Gaji",
      render: (r) => "Rp " + (r.salary ?? 0).toLocaleString("id-ID"),
    },
    {
      key: "actions",
      label: "Aksi",
      sortable: false,
      searchable: false,
      render: (r) => (
        <div style={{ display: "flex", gap: 4 }}>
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
          <h3>Karyawan</h3>
          <button className="btn btn-primary" onClick={openAdd}>
            <Plus size={16} /> Tambah
          </button>
        </div>
        <DataTable
          columns={columns}
          data={data}
          searchPlaceholder="Cari karyawan..."
          exportFilename="karyawan"
          containerClass="compact-table"
        />
      </div>
      <Modal
        open={show}
        title={edit ? "Edit Karyawan" : "Tambah Karyawan"}
        onClose={() => setShow(false)}
      >
        <div className="form-row">
          <div className="form-group">
            <label>Nama *</label>
            <input
              value={form.name}
              onChange={(e) => setForm({ ...form, name: e.target.value })}
              placeholder="Nama"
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
            <label>Tipe</label>
            <select
              value={form.employeeType}
              onChange={(e) => setForm({ ...form, employeeType: e.target.value })}
            >
              <option value="mechanic">Mekanik</option>
              <option value="admin">Admin</option>
              <option value="driver">Driver</option>
            </select>
          </div>
          <div className="form-group">
            <label>Spesialisasi</label>
            <input
              value={form.specialization}
              onChange={(e) => setForm({ ...form, specialization: e.target.value })}
              placeholder="Mesin / Electrical / dll"
            />
          </div>
        </div>
        <div className="form-row">
          <div className="form-group">
            <label>Tgl Masuk</label>
            <input
              type="date"
              value={form.hireDate}
              onChange={(e) => setForm({ ...form, hireDate: e.target.value })}
            />
          </div>
          <div className="form-group">
            <label>Gaji (Rp)</label>
            <input
              type="number"
              min={0}
              value={form.salary}
              onChange={(e) => setForm({ ...form, salary: e.target.value })}
            />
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
    </div>
  );
}
