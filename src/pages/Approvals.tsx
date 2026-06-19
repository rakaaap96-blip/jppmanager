import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { CheckCircle, XCircle } from "lucide-react";
import DataTable from "../components/DataTable";
import type { Column } from "../components/DataTable";
import type { Approval } from "../types";
import { useAuth } from "../hooks/useAuth";

const statusColors: Record<string, string> = {
  menunggu: "badge-warning",
  disetujui: "badge-success",
  ditolak: "badge-danger",
};

export default function Approvals() {
  const { admin } = useAuth();
  const [data, setData] = useState<Approval[]>([]);
  const [filter, setFilter] = useState<string>("menunggu");

  const load = () => {
    invoke<Approval[]>("get_approvals", { requesterId: admin?.id })
      .then(setData)
      .catch(console.error);
  };
  useEffect(load, [admin]);

  const handleAction = async (
    entityType: string,
    entityId: number,
    action: "approve" | "reject",
  ) => {
    if (!admin) return;
    try {
      if (action === "approve") {
        await invoke("approve_entity", { entityType, entityId, adminId: admin.id, notes: null });
      } else {
        await invoke("reject_entity", { entityType, entityId, adminId: admin.id, notes: null });
      }
      load();
    } catch (e) {
      alert("Gagal: " + e);
    }
  };

  const filtered = filter === "all" ? data : data.filter((a) => a.status === filter);

  const entityLabel = (t: string) => {
    const map: Record<string, string> = {
      cash_advance: "Kasbon",
      purchase_order: "PO",
      expense_request: "Expense",
      travel_permit: "Izin Jalan",
      travel_money: "Uang Jalan",
    };
    return map[t] || t;
  };

  const columns: Column<Approval>[] = [
    { key: "id", label: "ID", render: (r) => `#${r.id}` },
    {
      key: "entityType",
      label: "Tipe",
      render: (r) => <span className="badge badge-info">{entityLabel(r.entityType)}</span>,
    },
    { key: "description", label: "Deskripsi" },
    { key: "requesterName", label: "Pemohon", render: (r) => r.requesterName || "—" },
    { key: "requestDate", label: "Tanggal", render: (r) => r.requestDate?.slice(0, 10) || "—" },
    {
      key: "status",
      label: "Status",
      render: (r) => (
        <span className={`badge ${statusColors[r.status] || "badge-info"}`}>{r.status}</span>
      ),
    },
    { key: "approverName", label: "Disetujui Oleh", render: (r) => r.approverName || "—" },
    {
      key: "approvalDate",
      label: "Tgl Approve",
      render: (r) => r.approvalDate?.slice(0, 10) || "—",
    },
    {
      key: "actions",
      label: "Aksi",
      sortable: false,
      searchable: false,
      render: (r) => (
        <div style={{ display: "flex", gap: 4 }}>
          {r.status === "menunggu" && (
            <>
              <button
                className="btn btn-ghost btn-sm"
                style={{ color: "var(--success)" }}
                onClick={() => handleAction(r.entityType, r.entityId, "approve")}
              >
                <CheckCircle size={14} />
              </button>
              <button
                className="btn btn-ghost btn-sm"
                style={{ color: "var(--danger)" }}
                onClick={() => handleAction(r.entityType, r.entityId, "reject")}
              >
                <XCircle size={14} />
              </button>
            </>
          )}
        </div>
      ),
    },
  ];

  return (
    <div className="page-container">
      <div className="card">
        <div className="card-header">
          <h3>Persetujuan</h3>
          <div className="data-table-toolbar" style={{ display: "flex", gap: 8 }}>
            {["menunggu", "disetujui", "ditolak", "all"].map((f) => (
              <button
                key={f}
                className={`btn btn-sm ${filter === f ? "btn-primary" : "btn-outline"}`}
                onClick={() => setFilter(f)}
              >
                {f === "all"
                  ? "Semua"
                  : f === "menunggu"
                    ? "Menunggu"
                    : f === "disetujui"
                      ? "Disetujui"
                      : "Ditolak"}
              </button>
            ))}
          </div>
        </div>
        <DataTable
          columns={columns}
          data={filtered}
          exportFilename="persetujuan"
          containerClass="compact-table"
        />
      </div>
    </div>
  );
}
