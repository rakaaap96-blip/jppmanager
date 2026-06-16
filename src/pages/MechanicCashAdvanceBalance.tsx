import { invoke } from "@tauri-apps/api/core";
import { useEffect, useState } from "react";
import { Archive, DollarSign } from "lucide-react";
import DataTable, { Column } from "../components/DataTable";
import Modal from "../components/Modal";
import ArchiveModal from "../components/ArchiveModal";
import type { MechanicKasbonBalance, MechanicCashAdvance, MechanicCashAdvanceRepayment } from "../types";
import { useAuth } from "../hooks/useAuth";
import { useConfirm } from "../hooks/useConfirm";

const statusColors: Record<string, string> = { pending: "badge-warning", approved: "badge-success", rejected: "badge-danger", paid: "badge-info", settled: "badge-success" };
const statusLabels: Record<string, string> = { pending: "Pending", approved: "Disetujui", rejected: "Ditolak", paid: "Dicairkan", settled: "Lunas" };

export default function MechanicCashAdvanceBalance() {
  const { admin } = useAuth();
  const [balances, setBalances] = useState<MechanicKasbonBalance[]>([]);
  const [allAdvances, setAllAdvances] = useState<MechanicCashAdvance[]>([]);
  const [selected, setSelected] = useState<MechanicKasbonBalance | null>(null);
  const [detailAdv, setDetailAdv] = useState<MechanicCashAdvance | null>(null);
  const [detailRepayments, setDetailRepayments] = useState<MechanicCashAdvanceRepayment[]>([]);
  const [repayForm, setRepayForm] = useState({ amount: "", notes: "" });
  const [showArchive, setShowArchive] = useState(false);
  const [archived, setArchived] = useState<MechanicCashAdvance[]>([]);
  const confirm = useConfirm();

  const load = () => {
    Promise.all([
      invoke<MechanicKasbonBalance[]>("get_mechanic_kasbon_balances"),
      invoke<MechanicCashAdvance[]>("get_mechanic_cash_advances"),
    ]).then(([b, a]) => {
      setBalances(b);
      setAllAdvances(a);
    }).catch(console.error);
  };

  useEffect(load, []);

  const fmt = (n: number) => "Rp " + (n || 0).toLocaleString("id-ID");

  const totalOutstanding = balances.reduce((s, b) => s + b.outstanding_balance, 0);

  const columns: Column<MechanicKasbonBalance>[] = [
    { key: "employee_name", label: "Mekanik" },
    { key: "phone", label: "No. Telepon", render: (r) => r.phone || "—" },
    { key: "total_kasbon", label: "Total Kasbon", render: (r) => fmt(r.total_kasbon) },
    { key: "total_repaid", label: "Dibayar", render: (r) => fmt(r.total_repaid) },
    { key: "outstanding_balance", label: "Sisa", render: (r) => fmt(r.outstanding_balance) },
    {
      key: "status_color", label: "Status",
      render: (r) => r.outstanding_balance > 0
        ? <span className="badge badge-danger">Berhutang</span>
        : <span className="badge badge-success">Lunas</span>,
    },
  ];

  const employeeAdvances = selected
    ? allAdvances.filter((a) => a.employee_id === selected.employee_id)
    : [];

  const loadRepayments = async (adv: MechanicCashAdvance) => {
    setDetailAdv(adv);
    setRepayForm({ amount: "", notes: "" });
    try {
      const r = await invoke<MechanicCashAdvanceRepayment[]>("get_mechanic_cash_advance_repayments", { mechanicCashAdvanceId: adv.id });
      setDetailRepayments(r);
    } catch { setDetailRepayments([]); }
  };

  const addRepayment = async () => {
    if (!detailAdv || +repayForm.amount <= 0) return;
    try {
      await invoke("add_mechanic_cash_advance_repayment", { adminId: admin?.id || null, mechanicCashAdvanceId: detailAdv.id, amount: +repayForm.amount || 0, notes: repayForm.notes || null });
      setRepayForm({ amount: "", notes: "" });
      loadRepayments(detailAdv);
      load();
    } catch (e) { alert("Gagal: " + e); }
  };

  const loadArchived = async () => {
    try {
      const r = await invoke<MechanicCashAdvance[]>("get_archived_mechanic_cash_advances");
      setArchived(r);
    } catch { setArchived([]); }
  };

  return (
    <div>
      <div className="card">
        <div className="card-header">
          <h3>Saldo Kasbon Mekanik</h3>
          <div style={{ display: "flex", gap: 8, alignItems: "center" }}>
            <button className="btn btn-outline btn-sm" onClick={() => { setShowArchive(true); loadArchived(); }}>
              <Archive size={14} /> Arsip
            </button>
            <div style={{ fontSize: 14, fontWeight: 600 }}>
              Total Outstanding: {fmt(totalOutstanding)}
            </div>
          </div>
        </div>
        <DataTable columns={columns} data={balances} exportFilename="saldo_kasbon_mekanik" onRowClick={setSelected} />
      </div>

      <Modal open={!!selected} title={`Detail Kasbon — ${selected?.employee_name || ""}`} onClose={() => { setSelected(null); setDetailAdv(null); setDetailRepayments([]); }}>
        {selected && (
          <>
            <p style={{ marginBottom: 12, fontSize: 13, color: "var(--text-muted)" }}>
              Total Kasbon: {fmt(selected.total_kasbon)} — Dibayar: {fmt(selected.total_repaid)} — Sisa: {fmt(selected.outstanding_balance)}
            </p>
            <table className="table" style={{ marginBottom: 12 }}>
              <thead>
                <tr>
                  <th>ID</th><th>Total</th><th>Dibayar</th><th>Sisa</th><th>Status</th><th>Tgl</th><th>Cicilan</th><th>Arsip</th>
                </tr>
              </thead>
              <tbody>
                {employeeAdvances.length === 0 && (
                  <tr><td colSpan={8} style={{ textAlign: "center", color: "var(--text-muted)" }}>Tidak ada data</td></tr>
                )}
                {employeeAdvances.map((adv) => (
                  <tr key={adv.id}>
                    <td>#{adv.id}</td>
                    <td>{fmt(adv.disbursed_amount)}</td>
                    <td>{fmt(adv.paid_amount)}</td>
                    <td>{fmt(adv.remaining)}</td>
                    <td><span className={`badge ${statusColors[adv.approval_status] || "badge-info"}`}>{statusLabels[adv.approval_status] || adv.approval_status}</span></td>
                    <td>{adv.request_date?.slice(0, 10) || "—"}</td>
                    <td>
                      <button className="btn btn-ghost btn-sm" style={{ color: "var(--primary)" }} onClick={() => loadRepayments(adv)} title="Lihat & Bayar Cicilan">
                        <DollarSign size={14} />
                      </button>
                    </td>
                    <td>
                      {adv.approval_status === "settled" && (
                        <button className="btn btn-ghost btn-sm" style={{ color: "var(--danger)" }} onClick={async () => {
                          if (!(await confirm({ message: "Arsipkan kasbon #" + adv.id + "?" }))) return;
                          try { await invoke("archive_records", { table: "mechanic_cash_advances", ids: [adv.id] }); load(); } catch (e) { alert("Gagal: " + e); }
                        }} title="Arsipkan">
                          <Archive size={14} />
                        </button>
                      )}
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </>
        )}
      </Modal>

      <Modal open={!!detailAdv} title={`Cicilan — ${detailAdv ? detailAdv.employee_name : ""} #${detailAdv?.id || ""}`} onClose={() => { setDetailAdv(null); setDetailRepayments([]); }}>
        {detailAdv && (
          <>
            <p style={{ marginBottom: 8, fontSize: 13, color: "var(--text-muted)" }}>
              Total: {fmt(detailAdv.amount)} — Dibayar: {fmt(detailAdv.paid_amount)} — Sisa: {fmt(detailAdv.remaining)}
            </p>
            <table className="table" style={{ marginBottom: 12 }}>
              <thead><tr><th>Tanggal</th><th>Jumlah</th><th>Sumber</th><th>Catatan</th></tr></thead>
              <tbody>
                {detailRepayments.length === 0 && <tr><td colSpan={4} style={{ textAlign: "center", color: "var(--text-muted)" }}>Belum ada cicilan</td></tr>}
                {detailRepayments.map((rp) => (
                  <tr key={rp.id}>
                    <td>{rp.date?.slice(0, 10)}</td>
                    <td>{fmt(rp.amount)}</td>
                    <td>{rp.source === "salary_deduction" ? "Pot. Gajih" : "Manual"}</td>
                    <td>{rp.notes || "—"}</td>
                  </tr>
                ))}
              </tbody>
            </table>
            {detailAdv.remaining > 0 && (
              <div>
                <h4 style={{ fontSize: 14, marginBottom: 8 }}>Bayar Cicilan Baru</h4>
                <div className="form-row">
                  <div className="form-group">
                    <label>Jumlah (Rp)</label>
                    <input type="number" min={1} value={repayForm.amount} onChange={(e) => setRepayForm({ ...repayForm, amount: e.target.value })} max={detailAdv.remaining} placeholder="0" />
                  </div>
                  <div className="form-group">
                    <label>Catatan</label>
                    <input value={repayForm.notes} onChange={(e) => setRepayForm({ ...repayForm, notes: e.target.value })} placeholder="Opsional" />
                  </div>
                </div>
                <button className="btn btn-primary" onClick={addRepayment} disabled={+repayForm.amount <= 0 || +repayForm.amount > detailAdv.remaining}>
                  Bayar Rp{+repayForm.amount > 0 ? " " + (+repayForm.amount).toLocaleString("id-ID") : ""}
                </button>
              </div>
            )}
          </>
        )}
      </Modal>

      <ArchiveModal
        open={showArchive}
        title="Tampilkan Arsip — Kasbon Mekanik"
        onClose={() => setShowArchive(false)}
        archived={archived}
        columns={[
          { key: "id", label: "ID", render: (r: any) => `#${r.id}` },
          { key: "employee", label: "Mekanik", render: (r: any) => r.employee_name },
          { key: "amount", label: "Jumlah", render: (r: any) => fmt(r.amount) },
        ]}
        onRestore={async (item) => { try { await invoke("unarchive_record", { table: "mechanic_cash_advances", id: item.id }); loadArchived(); load(); } catch (e) { alert("Gagal: " + e); } }}
      />
    </div>
  );
}
