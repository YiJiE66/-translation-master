import { useEffect } from "react";

export default function usePreventWebActions() {
  useEffect(() => {
    const handleKeyDown = (e: KeyboardEvent) => {
      const isCtrlOrCmd = e.ctrlKey || e.metaKey;
      
      // 禁用 F12
      if (e.key === "F12") {
        e.preventDefault();
        return;
      }
      
      // 禁用 Ctrl+R / Cmd+R (刷新)
      if (isCtrlOrCmd && e.key === "r") {
        e.preventDefault();
        return;
      }
      
      // 禁用 Ctrl+Shift+I / Cmd+Shift+I (开发者工具)
      if (isCtrlOrCmd && e.shiftKey && e.key === "I") {
        e.preventDefault();
        return;
      }
      
      // 禁用 Ctrl+U / Cmd+U (查看源代码)
      if (isCtrlOrCmd && e.key === "u") {
        e.preventDefault();
        return;
      }
      
      // 禁用 Ctrl+S / Cmd+S (保存) - 可选
      if (isCtrlOrCmd && e.key === "s") {
        e.preventDefault();
        return;
      }
      
      // 禁用 Ctrl+P / Cmd+P (打印)
      if (isCtrlOrCmd && e.key === "p") {
        e.preventDefault();
        return;
      }
    };

    const handleContextMenu = (e: MouseEvent) => {
      e.preventDefault();
    };

    const handleDragOver = (e: DragEvent) => {
      e.preventDefault();
    };

    const handleDrop = (e: DragEvent) => {
      e.preventDefault();
    };

    // 添加事件监听
    document.addEventListener("keydown", handleKeyDown);
    document.addEventListener("contextmenu", handleContextMenu);
    document.addEventListener("dragover", handleDragOver);
    document.addEventListener("drop", handleDrop);

    // 禁用右键菜单 API（额外保险）
    if (document.oncontextmenu !== null) {
      document.oncontextmenu = (e) => {
        e.preventDefault();
        return false;
      };
    }

    return () => {
      document.removeEventListener("keydown", handleKeyDown);
      document.removeEventListener("contextmenu", handleContextMenu);
      document.removeEventListener("dragover", handleDragOver);
      document.removeEventListener("drop", handleDrop);
    };
  }, []);
}