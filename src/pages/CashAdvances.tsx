import { invoke } from "@tauri-apps/api/core";
import { useCallback, useEffect, useState } from "react";
import { Plus, Trash2, CheckCircle, HandCoins, Archive } from "lucide-react";
import Modal from "../components/Modal";
import ArchiveModal from "../components/ArchiveModal";
import DataTable from "../components/DataTable";
import type { Column } from "../components/DataTable";
import type { CashAdvance, Employee } from "../types";
import { useAuth } from "../hooks/useAuth";
import { useConfirm } from "../hooks/useConfirm";

const statusColors: Record<string, string> = {
  menunggu: "badge-warning",
  disetujui: "badge-success",
  ditolak: "badge-danger",
  dibayar: "badge-info",
  lunas: "badge-success",
};
const statusLabels: Record<string, string> = {
  menunggu: "Menunggu",
  disetujui: "Disetujui",
  ditolak: "Ditolak",
  dibayar: "Dicairkan",
  lunas: "Lunas",
};

export default function CashAdvances() {
  const { admin } = useAuth();
  const [data, setData] = useState<CashAdvance[]>([]);
  const [employees, setEmployees] = useState<Employee[]>([]);
  const [show, setShow] = useState(false);
  const [form, setForm] = useState({ employeeId: 0, amount: "", notes: "" });
  const [disburseTarget, setDisburseTarget] = useState<CashAdvance | null>(null);
  const [disburseAmount, setDisburseAmount] = useState("");
  const [sel, setSel] = useState<Set<number>>(new Set());
  const [showArchive, setShowArchive] = useState(false);
  const [archived] = useState<CashAdvance[]>([]);
  const confirm = useConfirm();

  const load = useCallback(async () => {
    try {
      const [adv, emp] = await Promise.all([
        invoke<CashAdvance[]>("get_cash_advances", { requesterId: admin?.id }),
        invoke<Employee[]>("get_employees"),
      ]);
      setData(adv);
      setEmployees(emp);
    } catch (e) {
      console.error(e);
    }
  }, [admin]);

  useEffect(() => {
    void Promise.resolve().then(load);
  }, [load]);

  const save = async () => {
    try {
      await invoke("add_cash_advance", {
        adminId: admin?.id || null,
        employeeId: form.employeeId,
        amount: +form.amount || 0,
        notes: form.notes || null,
      });
      setShow(false);
      setForm({ employeeId: 0, amount: "", notes: "" });
      load();
    } catch (e) {
      alert("Gagal: " + e);
    }
  };

  const approve = async (id: number) => {
    try {
      await invoke("approve_entity", {
        adminId: admin?.id,
        entityType: "cash_advance",
        entityId: id,
        notes: null,
      });
      load();
    } catch (e) {
      alert("Gagal: " + e);
    }
  };

  const openDisburse = (r: CashAdvance) => {
    if (r.approvalStatus === "disetujui") {
      setDisburseTarget(r);
      setDisburseAmount(String(r.amount));
    } else if (r.approvalStatus === "dibayar") {
      setDisburseTarget(r);
      setDisburseAmount(String(r.amount - r.disbursedAmount));
    }
  };

  const doDisburse = async () => {
    if (!disburseTarget || +disburseAmount <= 0) return;
    const max = disburseTarget.amount - disburseTarget.disbursedAmount;
    if (+disburseAmount > max) {
      alert("Jumlah melebihi sisa pencairan");
      return;
    }
    try {
      await invoke("disburse_cash_advance", {
        adminId: admin?.id || null,
        id: disburseTarget.id,
        amount: +disburseAmount || 0,
      });
      setDisburseTarget(null);
      load();
    } catch (e) {
      alert("Gagal: " + e);
    }
  };

  const remove = async (id: number) => {
    if (!(await confirm({ message: "Hapus kasbon ini?" }))) return;
    try {
      await invoke("delete_cash_advance", { adminId: admin?.id || null, id });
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

  const columns: Column<CashAdvance>[] = [
    {
      key: "check",
      label: "☐",
      sortable: false,
      searchable: false,
      render: (r) => (
        <input
          type="checkbox"
          checked={sel.has(r.id)}
          disabled={r.approvalStatus !== "lunas"}
          onChange={() => toggle(r.id)}
        />
      ),
    },
    { key: "employeeName", label: "Nama Karyawan" },
    {
      key: "employeeType",
      label: "Tipe",
      render: (r) => <span className="capitalize">{r.employeeType}</span>,
    },
    { key: "amount", label: "Jumlah", render: (r) => (r.amount || 0).toLocaleString("id-ID") },
    {
      key: "disbursedAmount",
      label: "Cair",
      render: (r) => (r.disbursedAmount || 0).toLocaleString("id-ID"),
    },
    {
      key: "remaining",
      label: "Hutang",
      render: (r) => (r.remaining || 0).toLocaleString("id-ID"),
    },
    { key: "requestDate", label: "Tgl", render: (r) => r.requestDate?.slice(0, 10) || "—" },
    {
      key: "approvalStatus",
      label: "Sts",
      render: (r) => (
        <span className={`badge ${statusColors[r.approvalStatus] || "badge-info"}`}>
          {statusLabels[r.approvalStatus] || r.approvalStatus}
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
          {(r.approvalStatus === "disetujui" || r.approvalStatus === "dibayar") &&
            r.disbursedAmount < r.amount && (
              <button
                className="btn btn-ghost btn-sm"
                style={{ color: "var(--primary)" }}
                onClick={() => openDisburse(r)}
                title="Cairkan"
              >
                <HandCoins size={12} />
              </button>
            )}
          {r.approvalStatus === "menunggu" && (
            <>
              <button
                className="btn btn-ghost btn-sm"
                style={{ color: "var(--success)" }}
                onClick={() => approve(r.id)}
                title="Setujui"
              >
                <CheckCircle size={12} />
              </button>
            </>
          )}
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
          <h3>Kasbon Karyawan</h3>
          <div style={{ display: "flex", gap: 8 }}>
            <button className="btn btn-outline" onClick={() => setShowArchive(true)}>
              <Archive size={16} /> Arsip
            </button>
            <button
              className="btn btn-primary"
              onClick={() => {
                setShow(true);
                setForm({ employeeId: 0, amount: "", notes: "" });
              }}
            >
              <Plus size={16} /> Ajukan Kasbon
            </button>
          </div>
        </div>
        <DataTable
          columns={columns}
          data={data}
          exportFilename="kasbon_karyawan"
          containerClass="compact-table"
        />
      </div>

      <Modal open={show} title="Pengajuan Kasbon Baru" onClose={() => setShow(false)}>
        <div className="form-group">
          <label>Karyawan *</label>
          <select
            value={form.employeeId}
            onChange={(e) => setForm({ ...form, employeeId: +e.target.value })}
          >
            <option value={0}>— Pilih Karyawan —</option>
            {employees
              .filter((e) => admin?.role === "owner" || e.employeeType !== "admin")
              .map((e) => (
                <option key={e.id} value={e.id}>
                  {e.name} ({e.employeeType})
                </option>
              ))}
          </select>
        </div>
        <div className="form-group">
          <label>Jumlah (Rp) *</label>
          <input
            type="number"
            min={0}
            value={form.amount}
            onChange={(e) => setForm({ ...form, amount: e.target.value })}
          />
        </div>
        <div className="form-group">
          <label>Catatan</label>
          <textarea
            value={form.notes}
            onChange={(e) => setForm({ ...form, notes: e.target.value })}
            placeholder="Alasan pengajuan"
          />
        </div>
        <div className="modal-actions">
          <button className="btn btn-outline" onClick={() => setShow(false)}>
            Batal
          </button>
          <button className="btn btn-primary" onClick={save}>
            Ajukan
          </button>
        </div>
      </Modal>

      <Modal open={!!disburseTarget} title="Cairkan Kasbon" onClose={() => setDisburseTarget(null)}>
        {disburseTarget && (
          <>
            <p style={{ marginBottom: 8, fontSize: 13, color: "var(--text-muted)" }}>
              {disburseTarget.employeeName} — Sisa cair:{" "}
              {"Rp " +
                (disburseTarget.amount - disburseTarget.disbursedAmount || 0).toLocaleString(
                  "id-ID",
                )}
            </p>
            <div className="form-group">
              <label>Jumlah Pencairan</label>
              <input
                type="number"
                min={1}
                value={disburseAmount}
                onChange={(e) => setDisburseAmount(e.target.value)}
                max={disburseTarget.amount - disburseTarget.disbursedAmount}
              />
            </div>
            <div className="modal-actions">
              <button className="btn btn-outline" onClick={() => setDisburseTarget(null)}>
                Batal
              </button>
              <button
                className="btn btn-primary"
                onClick={doDisburse}
                disabled={+disburseAmount <= 0}
              >
                Cairkan
              </button>
            </div>
          </>
        )}
      </Modal>

      <ArchiveModal
        open={showArchive}
        title="Arsip Kasbon"
        onClose={() => setShowArchive(false)}
        archived={archived}
        columns={[
          { key: "employeeName", label: "Karyawan", render: (r) => r.employeeName },
          { key: "amount", label: "Jumlah", render: (r) => r.amount.toLocaleString() },
          { key: "approvalStatus", label: "Status", render: (r) => r.approvalStatus },
        ]}
        onRestore={async (item) => {
          try {
            await invoke("unarchive_record", { table: "cash_advances", id: item.id });
            load();
          } catch (e) {
            alert("Gagal: " + e);
          }
        }}
      />
    </div>
  );
}
