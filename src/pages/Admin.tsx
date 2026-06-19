import { invoke } from "@tauri-apps/api/core";
import { useEffect, useState } from "react";
import { Database, Plus, Pencil, Trash2 } from "lucide-react";
import { useAuth } from "../hooks/useAuth";
import { useConfirm } from "../hooks/useConfirm";
import type { AdminInfo } from "../types";
import Modal from "../components/Modal";

export default function Admin() {
  const { admin, setAdmin } = useAuth();
  const [admins, setAdmins] = useState<AdminInfo[]>([]);
  const [username, setUsername] = useState("");
  const [pin, setPin] = useState("");
  const [confirmPin, setConfirmPin] = useState("");
  const [role, setRole] = useState("admin");
  const [saved, setSaved] = useState(false);
  const [error, setError] = useState("");
  const [clearing, setClearing] = useState(false);
  const [clearMsg, setClearMsg] = useState("");
  const [showClearConfirm, setShowClearConfirm] = useState(false);
  const [editId, setEditId] = useState<number | null>(null);
  const confirm = useConfirm();

  const load = () => {
    invoke<AdminInfo[]>("get_admins").then(setAdmins).catch(console.error);
  };
  useEffect(load, []);

  const selectAdmin = (a: AdminInfo) => {
    setUsername(a.username);
    setRole(a.role);
    setEditId(a.id);
    setPin("");
    setConfirmPin("");
    setError("");
  };

  const addNew = () => {
    setUsername("");
    setPin("");
    setConfirmPin("");
    setRole("admin");
    setEditId(null);
    setError("");
  };

  const handleSave = async () => {
    setError("");
    if (!username.trim()) {
      setError("Username harus diisi");
      return;
    }
    if (editId) {
      if (pin && pin.length < 4) {
        setError("PIN minimal 4 karakter");
        return;
      }
      if (pin && pin !== confirmPin) {
        setError("PIN tidak cocok");
        return;
      }
    } else {
      if (pin.length < 4) {
        setError("PIN minimal 4 karakter");
        return;
      }
      if (pin !== confirmPin) {
        setError("PIN tidak cocok");
        return;
      }
    }
    try {
      const result = await invoke<AdminInfo>("save_admin", {
        username: username.trim(),
        pin: editId && !pin ? null : pin,
        role,
        editId,
        adminId: admin?.id ?? null,
      });
      setSaved(true);
      setPin("");
      setConfirmPin("");
      load();
      if (admin && editId === admin.id) {
        setAdmin(result);
      }
      setTimeout(() => setSaved(false), 2000);
    } catch (e) {
      setError(String(e));
    }
  };

  const handleClear = () => {
    if (!admin) return;
    setShowClearConfirm(true);
  };

  const handleDelete = async (id: number, username: string) => {
    if (!(await confirm({ message: `Hapus akun "${username}"?` }))) return;
    if (!admin) return;
    try {
      await invoke("delete_admin", { adminId: admin.id, id });
      load();
    } catch (e) {
      alert("Gagal: " + e);
    }
  };

  const confirmClear = async () => {
    if (!admin) return;
    setShowClearConfirm(false);
    setClearing(true);
    setClearMsg("");
    try {
      await invoke("clear_all_data", { adminId: admin.id });
      setClearMsg("Semua data berhasil dihapus ✓ (nomor ID reset ke #1)");
    } catch (e) {
      setClearMsg("Gagal: " + e);
    } finally {
      setClearing(false);
    }
  };

  return (
    <div>
      <div className="card">
        <div className="card-header">
          <h3>Daftar Akun</h3>
          <button className="btn btn-primary" onClick={addNew}>
            <Plus size={16} /> Tambah Baru
          </button>
        </div>
        <div className="table-wrapper compact-table">
          <table className="table">
            <thead>
              <tr>
                <th>ID</th>
                <th>Username</th>
                <th>Role</th>
                <th></th>
              </tr>
            </thead>
            <tbody>
              {admins.length === 0 && (
                <tr>
                  <td colSpan={4} style={{ textAlign: "center", color: "var(--text-muted)" }}>
                    Belum ada akun
                  </td>
                </tr>
              )}
              {admins.map((a) => (
                <tr
                  key={a.id}
                  onClick={() => selectAdmin(a)}
                  style={{
                    cursor: "pointer",
                    background:
                      a.id === editId ? "var(--bg-active, rgba(59,130,246,0.08))" : undefined,
                  }}
                >
                  <td>{a.id}</td>
                  <td>{a.username}</td>
                  <td>
                    <span
                      className={`badge ${a.role === "owner" ? "badge-warning" : "badge-info"}`}
                    >
                      {a.role}
                    </span>
                  </td>
                  <td style={{ display: "flex", gap: 4, alignItems: "center" }}>
                    <Pencil size={14} />
                    {admin?.role === "owner" && a.role !== "owner" && (
                      <button
                        className="btn btn-ghost btn-sm"
                        style={{ color: "var(--danger)", padding: 0 }}
                        onClick={(e) => {
                          e.stopPropagation();
                          handleDelete(a.id, a.username);
                        }}
                        title="Hapus admin"
                      >
                        <Trash2 size={14} />
                      </button>
                    )}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      </div>

      <div className="card">
        <div className="card-header">
          <h3>{editId ? `Edit Akun: ${username}` : "Tambah Akun Baru"}</h3>
        </div>
        <div style={{ maxWidth: 400 }}>
          <div className="form-group">
            <label>Username</label>
            <input type="text" value={username} onChange={(e) => setUsername(e.target.value)} />
          </div>
          <div className="form-group">
            <label>PIN Baru</label>
            <input
              type="password"
              value={pin}
              onChange={(e) => setPin(e.target.value)}
              placeholder="Minimal 4 karakter"
            />
          </div>
          <div className="form-group">
            <label>Konfirmasi PIN</label>
            <input
              type="password"
              value={confirmPin}
              onChange={(e) => setConfirmPin(e.target.value)}
              placeholder="Ulangi PIN"
            />
          </div>
          <div className="form-group">
            <label>Role</label>
            <select value={role} onChange={(e) => setRole(e.target.value)}>
              <option value="admin">Admin</option>
              <option value="owner">Owner</option>
            </select>
          </div>
          {error && <p style={{ color: "var(--danger)", fontSize: 13, marginTop: 4 }}>{error}</p>}
          <div style={{ marginTop: 8, display: "flex", alignItems: "center", gap: 12 }}>
            <button className="btn btn-primary" onClick={handleSave}>
              {editId ? "Simpan Perubahan" : "Tambah Akun"}
            </button>
            {saved && (
              <span style={{ color: "var(--success)", fontSize: 13, fontWeight: 500 }}>
                Tersimpan ✓
              </span>
            )}
          </div>
        </div>
      </div>

      {admin?.role === "owner" && (
        <div className="card">
          <div className="card-header">
            <h3>
              <Database size={16} /> Reset Database
            </h3>
          </div>
          <div style={{ fontSize: 13, color: "var(--text-secondary)", lineHeight: 1.8 }}>
            <p>
              Hapus semua data transaksi, master data, dan file yang terupload. Akun admin/owner
              tetap aman.
            </p>
            <p style={{ fontSize: 12, color: "var(--danger)", marginTop: 4 }}>
              Tindakan ini tidak dapat dibatalkan!
            </p>
            <div style={{ marginTop: 12, display: "flex", alignItems: "center", gap: 12 }}>
              <button className="btn btn-danger" onClick={handleClear} disabled={clearing}>
                <Database size={16} /> {clearing ? "Menghapus..." : "Hapus Semua Data"}
              </button>
              {clearMsg && (
                <span
                  style={{
                    color: clearMsg.includes("Gagal") ? "var(--danger)" : "var(--success)",
                    fontSize: 13,
                    fontWeight: 500,
                  }}
                >
                  {clearMsg}
                </span>
              )}
            </div>
          </div>
        </div>
      )}

      <div className="card">
        <div className="card-header">
          <h3>Tentang Aplikasi</h3>
        </div>
        <div style={{ fontSize: 13, color: "var(--text-secondary)", lineHeight: 1.8 }}>
          <p>
            <strong>JPP Manager</strong> v0.1.0
          </p>
          <p>Manajemen Armada & Inventaris — PT Jaya Pasifik Permana</p>
          <p>Database: SQLite Offline</p>
        </div>
      </div>

      <Modal
        open={showClearConfirm}
        title="Konfirmasi Hapus Semua Data"
        onClose={() => setShowClearConfirm(false)}
      >
        <p style={{ marginBottom: 12, lineHeight: 1.6 }}>
          Anda yakin ingin menghapus <strong>SEMUA</strong> data berikut?
        </p>
        <ul style={{ marginLeft: 20, lineHeight: 2 }}>
          <li>Semua data transaksi (invoice, POD, PO, pembayaran, dll)</li>
          <li>Semua data master (klien, supplier, kendaraan, driver, dll)</li>
          <li>Semua file upload (foto, dokumen)</li>
        </ul>
        <p style={{ color: "var(--success)", fontWeight: 500, margin: "8px 0" }}>
          Akun admin/owner tetap aman.
        </p>
        <p style={{ color: "var(--warning)", fontSize: 13 }}>
          Nomor ID akan direset &mdash; record baru mulai dari #1.
        </p>
        <p style={{ color: "var(--danger)", fontSize: 13, marginTop: 8 }}>
          Tindakan ini tidak dapat dibatalkan!
        </p>
        <div className="modal-actions" style={{ marginTop: 16 }}>
          <button className="btn btn-outline" onClick={() => setShowClearConfirm(false)}>
            Batal
          </button>
          <button className="btn btn-danger" onClick={confirmClear}>
            Ya, Hapus Semua
          </button>
        </div>
      </Modal>
    </div>
  );
}
