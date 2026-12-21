#!/bin/bash
# Requires the workspace-local LLVM MinGW and NSIS directories on a Mac.
set -euo pipefail
export PATH="$PWD/.tools/mingw/bin:$PWD/.tools/nsis/bin:$PATH"
export NSISDIR="$PWD/.tools/nsis/share/nsis"
export CARGO_TARGET_X86_64_PC_WINDOWS_GNULLVM_LINKER=x86_64-w64-mingw32-clang
export CC_x86_64_pc_windows_gnullvm=x86_64-w64-mingw32-clang
export AR_x86_64_pc_windows_gnullvm=x86_64-w64-mingw32-ar
export RC_x86_64_pc_windows_gnullvm=x86_64-w64-mingw32-windres
target=x86_64-pc-windows-gnullvm
node scripts/sidecars.mjs win32-x64 .tools/win/node_modules
for bin in ffmpeg ffprobe; do
  cp "src-tauri/binaries/$bin-x86_64-pc-windows-msvc.exe" "src-tauri/binaries/$bin-$target.exe"
done
npm run tauri build -- --ci --target "$target" --no-bundle
npm run tauri bundle -- --ci --target "$target" --config src-tauri/tauri.gnullvm.conf.json --bundles nsis
grep -Fq '/oname=WebView2Loader.dll' "src-tauri/target/$target/release/nsis/x64/installer.nsi"
