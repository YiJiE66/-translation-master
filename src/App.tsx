import { BrowserRouter, Routes, Route, useLocation } from "react-router-dom";
import { AnimatePresence, motion } from "framer-motion";
import { ReactNode, useState, useEffect } from "react";
import Layout from "./components/Layout";
import TextTranslate from "./pages/TextTranslate";
import ImageTranslate from "./pages/ImageTranslate";
import VoiceTranslate from "./pages/VoiceTranslate";
import Settings from "./pages/Settings";
import usePreventWebActions from "./hooks/usePreventWebActions";
import { LogProvider } from "./contexts/LogContext";
import { ThemeProvider, useTheme } from "./contexts/ThemeContext";

function PageWrapper({ children }: { children: ReactNode }) {
  return (
    <motion.div
      initial={{ opacity: 0, y: 10 }}
      animate={{ opacity: 1, y: 0 }}
      exit={{ opacity: 0, y: -10 }}
      transition={{ duration: 0.2, ease: "easeOut" }}
    >
      {children}
    </motion.div>
  );
}

function AnimatedRoutes() {
  const location = useLocation();

  return (
    <AnimatePresence mode="wait">
      <Routes location={location} key={location.pathname}>
        <Route path="/" element={<Layout />}>
          <Route index element={<PageWrapper><TextTranslate /></PageWrapper>} />
          <Route path="image" element={<PageWrapper><ImageTranslate /></PageWrapper>} />
          <Route path="voice" element={<PageWrapper><VoiceTranslate /></PageWrapper>} />
          <Route path="settings" element={<PageWrapper><Settings /></PageWrapper>} />
        </Route>
      </Routes>
    </AnimatePresence>
  );
}

function ThemeTransition() {
  const { resolvedTheme } = useTheme();
  const [transitioning, setTransitioning] = useState(false);
  const [showRipple, setShowRipple] = useState(false);
  const [prevTheme, setPrevTheme] = useState(resolvedTheme);

  useEffect(() => {
    if (resolvedTheme !== prevTheme && prevTheme !== null) {
      setShowRipple(true);
      setTransitioning(true);
      
      const timer1 = setTimeout(() => setShowRipple(false), 600);
      const timer2 = setTimeout(() => setTransitioning(false), 700);
      
      return () => {
        clearTimeout(timer1);
        clearTimeout(timer2);
      };
    }
    setPrevTheme(resolvedTheme);
  }, [resolvedTheme, prevTheme]);

  return (
    <>
      {showRipple && (
        <motion.div
          className="theme-ripple"
          initial={{ scale: 0, opacity: 1 }}
          animate={{ 
            scale: transitioning ? 20 : 0,
            opacity: transitioning ? 0 : 1 
          }}
          transition={{ 
            duration: 0.6,
            ease: [0.4, 0, 0.2, 1]
          }}
          style={{
            position: 'fixed',
            left: 0,
            bottom: 0,
            width: 60,
            height: 60,
            borderRadius: '50%',
            background: resolvedTheme === 'dark' ? '#1a1a1a' : '#ffffff',
            zIndex: 9999,
            transformOrigin: 'bottom left',
          }}
        />
      )}
    </>
  );
}

function App() {
  usePreventWebActions();

  return (
    <ThemeProvider>
      <ThemeTransition />
      <LogProvider>
        <BrowserRouter>
          <AnimatedRoutes />
        </BrowserRouter>
      </LogProvider>
    </ThemeProvider>
  );
}

export default App;