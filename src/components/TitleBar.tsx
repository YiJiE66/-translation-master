import { getCurrentWindow } from "@tauri-apps/api/window";
import { Minus, X } from "lucide-react";

const appWindow = getCurrentWindow();

export default function TitleBar() {
  return (
    <div className="titlebar" data-tauri-drag-region>
      <div className="titlebar-title" data-tauri-drag-region>
        Translation Master
      </div>
      <div className="titlebar-buttons">
        <button
          className="titlebar-btn titlebar-btn-minimize"
          onClick={() => appWindow.minimize()}
          title="最小化"
        >
          <Minus size={14} />
        </button>
        <button
          className="titlebar-btn titlebar-btn-close"
          onClick={() => appWindow.close()}
          title="退出"
        >
          <X size={14} />
        </button>
      </div>
    </div>
  );
}
