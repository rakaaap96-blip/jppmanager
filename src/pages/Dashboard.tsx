import { invoke } from "@tauri-apps/api/core";
import { useEffect, useState, useMemo } from "react";
import { Package, Truck, FileText, AlertTriangle, Wrench, UserCircle, ClipboardList, DollarSign, TrendingUp, Activity, Bell } from "lucide-react";
import { StatCard, BarChart } from "../components/Charts";
import type { EnhancedDashboardStats, Reminder } from "../types";

export default function Dashboard() {
  const [stats, setStats] = useState<EnhancedDashboardStats | null>(null);
  const [reminders, setReminders] = useState<Reminder[]>([]);

  useEffect(() => {
    invoke<EnhancedDashboardStats>("get_enhanced_dashboard_stats").then(setStats).catch(console.error);
    invoke<Reminder[]>("get_reminders").then(setReminders).catch(console.error);
  }, []);

  const stockData = (stats?.stock_trend ?? []).map((s) => ({
    label: s.month,
    value: s.stock_in,
    color: "#10b981",
  }));
  const stockOutData = (stats?.stock_trend ?? []).map((s) => ({
    label: s.month,
    value: s.stock_out,
    color: "#ef4444",
  }));

  const earlyReminders = reminders.filter((r) => !r.done);
  const overdueSet = useMemo(() => {
    // eslint-disable-next-line react-hooks/purity
    const now = Date.now();
    return new Set(earlyReminders.filter((r) => new Date(r.remind_at).getTime() < now).map((r) => r.id));
  }, [earlyReminders]);

  return (
    <div>
      <div className="stats-grid">
        <StatCard label="Total Part" value={stats?.total_parts ?? "—"} icon={<Package size={24} />} color="blue" suffix="part tercatat" />
        <StatCard label="Kendaraan" value={stats?.total_vehicles ?? "—"} icon={<Truck size={24} />} color="green" suffix="dump truck" />
        <StatCard label="Invoice Belum Lunas" value={stats?.unpaid_invoices ?? "—"} icon={<FileText size={24} />} color="yellow" suffix="perlu ditagih" />
        <StatCard label="Stok Menipis" value={stats?.low_stock_parts ?? "—"} icon={<AlertTriangle size={24} />} color="red" suffix="perlu order" />
        <StatCard label="Mekanik" value={stats?.total_mechanics ?? "—"} icon={<Wrench size={24} />} color="purple" suffix="tenaga ahli" />
        <StatCard label="Driver" value={stats?.total_drivers ?? "—"} icon={<UserCircle size={24} />} color="cyan" suffix="terdaftar" />
        <StatCard label="Perbaikan Aktif" value={stats?.active_repairs ?? "—"} icon={<Activity size={24} />} color="orange" suffix="dalam proses" />
        <StatCard label="Kasbon Pending" value={stats?.pending_kasbon ?? "—"} icon={<DollarSign size={24} />} color="pink" suffix="menunggu approve" />
      </div>

      <div className="dashboard-grid">
        <div className="card">
          <div className="card-header">
            <h3>Trend Stok Masuk</h3>
            <TrendingUp size={18} />
          </div>
          {stockData.length > 0 ? <BarChart data={stockData} title="" /> : <div className="empty-state"><ClipboardList size={48} /><p>Belum ada data transaksi stok</p></div>}
        </div>
        <div className="card">
          <div className="card-header">
            <h3>Trend Stok Keluar</h3>
            <TrendingUp size={18} />
          </div>
          {stockOutData.length > 0 ? <BarChart data={stockOutData} title="" /> : <div className="empty-state"><ClipboardList size={48} /><p>Belum ada data transaksi stok</p></div>}
        </div>
      </div>

      <div className="dashboard-grid">
        <div className="card">
          <div className="card-header">
            <h3>Aktivitas Terbaru</h3>
          </div>
          {stats && stats.recent_activities.length > 0 ? (
            <div style={{ fontSize: 13 }}>
              {stats.recent_activities.slice(0, 10).map((log) => (
                <div key={log.id} style={{ display: "flex", gap: 12, padding: "8px 0", borderBottom: "1px solid var(--border-light)" }}>
                  <span style={{ color: "var(--text-muted)", minWidth: 140, fontSize: 12 }}>{log.created_at?.slice(0, 19).replace("T", " ")}</span>
                  <span className="badge badge-info" style={{ minWidth: 60, textAlign: "center" }}>{log.action}</span>
                  <span style={{ color: "var(--text-secondary)", flex: 1 }}>{log.description || `${log.entity_type} #${log.entity_id}`}</span>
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
            <h3>Pengingat Aktif</h3>
            <Bell size={18} />
          </div>
          {reminders.length > 0 ? (
            <div style={{ fontSize: 13 }}>
              {reminders.filter((r) => !r.done).slice(0, 8).map((r) => {
                const isOverdue = overdueSet.has(r.id);
                return (
                  <div key={r.id} style={{ display: "flex", gap: 12, padding: "8px 0", borderBottom: "1px solid var(--border-light)", alignItems: "center" }}>
                    <span style={{ color: isOverdue ? "var(--danger)" : "var(--warning)", fontSize: 16 }}>{isOverdue ? "⚠" : "⏰"}</span>
                    <div style={{ flex: 1 }}>
                      <strong>{r.title}</strong>
                      <div style={{ color: "var(--text-muted)", fontSize: 12 }}>{r.remind_at.slice(0, 16).replace("T", " ")}</div>
                    </div>
                    <span className={`badge ${isOverdue ? "badge-danger" : "badge-warning"}`}>{isOverdue ? "Terlewat" : "Mendatang"}</span>
                  </div>
                );
              })}
            </div>
          ) : (
            <div className="empty-state">
              <Bell size={48} />
              <p>Tidak ada pengingat aktif</p>
            </div>
          )}
        </div>
      </div>
    </div>
  );
}
