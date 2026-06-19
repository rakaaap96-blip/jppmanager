import { useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { useAuth } from "../hooks/useAuth";

const buttonStyles = "btn btn-outline";

export default function Maintenance() {
  const { admin } = useAuth();
  const [status, setStatus] = useState<string | null>(null);
  const [loadingAction, setLoadingAction] = useState<string | null>(null);
  const [archiveMonths, setArchiveMonths] = useState(6);

  const runAction = async (action: string) => {
    if (!admin) return;
    setStatus(null);
    setLoadingAction(action);
    try {
      if (action === "archive") {
        const moved = await invoke<number>("archive_old_audit_logs", {
          adminId: Number(admin.id),
          months: archiveMonths,
        });
        setStatus(`Arsip berhasil: ${moved} baris dipindahkan.`);
      } else {
        const result = await invoke<string>("run_maintenance", {
          adminId: Number(admin.id),
          action: action === "optimize" ? "vacuum" : action,
        });
        setStatus(`Selesai: ${result}`);
      }
    } catch (err) {
      setStatus(`Gagal: ${String(err)}`);
    } finally {
      setLoadingAction(null);
    }
  };

  return (
    <div>
      <div className="card">
        <div className="card-header">
          <h3>Maintenance Database</h3>
        </div>
        <div className="card-body">
          <div className="form-group">
            <label>Backup Database</label>
            <p className="text-muted">Membuat cadangan file database saat ini ke folder backups.</p>
            <button
              className={buttonStyles}
              onClick={() => runAction("backup")}
              disabled={loadingAction !== null}
            >
              {loadingAction === "backup" ? "Mencadangkan..." : "Backup Database"}
            </button>
          </div>
          <div className="form-group">
            <label>Optimize Database</label>
            <p className="text-muted">
              Jalankan VACUUM untuk merapikan database dan mengurangi ukuran file.
            </p>
            <button
              className={buttonStyles}
              onClick={() => runAction("optimize")}
              disabled={loadingAction !== null}
            >
              {loadingAction === "optimize" ? "Mengoptimalkan..." : "Optimize Database"}
            </button>
          </div>
          <div className="form-group">
            <label>Archive Audit Logs</label>
            <p className="text-muted">
              Pindahkan riwayat aktivitas lama ke arsip untuk menjaga ukuran tabel audit tetap
              kecil.
            </p>
            <div style={{ display: "flex", gap: 12, flexWrap: "wrap", alignItems: "center" }}>
              <input
                type="number"
                min={1}
                max={36}
                value={archiveMonths}
                onChange={(e) => setArchiveMonths(Number(e.target.value))}
                style={{ width: 90 }}
              />
              <span style={{ alignSelf: "center" }}>bulan ke belakang</span>
              <button
                className={buttonStyles}
                onClick={() => runAction("archive")}
                disabled={loadingAction !== null}
              >
                {loadingAction === "archive" ? "Mengarsipkan..." : "Archive Audit Logs"}
              </button>
            </div>
          </div>
          {status && (
            <div className="empty-state" style={{ marginTop: 16 }}>
              <p>{status}</p>
            </div>
          )}
        </div>
      </div>
    </div>
  );
}
