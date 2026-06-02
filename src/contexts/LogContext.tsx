import { createContext, useContext, useState, useCallback, useMemo, ReactNode } from "react";

export type LogLevel = "info" | "warn" | "error" | "debug";
export type LogCategory = "tts" | "translate" | "audio" | "system" | "general";

interface LogEntry {
  id: number;
  message: string;
  level: LogLevel;
  category: LogCategory;
  timestamp: Date;
}

interface LogContextType {
  logs: LogEntry[];
  addLog: (message: string, level?: LogLevel, category?: LogCategory) => void;
  clearLogs: () => void;
  filterByCategory: (category: LogCategory | "all") => void;
  filterByLevel: (level: LogLevel | "all") => void;
  currentFilter: { category: LogCategory | "all"; level: LogLevel | "all" };
  stats: { info: number; warn: number; error: number; debug: number };
}

const LogContext = createContext<LogContextType | null>(null);

const MAX_LOGS = 200;

export function LogProvider({ children }: { children: ReactNode }) {
  const [logs, setLogs] = useState<LogEntry[]>([]);
  const [categoryFilter, setCategoryFilter] = useState<LogCategory | "all">("all");
  const [levelFilter, setLevelFilter] = useState<LogLevel | "all">("all");
  const idRef = { current: 0 };

  const addLog = useCallback((message: string, level: LogLevel = "info", category: LogCategory = "general") => {
    const id = ++idRef.current;
    const timestamp = new Date();
    
    setLogs((prev) => {
      const newLogs = [...prev, { id, message, level, category, timestamp }];
      if (newLogs.length > MAX_LOGS) {
        return newLogs.slice(-MAX_LOGS);
      }
      return newLogs;
    });
    
    // Auto-log to console for debugging
    const prefix = `[${category.toUpperCase()}]`;
    switch (level) {
      case "error":
        console.error(prefix, message);
        break;
      case "warn":
        console.warn(prefix, message);
        break;
      case "debug":
        console.debug(prefix, message);
        break;
      default:
        console.log(prefix, message);
    }
  }, []);

  const clearLogs = useCallback(() => {
    setLogs([]);
    idRef.current = 0;
  }, []);

  const filterByCategory = useCallback((category: LogCategory | "all") => {
    setCategoryFilter(category);
  }, []);

  const filterByLevel = useCallback((level: LogLevel | "all") => {
    setLevelFilter(level);
  }, []);

  const currentFilter = useMemo(() => ({
    category: categoryFilter,
    level: levelFilter,
  }), [categoryFilter, levelFilter]);

  const stats = useMemo(() => {
    return logs.reduce((acc, log) => {
      acc[log.level]++;
      return acc;
    }, { info: 0, warn: 0, error: 0, debug: 0 });
  }, [logs]);

  return (
    <LogContext.Provider value={{ 
      logs, 
      addLog, 
      clearLogs, 
      filterByCategory, 
      filterByLevel,
      currentFilter,
      stats 
    }}>
      {children}
    </LogContext.Provider>
  );
}

export function useLog() {
  const context = useContext(LogContext);
  if (!context) {
    throw new Error("useLog must be used within LogProvider");
  }
  return context;
}