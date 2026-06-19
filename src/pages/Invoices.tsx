import { invoke } from "@tauri-apps/api/core";
import { useEffect, useState } from "react";
import { FileText, Plus, Archive } from "lucide-react";
import { useAuth } from "../hooks/useAuth";
import { useConfirm } from "../hooks/useConfirm";
import Modal from "../components/Modal";
import ArchiveModal from "../components/ArchiveModal";
import type { Invoice, Client } from "../types";

function StatusBadge({ status }: { status: string }) {
  const cls =
    status === "Lunas" ? "badge-success" : status === "Angsuran" ? "badge-warning" : "badge-danger";
  return <span className={`badge ${cls}`}>{status}</span>;
}

export default function Invoices() {
  const { admin } = useAuth();
  const [invoices, setInvoices] = useState<Invoice[]>([]);
  const [clients, setClients] = useState<Client[]>([]);
  const [showInv, setShowInv] = useState(false);
  const [showPay, setShowPay] = useState<number | null>(null);
  const [invForm, setInvForm] = useState({
    clientId: 0,
    total: "",
    dueDate: "",
    attachedDeliveryOrders: "",
  });
  const [payForm, setPayForm] = useState({ amount: "", method: "Tunai" });
  const [sel, setSel] = useState<Set<number>>(new Set());
  const [showArchive, setShowArchive] = useState(false);
  const [archived, setArchived] = useState<Invoice[]>([]);
  const [filterClient, setFilterClient] = useState("");
  const [filterStatus, setFilterStatus] = useState("");
  const confirm = useConfirm();

  const load = () => {
    invoke<Invoice[]>("get_invoices").then(setInvoices).catch(console.error);
    invoke<Client[]>("get_clients").then(setClients).catch(console.error);
  };
  useEffect(load, []);

  const filtered = invoices.filter((inv) => {
    if (filterClient && inv.clientId !== +filterClient) return false;
    if (filterStatus && inv.status !== filterStatus) return false;
    return true;
  });

  const loadArchived = async () => {
    try {
      const r = await invoke<Invoice[]>("get_archived_invoices");
      setArchived(r);
    } catch {
      setArchived([]);
    }
  };

  const addInvoice = async () => {
    try {
      if (!invForm.clientId) {
        alert("Pilih klien terlebih dahulu.");
        return;
      }
      if (+invForm.total <= 0) {
        alert("Total invoice harus lebih dari 0.");
        return;
      }
      await invoke("add_invoice", {
        clientId: invForm.clientId,
        total: +invForm.total || 0,
        dueDate: invForm.dueDate || null,
        attachedDeliveryOrders: invForm.attachedDeliveryOrders
          ? +invForm.attachedDeliveryOrders
          : 0,
        adminId: admin?.id ?? null,
      });
      setShowInv(false);
      setInvForm({ clientId: 0, total: "", dueDate: "", attachedDeliveryOrders: "" });
      load();
    } catch (e) {
      alert("Gagal membuat invoice: " + e);
    }
  };

  const addPayment = async () => {
    try {
      if (showPay === null) return;
      await invoke("add_payment", {
        adminId: admin?.id ?? null,
        invoiceId: showPay,
        amount: +payForm.amount || 0,
        method: payForm.method,
      });
      setShowPay(null);
      setPayForm({ amount: "", method: "Tunai" });
      load();
    } catch (e) {
      alert("Gagal mencatat pembayaran: " + e);
    }
  };

  const toggle = (id: number) => {
    setSel((prev) => {
      const next = new Set(prev);
      if (next.has(id)) next.delete(id);
      else next.add(id);
      return next;
    });
  };

  const toggleAll = () => {
    const lunas = filtered.filter((i) => i.status === "Lunas").map((i) => i.id);
    if (lunas.every((id) => sel.has(id))) {
      setSel(new Set());
    } else {
      setSel(new Set(lunas));
    }
  };

  const archiveSelected = async () => {
    if (sel.size === 0) return;
    if (!(await confirm({ message: `Arsipkan ${sel.size} data invoice?` }))) return;
    try {
      await invoke("archive_records", { table: "invoices", ids: Array.from(sel) });
      setSel(new Set());
      load();
    } catch (e) {
      alert("Gagal mengarsip: " + e);
    }
  };

  const clientName = (id: number) => clients.find((c) => c.id === id)?.name || `Klien #${id}`;

  const allLunasSelected =
    filtered.filter((i) => i.status === "Lunas").length > 0 &&
    filtered.filter((i) => i.status === "Lunas").every((i) => sel.has(i.id));

  return (
    <div className="page-container">
      <div className="card">
        <div className="card-header">
          <h3>Invoice</h3>
          <div style={{ display: "flex", gap: 8 }}>
            <button
              className="btn btn-outline"
              onClick={() => {
                setShowArchive(true);
                loadArchived();
              }}
            >
              <Archive size={16} /> Tampilkan Arsip
            </button>
            <button className="btn btn-primary" disabled={sel.size === 0} onClick={archiveSelected}>
              Arsipkan {sel.size > 0 && `(${sel.size})`}
            </button>
            <button className="btn btn-primary" onClick={() => setShowInv(true)}>
              <Plus size={16} />
              Invoice Baru
            </button>
          </div>
        </div>

        <div style={{ display: "flex", gap: 8, padding: "0 24px 16px", alignItems: "center" }}>
          <select
            value={filterClient}
            onChange={(e) => setFilterClient(e.target.value)}
            style={{ maxWidth: 200 }}
          >
            <option value="">Semua Klien</option>
            {clients.map((c) => (
              <option key={c.id} value={c.id}>
                {c.name}
              </option>
            ))}
          </select>
          <select
            value={filterStatus}
            onChange={(e) => setFilterStatus(e.target.value)}
            style={{ maxWidth: 160 }}
          >
            <option value="">Semua Status</option>
            <option value="Piutang">Piutang</option>
            <option value="Angsuran">Angsuran</option>
            <option value="Lunas">Lunas</option>
          </select>
        </div>

        <div className="table-wrapper compact-table">
          <table>
            <thead>
              <tr>
                <th style={{ width: 40 }}>
                  <input
                    type="checkbox"
                    checked={allLunasSelected}
                    onChange={toggleAll}
                    disabled={filtered.filter((i) => i.status === "Lunas").length === 0}
                  />
                </th>
                <th>ID</th>
                <th>Klien</th>
                <th>Total</th>
                <th>Dibyr</th>
                <th>Sisa</th>
                <th>Sts</th>
                <th>DO</th>
                <th>Aksi</th>
              </tr>
            </thead>
            <tbody>
              {filtered.length === 0 ? (
                <tr>
                  <td colSpan={9}>
                    <div className="empty-state">
                      <FileText size={48} />
                      <p>Belum ada invoice</p>
                    </div>
                  </td>
                </tr>
              ) : (
                filtered.map((inv) => {
                  const canArchive = inv.status === "Lunas";
                  const sisa = Math.max(0, inv.total - inv.paid);
                  return (
                    <tr key={inv.id}>
                      <td>
                        <input
                          type="checkbox"
                          checked={sel.has(inv.id)}
                          disabled={!canArchive}
                          title={!canArchive ? "Belum Lunas" : ""}
                          onChange={() => toggle(inv.id)}
                        />
                      </td>
                      <td style={{ fontWeight: 600 }}>#{inv.id}</td>
                      <td>{clientName(inv.clientId)}</td>
                      <td>{inv.total.toLocaleString("id-ID")}</td>
                      <td>{inv.paid.toLocaleString("id-ID")}</td>
                      <td style={{ fontWeight: 600 }}>{sisa.toLocaleString("id-ID")}</td>
                      <td>
                        <StatusBadge status={inv.status} />
                      </td>
                      <td>{inv.attachedDeliveryOrders}</td>
                      <td>
                        {inv.status !== "Lunas" && (
                          <button
                            className="btn btn-ghost btn-sm"
                            onClick={() => {
                              setShowPay(inv.id);
                              setPayForm({ amount: String(sisa), method: "Tunai" });
                            }}
                          >
                            Bayar
                          </button>
                        )}
                      </td>
                    </tr>
                  );
                })
              )}
            </tbody>
          </table>
        </div>
      </div>

      <ArchiveModal
        open={showArchive}
        title="Tampilkan Arsip — Invoice"
        onClose={() => setShowArchive(false)}
        archived={archived}
        columns={[
          { key: "id", label: "ID", render: (r) => `#${r.id}` },
          { key: "client", label: "Klien", render: (r) => clientName(r.clientId) },
          { key: "total", label: "Total", render: (r) => (r.total || 0).toLocaleString("id-ID") },
        ]}
        onRestore={async (item) => {
          try {
            await invoke("unarchive_record", { table: "invoices", id: item.id });
            loadArchived();
            load();
          } catch (e) {
            alert("Gagal: " + e);
          }
        }}
      />

      <Modal open={showInv} title="Invoice Baru" onClose={() => setShowInv(false)}>
        <div className="form-group">
          <label>Klien</label>
          <select
            value={invForm.clientId}
            onChange={(e) => setInvForm({ ...invForm, clientId: +e.target.value })}
          >
            <option value={0}>Pilih klien...</option>
            {clients.map((c) => (
              <option key={c.id} value={c.id}>
                {c.name}
              </option>
            ))}
          </select>
        </div>
        <div className="form-group">
          <label>Total (Rp)</label>
          <input
            type="number"
            min={0}
            value={invForm.total}
            onChange={(e) => setInvForm({ ...invForm, total: e.target.value })}
          />
        </div>
        <div className="form-group">
          <label>Jatuh Tempo</label>
          <input
            type="date"
            value={invForm.dueDate}
            onChange={(e) => setInvForm({ ...invForm, dueDate: e.target.value })}
          />
        </div>
        <div className="form-group">
          <label>Jumlah Delivery Order</label>
          <input
            type="number"
            value={invForm.attachedDeliveryOrders}
            onChange={(e) => setInvForm({ ...invForm, attachedDeliveryOrders: e.target.value })}
          />
        </div>
        <div className="modal-actions">
          <button className="btn btn-outline" onClick={() => setShowInv(false)}>
            Batal
          </button>
          <button className="btn btn-primary" onClick={addInvoice}>
            Buat Invoice
          </button>
        </div>
      </Modal>

      <Modal open={showPay !== null} title="Catat Pembayaran" onClose={() => setShowPay(null)}>
        <div className="form-group">
          <label>Jumlah Bayar (Rp)</label>
          <input
            type="number"
            min={0}
            value={payForm.amount}
            onChange={(e) => setPayForm({ ...payForm, amount: e.target.value })}
          />
        </div>
        <div className="form-group">
          <label>Metode</label>
          <select
            value={payForm.method}
            onChange={(e) => setPayForm({ ...payForm, method: e.target.value })}
          >
            <option>Tunai</option>
            <option>Transfer</option>
            <option>Cek</option>
          </select>
        </div>
        <div className="modal-actions">
          <button className="btn btn-outline" onClick={() => setShowPay(null)}>
            Batal
          </button>
          <button className="btn btn-success" onClick={addPayment}>
            Simpan Bayar
          </button>
        </div>
      </Modal>
    </div>
  );
}
