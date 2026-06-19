import { invoke } from "@tauri-apps/api/core";
import { useEffect, useState } from "react";
import {
  Package,
  Truck,
  FileText,
  AlertTriangle,
  Wrench,
  UserCircle,
  ClipboardList,
  DollarSign,
  TrendingUp,
  Activity,
  Bell,
  Car,
} from "lucide-react";
import { StatCard, BarChart } from "../components/Charts";
import { useAuth } from "../hooks/useAuth";
import type { EnhancedDashboardStats } from "../types";

export default function Dashboard() {
  const [stats, setStats] = useState<EnhancedDashboardStats | null>(null);
  const { admin } = useAuth();

  useEffect(() => {
    invoke<EnhancedDashboardStats>("get_enhanced_dashboard_stats", { requesterId: admin?.id })
      .then(setStats)
      .catch(console.error);
  }, [admin]);

  const stockData = (stats?.stockTrend ?? []).map((s) => ({
    label: s.month,
    value: s.stockIn,
    color: "#10b981",
  }));
  const stockOutData = (stats?.stockTrend ?? []).map((s) => ({
    label: s.month,
    value: s.stockOut,
    color: "#ef4444",
  }));

  const allExpiry = [
    ...(stats?.upcomingStnk ?? []).map((e) => ({ ...e, expiryType: "STNK" })),
    ...(stats?.upcomingKir ?? []).map((e) => ({ ...e, expiryType: "KIR" })),
  ];

  return (
    <div>
      <div className="stats-grid">
        <StatCard
          label="Total Part"
          value={stats?.totalParts ?? "—"}
          icon={<Package size={24} />}
          color="blue"
          suffix="part tercatat"
        />
        <StatCard
          label="Kendaraan"
          value={stats?.totalVehicles ?? "—"}
          icon={<Truck size={24} />}
          color="green"
          suffix="dump truck"
        />
        <StatCard
          label="Invoice Belum Lunas"
          value={stats?.unpaidInvoices ?? "—"}
          icon={<FileText size={24} />}
          color="yellow"
          suffix="perlu ditagih"
        />
        <StatCard
          label="Stok Menipis"
          value={stats?.lowStockParts ?? "—"}
          icon={<AlertTriangle size={24} />}
          color="red"
          suffix="perlu order"
        />
        <StatCard
          label="Mekanik"
          value={stats?.totalMechanics ?? "—"}
          icon={<Wrench size={24} />}
          color="purple"
          suffix="tenaga ahli"
        />
        <StatCard
          label="Driver"
          value={stats?.totalDrivers ?? "—"}
          icon={<UserCircle size={24} />}
          color="cyan"
          suffix="terdaftar"
        />
        <StatCard
          label="Perbaikan Aktif"
          value={stats?.activeRepairs ?? "—"}
          icon={<Activity size={24} />}
          color="orange"
          suffix="dalam proses"
        />
        <StatCard
          label="Kasbon Pending"
          value={stats?.pendingKasbon ?? "—"}
          icon={<DollarSign size={24} />}
          color="pink"
          suffix="menunggu approve"
        />
      </div>

      <div className="dashboard-grid">
        <div className="card">
          <div className="card-header">
            <h3>Trend Stok Masuk</h3>
            <TrendingUp size={18} />
          </div>
          {stockData.length > 0 ? (
            <BarChart data={stockData} title="" />
          ) : (
            <div className="empty-state">
              <ClipboardList size={48} />
              <p>Belum ada data transaksi stok</p>
            </div>
          )}
        </div>
        <div className="card">
          <div className="card-header">
            <h3>Trend Stok Keluar</h3>
            <TrendingUp size={18} />
          </div>
          {stockOutData.length > 0 ? (
            <BarChart data={stockOutData} title="" />
          ) : (
            <div className="empty-state">
              <ClipboardList size={48} />
              <p>Belum ada data transaksi stok</p>
            </div>
          )}
        </div>
      </div>

      <div className="dashboard-grid">
        <div className="card">
          <div className="card-header">
            <h3>Aktivitas Terbaru</h3>
          </div>
          {stats && stats.recentActivities.length > 0 ? (
            <div style={{ fontSize: 13 }}>
              {stats.recentActivities.slice(0, 10).map((log) => (
                <div
                  key={log.id}
                  style={{
                    display: "flex",
                    gap: 12,
                    padding: "8px 0",
                    borderBottom: "1px solid var(--border-light)",
                  }}
                >
                  <span style={{ color: "var(--text-muted)", minWidth: 140, fontSize: 12 }}>
                    {log.createdAt?.slice(0, 19).replace("T", " ")}
                  </span>
                  <span className="badge badge-info" style={{ minWidth: 60, textAlign: "center" }}>
                    {log.action}
                  </span>
                  <span style={{ color: "var(--text-secondary)", flex: 1 }}>
                    {log.description || `${log.entityType} #${log.entityId}`}
                  </span>
                </div>
              ))}
            </div>
          ) : (
            <div className="empty-state">
              <ClipboardList size={48} />
              <p>Belum ada aktivitas. Mulai dengan menambah inventaris atau kendaraan.</p>
            </div>
          )}
        </div>
        <div className="card">
          <div className="card-header">
            <h3>Masa Berlaku Kendaraan</h3>
            <Car size={18} />
          </div>
          {allExpiry.length > 0 ? (
            <div style={{ fontSize: 13 }}>
              {allExpiry.slice(0, 8).map((e, i) => (
                <div
                  key={i}
                  style={{
                    display: "flex",
                    gap: 12,
                    padding: "8px 0",
                    borderBottom: "1px solid var(--border-light)",
                    alignItems: "center",
                  }}
                >
                  <span style={{ color: "var(--danger)", fontSize: 16 }}>⚠</span>
                  <div style={{ flex: 1 }}>
                    <strong>{e.plate}</strong>
                    <div style={{ color: "var(--text-muted)", fontSize: 12 }}>
                      {e.expiryType} — {e.expiryDate || "—"}
                    </div>
                  </div>
                  <span className="badge badge-danger">Hampir Habis</span>
                </div>
              ))}
            </div>
          ) : (
            <div className="empty-state">
              <Bell size={48} />
              <p>Tidak ada masa berlaku yang akan habis</p>
            </div>
          )}
        </div>
      </div>
    </div>
  );
}
