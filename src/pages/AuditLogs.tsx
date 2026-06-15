import { invoke } from "@tauri-apps/api/core";
import { useEffect, useState } from "react";

import DataTable from "../components/DataTable";
import type { Column } from "../components/DataTable";
import type { AuditLog } from "../types";

export default function AuditLogs() {
  const [data, setData] = useState<AuditLog[]>([]);

  useEffect(() => {
    invoke<AuditLog[]>("get_audit_logs", { limit: 500 }).then(setData).catch(console.error);
  }, []);

  const actionLabels: Record<string, string> = {
    create: "Buat", update: "Ubah", delete: "Hapus", login: "Login", logout: "Logout", import: "Import", export: "Export",
  };

  const columns: Column<AuditLog>[] = [
    { key: "id", label: "ID", render: (r) => `#${r.id}` },
    { key: "created_at", label: "Waktu", render: (r) => r.created_at?.slice(0, 19).replace("T", " ") || "—" },
    { key: "action", label: "Aksi", render: (r) => <span className="badge badge-info">{actionLabels[r.action] || r.action}</span> },
    { key: "entity_type", label: "Tipe", render: (r) => {
      const labels: Record<string, string> = {
        part: "Part", vehicle: "Kendaraan", supplier: "Supplier", client: "Klien",
        invoice: "Invoice", todo: "Todo", mechanic: "Mekanik", driver: "Driver",
        repair: "Perbaikan", kasbon: "Kasbon",
      };
      return labels[r.entity_type] || r.entity_type;
    }},
    { key: "entity_id", label: "ID Rekaman", render: (r) => r.entity_id ? `#${r.entity_id}` : "—" },
    { key: "description", label: "Deskripsi", render: (r) => r.description || "—" },
  ];

  return (
    <div>
      <div className="card">
        <div className="card-header">
          <h3>Riwayat Aktivitas</h3>
        </div>
        <DataTable columns={columns} data={data} searchPlaceholder="Cari aktivitas..." exportFilename="riwayat_aktivitas" containerClass="compact-table" />
      </div>
    </div>
  );
}
