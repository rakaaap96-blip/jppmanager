import { invoke } from "@tauri-apps/api/core";
import { useEffect, useState } from "react";
import { CheckSquare, Plus, Trash2 } from "lucide-react";
import Modal from "../components/Modal";

interface Todo {
  id: number;
  title: string;
  description: string | null;
  done: boolean;
  dueDate: string | null;
  createdAt: string;
}

export default function Todos() {
  const [todos, setTodos] = useState<Todo[]>([]);
  const [show, setShow] = useState(false);
  const [form, setForm] = useState({ title: "", description: "", due_date: "" });

  const load = () => {
    invoke<Todo[]>("get_todos").then(setTodos).catch(console.error);
  };
  useEffect(load, []);

  const handleToggle = async (id: number) => {
    try {
      await invoke("toggle_todo", { id });
      load();
    } catch (e) {
      console.error(e);
    }
  };

  const handleDelete = async (id: number) => {
    try {
      await invoke("delete_todo", { id });
      load();
    } catch (e) {
      alert("Gagal menghapus: " + e);
    }
  };

  const addTodo = async () => {
    try {
      await invoke("add_todo", {
        title: form.title,
        description: form.description || null,
        dueDate: form.due_date || null,
      });
      setShow(false);
      setForm({ title: "", description: "", due_date: "" });
      load();
    } catch (e) {
      alert("Gagal: " + e);
    }
  };

  return (
    <div>
      <div className="card">
        <div className="card-header">
          <h3>To-Do List Admin</h3>
          <button className="btn btn-primary" onClick={() => setShow(true)}>
            <Plus size={16} />
            Tambah
          </button>
        </div>
        {todos.length === 0 ? (
          <div className="empty-state">
            <CheckSquare size={48} />
            <p>Belum ada tugas</p>
          </div>
        ) : (
          todos.map((t) => (
            <div key={t.id} className="todo-item">
              <input
                type="checkbox"
                className="todo-checkbox"
                checked={t.done}
                onChange={() => handleToggle(t.id)}
              />
              <div className="todo-content">
                <div className={`todo-title ${t.done ? "done" : ""}`}>{t.title}</div>
                {t.description && <div className="todo-desc">{t.description}</div>}
                {t.dueDate && <div className="todo-due">Jatuh tempo: {t.dueDate}</div>}
              </div>
              <div className="todo-actions">
                <button className="btn btn-ghost btn-sm" onClick={() => handleDelete(t.id)}>
                  <Trash2 size={14} />
                </button>
              </div>
            </div>
          ))
        )}
      </div>

      <Modal open={show} title="Tambah Tugas" onClose={() => setShow(false)}>
        <div className="form-group">
          <label>Judul Tugas *</label>
          <input
            value={form.title}
            onChange={(e) => setForm({ ...form, title: e.target.value })}
            placeholder="Beli oli baru"
          />
        </div>
        <div className="form-group">
          <label>Deskripsi</label>
          <textarea
            value={form.description}
            onChange={(e) => setForm({ ...form, description: e.target.value })}
          />
        </div>
        <div className="form-group">
          <label>Jatuh Tempo</label>
          <input
            type="date"
            value={form.due_date}
            onChange={(e) => setForm({ ...form, due_date: e.target.value })}
          />
        </div>
        <div className="modal-actions">
          <button className="btn btn-outline" onClick={() => setShow(false)}>
            Batal
          </button>
          <button className="btn btn-primary" onClick={addTodo}>
            Tambah
          </button>
        </div>
      </Modal>
    </div>
  );
}
