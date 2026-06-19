import { save as saveDialog } from "@tauri-apps/plugin-dialog";
import { invoke } from "@tauri-apps/api/core";
import { useEffect, useState } from "react";
import { Plus, Trash2, Printer, Archive } from "lucide-react";
import Modal from "../components/Modal";
import ArchiveModal from "../components/ArchiveModal";
import DataTable from "../components/DataTable";
import type { Column } from "../components/DataTable";
import type { TravelPermit, Employee, Vehicle } from "../types";
import { useAuth } from "../hooks/useAuth";
import { useConfirm } from "../hooks/useConfirm";

const statusColors: Record<string, string> = {
  menunggu: "badge-warning",
  disetujui: "badge-success",
  ditolak: "badge-danger",
};
const statusLabels: Record<string, string> = {
  menunggu: "Pending",
  disetujui: "Disetujui",
  ditolak: "Ditolak",
};

const emptyForm = {
  driver_id: 0,
  vehicle_id: 0,
  destination: "",
  purpose: "",
  start_date: "",
  end_date: "",
  notes: "",
};

export default function TravelPermits() {
  const { admin } = useAuth();
  const [data, setData] = useState<TravelPermit[]>([]);
  const [drivers, setDrivers] = useState<Employee[]>([]);
  const [vehicles, setVehicles] = useState<Vehicle[]>([]);
  const [show, setShow] = useState(false);
  const [form, setForm] = useState(emptyForm);
  const [sel, setSel] = useState<Set<number>>(new Set());
  const [showArchive, setShowArchive] = useState(false);
  const [archived, setArchived] = useState<TravelPermit[]>([]);
  const confirm = useConfirm();

  const load = () => {
    invoke<TravelPermit[]>("get_travel_permits").then(setData).catch(console.error);
    invoke<Employee[]>("get_drivers").then(setDrivers).catch(console.error);
    invoke<Vehicle[]>("get_vehicles").then(setVehicles).catch(console.error);
  };
  useEffect(load, []);

  const save = async () => {
    if (!form.driver_id || !form.destination || !form.start_date || !form.end_date) {
      alert("Lengkapi semua field wajib");
      return;
    }
    if (form.start_date > form.end_date) {
      alert("Tanggal berangkat tidak boleh setelah tanggal kembali");
      return;
    }
    try {
      await invoke("add_travel_permit", {
        adminId: admin?.id || null,
        driverId: form.driver_id,
        vehicleId: form.vehicle_id || null,
        destination: form.destination,
        purpose: form.purpose || null,
        startDate: form.start_date,
        endDate: form.end_date,
        notes: form.notes || null,
      });
      setShow(false);
      setForm(emptyForm);
      load();
    } catch (e) {
      alert("Gagal: " + e);
    }
  };

  const remove = async (id: number) => {
    if (!(await confirm({ message: "Hapus surat izin ini?" }))) return;
    try {
      await invoke("delete_travel_permit", { adminId: admin?.id || null, id });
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
    if (!(await confirm({ message: `Arsipkan ${sel.size} data surat izin?` }))) return;
    try {
      await invoke("archive_records", { table: "travel_permits", ids: Array.from(sel) });
      setSel(new Set());
      load();
    } catch (e) {
      alert("Gagal mengarsip: " + e);
    }
  };

  const loadArchived = async () => {
    try {
      const r = await invoke<TravelPermit[]>("get_archived_travel_permits");
      setArchived(r);
    } catch {
      setArchived([]);
    }
  };

  const canArchive = (r: TravelPermit) => r.status === "disetujui";

  const handlePrint = async (id: number) => {
    try {
      const filePath = await saveDialog({
        defaultPath: `surat_izin_jalan_${id}_${new Date().toISOString().slice(0, 10)}.pdf`,
        filters: [{ name: "PDF", extensions: ["pdf"] }],
      });
      if (!filePath) return;
      await invoke<string>("print_travel_permit", { id, filePath });
      alert(`PDF tersimpan di:\n${filePath}`);
    } catch (e) {
      alert("Gagal cetak: " + e);
    }
  };

  const columns: Column<TravelPermit>[] = [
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
          title={!canArchive(r) ? "Belum Disetujui" : ""}
          onChange={() => toggle(r.id)}
        />
      ),
    },
    { key: "id", label: "ID", render: (r) => `#${r.id}` },
    { key: "driverName", label: "Driver" },
    { key: "destination", label: "Tujuan" },
    { key: "purpose", label: "Keperluan", render: (r) => r.purpose || "—" },
    { key: "start_date", label: "Brangkat", render: (r) => r.startDate?.slice(5, 10) || "" },
    { key: "end_date", label: "Kmbali", render: (r) => r.endDate?.slice(5, 10) || "" },
    { key: "vehicle_plate", label: "Unit", render: (r) => r.vehiclePlate || "—" },
    { key: "notes", label: "Ket", render: (r) => r.notes || "—" },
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
        <div style={{ display: "flex", gap: 2 }}>
          <button className="btn btn-ghost btn-sm" onClick={() => handlePrint(r.id)} title="Cetak">
            <Printer size={12} />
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
          <h3>Surat Izin Jalan</h3>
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
                setShow(true);
                setForm(emptyForm);
              }}
            >
              <Plus size={16} /> Buat Baru
            </button>
          </div>
        </div>
        <DataTable
          columns={columns}
          data={data}
          exportFilename="surat_izin_jalan"
          containerClass="compact-table"
        />
      </div>

      <Modal open={show} title="Buat Surat Izin Jalan" onClose={() => setShow(false)}>
        <div className="form-group">
          <label>Driver *</label>
          <select
            value={form.driver_id}
            onChange={(e) => setForm({ ...form, driver_id: +e.target.value })}
          >
            <option value={0}>— Pilih —</option>
            {drivers.map((d) => (
              <option key={d.id} value={d.id}>
                {d.name}
              </option>
            ))}
          </select>
        </div>
        <div className="form-group">
          <label>Kendaraan</label>
          <select
            value={form.vehicle_id}
            onChange={(e) => setForm({ ...form, vehicle_id: +e.target.value })}
          >
            <option value={0}>— Tidak pakai —</option>
            {vehicles.map((v) => (
              <option key={v.id} value={v.id}>
                {v.plate}
              </option>
            ))}
          </select>
        </div>
        <div className="form-group">
          <label>Tujuan *</label>
          <input
            value={form.destination}
            onChange={(e) => setForm({ ...form, destination: e.target.value })}
            placeholder="Jakarta"
          />
        </div>
        <div className="form-group">
          <label>Keperluan</label>
          <input
            value={form.purpose}
            onChange={(e) => setForm({ ...form, purpose: e.target.value })}
            placeholder="Mengantar barang"
          />
        </div>
        <div className="form-row">
          <div className="form-group">
            <label>Tgl Berangkat *</label>
            <input
              type="date"
              value={form.start_date}
              onChange={(e) => setForm({ ...form, start_date: e.target.value })}
            />
          </div>
          <div className="form-group">
            <label>Tgl Kembali *</label>
            <input
              type="date"
              value={form.end_date}
              onChange={(e) => setForm({ ...form, end_date: e.target.value })}
            />
          </div>
        </div>
        <div className="form-group">
          <label>Catatan</label>
          <textarea
            value={form.notes}
            onChange={(e) => setForm({ ...form, notes: e.target.value })}
          />
        </div>
        <div className="modal-actions">
          <button className="btn btn-outline" onClick={() => setShow(false)}>
            Batal
          </button>
          <button className="btn btn-primary" onClick={save}>
            Simpan
          </button>
        </div>
      </Modal>

      <ArchiveModal
        open={showArchive}
        title="Tampilkan Arsip — Surat Izin Jalan"
        onClose={() => setShowArchive(false)}
        archived={archived}
        columns={[
          { key: "id", label: "ID", render: (r) => `#${r.id}` },
          { key: "driver", label: "Driver", render: (r) => r.driverName },
          { key: "destination", label: "Tujuan", render: (r) => r.destination },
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
            await invoke("unarchive_record", { table: "travel_permits", id: item.id });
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
