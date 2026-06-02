 # Translation Master

  [中文](README_zh.md) | English

  I built this because I needed a high-performance translation and audio processing tool that doesn't eat up RAM like
  typical Electron apps. By combining Tauri, Rust, and React, this tool hooks directly into Windows native APIs to keep
  things incredibly fast and lightweight.

  ## What makes it different?

  * **Native Audio Loopback**: Bypasses virtual audio cables. It uses Windows WASAPI to capture system audio directly
  with almost zero latency.
  * **Hardware-Accelerated OCR**: Drops the heavy third-party dependencies (like Tesseract). It taps into Windows Media
  OCR natively, which makes text extraction extremely fast and accurate.
  * **Edge TTS**: Hooked up to Microsoft Edge TTS for natural-sounding voice synthesis.
  * **Driver-Level Control**: Includes built-in rust modules to handle system audio drivers and deeper OS-level routing.
  * **Smooth UI**: Frontend is built with React 18 and Framer Motion for a snappy, modern feel.

  ## Tech Stack

  * **Frontend**: React 18, TypeScript, Vite, Framer Motion, Tailwind
  * **Backend**: Rust (2024 Edition), Tauri v2, Tokio (Async)
  * **System Calls**: Windows WASAPI, Media OCR, Win32 System COM

  ## Getting Started

  ### What you need
  * Node.js (v18+)
  * Rust (Latest stable)
  * Windows 10 or 11 (Strictly required for the native API calls)
  * Visual Studio C++ Build Tools

  ### Running locally

  1. Install dependencies:
     ```bash
     npm install
  2. Fire up the dev server:
  npm run tauri dev
  3. Build the executable:
  npm run tauri build