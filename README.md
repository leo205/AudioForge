# Run AudioForge

## On a Mac with AudioForge already installed

Open Terminal and paste this command.

```sh
open -a AudioForge
```

## First run from GitHub

You’ll need Git, Node.js 22.21 or later with npm, and stable Rust with Cargo.

- **macOS** — Install Xcode Command Line Tools with `xcode-select --install` if needed.
- **Windows 10 or 11** — Install Visual Studio Build Tools with **Desktop development with C++**, the Windows SDK and WebView2.

Open Terminal on Mac or PowerShell on Windows. Paste these commands one line at a time.

```sh
cd "$HOME"
git clone https://github.com/leo205/AudioForge.git
cd AudioForge
npm ci
npm run tauri dev
```

The first launch can take a few minutes. Wait for the AudioForge window to open. Keep the terminal open while you use the app. Press **Ctrl+C** to stop it.

## Run again from source

```sh
cd "$HOME/AudioForge"
npm run tauri dev
```

If you already have the project in a different folder, open a terminal there instead. On a Mac with Rust installed inside the project’s `.tools` folder, run `source scripts/local-rust.sh` before `npm run tauri dev`.
