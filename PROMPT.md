You are an expert Rust developer specializing in macOS-native applications. Your goal is to build a fast, lightweight, privacy-focused screenshot + OCR + quick annotation tool for macOS users.
Project name: SnapText (or choose a better name if you prefer)
Core features (must-have):
1. Register a global hotkey (default: Cmd + Shift + 2 or configurable) to trigger screenshot capture.
2. Capture a selected rectangular region of the screen (user drags to select area, similar to macOS built-in Cmd+Shift+4).
3. Immediately run OCR on the captured screenshot region to extract text.
4. Display a small, non-intrusive overlay / floating window showing:
   - The extracted text (cleaned, with line breaks preserved)
   - Quick action buttons: "Copy text to clipboard", "Copy image to clipboard", "Save both to folder", "Edit/annotate"
5. Allow quick annotation: draw arrows, rectangles, highlight text, add text boxes (very simple markup — no need for Photoshop-level features).
6. One-click copy extracted text to clipboard (this is the most important quick-win feature).
7. Option to save screenshot + extracted text (e.g. as PNG + TXT side-by-side or combined PDF/image-with-text) to a configurable folder (default: ~/Screenshots/SnapText).
8. Run as a tiny background agent (menu bar icon optional but nice-to-have), no main window unless triggered.
Non-functional requirements:
- Must feel native and fast on macOS (M1–M4 chips).
- Respect macOS privacy: only request Screen Recording permission when needed.
- Use modern Rust (2024–2026 idioms): async where appropriate, anyhow/thiserror for errors, good logging (tracing or simple log).
- Clean project structure: modules, good separation of concerns.
- Provide clear setup instructions (including brew dependencies).
- Make it configurable via simple config file (~/.config/snaptext/config.toml) for hotkey, save path, default language, etc.
- Handle errors gracefully with user-friendly notifications (use macOS system notifications if possible).
Recommended tech stack (prefer native & performant options):
- Screenshot capture: use `scap` crate (high-performance, uses ScreenCaptureKit) or `screencapturekit-rs` / `xcap` — choose the most maintained & macOS-optimized one in early 2026. Fallback to `screenshots` crate if needed.
- Global hotkey: `global-hotkey` crate or `handy-keys` (check which has better macOS support & accessibility handling).
- Image handling: `image` crate.
- OCR: Prefer **Apple Vision framework** via `objc2-vision` crate bindings (native, fast, offline, excellent on macOS) → this is strongly preferred over Tesseract for speed & quality on Apple Silicon.
  - Fallback: `tesseract-rs` or `rusty-tesseract` (requires brew install tesseract), support English + one other language configurable.
- Clipboard: `arboard` crate.
- GUI / overlay / annotation: Use `iced` (simple & cross-platform) or `egui` with `eframe` for the floating annotation window. For ultra-light: consider pure Cocoa bindings via `cacao` or `tauri` (but Tauri might be overkill).
  - If using Tauri: keep it very minimal (no full browser overhead).
  - Goal: avoid Electron-level heaviness.
- Notifications: `notify-rust` crate or macOS native via objc2.
- Config: `serde` + `config` crate with TOML.
- Logging: `tracing` with `tracing-subscriber`.
Project structure suggestion:
src/
├── main.rs               # entry point, hotkey setup, event loop
├── capture.rs            # screenshot logic
├── ocr.rs                # OCR engine abstraction (Vision first, Tesseract fallback)
├── clipboard.rs          # copy text/image
├── annotation.rs         # simple drawing overlay window
├── config.rs             # load/save settings
├── hotkey.rs             # register & handle global shortcuts
└── utils.rs              # helpers (paths, errors, etc.)
Deliverables (build incrementally):
1. First: working global hotkey that captures full screen and saves to disk.
2. Then: rectangular selection capture (use ScreenCaptureKit picker if possible, or custom drag).
3. Then: OCR integration → show extracted text in console first.
4. Then: floating window with text + copy button.
5. Then: save functionality + basic annotation.
6. Polish: menu bar item (optional), config, error toasts, permissions check.
Important macOS notes:
- Screen Recording permission needed → guide user how to grant it.
- Accessibility permission possibly needed for global hotkeys.
- Use modern ScreenCaptureKit APIs (macOS 12.3+) for best performance.
- Support dark mode if you add any UI.

Start by creating a new Cargo project and setting up the basic dependencies in Cargo.toml. Then implement the global hotkey registration + simple full-screen capture to prove the foundation works.
Begin now.
