import { createContext, useContext, useState, useEffect, useCallback, useRef, ReactNode } from "react";

type Theme = "light" | "dark" | "system";
type ResolvedTheme = "light" | "dark";

interface ThemeContextType {
  theme: Theme;
  resolvedTheme: ResolvedTheme;
  setTheme: (theme: Theme) => void;
}

const ThemeContext = createContext<ThemeContextType | null>(null);

function getSystemTheme(): ResolvedTheme {
  if (typeof window !== "undefined" && window.matchMedia) {
    return window.matchMedia("(prefers-color-scheme: dark)").matches ? "dark" : "light";
  }
  return "dark";
}

// 创建波纹动画元素 - 真正的主题颜色过渡
function createRippleAnimation(_fromTheme: ResolvedTheme, toTheme: ResolvedTheme, callback: () => void) {
  // 获取视口尺寸
  const width = window.innerWidth;
  const height = window.innerHeight;
  
  // 计算从左下角到右上角的最大距离（对角线）
  const maxRadius = Math.sqrt(width * width + height * height);
  
  // 创建新主题层 - 使用 clip-path 实现波纹扩散效果
  const newThemeLayer = document.createElement("div");
  newThemeLayer.className = "theme-ripple-layer";
  newThemeLayer.setAttribute("data-theme", toTheme);
  
  // 设置初始状态：clip-path 从左下角开始，opacity 完全显示
  newThemeLayer.style.clipPath = "circle(0% at 0% 100%)";
  newThemeLayer.style.opacity = "1";
  
  // 将新主题层添加到 body
  document.body.appendChild(newThemeLayer);
  
  // 强制重绘
  newThemeLayer.getBoundingClientRect();
  
  // 第一阶段：波纹快速扩散（400ms）
  requestAnimationFrame(() => {
    newThemeLayer.style.clipPath = `circle(${maxRadius}px at 0% 100%)`;
  });
  
  // 动画完成后添加渐变退出
  const onExpandEnd = () => {
    // 触发回调，实际切换主题
    callback();
    
    // 第二阶段：渐变淡出（150ms）
    newThemeLayer.classList.add("theme-ripple-fade-out");
    newThemeLayer.style.opacity = "0";
    
    // 淡出完成后清理
    const onFadeEnd = () => {
      newThemeLayer.remove();
    };
    
    newThemeLayer.addEventListener("transitionend", onFadeEnd, { once: true });
    
    // 超时保护
    setTimeout(() => {
      if (newThemeLayer.parentNode) {
        newThemeLayer.remove();
      }
    }, 200);
  };
  
  newThemeLayer.addEventListener("transitionend", (e) => {
    // 只响应 clip-path 的 transitionend
    if (e.propertyName === "clip-path") {
      onExpandEnd();
    }
  }, { once: true });
  
  // 超时保护
  setTimeout(() => {
    if (newThemeLayer.parentNode) {
      onExpandEnd();
    }
  }, 450);
}

export function ThemeProvider({ children }: { children: ReactNode }) {
  const [theme, setThemeState] = useState<Theme>(() => {
    const saved = localStorage.getItem("theme");
    return (saved as Theme) || "system";
  });
  const [systemTheme, setSystemTheme] = useState<ResolvedTheme>(getSystemTheme);
  const [displayTheme, setDisplayTheme] = useState<ResolvedTheme>(
    (() => {
      const saved = localStorage.getItem("theme") as Theme | null;
      if (saved === "system" || !saved) return getSystemTheme();
      return saved;
    })()
  );
  const isAnimating = useRef(false);

  useEffect(() => {
    const mediaQuery = window.matchMedia("(prefers-color-scheme: dark)");
    const handler = (e: MediaQueryListEvent) => {
      setSystemTheme(e.matches ? "dark" : "light");
    };
    mediaQuery.addEventListener("change", handler);
    return () => mediaQuery.removeEventListener("change", handler);
  }, []);

  useEffect(() => {
    localStorage.setItem("theme", theme);
  }, [theme]);

  const resolvedTheme: ResolvedTheme = theme === "system" ? systemTheme : theme;

  // 实际应用到 DOM 的主题是 displayTheme（动画控制）
  useEffect(() => {
    document.documentElement.setAttribute("data-theme", displayTheme);
  }, [displayTheme]);

  const setTheme = useCallback((newTheme: Theme) => {
    if (newTheme === theme || isAnimating.current) return;
    
    const newResolvedTheme: ResolvedTheme = newTheme === "system" ? systemTheme : newTheme;
    const currentResolvedTheme: ResolvedTheme = theme === "system" ? systemTheme : theme;
    
    if (newResolvedTheme === currentResolvedTheme) {
      // 如果解析后的主题相同，直接设置，不播放动画
      setThemeState(newTheme);
      setDisplayTheme(newResolvedTheme);
      return;
    }
    
    isAnimating.current = true;
    setThemeState(newTheme);
    
    // 创建波纹动画
    createRippleAnimation(currentResolvedTheme, newResolvedTheme, () => {
      setDisplayTheme(newResolvedTheme);
      isAnimating.current = false;
    });
  }, [theme, systemTheme]);

  return (
    <ThemeContext.Provider value={{ theme, resolvedTheme, setTheme }}>
      {children}
    </ThemeContext.Provider>
  );
}

export function useTheme() {
  const context = useContext(ThemeContext);
  if (!context) {
    throw new Error("useTheme must be used within ThemeProvider");
  }
  return context;
}