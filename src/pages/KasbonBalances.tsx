import { invoke } from "@tauri-apps/api/core";
import { useCallback, useEffect, useState } from "react";
import DataTable from "../components/DataTable";
import type { Column } from "../components/DataTable";
import { useAuth } from "../hooks/useAuth";

interface KasbonBalance {
  employeeId: number;
  employeeName: string;
  phone: string | null;
  totalKasbon: number;
  totalRepaid: number;
  outstandingBalance: number;
}

export default function KasbonBalances() {
  const [items, setItems] = useState<KasbonBalance[]>([]);
  const [loading, setLoading] = useState(true);
  const { admin } = useAuth();

  const load = useCallback(async () => {
    try {
      const data = await invoke<KasbonBalance[]>("get_kasbon_balances", { requesterId: admin?.id });
      setItems(data);
    } catch (e) {
      alert("Gagal memuat data: " + e);
    } finally {
      setLoading(false);
    }
  }, [admin]);

  useEffect(() => {
    void Promise.resolve().then(load);
  }, [load]);

  const columns: Column<KasbonBalance>[] = [
    { key: "employeeName", label: "Nama Karyawan" },
    { key: "phone", label: "No. HP", render: (r) => r.phone || "—" },
    { key: "totalKasbon", label: "Total Pinjaman", render: (r) => r.totalKasbon.toLocaleString() },
    { key: "totalRepaid", label: "Total Dibayar", render: (r) => r.totalRepaid.toLocaleString() },
    {
      key: "outstandingBalance",
      label: "Sisa Hutang",
      render: (r) => (
        <span
          style={{
            fontWeight: "bold",
            color: r.outstandingBalance > 0 ? "var(--danger)" : "var(--success)",
          }}
        >
          {r.outstandingBalance.toLocaleString()}
        </span>
      ),
    },
  ];

  return (
    <div>
      <div className="card">
        <div className="card-header">
          <h3>Detail Kasbon Karyawan</h3>
        </div>
        <DataTable columns={columns} data={items} loading={loading} exportFilename="saldo_kasbon" containerClass="compact-table" />
      </div>
    </div>
  );
}
