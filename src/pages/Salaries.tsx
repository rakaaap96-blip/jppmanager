import { invoke } from "@tauri-apps/api/core";
import { useEffect, useState } from "react";
import { Plus, Trash2, Pencil, Archive, AlertCircle } from "lucide-react";
import Modal from "../components/Modal";
import ArchiveModal from "../components/ArchiveModal";
import DataTable from "../components/DataTable";
import type { Column } from "../components/DataTable";
import type { MechanicKasbonBalance } from "../types";
import { useAuth } from "../hooks/useAuth";
import { useConfirm } from "../hooks/useConfirm";

interface Salary {
  id: number;
  employeeId: number;
  employeeName: string;
  employeeType: string;
  amount: number;
  paidAmount: number;
  remaining: number;
  period: string;
  status: string;
  paymentDate: string | null;
  notes: string | null;
}

interface Employee {
  id: number;
  name: string;
  employeeType: string;
}

const statusLabels: Record<string, string> = {
  menunggu: "Pending",
  sebagian: "Sebagian",
  dibayar: "Lunas",
};

const statusColors: Record<string, string> = {
  menunggu: "badge-warning",
  sebagian: "badge-info",
  dibayar: "badge-success",
};

export default function Salaries() {
  const [items, setItems] = useState<Salary[]>([]);
  const [employees, setEmployees] = useState<Employee[]>([]);
  const [kasbonBalances, setKasbonBalances] = useState<MechanicKasbonBalance[]>([]);
  const [showAdd, setShowAdd] = useState(false);
  const [editing, setEditing] = useState<Salary | null>(null);
  const [loading, setLoading] = useState(true);
  const [showArchive, setShowArchive] = useState(false);
  const [archived, setArchived] = useState<Salary[]>([]);
  const { admin } = useAuth();
  const confirm = useConfirm();

  // Form states
  const [employeeId, setEmployeeId] = useState("");
  const [amount, setAmount] = useState("");
  const [period, setPeriod] = useState("");
  const [notes, setNotes] = useState("");
  const [paidAmount, setPaidAmount] = useState("");
  const [status, setStatus] = useState("pending");
  const [paymentDate, setPaymentDate] = useState("");
  const [kasbonDeduction, setKasbonDeduction] = useState("0");

  const currentBalance = kasbonBalances.find((b) => b.employeeId === parseInt(employeeId));
  const fmt = (n: number) => n.toLocaleString("id-ID", { style: "currency", currency: "IDR" });

  useEffect(() => {
    load();
    loadEmployees();
    loadKasbonBalances();
  }, []);

  async function loadArchived() {
    try {
      const data = await invoke<Salary[]>("get_archived_salaries");
      setArchived(data);
    } catch (e) {
      console.error(e);
    }
  }

  async function load() {
    try {
      const data = await invoke<Salary[]>("get_salaries");
      setItems(data);
    } catch (e) {
      alert("Gagal memuat data: " + e);
    } finally {
      setLoading(false);
    }
  }

  async function loadEmployees() {
    try {
      const data = await invoke<Employee[]>("get_employees");
      setEmployees(data);
    } catch (e) {
      console.error(e);
    }
  }

  async function loadKasbonBalances() {
    try {
      const data = await invoke<MechanicKasbonBalance[]>("get_kasbon_balances", { requesterId: admin?.id });
      setKasbonBalances(data);
    } catch (e) {
      console.error(e);
    }
  }

  async function save() {
    try {
      if (editing) {
        await invoke("update_salary", {
          adminId: admin?.id,
          id: editing.id,
          amount: parseFloat(amount),
          paidAmount: parseFloat(paidAmount),
          status,
          paymentDate: paymentDate || null,
          notes,
          kasbonDeduction: parseFloat(kasbonDeduction),
        });
      } else {
        if (!employeeId || !amount || parseFloat(amount) <= 0) {
          alert("Lengkapi data karyawan dan jumlah gaji");
          return;
        }
        await invoke("add_salary", {
          adminId: admin?.id,
          employeeId: parseInt(employeeId),
          amount: parseFloat(amount),
          period,
          notes,
          kasbonDeduction: parseFloat(kasbonDeduction) || null,
        });
      }
      setShowAdd(false);
      setEditing(null);
      resetForm();
      load();
    } catch (e) {
      alert("Gagal menyimpan: " + e);
    }
  }

  async function remove(id: number) {
    if (!(await confirm({ message: "Hapus data gaji ini?" }))) return;
    try {
      await invoke("delete_salary", { adminId: admin?.id, id });
      load();
    } catch (e) {
      alert("Gagal menghapus: " + e);
    }
  }

  function resetForm() {
    setEmployeeId("");
    setAmount("");
    setPeriod("");
    setNotes("");
    setPaidAmount("");
    setStatus("pending");
    setPaymentDate("");
    setKasbonDeduction("0");
  }

  function startEdit(item: Salary) {
    setEditing(item);
    setEmployeeId(item.employeeId.toString());
    setAmount(item.amount.toString());
    setPeriod(item.period || "");
    setNotes(item.notes || "");
    setPaidAmount(item.paidAmount.toString());
    setStatus(item.status);
    setPaymentDate(item.paymentDate || "");
    setShowAdd(true);
  }

  const columns: Column<Salary>[] = [
    { key: "employeeName", label: "Nama Karyawan" },
    {
      key: "employeeType",
      label: "Tipe",
      render: (r) => <span className="capitalize">{r.employeeType}</span>,
    },
    { key: "period", label: "Periode" },
    {
      key: "amount",
      label: "Gaji Pokok",
      render: (r) => r.amount.toLocaleString(),
    },
    {
      key: "paidAmount",
      label: "Dibayar",
      render: (r) => r.paidAmount.toLocaleString(),
    },
    {
      key: "remaining",
      label: "Sisa",
      render: (r) => r.remaining.toLocaleString(),
    },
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
          <button className="btn btn-ghost btn-sm" onClick={() => startEdit(r)}>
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
      {/* Kartu utama dengan header dan tombol aksi */}
      <div className="card">
        <div className="card-header">
          <h3>Penggajian Karyawan</h3>
          <div style={{ display: "flex", gap: 8 }}>
            <button
              className="btn btn-secondary"
              onClick={() => {
                loadArchived();
                setShowArchive(true);
              }}
            >
              <Archive size={16} /> Arsip
            </button>
            <button
              className="btn btn-primary"
              onClick={() => {
                resetForm();
                setShowAdd(true);
              }}
            >
              <Plus size={16} /> Tambah Gaji
            </button>
          </div>
        </div>
        <DataTable
          columns={columns}
          data={items}
          loading={loading}
          exportFilename="daftar_gaji"
          containerClass="compact-table"
        />
      </div>

      {/* Modal tambah/edit */}
      <Modal
        open={showAdd}
        title={editing ? "Edit Gaji" : "Tambah Gaji"}
        onClose={() => setShowAdd(false)}
      >
        {!editing && (
          <div className="form-row">
            <div className="form-group">
              <label>Karyawan *</label>
              <select value={employeeId} onChange={(e) => setEmployeeId(e.target.value)}>
                <option value="">Pilih Karyawan</option>
                {employees
                  .filter((e) => e.employeeType !== "driver")
                  .map((e) => (
                    <option key={e.id} value={e.id}>
                      {e.name} ({e.employeeType})
                    </option>
                  ))}
              </select>
            </div>
            <div className="form-group">
              <label>Periode</label>
              <input
                type="text"
                value={period}
                onChange={(e) => setPeriod(e.target.value)}
                placeholder="Contoh: Juni 2026"
              />
            </div>
          </div>
        )}

        {!editing && employeeId && currentBalance && currentBalance.outstandingBalance > 0 && (
          <div
            className="alert alert-warning"
            style={{
              display: "flex",
              alignItems: "center",
              gap: 8,
              padding: "8px 12px",
              marginBottom: 16,
              fontSize: 13,
            }}
          >
            <AlertCircle size={16} />
            <span>
              Karyawan ini memiliki sisa kasbon:{" "}
              <strong>{fmt(currentBalance.outstandingBalance)}</strong>
            </span>
          </div>
        )}

        <div className="form-row">
          <div className="form-group">
            <label>Jumlah Gaji *</label>
            <input
              type="number"
              min={0}
              value={amount}
              onChange={(e) => setAmount(e.target.value)}
              placeholder="0"
            />
          </div>
          {editing && (
            <div className="form-group">
              <label>Dibayar Saat Ini</label>
              <input
                type="number"
                min={0}
                value={paidAmount}
                onChange={(e) => setPaidAmount(e.target.value)}
              />
            </div>
          )}
        </div>

        <div className="form-row">
          <div className="form-group">
            <label>Potongan Kasbon *</label>
            <input
              type="number"
              min={0}
              value={kasbonDeduction}
              onChange={(e) => setKasbonDeduction(e.target.value)}
              placeholder="0"
            />
            <div style={{ fontSize: 11, color: "var(--text-muted)", marginTop: 4 }}>
              {currentBalance && currentBalance.outstandingBalance > 0
                ? `Sisa kasbon: ${fmt(currentBalance.outstandingBalance)}`
                : "Karyawan ini tidak memiliki kasbon aktif"}
            </div>
          </div>
          {editing && (
            <div className="form-group">
              <label>Status</label>
              <select value={status} onChange={(e) => setStatus(e.target.value)}>
                <option value="menunggu">Pending</option>
                <option value="sebagian">Sebagian</option>
                <option value="dibayar">Lunas</option>
              </select>
            </div>
          )}
        </div>

        {editing && (
          <div className="form-row">
            <div className="form-group">
              <label>Tanggal Pembayaran</label>
              <input
                type="date"
                value={paymentDate}
                onChange={(e) => setPaymentDate(e.target.value)}
              />
            </div>
            <div className="form-group">{/* kosong */}</div>
          </div>
        )}

        <div className="form-group" style={{ gridColumn: "1 / -1" }}>
          <label>Keterangan</label>
          <textarea
            value={notes}
            onChange={(e) => setNotes(e.target.value)}
            rows={3}
            placeholder="Catatan tambahan..."
          />
        </div>

        <div className="modal-actions">
          <button className="btn btn-outline" onClick={() => setShowAdd(false)}>
            Batal
          </button>
          <button className="btn btn-primary" onClick={save}>
            {editing ? "Simpan" : "Tambah"}
          </button>
        </div>
      </Modal>

      {/* Modal Arsip (tetap pakai komponen ArchiveModal) */}
      <ArchiveModal
        open={showArchive}
        title="Arsip Gaji"
        onClose={() => setShowArchive(false)}
        archived={archived}
        columns={[
          { key: "employeeName", label: "Nama", render: (r) => r.employeeName },
          { key: "period", label: "Periode", render: (r) => r.period },
          {
            key: "amount",
            label: "Gaji",
            render: (r) => r.amount.toLocaleString(),
          },
          { key: "status", label: "Status", render: (r) => r.status },
        ]}
        onRestore={async (item) => {
          try {
            await invoke("unarchive_record", { table: "salaries", id: item.id });
            load();
          } catch (e) {
            alert("Gagal: " + e);
          }
        }}
      />
    </div>
  );
}
