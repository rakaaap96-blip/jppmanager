import { invoke } from "@tauri-apps/api/core";
import { useCallback, useEffect, useMemo, useState } from "react";

import DataTable from "../components/DataTable";
import { useAuth } from "../hooks/useAuth";
import type { Column } from "../components/DataTable";
import type { AuditLog } from "../types";

export default function AuditLogs() {
  const { admin } = useAuth();
  const [data, setData] = useState<AuditLog[]>([]);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [actionFilter, setActionFilter] = useState<string>("all");
  const [entityFilter, setEntityFilter] = useState<string>("all");

  const load = useCallback(() => {
    if (!admin?.id) {
      return;
    }

    setLoading(true);
    setError(null);

    invoke<AuditLog[]>("get_audit_logs", { requesterId: Number(admin.id) })
      .then((result) => setData(result))
      .catch((err) => {
        console.error(err);
        setError(String(err));
      })
      .finally(() => setLoading(false));
  }, [admin]);

  useEffect(() => {
    void Promise.resolve().then(load);
  }, [load]);

  const actionOptions = useMemo(
    () => ["all", ...Array.from(new Set(data.map((log) => log.action))).sort()],
    [data],
  );

  const entityOptions = useMemo(
    () => ["all", ...Array.from(new Set(data.map((log) => log.entityType))).sort()],
    [data],
  );

  const filteredData = useMemo(() => {
    return data.filter((log) => {
      if (actionFilter !== "all" && log.action !== actionFilter) {
        return false;
      }
      if (entityFilter !== "all" && log.entityType !== entityFilter) {
        return false;
      }
      return true;
    });
  }, [data, actionFilter, entityFilter]);

  const actionLabels: Record<string, string> = {
    create: "Buat",
    update: "Ubah",
    delete: "Hapus",
    login: "Login",
    logout: "Logout",
    import: "Import",
    export: "Export",
  };

  const columns: Column<AuditLog>[] = [
    { key: "id", label: "ID", render: (r) => `#${r.id}` },
    {
      key: "created_at",
      label: "Waktu",
      render: (r) => r.createdAt?.slice(0, 19).replace("T", " ") || "—",
    },
    {
      key: "action",
      label: "Aksi",
      render: (r) => <span className="badge badge-info">{actionLabels[r.action] || r.action}</span>,
    },
    {
      key: "entity_type",
      label: "Tipe",
      render: (r) => {
        const labels: Record<string, string> = {
          part: "Part",
          vehicle: "Kendaraan",
          supplier: "Supplier",
          client: "Klien",
          invoice: "Invoice",
          todo: "Todo",
          mechanic: "Mekanik",
          driver: "Driver",
          repair: "Perbaikan",
          kasbon: "Kasbon",
        };
        return labels[r.entityType] || r.entityType;
      },
    },
    { key: "entity_id", label: "ID Rekaman", render: (r) => (r.entityId ? `#${r.entityId}` : "—") },
    { key: "description", label: "Deskripsi", render: (r) => r.description || "—" },
  ];

  return (
    <div>
      <div className="card">
        <div className="card-header">
          <h3>Riwayat Aktivitas</h3>
        </div>
        <div className="card-body">
          <div className="filters-row">
            <div className="form-group">
              <label>Filter Aksi</label>
              <select value={actionFilter} onChange={(e) => setActionFilter(e.target.value)}>
                {actionOptions.map((action) => (
                  <option key={action} value={action}>
                    {action === "all" ? "Semua aksi" : action}
                  </option>
                ))}
              </select>
            </div>
            <div className="form-group">
              <label>Filter Tipe</label>
              <select value={entityFilter} onChange={(e) => setEntityFilter(e.target.value)}>
                {entityOptions.map((entity) => (
                  <option key={entity} value={entity}>
                    {entity === "all" ? "Semua tipe" : entity}
                  </option>
                ))}
              </select>
            </div>
            <div className="form-group" style={{ display: "flex", alignItems: "flex-end" }}>
              <button
                className="btn btn-outline"
                onClick={() => {
                  setActionFilter("all");
                  setEntityFilter("all");
                }}
              >
                Reset Filter
              </button>
            </div>
          </div>
        </div>
        {error ? (
          <div className="empty-state text-danger">
            <p>Gagal memuat riwayat aktivitas: {error}</p>
          </div>
        ) : (
          <DataTable
            columns={columns}
            data={filteredData}
            loading={loading}
            searchPlaceholder="Cari aktivitas..."
            exportFilename="riwayat_aktivitas"
            containerClass="compact-table"
          />
        )}
      </div>
    </div>
  );
}
