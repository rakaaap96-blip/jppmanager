import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { CheckCircle, XCircle } from "lucide-react";
import DataTable from "../components/DataTable";
import type { Column } from "../components/DataTable";
import type { Approval } from "../types";
import { useAuth } from "../hooks/useAuth";

const statusColors: Record<string, string> = { pending: "badge-warning", approved: "badge-success", rejected: "badge-danger" };

export default function Approvals() {
  const { admin } = useAuth();
  const [data, setData] = useState<Approval[]>([]);
  const [filter, setFilter] = useState<string>("pending");

  const load = () => {
    invoke<Approval[]>("get_approvals").then(setData).catch(console.error);
  };
  useEffect(load, []);

  const handleAction = async (entityType: string, entityId: number, action: "approve" | "reject") => {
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
    const map: Record<string, string> = { cash_advance: "Kasbon", purchase_order: "PO", expense_request: "Expense", travel_permit: "Izin Jalan", travel_money: "Uang Jalan" };
    return map[t] || t;
  };

  const columns: Column<Approval>[] = [
    { key: "id", label: "ID", render: (r) => `#${r.id}` },
    { key: "entity_type", label: "Tipe", render: (r) => <span className="badge badge-info">{entityLabel(r.entity_type)}</span> },
    { key: "description", label: "Deskripsi" },
    { key: "requester_name", label: "Pemohon", render: (r) => r.requester_name || "—" },
    { key: "request_date", label: "Tanggal", render: (r) => r.request_date?.slice(0, 10) || "—" },
    { key: "status", label: "Status", render: (r) => <span className={`badge ${statusColors[r.status] || "badge-info"}`}>{r.status}</span> },
    { key: "approver_name", label: "Disetujui Oleh", render: (r) => r.approver_name || "—" },
    { key: "approval_date", label: "Tgl Approve", render: (r) => r.approval_date?.slice(0, 10) || "—" },
    {
      key: "actions", label: "Aksi", sortable: false, searchable: false,
      render: (r) => (
        <div style={{ display: "flex", gap: 4 }}>
          {r.status === "pending" && (
            <>
              <button className="btn btn-ghost btn-sm" style={{ color: "var(--success)" }} onClick={() => handleAction(r.entity_type, r.entity_id, "approve")}><CheckCircle size={14} /></button>
              <button className="btn btn-ghost btn-sm" style={{ color: "var(--danger)" }} onClick={() => handleAction(r.entity_type, r.entity_id, "reject")}><XCircle size={14} /></button>
            </>
          )}
        </div>
      ),
    },
  ];

  return (
    <div>
      <div className="card">
        <div className="card-header">
          <h3>Persetujuan</h3>
          <div className="data-table-toolbar" style={{ display: "flex", gap: 8 }}>
            {["pending", "approved", "rejected", "all"].map((f) => (
              <button
                key={f}
                className={`btn btn-sm ${filter === f ? "btn-primary" : "btn-outline"}`}
                onClick={() => setFilter(f)}
              >
                {f === "all" ? "Semua" : f.charAt(0).toUpperCase() + f.slice(1)}
              </button>
            ))}
          </div>
        </div>
        <DataTable columns={columns} data={filtered} exportFilename="persetujuan" containerClass="compact-table" />
      </div>
    </div>
  );
}
