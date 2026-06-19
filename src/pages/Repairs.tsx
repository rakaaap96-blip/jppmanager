import { invoke } from "@tauri-apps/api/core";
import { useEffect, useState, useRef } from "react";
import { Plus, Pencil, Trash2, Archive } from "lucide-react";
import Modal from "../components/Modal";
import ArchiveModal from "../components/ArchiveModal";
import DataTable from "../components/DataTable";
import type { Column } from "../components/DataTable";
import type { Repair, RepairPart, Vehicle, Employee, Part } from "../types";
import { useAuth } from "../hooks/useAuth";
import { useConfirm } from "../hooks/useConfirm";

const statusColors: Record<string, string> = {
  sedang_diperbaiki: "badge-warning",
  selesai: "badge-success",
  dibatalkan: "badge-danger",
};
const statusLabels: Record<string, string> = {
  sedang_diperbaiki: "Proses",
  selesai: "Selesai",
  dibatalkan: "Dibatalkan",
};

const emptyForm = {
  vehicle_id: 0,
  mechanic_id: 0,
  description: "",
  damage_report: "",
  actions_taken: "",
  start_date: "",
  end_date: "",
  status: "sedang_diperbaiki",
  total_cost: "",
};

export default function Repairs() {
  const { admin } = useAuth();
  const [data, setData] = useState<Repair[]>([]);
  const [vehicles, setVehicles] = useState<Vehicle[]>([]);
  const [mechanics, setMechanics] = useState<Employee[]>([]);
  const [show, setShow] = useState(false);
  const [edit, setEdit] = useState<Repair | null>(null);
  const [form, setForm] = useState(emptyForm);
  const [showParts, setShowParts] = useState<Repair | null>(null);
  const [parts, setParts] = useState<RepairPart[]>([]);
  const [allParts, setAllParts] = useState<Part[]>([]);
  const [partForm, setPartForm] = useState({ part_id: 0, qty: 1, price: "" });
  const partsRef = useRef<number | null>(null);
  const [sel, setSel] = useState<Set<number>>(new Set());
  const [showArchive, setShowArchive] = useState(false);
  const [archived, setArchived] = useState<Repair[]>([]);
  const confirm = useConfirm();

  const load = () => {
    invoke<Repair[]>("get_repairs").then(setData).catch(console.error);
    invoke<Vehicle[]>("get_vehicles").then(setVehicles).catch(console.error);
    invoke<Employee[]>("get_mechanics").then(setMechanics).catch(console.error);
    invoke<Part[]>("get_parts").then(setAllParts).catch(console.error);
  };
  useEffect(load, []);

  const openAdd = () => {
    setEdit(null);
    setForm(emptyForm);
    setShow(true);
  };
  const openEdit = (r: Repair) => {
    setEdit(r);
    setForm({
      vehicle_id: r.vehicleId,
      mechanic_id: r.mechanicId || 0,
      description: r.description,
      damage_report: r.damageReport || "",
      actions_taken: r.actionsTaken || "",
      start_date: r.startDate || "",
      end_date: r.endDate || "",
      status: r.status,
      total_cost: String(r.totalCost),
    });
    setShow(true);
  };

  const save = async () => {
    try {
      if (edit) {
        await invoke("update_repair", {
          id: edit.id,
          vehicleId: form.vehicle_id,
          mechanicId: form.mechanic_id || null,
          description: form.description,
          damageReport: form.damage_report || null,
          actionsTaken: form.actions_taken || null,
          startDate: form.start_date || null,
          endDate: form.end_date || null,
          status: form.status,
          totalCost: +form.total_cost || 0,
          adminId: admin?.id || null,
        });
      } else {
        await invoke("add_repair", {
          vehicleId: form.vehicle_id,
          mechanicId: form.mechanic_id || null,
          description: form.description,
          damageReport: form.damage_report || null,
          actionsTaken: form.actions_taken || null,
          startDate: form.start_date || null,
          endDate: form.end_date || null,
          status: form.status,
          totalCost: +form.total_cost || 0,
          adminId: admin?.id || null,
        });
      }
      setShow(false);
      load();
    } catch (e) {
      alert("Gagal menyimpan: " + e);
    }
  };

  const remove = async (id: number) => {
    if (!(await confirm({ message: "Hapus perbaikan ini?" }))) return;
    try {
      await invoke("delete_repair", { id, adminId: admin?.id || null });
      load();
    } catch (e) {
      alert("Gagal menghapus: " + e);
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
    if (!(await confirm({ message: `Arsipkan ${sel.size} data perbaikan?` }))) return;
    try {
      await invoke("archive_records", { table: "repairs", ids: Array.from(sel) });
      setSel(new Set());
      load();
    } catch (e) {
      alert("Gagal mengarsip: " + e);
    }
  };

  const loadArchived = async () => {
    try {
      const r = await invoke<Repair[]>("get_archived_repairs");
      setArchived(r);
    } catch {
      setArchived([]);
    }
  };

  const canArchive = (r: Repair) => r.status === "selesai";

  const loadParts = async (repair: Repair) => {
    partsRef.current = repair.id;
    setShowParts(repair);
    try {
      const p = await invoke<RepairPart[]>("get_repair_parts", { repairId: repair.id });
      if (partsRef.current === repair.id) setParts(p);
    } catch (e) {
      console.error(e);
    }
    setPartForm({ part_id: 0, qty: 1, price: "" });
  };

  const addPart = async () => {
    if (!showParts || !partForm.part_id) return;
    try {
      const price = +partForm.price || 0;
      await invoke("add_repair_part", {
        repairId: showParts.id,
        partId: partForm.part_id,
        qty: partForm.qty,
        price,
        adminId: admin?.id || null,
      });
      const p = await invoke<RepairPart[]>("get_repair_parts", { repairId: showParts.id });
      setParts(p);
      setPartForm({ part_id: 0, qty: 1, price: "" });
    } catch (e) {
      alert("Gagal: " + e);
    }
  };

  const removePart = async (id: number) => {
    try {
      await invoke("delete_repair_part", { id, adminId: admin?.id || null });
      setParts((p) => p.filter((x) => x.id !== id));
    } catch (e) {
      alert("Gagal: " + e);
    }
  };

  const columns: Column<Repair>[] = [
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
          title={!canArchive(r) ? "Belum Selesai" : ""}
          onChange={() => toggle(r.id)}
        />
      ),
    },
    { key: "id", label: "ID", render: (r) => `#${r.id}` },
    {
      key: "vehicleId",
      label: "Unit",
      render: (r) => vehicles.find((v) => v.id === r.vehicleId)?.plate || `#${r.vehicleId}`,
    },
    {
      key: "mechanicId",
      label: "Mekanik",
      render: (r) => mechanics.find((m) => m.id === r.mechanicId)?.name || "—",
    },
    {
      key: "description",
      label: "Masalah",
      render: (r) =>
        r.description.length > 30 ? r.description.slice(0, 30) + "..." : r.description,
    },
    {
      key: "status",
      label: "Sts",
      render: (r) => (
        <span className={`badge ${statusColors[r.status] || "badge-info"}`}>
          {statusLabels[r.status] || r.status}
        </span>
      ),
    },
    { key: "totalCost", label: "Biaya", render: (r) => (r.totalCost || 0).toLocaleString("id-ID") },
    {
      key: "actions",
      label: "Aksi",
      sortable: false,
      searchable: false,
      render: (r) => (
        <div style={{ display: "flex", gap: 2 }}>
          <button className="btn btn-ghost btn-sm" onClick={() => loadParts(r)}>
            Part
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
          <h3>Perbaikan & Servis Kendaraan</h3>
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
            <button className="btn btn-primary" onClick={openAdd}>
              <Plus size={16} /> Tambah
            </button>
          </div>
        </div>
        <DataTable
          columns={columns}
          data={data}
          exportFilename="perbaikan"
          containerClass="compact-table"
        />
      </div>

      <Modal
        open={show}
        title={edit ? "Edit Perbaikan" : "Tambah Perbaikan"}
        onClose={() => setShow(false)}
      >
        <div className="form-row">
          <div className="form-group">
            <label>Kendaraan *</label>
            <select
              value={form.vehicle_id}
              onChange={(e) => setForm({ ...form, vehicle_id: +e.target.value })}
            >
              <option value={0}>— Pilih —</option>
              {vehicles.map((v) => (
                <option key={v.id} value={v.id}>
                  {v.plate}
                </option>
              ))}
            </select>
          </div>
          <div className="form-group">
            <label>Mekanik</label>
            <select
              value={form.mechanic_id}
              onChange={(e) => setForm({ ...form, mechanic_id: +e.target.value })}
            >
              <option value={0}>— Pilih —</option>
              {mechanics.map((m) => (
                <option key={m.id} value={m.id}>
                  {m.name}
                </option>
              ))}
            </select>
          </div>
        </div>
        <div className="form-group">
          <label>Deskripsi *</label>
          <textarea
            value={form.description}
            onChange={(e) => setForm({ ...form, description: e.target.value })}
            placeholder="Deskripsi perbaikan"
          />
        </div>
        <div className="form-group">
          <label>Laporan Kerusakan</label>
          <textarea
            value={form.damage_report}
            onChange={(e) => setForm({ ...form, damage_report: e.target.value })}
            placeholder="Deskripsi kerusakan"
          />
        </div>
        <div className="form-group">
          <label>Tindakan</label>
          <textarea
            value={form.actions_taken}
            onChange={(e) => setForm({ ...form, actions_taken: e.target.value })}
            placeholder="Tindakan yang dilakukan"
          />
        </div>
        <div className="form-row">
          <div className="form-group">
            <label>Tgl Mulai</label>
            <input
              type="date"
              value={form.start_date}
              onChange={(e) => setForm({ ...form, start_date: e.target.value })}
            />
          </div>
          <div className="form-group">
            <label>Tgl Selesai</label>
            <input
              type="date"
              value={form.end_date}
              onChange={(e) => setForm({ ...form, end_date: e.target.value })}
            />
          </div>
          <div className="form-group">
            <label>Status</label>
            <select
              value={form.status}
              onChange={(e) => setForm({ ...form, status: e.target.value })}
            >
              <option value="sedang_diperbaiki">Proses</option>
              <option value="selesai">Selesai</option>
              <option value="dibatalkan">Dibatalkan</option>
            </select>
          </div>
        </div>
        <div className="form-group">
          <label>Total Biaya (Rp)</label>
          <input
            type="number"
            min={0}
            value={form.total_cost}
            onChange={(e) => setForm({ ...form, total_cost: e.target.value })}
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

      <Modal
        open={showParts !== null}
        title={`Part Digunakan — #${showParts?.id}`}
        onClose={() => setShowParts(null)}
      >
        <table>
          <thead>
            <tr>
              <th>Part</th>
              <th>Qty</th>
              <th>Harga</th>
              <th>Aksi</th>
            </tr>
          </thead>
          <tbody>
            {parts.length === 0 ? (
              <tr>
                <td colSpan={4}>
                  <div className="empty-state">
                    <p>Belum ada part</p>
                  </div>
                </td>
              </tr>
            ) : (
              parts.map((rp) => (
                <tr key={rp.id}>
                  <td>{allParts.find((p) => p.id === rp.partId)?.name || `#${rp.partId}`}</td>
                  <td>{rp.qty}</td>
                  <td>Rp {(rp.price ?? 0).toLocaleString("id-ID")}</td>
                  <td>
                    <button
                      className="btn btn-ghost btn-sm"
                      style={{ color: "var(--danger)" }}
                      onClick={() => removePart(rp.id)}
                    >
                      <Trash2 size={14} />
                    </button>
                  </td>
                </tr>
              ))
            )}
          </tbody>
        </table>
        <div style={{ marginTop: 16, display: "flex", gap: 8, alignItems: "end" }}>
          <div className="form-group" style={{ flex: 1, margin: 0 }}>
            <label>Part</label>
            <select
              value={partForm.part_id}
              onChange={(e) => {
                const pid = +e.target.value;
                setPartForm({ ...partForm, part_id: pid, price: "" });
              }}
            >
              <option value={0}>— Pilih —</option>
              {allParts.map((p) => (
                <option key={p.id} value={p.id}>
                  {p.name} (stok: {p.qty})
                </option>
              ))}
            </select>
          </div>
          <div className="form-group" style={{ width: 80, margin: 0 }}>
            <label>Qty</label>
            <input
              type="number"
              min={1}
              value={partForm.qty}
              onChange={(e) => setPartForm({ ...partForm, qty: +e.target.value })}
            />
          </div>
          <div className="form-group" style={{ width: 120, margin: 0 }}>
            <label>Harga</label>
            <input
              type="number"
              min={0}
              value={partForm.price}
              onChange={(e) => setPartForm({ ...partForm, price: e.target.value })}
            />
          </div>
          <button className="btn btn-primary btn-sm" onClick={addPart}>
            Tambah
          </button>
        </div>
      </Modal>

      <ArchiveModal
        open={showArchive}
        title="Tampilkan Arsip — Perbaikan"
        onClose={() => setShowArchive(false)}
        archived={archived}
        columns={[
          { key: "id", label: "ID", render: (r) => `#${r.id}` },
          {
            key: "vehicle",
            label: "Kendaraan",
            render: (r) => vehicles.find((v) => v.id === r.vehicleId)?.plate || `#${r.vehicleId}`,
          },
          { key: "status", label: "Status", render: (r) => statusLabels[r.status] || r.status },
          {
            key: "cost",
            label: "Biaya",
            render: (r) => "Rp " + (r.totalCost || 0).toLocaleString("id-ID"),
          },
        ]}
        onRestore={async (item) => {
          try {
            await invoke("unarchive_record", { table: "repairs", id: item.id });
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
