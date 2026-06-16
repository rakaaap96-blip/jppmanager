
import { Archive, RotateCcw } from "lucide-react";
import Modal from "./Modal";

// eslint-disable-next-line @typescript-eslint/no-explicit-any
type AnyItem = any;

interface ArchiveCol {
  key: string;
  label: string;
  render: (item: AnyItem) => React.ReactNode;
}

interface ArchiveModalProps {
  open: boolean;
  title: string;
  onClose: () => void;
  archived: AnyItem[];
  columns: ArchiveCol[];
  onRestore: (item: AnyItem) => Promise<void>;
}

export default function ArchiveModal({ open, title, onClose, archived, columns, onRestore }: ArchiveModalProps) {
  const grouped = archived.reduce<Record<string, AnyItem[]>>((acc, item) => {
    const m = (item.archived_at || "").slice(0, 7) || "-";
    if (!acc[m]) acc[m] = [];
    acc[m].push(item);
    return acc;
  }, {});
  const monthKeys = Object.keys(grouped).sort((a, b) => b.localeCompare(a));

  return (
    <Modal open={open} title={title} onClose={onClose}>
      {archived.length === 0 ? (
        <div className="empty-state">
          <Archive size={48} />
          <p>Belum ada data arsip</p>
        </div>
      ) : (
        <div className="table-wrapper">
          <table>
            <thead>
              <tr>
                {columns.map((col) => <th key={col.key}>{col.label}</th>)}
                <th>Aksi</th>
              </tr>
            </thead>
            <tbody>
              {monthKeys.flatMap((month) => [
                <tr key={month} style={{ background: "var(--bg-muted)" }}>
                  <td colSpan={columns.length + 1} style={{ padding: "8px 12px", fontWeight: 600, color: "var(--text-muted)" }}>
                    {month === "-" ? "Tidak diketahui" : new Date(month + "-01").toLocaleDateString("id-ID", { year: "numeric", month: "long" })}
                  </td>
                </tr>,
                ...grouped[month].map((item) => (
                  <tr key={item.id ?? `${month}-${grouped[month].indexOf(item)}`}>
                    {columns.map((col) => <td key={col.key}>{col.render(item)}</td>)}
                    <td>
                      <button className="btn btn-ghost btn-sm" style={{ color: "var(--primary)" }} onClick={() => onRestore(item)} title="Kembalikan">
                        <RotateCcw size={14} />
                      </button>
                    </td>
                  </tr>
                ))
              ])}
            </tbody>
          </table>
        </div>
      )}
    </Modal>
  );
}