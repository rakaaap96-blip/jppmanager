import { invoke } from "@tauri-apps/api/core";
import { useEffect, useState } from "react";
import { Plus, Pencil, Trash2 } from "lucide-react";
import Modal from "../components/Modal";
import DataTable from "../components/DataTable";
import { useConfirm } from "../hooks/useConfirm";
import type { Column } from "../components/DataTable";
import type { Client } from "../types";

const emptyForm = { name: "", contact: "", address: "" };

export default function Clients() {
  const [data, setData] = useState<Client[]>([]);
  const [show, setShow] = useState(false);
  const [edit, setEdit] = useState<Client | null>(null);
  const [form, setForm] = useState(emptyForm);
  const confirm = useConfirm();

  const load = () => {
    invoke<Client[]>("get_clients").then(setData).catch(console.error);
  };
  useEffect(load, []);

  const openAdd = () => {
    setEdit(null);
    setForm(emptyForm);
    setShow(true);
  };
  const openEdit = (c: Client) => {
    setEdit(c);
    setForm({ name: c.name, contact: c.contact || "", address: c.address || "" });
    setShow(true);
  };

  const save = async () => {
    try {
      if (edit) {
        await invoke("update_client", {
          id: edit.id,
          name: form.name,
          contact: form.contact || null,
          address: form.address || null,
        });
      } else {
        await invoke("add_client", {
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
    if (!(await confirm({ message: "Hapus klien ini?" }))) return;
    try {
      await invoke("delete_client", { id });
      load();
    } catch (e) {
      alert("Gagal menghapus: " + e);
    }
  };

  const columns: Column<Client>[] = [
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
          <h3>Klien / Mitra</h3>
          <button className="btn btn-primary" onClick={openAdd}>
            <Plus size={16} /> Tambah
          </button>
        </div>
        <DataTable
          columns={columns}
          data={data}
          exportFilename="clients"
          containerClass="compact-table"
        />
      </div>

      <Modal
        open={show}
        title={edit ? "Edit Klien" : "Tambah Klien"}
        onClose={() => setShow(false)}
      >
        <div className="form-group">
          <label>Nama Klien *</label>
          <input
            value={form.name}
            onChange={(e) => setForm({ ...form, name: e.target.value })}
            placeholder="PT Mitra"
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
