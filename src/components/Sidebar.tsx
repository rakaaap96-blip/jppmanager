import { useState, useEffect, useMemo } from "react";
import { useAuth } from "../hooks/useAuth";
import logoSrc from "../assets/logo.png";
import {
  LayoutDashboard, Package, Truck, Store, Users, FileText, ListTodo,
  FileBarChart, Settings, LogOut, Wrench, UserCircle, DollarSign,
  History, ShoppingCart, Bell,
  ChevronDown, Database, ArrowLeftRight, MoreHorizontal, CheckSquare,
  Menu, ChevronLeft
} from "lucide-react";

interface NavChild {
  id: string;
  label: string;
  icon: React.ComponentType<{ size?: number }>;
}

interface NavSection {
  id: string;
  label: string;
  icon: React.ComponentType<{ size?: number }>;
  children: NavChild[];
}

interface SidebarProps {
  active: string;
  onNavigate: (page: string) => void;
  onLogout: () => void;
  collapsed: boolean;
  onToggle: () => void;
}

function isChildOf(sectionId: string, pageId: string, role: string): boolean {
  if (sectionId === "owner_dashboard") return pageId === "owner_dashboard";
  if (sectionId === "approvals") return pageId === "approvals";
  if (sectionId === "data") return ["inventory","vehicles","suppliers","clients","employees","drivers"].includes(pageId);
  if (sectionId === "transactions") return ["repairs","expense_requests","purchase_orders","supplier_invoices","invoices","travel_permits","travel_money","proof_of_delivery"].includes(pageId);
  if (sectionId === "employee_transactions") return ["cash_advances","cash_advance_balance","mechanic_cash_advances","mechanic_cash_advance_balance","mechanic_salaries", ...(role === "owner" ? ["admin_cash_advances","admin_cash_advance_balance","admin_salaries"] : [])].includes(pageId);
  if (sectionId === "reports") return ["reports","audit_logs"].includes(pageId);
  if (sectionId === "others") return ["reminders","todos","admin"].includes(pageId);
  return false;
}

function buildSections(role: string): NavSection[] {
  const result: NavSection[] = [];
  if (role === "owner") {
    result.push({
      id: "owner_dashboard",
      label: "Dashboard Owner",
      icon: LayoutDashboard,
      children: [{ id: "owner_dashboard", label: "Dashboard Owner", icon: LayoutDashboard }],
    });
  }
  result.push(
    {
      id: "dashboard",
      label: "Dashboard",
      icon: LayoutDashboard,
      children: [],
    },
    {
      id: "approvals",
      label: "Persetujuan",
      icon: CheckSquare,
      children: [{ id: "approvals", label: "Persetujuan", icon: CheckSquare }],
    },
    {
      id: "data",
      label: "Data Master",
      icon: Database,
      children: [
        { id: "inventory", label: "Inventaris", icon: Package },
        { id: "vehicles", label: "Kendaraan", icon: Truck },
        { id: "suppliers", label: "Supplier", icon: Store },
        { id: "clients", label: "Klien", icon: Users },
        { id: "employees", label: "Karyawan", icon: Wrench },
        { id: "drivers", label: "Driver", icon: UserCircle },
      ],
    },
    {
      id: "transactions",
      label: "Transaksi",
      icon: ArrowLeftRight,
      children: [
        { id: "repairs", label: "Perbaikan & Servis", icon: Wrench },
        { id: "expense_requests", label: "Pengajuan Biaya", icon: DollarSign },
        { id: "purchase_orders", label: "Purchase Order", icon: ShoppingCart },
        { id: "supplier_invoices", label: "Invoice Supplier", icon: FileText },
        { id: "invoices", label: "Invoice", icon: FileText },
        { id: "travel_permits", label: "Surat Izin Jalan", icon: FileText },
        { id: "travel_money", label: "Uang Jalan", icon: DollarSign },
        { id: "proof_of_delivery", label: "Proof of Delivery", icon: FileText },
      ],
    },
    {
      id: "employee_transactions",
      label: "Transaksi Karyawan",
      icon: Users,
      children: [
        { id: "cash_advances", label: "Kasbon Driver", icon: DollarSign },
        { id: "cash_advance_balance", label: "Saldo Kasbon Driver", icon: DollarSign },
        { id: "mechanic_cash_advances", label: "Kasbon Mekanik", icon: DollarSign },
        { id: "mechanic_cash_advance_balance", label: "Saldo Kasbon Mekanik", icon: DollarSign },
        { id: "mechanic_salaries", label: "Gajih Mekanik", icon: DollarSign },
        ...(role === "owner"
          ? [
              { id: "admin_cash_advances", label: "Kasbon Admin", icon: DollarSign } as NavChild,
              { id: "admin_cash_advance_balance", label: "Saldo Kasbon Admin", icon: DollarSign } as NavChild,
              { id: "admin_salaries", label: "Gajih Admin", icon: DollarSign } as NavChild,
            ]
          : []),
      ],
    },
    {
      id: "reports",
      label: "Laporan",
      icon: FileBarChart,
      children: [
        { id: "reports", label: "Pusat Laporan", icon: FileBarChart },
        { id: "audit_logs", label: "Riwayat Aktivitas", icon: History },
      ],
    },
    {
      id: "others",
      label: "Lainnya",
      icon: MoreHorizontal,
      children: [
        { id: "reminders", label: "Pengingat", icon: Bell },
        { id: "todos", label: "To-Do List", icon: ListTodo },
        { id: "admin", label: "Pengaturan", icon: Settings },
      ],
    },
  );
  return result;
}

export default function Sidebar({ active, onNavigate, onLogout, collapsed, onToggle }: SidebarProps) {
  const { admin } = useAuth();
  const role = admin?.role || "admin";

  const SECTIONS = useMemo(() => buildSections(role), [role]);

  const [openSections, setOpenSections] = useState<Set<string>>(() => {
    const s = new Set<string>();
    SECTIONS.forEach((sec) => {
      if (sec.id !== "dashboard" && isChildOf(sec.id, active, role)) s.add(sec.id);
    });
    return s;
  });

  useEffect(() => {
    if (collapsed) return;
    // eslint-disable-next-line react-hooks/set-state-in-effect
    setOpenSections((prev) => {
      const next = new Set(prev);
      SECTIONS.forEach((sec) => {
        if (sec.id === "dashboard") return;
        if (isChildOf(sec.id, active, role)) next.add(sec.id);
      });
      return next;
    });
  }, [active, role, collapsed, SECTIONS]);

  const toggle = (id: string) => {
    if (collapsed) {
      onToggle();
      setOpenSections(new Set([id]));
      return;
    }
    setOpenSections((prev) => {
      const next = new Set(prev);
      if (next.has(id)) next.delete(id);
      else next.add(id);
      return next;
    });
  };

  return (
    <div className={`sidebar ${collapsed ? "collapsed" : ""}`} style={{ width: collapsed ? "var(--sidebar-collapsed-width)" : "var(--sidebar-width)" }}>
      <div className="sidebar-header">
        <div className="sidebar-brand">
          <img src={logoSrc} alt="JPP" className="sidebar-logo" />
          {!collapsed && (
            <div className="sidebar-brand-text">
              <h1>JPP</h1>
              <p>Manager</p>
            </div>
          )}
        </div>
        {!collapsed && (
           <button className="btn btn-ghost btn-sm" onClick={onToggle} style={{ marginLeft: "auto", color: "white" }}>
            <ChevronLeft size={20} />
          </button>
        )}
      </div>
      
      {collapsed && (
        <div style={{ display: "flex", justifyContent: "center", padding: "12px 0" }}>
           <button className="btn btn-ghost btn-sm" onClick={onToggle} style={{ color: "white" }}>
            <Menu size={20} />
          </button>
        </div>
      )}

      <nav className="sidebar-nav">
        {SECTIONS.map((section) => {
          const Icon = section.icon;
          if (section.id === "dashboard" || section.id === "owner_dashboard") {
            return (
              <div
                key={section.id}
                className={`nav-item ${active === section.id ? "active" : ""}`}
                onClick={() => onNavigate(section.id)}
                title={collapsed ? section.label : ""}
              >
                <span className="nav-icon"><Icon size={20} /></span>
                {!collapsed && <span>{section.label}</span>}
              </div>
            );
          }
          if (section.id === "approvals") {
            return (
              <div
                key="approvals"
                className={`nav-item ${active === "approvals" ? "active" : ""}`}
                onClick={() => onNavigate("approvals")}
                title={collapsed ? "Persetujuan" : ""}
              >
                <span className="nav-icon"><CheckSquare size={20} /></span>
                {!collapsed && <span>Persetujuan</span>}
              </div>
            );
          }
          const isOpen = openSections.has(section.id);
          const hasActive = isChildOf(section.id, active, role);
          return (
            <div key={section.id} className={`nav-section ${isOpen ? "open" : ""}`}>
              <div
                className={`nav-section-header ${hasActive ? "active-parent" : ""}`}
                onClick={() => toggle(section.id)}
                title={collapsed ? section.label : ""}
              >
                <span className="nav-icon"><Icon size={20} /></span>
                {!collapsed && (
                  <>
                    <span className="nav-section-label-text">{section.label}</span>
                    <ChevronDown size={15} className={`nav-chevron ${isOpen ? "rotated" : ""}`} />
                  </>
                )}
              </div>
              {!collapsed && (
                <div className={`nav-section-items ${isOpen ? "open" : ""}`}>
                  {section.children.map((child) => {
                    const ChildIcon = child.icon;
                    return (
                      <div
                        key={child.id}
                        className={`nav-item nav-sub-item ${active === child.id ? "active" : ""}`}
                        onClick={() => onNavigate(child.id)}
                      >
                        <span className="nav-icon"><ChildIcon size={18} /></span>
                        <span>{child.label}</span>
                      </div>
                    );
                  })}
                </div>
              )}
            </div>
          );
        })}
      </nav>
      <div className="sidebar-footer">
        {!collapsed && (
          <div className="sidebar-user">
            <span>Signed in as</span>
            <strong>{admin?.username}</strong>
            <span style={{ fontSize: 10, textTransform: "uppercase", letterSpacing: 1 }}>{role}</span>
          </div>
        )}
        <div className="nav-item" onClick={onLogout} title={collapsed ? "Logout" : ""}>
          <span className="nav-icon"><LogOut size={20} /></span>
          {!collapsed && <span>Logout</span>}
        </div>
      </div>
    </div>
  );
}
