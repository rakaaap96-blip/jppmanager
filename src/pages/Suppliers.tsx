import { invoke } from "@tauri-apps/api/core";
import { useEffect, useState } from "react";
import { Plus, Pencil, Trash2 } from "lucide-react";
import Modal from "../components/Modal";
import DataTable from "../components/DataTable";
import { useConfirm } from "../hooks/useConfirm";
import type { Column } from "../components/DataTable";
import type { Supplier } from "../types";

const emptyForm = { name: "", contact: "", address: "" };

export default function Suppliers() {
  const [data, setData] = useState<Supplier[]>([]);
  const [show, setShow] = useState(false);
  const [edit, setEdit] = useState<Supplier | null>(null);
  const [form, setForm] = useState(emptyForm);
  const confirm = useConfirm();

  const load = () => {
    invoke<Supplier[]>("get_suppliers").then(setData).catch(console.error);
  };
  useEffect(load, []);

  const openAdd = () => {
    setEdit(null);
    setForm(emptyForm);
    setShow(true);
  };
  const openEdit = (s: Supplier) => {
    setEdit(s);
    setForm({ name: s.name, contact: s.contact || "", address: s.address || "" });
    setShow(true);
  };

  const save = async () => {
    try {
      if (edit) {
        await invoke("update_supplier", {
          id: edit.id,
          name: form.name,
          contact: form.contact || null,
          address: form.address || null,
        });
      } else {
        await invoke("add_supplier", {
          name: form.name,
          contact: form.contact || null,
          address: form.address || null,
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
    if (!(await confirm({ message: "Hapus supplier ini?" }))) return;
    try {
      await invoke("delete_supplier", { id });
      load();
    } catch (e) {
      alert("Gagal menghapus: " + e);
    }
  };

  const columns: Column<Supplier>[] = [
    { key: "name", label: "Nama" },
    { key: "contact", label: "Kontak", render: (r) => r.contact || "—" },
    { key: "address", label: "Alamat", render: (r) => r.address || "—" },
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
    <div>
      <div className="card">
        <div className="card-header">
          <h3>Supplier</h3>
          <button className="btn btn-primary" onClick={openAdd}>
            <Plus size={16} /> Tambah
          </button>
        </div>
        <DataTable
          columns={columns}
          data={data}
          exportFilename="suppliers"
          containerClass="compact-table"
        />
      </div>

      <Modal
        open={show}
        title={edit ? "Edit Supplier" : "Tambah Supplier"}
        onClose={() => setShow(false)}
      >
        <div className="form-group">
          <label>Nama Supplier *</label>
          <input
            value={form.name}
            onChange={(e) => setForm({ ...form, name: e.target.value })}
            placeholder="PT Supplier"
          />
        </div>
        <div className="form-group">
          <label>Kontak</label>
          <input
            value={form.contact}
            onChange={(e) => setForm({ ...form, contact: e.target.value })}
            placeholder="0812-xxxx"
          />
        </div>
        <div className="form-group">
          <label>Alamat</label>
          <textarea
            value={form.address}
            onChange={(e) => setForm({ ...form, address: e.target.value })}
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
