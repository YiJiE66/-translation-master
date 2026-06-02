import { Outlet, NavLink } from "react-router-dom";
import { Languages, Image, Mic, Settings, Terminal, Sun, Moon, Monitor, Trash2 } from "lucide-react";
import { useState, useRef, useEffect, useMemo } from "react";
import TitleBar from "./TitleBar";
import { useLog, LogCategory, LogLevel } from "../contexts/LogContext";
import { useTheme } from "../contexts/ThemeContext";

const navItems = [
  { to: "/", icon: Languages, label: "文本翻译" },
  { to: "/image", icon: Image, label: "图片翻译" },
  { to: "/voice", icon: Mic, label: "语音翻译" },
  { to: "/settings", icon: Settings, label: "设置" },
];

const CATEGORIES: { value: LogCategory | "all"; label: string }[] = [
  { value: "all", label: "全部分类" },
  { value: "tts", label: "TTS" },
  { value: "translate", label: "翻译" },
  { value: "audio", label: "音频" },
  { value: "system", label: "系统" },
  { value: "general", label: "通用" },
];

const LEVELS: { value: LogLevel | "all"; label: string; color: string }[] = [
  { value: "all", label: "全部", color: "var(--text-primary)" },
  { value: "info", label: "信息", color: "#3b82f6" },
  { value: "debug", label: "调试", color: "#6b7280" },
  { value: "warn", label: "警告", color: "#f59e0b" },
  { value: "error", label: "错误", color: "#ef4444" },
];

export default function Layout() {
  const [showLog, setShowLog] = useState(false);
  const { logs, filterByCategory, filterByLevel, clearLogs, stats, currentFilter } = useLog();
  const { theme, setTheme } = useTheme();
  
  const cycleTheme = () => {
    if (theme === "light") setTheme("dark");
    else if (theme === "dark") setTheme("system");
    else setTheme("light");
  };

  const getThemeIcon = () => {
    if (theme === "light") return <Sun size={16} />;
    if (theme === "dark") return <Moon size={16} />;
    return <Monitor size={16} />;
  };

  const getThemeLabel = () => {
    if (theme === "light") return "浅色";
    if (theme === "dark") return "深色";
    return "跟随系统";
  };
  
  return (
    <div className="app-wrapper">
      <TitleBar />
      <div className="app-layout">
        <aside className="sidebar">
          <div className="sidebar-logo">
            <div className="logo-text">Translation Master</div>
            <div className="logo-sub">by: YIJIE</div>
          </div>
          <nav className="sidebar-nav">
            {navItems.map((item) => (
              <NavLink
                key={item.to}
                to={item.to}
                end={item.to === "/"}
                className={({ isActive }) =>
                  `nav-item ${isActive ? "active" : ""}`
                }
              >
                <item.icon size={18} />
                {item.label}
              </NavLink>
            ))}
          </nav>
          <div className="sidebar-footer">
            <button 
              className="theme-toggle-btn"
              onClick={cycleTheme}
              title="切换主题"
            >
              {getThemeIcon()}
              <span>{getThemeLabel()}</span>
            </button>
            <button 
              className="log-toggle-btn"
              onClick={() => setShowLog(!showLog)}
            >
              <Terminal size={16} />
              {showLog ? "隐藏日志" : "显示日志"}
            </button>
          </div>
        </aside>
        <main className="main-content">
          <Outlet />
        </main>
      </div>
      {showLog && <LogPanel 
        logs={logs} 
        onClose={() => setShowLog(false)}
        onFilterCategory={filterByCategory}
        onFilterLevel={filterByLevel}
        clearLogs={clearLogs}
        stats={stats}
        currentFilter={currentFilter}
      />}
    </div>
  );
}

interface LogPanelProps {
  logs: any[];
  onClose: () => void;
  onFilterCategory: (category: LogCategory | "all") => void;
  onFilterLevel: (level: LogLevel | "all") => void;
  clearLogs: () => void;
  stats: { info: number; warn: number; error: number; debug: number };
  currentFilter: { category: LogCategory | "all"; level: LogLevel | "all" };
}

function LogPanel({ logs, onClose, onFilterCategory, onFilterLevel, clearLogs, stats, currentFilter }: LogPanelProps) {
  const contentRef = useRef<HTMLDivElement>(null);

  const filteredLogs = useMemo(() => {
    return logs.filter(log => {
      if (currentFilter.category !== "all" && log.category !== currentFilter.category) return false;
      if (currentFilter.level !== "all" && log.level !== currentFilter.level) return false;
      return true;
    });
  }, [logs, currentFilter]);

  useEffect(() => {
    if (contentRef.current) {
      contentRef.current.scrollTop = contentRef.current.scrollHeight;
    }
  }, [filteredLogs.length]);

  return (
    <div className="log-panel">
      <div className="log-header">
        <div className="log-title">
          <span>日志输出</span>
          <span className="log-count">({filteredLogs.length})</span>
        </div>
        <div className="log-filters">
          <select 
            className="log-filter-select"
            value={currentFilter.category}
            onChange={(e) => onFilterCategory(e.target.value as LogCategory | "all")}
          >
            {CATEGORIES.map(cat => (
              <option key={cat.value} value={cat.value}>{cat.label}</option>
            ))}
          </select>
          <select 
            className="log-filter-select"
            value={currentFilter.level}
            onChange={(e) => onFilterLevel(e.target.value as LogLevel | "all")}
          >
            {LEVELS.map(lvl => (
              <option key={lvl.value} value={lvl.value}>{lvl.label}</option>
            ))}
          </select>
          <button className="log-clear-btn" onClick={clearLogs} title="清空日志">
            <Trash2 size={14} />
          </button>
        </div>
        <button className="log-close" onClick={onClose}>×</button>
      </div>
      <div className="log-stats">
        <span className="stat-item info">信息: {stats.info}</span>
        <span className="stat-item debug">调试: {stats.debug}</span>
        <span className="stat-item warn">警告: {stats.warn}</span>
        <span className="stat-item error">错误: {stats.error}</span>
      </div>
      <div className="log-content" ref={contentRef}>
        {filteredLogs.length === 0 ? (
          <div className="log-empty">暂无日志</div>
        ) : (
          filteredLogs.map((log) => (
            <div key={log.id} className={`log-line ${log.level}`}>
              <span className="log-category">[{log.category.toUpperCase()}]</span>
              <span className="log-time">[{log.timestamp.toLocaleTimeString()}]</span>
              <span className="log-message">{log.message}</span>
            </div>
          ))
        )}
      </div>
    </div>
  );
}