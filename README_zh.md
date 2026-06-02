# Translation Master

  [English](README.md) | 中文

  搞这个项目主要是受够了那些一开就狂吃内存的 Electron 应用。这是一个用 Tauri、Rust 和 React
  撸出来的系统级翻译和音频处理工具。因为直接调用了 Windows 底层 API，所以它的体积很小，运行起来非常轻量和极速。

  ## 核心点

  * **纯原生音频捕获**：没有用虚拟声卡绕弯路。直接调 Windows WASAPI 抓取系统音频回环，延迟压到了最低。
  * **硬件加速 OCR**：彻底抛弃了 Tesseract 这种庞大且容易拖慢速度的第三方识别库。直接白嫖 Windows 原生的 Media OCR
  接口，识别又快又准。
  * **高阶语音合成**：接了微软的 Edge TTS，发音自然，不是那种干瘪的机器音。
  * **驱动级控制**：Rust 后端直接内置了驱动安装和管理的模块，能做到底层的音频路由干预。
  * **丝滑的界面**：前端是 React 18 配合 Framer Motion，动画顺滑，不会有卡顿感。

  ## 技术栈

  * **前端**：React 18 + TypeScript + Vite，配合 Framer Motion 做动效。
  * **后端**：Rust (2024 Edition) + Tauri v2，用 Tokio 处理高并发音频流。
  * **系统调用**：强依赖 Windows WASAPI 和 Media OCR 等 Win32 接口。

  ## 怎么跑起来

  ### 环境门槛
  * Node.js (v18+)
  * Rust 最新稳定版
  * Windows 10/11（必须，因为深度绑定了 Win 原生接口）
  * Visual Studio C++ Build Tools

  ### 本地运行

  1. 装依赖：
     ```bash
     npm install
  2. 启动开发模式：
  npm run tauri dev
  3. 打包发布：
  npm run tauri build