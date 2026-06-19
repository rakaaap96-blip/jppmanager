import { useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { LogIn } from "lucide-react";
import logoSrc from "../assets/logo.png";
import type { AdminInfo } from "../types";

interface LoginModalProps {
  open: boolean;
  onLogin: (info: AdminInfo) => void;
}

export default function LoginModal({ open, onLogin }: LoginModalProps) {
  const [username, setUsername] = useState("admin");
  const [pin, setPin] = useState("");
  const [error, setError] = useState("");
  const [loading, setLoading] = useState(false);

  if (!open) return null;

  const handleLogin = async () => {
    setLoading(true);
    setError("");
    try {
      const info = await invoke<AdminInfo | null>("verify_admin", { username, pin });
      if (info) {
        setPin("");
        onLogin(info);
      } else {
        setError("Username atau PIN salah");
      }
    } catch (e) {
      setError(String(e));
    } finally {
      setLoading(false);
    }
  };

  return (
    <div className="login-overlay">
      <div className="login-card">
        <img
          src={logoSrc}
          alt="JPP"
          className="login-logo"
          style={{ objectFit: "contain", padding: 8 }}
        />
        <h2>E-Manager</h2>
        <p className="login-subtitle">Masuk untuk melanjutkan</p>
        <div className="login-form">
          <div className="form-group">
            <label>Username</label>
            <input
              value={username}
              onChange={(e) => setUsername(e.target.value)}
              onKeyDown={(e) => {
                if (e.key === "Enter" && !loading) handleLogin().catch(console.error);
              }}
              autoFocus
            />
          </div>
          <div className="form-group">
            <label>PIN</label>
            <input
              type="password"
              value={pin}
              onChange={(e) => setPin(e.target.value)}
              onKeyDown={(e) => {
                if (e.key === "Enter" && !loading) handleLogin().catch(console.error);
              }}
              placeholder="******"
            />
          </div>
          {error && <p className="login-error">{error}</p>}
          <button className="btn btn-primary login-btn" onClick={handleLogin} disabled={loading}>
            <LogIn size={16} />
            {loading ? "Memeriksa..." : "Login"}
          </button>
        </div>
      </div>
    </div>
  );
}
