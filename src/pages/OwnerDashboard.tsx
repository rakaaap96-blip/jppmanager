import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import {
  DollarSign,
  Wrench,
  Package,
  AlertTriangle,
  TrendingUp,
  Activity,
  Bell,
  ShieldAlert,
} from "lucide-react";
import { StatCard, BarChart } from "../components/Charts";
import type { OwnerDashboardStats } from "../types";

export default function OwnerDashboard() {
  const [stats, setStats] = useState<OwnerDashboardStats | null>(null);
  const [error, setError] = useState("");

  useEffect(() => {
    invoke<OwnerDashboardStats>("get_owner_kpi_stats")
      .then(setStats)
      .catch((e) => setError(String(e)));
  }, []);

  if (error)
    return (
      <div className="loading" style={{ color: "var(--danger)" }}>
        Gagal memuat data: {error}
      </div>
    );
  if (!stats) return <div className="loading">Loading...</div>;

  const formatRp = (v: number) => "Rp " + (v || 0).toLocaleString("id-ID");

  const vehicleCostData = stats.topVehicleCosts.map((v) => ({
    label: v.plate,
    value: v.totalCost,
    color: "#4f46e5",
  }));

  const sparePartData = stats.topSpareParts.map((p) => ({
    label: p.partName,
    value: p.usageCount,
    color: "#10b981",
  }));

  return (
    <div className="owner-dashboard">
      <div className="stats-grid">
        <StatCard
          label="Biaya Bulan Ini"
          value={formatRp(stats.totalExpensesThisMonth)}
          icon={<TrendingUp size={24} />}
          color="indigo"
          suffix="Pengeluaran operasional"
        />
        <StatCard
          label="Biaya Tahun Ini"
          value={formatRp(stats.totalExpensesThisYear)}
          icon={<Activity size={24} />}
          color="cyan"
          suffix="Akumulasi tahunan"
        />
        <StatCard
          label="Kasbon Aktif"
          value={stats.totalActiveCashAdvances}
          icon={<DollarSign size={24} />}
          color="orange"
          suffix="Jumlah pengajuan aktif"
        />
        <StatCard
          label="Outstanding Kasbon"
          value={formatRp(stats.totalOutstandingKasbon)}
          icon={<DollarSign size={24} />}
          color="red"
          suffix="Total yang belum lunas"
        />
        <StatCard
          label="Pembayaran Masuk"
          value={formatRp(stats.recentPaymentsTotal)}
          icon={<TrendingUp size={24} />}
          color="green"
          suffix="Bulan ini"
        />
        <StatCard
          label="Mutasi Stok"
          value={stats.recentInventoryMovements}
          icon={<Package size={24} />}
          color="emerald"
          suffix="Barang masuk/keluar"
        />
      </div>

      <div className="dashboard-grid">
        <div className="card">
          <div className="card-header">
            <h3>Top 5 Biaya Kendaraan</h3>
            <TrendingUp size={18} />
          </div>
          {vehicleCostData.length > 0 ? (
            <BarChart data={vehicleCostData} title="" />
          ) : (
            <div className="empty-state">
              <Activity size={48} />
              <p>Belum ada data biaya kendaraan</p>
            </div>
          )}
        </div>

        <div className="card">
          <div className="card-header">
            <h3>Spare Part Paling Sering Digunakan</h3>
            <Package size={18} />
          </div>
          {sparePartData.length > 0 ? (
            <BarChart data={sparePartData} title="" />
          ) : (
            <div className="empty-state">
              <Package size={48} />
              <p>Belum ada data penggunaan spare part</p>
            </div>
          )}
        </div>
      </div>

      <div className="dashboard-grid" style={{ gridTemplateColumns: "2fr 1fr" }}>
        <div className="card">
          <div className="card-header">
            <h3>
              <Wrench size={18} /> Perbaikan Terbaru
            </h3>
          </div>
          <div className="table-container">
            <table className="table">
              <thead>
                <tr>
                  <th>Kendaraan</th>
                  <th>Deskripsi</th>
                  <th>Status</th>
                  <th>Biaya</th>
                  <th>Tanggal</th>
                </tr>
              </thead>
              <tbody>
                {stats.recentRepairs.length === 0 ? (
                  <tr>
                    <td colSpan={5}>
                      <div className="empty-state">
                        <p>Belum ada perbaikan terbaru</p>
                      </div>
                    </td>
                  </tr>
                ) : (
                  stats.recentRepairs.map((r) => (
                    <tr key={r.id}>
                      <td>
                        <strong>{r.plate}</strong>
                      </td>
                      <td>{r.description}</td>
                      <td>
                        <span
                          className={`badge ${r.status === "completed" ? "badge-success" : r.status === "in_progress" ? "badge-warning" : "badge-info"}`}
                        >
                          {r.status === "completed"
                            ? "Selesai"
                            : r.status === "in_progress"
                              ? "Proses"
                              : r.status}
                        </span>
                      </td>
                      <td>{formatRp(r.totalCost)}</td>
                      <td>{r.createdAt?.slice(0, 10)}</td>
                    </tr>
                  ))
                )}
              </tbody>
            </table>
          </div>
        </div>

        <div className="card">
          <div className="card-header">
            <h3>
              <Bell size={18} /> Perhatian & Masa Berlaku
            </h3>
          </div>
          <div className="alerts-list">
            {stats.criticalInventoryItems > 0 && (
              <div className="alert-item danger">
                <AlertTriangle size={20} />
                <div>
                  <strong>Stok Kritis</strong>
                  <p>{stats.criticalInventoryItems} item perlu segera dipesan</p>
                </div>
              </div>
            )}

            {stats.upcomingStnk.length === 0 &&
            stats.upcomingKir.length === 0 &&
            stats.criticalInventoryItems === 0 ? (
              <div className="empty-state" style={{ padding: "20px 0" }}>
                <ShieldAlert size={32} />
                <p>Semua operasional aman</p>
              </div>
            ) : (
              <>
                {stats.upcomingStnk.map((v) => (
                  <div key={`stnk-${v.vehicleId}`} className="alert-item warning">
                    <ShieldAlert size={20} />
                    <div>
                      <strong>STNK Akan Habis</strong>
                      <p>
                        {v.plate} - {v.expiryDate?.slice(0, 10)}
                      </p>
                    </div>
                  </div>
                ))}
                {stats.upcomingKir.map((v) => (
                  <div key={`kir-${v.vehicleId}`} className="alert-item orange">
                    <ShieldAlert size={20} />
                    <div>
                      <strong>KIR Akan Habis</strong>
                      <p>
                        {v.plate} - {v.expiryDate?.slice(0, 10)}
                      </p>
                    </div>
                  </div>
                ))}
              </>
            )}
          </div>
        </div>
      </div>

      <div className="dashboard-grid">
        <div className="card">
          <div className="card-header">
            <h3>Rincian Biaya Kendaraan Teratas</h3>
          </div>
          <table className="table">
            <thead>
              <tr>
                <th>Kendaraan</th>
                <th>Service/Repair</th>
                <th>Total Biaya</th>
              </tr>
            </thead>
            <tbody>
              {stats.topVehicleCosts.map((v) => (
                <tr key={v.vehicleId}>
                  <td>
                    <strong>{v.plate}</strong>
                  </td>
                  <td>{formatRp(v.totalRepairCost)}</td>
                  <td>
                    <strong>{formatRp(v.totalCost)}</strong>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
        <div className="card">
          <div className="card-header">
            <h3>Detail Penggunaan Spare Part</h3>
          </div>
          <table className="table">
            <thead>
              <tr>
                <th>Nama Part</th>
                <th>Frekuensi Penggunaan</th>
              </tr>
            </thead>
            <tbody>
              {stats.topSpareParts.map((p) => (
                <tr key={p.partId}>
                  <td>{p.partName}</td>
                  <td>{p.usageCount} kali</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      </div>
    </div>
  );
}
