# AudioForge

AudioForge converts audio and extracts sound from local video files on macOS and Windows. Export MP3, WAV, FLAC, AAC, M4A, OGG or Opus, track progress and keep a history of your conversions on your device.

[Developer setup](#developer-setup) · [Installer builds](#installer-builds) · [Test guide](#implementation-and-test-guide)

The app uses Rust, Tauri 2, React, strict TypeScript, Vite and Tailwind CSS. The installed app runs without a development server, account, API key or developer tools. FFmpeg and FFprobe ship with the app. SQLite is linked into the native executable.

## Using the app

This repository contains the source code. Follow the [installer build instructions](#installer-builds) to create a local installer.

On macOS 13 or later, open the disk image for your Mac and drag AudioForge into Applications. Choose **arm64** for Apple Silicon or **x86_64** for Intel. The local builds use ad hoc signatures and have no Apple notarization. A downloaded copy may be blocked by Gatekeeper.

On Windows 10 or 11 x64, run the NSIS setup program for the current user. The build configuration includes the WebView2 offline installer. Unsigned installers may trigger a Windows reputation warning.

1. Click **Import file** to select a local media file. The preview shows a title, filename, duration and artwork or a frame when available.
2. Alternatively, paste a public YouTube video or SoundCloud track URL and click **Check link**. The app asks the provider for public metadata. A preview alone does not grant permission to download.
   - For your own upload, use **Open Studio**, then **Content → Menu → Download** as described in [YouTube Help](https://support.google.com/youtube/answer/56100?hl=en).
   - For an individual track, use **Open track** and the artist-enabled download option described in [SoundCloud Help](https://help.soundcloud.com/hc/en-us/articles/115003448787-Downloading-tracks).
   - Click **Attach file** to select the authorized download or your original copy. You are responsible for matching the file to the link and having permission to convert it. Sign-in, permission checks and downloads stay in your browser. No cookies, credentials, stream extraction, video export or playlist downloads are used. If the item is private or preview access is restricted, import your authorized local file directly.
3. Select a format, quality and output folder. The default folder is Downloads when available. Settings last for the current session. Click **Convert**. The first audio stream is encoded. Cancel stops the worker and discards unfinished output. Progress is indeterminate if no reliable duration is available.
4. Click **Open folder** after success. Use the folder or trash icons in history to open a location or forget an entry. **Clear all** asks before clearing history. Neither action removes saved audio.

| Output | Choices | Notes |
|---|---|---|
| MP3 | 128, 192, 256, 320 kbps | Starts at 320. Uses the nearest preset for a known lossy source bitrate unless you chose a preset. |
| WAV | 16-bit or 24-bit PCM, 32-bit float | Uncompressed |
| FLAC | Levels 0, 5, 8 | Higher compression takes longer and preserves the same audio data at the same bit depth. |
| AAC, M4A | 96, 128, 192, 256 kbps | AAC in ADTS or MPEG-4 respectively |
| OGG | 96, 128, 192, 256 kbps | Vorbis stereo |
| Opus | 64, 96, 128, 160, 192 kbps | Ogg Opus |

Bitrates are encoding targets. Higher bitrates cannot restore lost detail. Files are re-encoded, including when the input and output types match. MP3, Vorbis and Opus use 48 kHz. This is an audio extraction tool and does not preserve cover art, chapters or the original container's metadata in exports.

## Local data and permissions

- Media selected in native dialogs stays on the machine. The React view never sends arbitrary file paths or process arguments to the backend. The Rust session retains the chosen paths. AudioForge runs one conversion at a time.
- No network service is started by the packaged app. Link checks contact only the selected provider's oEmbed endpoint and its image host for artwork. [SoundCloud documents the oEmbed API](https://developers.soundcloud.com/docs/oembed). Only normalized single-item HTTPS links are accepted. Query tracking parameters are discarded. Short SoundCloud redirect links, playlists, private tokens and arbitrary download sites are unsupported.
- FFprobe and FFmpeg run as separate processes with argument vectors, allowlisted local formats and file-only input. The working directory is temporary and inside the output folder. A successful job syncs the file and publishes it without overwriting another file. Normal errors and cancellation drop the temporary directory. A forced kill or crash can leave a hidden `.audioforge-*` folder.
- History lives in `history.sqlite3` under the Tauri app-local data directory, typically `~/Library/Application Support/local.audioforge.desktop/` or `%LOCALAPPDATA%\\local.audioforge.desktop\\`. It includes titles, normalized URLs for linked items, paths for successes, quality, numeric bitrate where applicable, time and status. It is local and unencrypted.

## Developer setup

Use a current stable Rust toolchain with Cargo, Node.js 22.21 or later in the 22 series, and npm. On macOS install Xcode Command Line Tools and the platform SDK. On Windows use the x64 MSVC Rust toolchain, Visual Studio Build Tools with Desktop development with C++, the Windows SDK and WebView2. Build on the corresponding host architecture for the simplest setup.

Run the following from the directory containing package.json. Use your system Rust installation for a fresh checkout. The optional `scripts/local-rust.sh` helper is only for an existing local Rust installation inside `.tools`.

```sh
npm ci
npm run build
npm run tauri dev
```

The first command installs dependencies from the lockfile and runs the prepare hook. The hook checks the platform FFmpeg and FFprobe SHA-256 values against the pinned package manifests and stages binaries and license notices. Keep optional dependencies and lifecycle scripts enabled. The second command checks types and builds the UI. The third runs the native app with the Vite dev server on localhost port 1420. A browser running Vite alone lacks Tauri IPC.

## Verification

```sh
npm test
npm run build
cargo fmt --manifest-path src-tauri/Cargo.toml --check
cargo test --locked --release --manifest-path src-tauri/Cargo.toml
cargo clippy --locked --release --all-targets --manifest-path src-tauri/Cargo.toml -- -D warnings
```

Vitest and Testing Library exercise the UI with a mocked native boundary. Rust tests generate local samples at runtime, use the bundled binaries and isolate output and SQLite in temporary folders. To additionally query both public metadata services, run the following optional network test.

```sh
cargo test --locked --release --manifest-path src-tauri/Cargo.toml provider_smoke -- --ignored --nocapture
```

## Installer builds

**Mac, native architecture**. On the matching Mac, these commands produce the app and an ad hoc signed disk image. The second command stages a copy, signs the helpers before the main app, adds an Applications shortcut, and verifies the result. Move an earlier image out of the way before rebuilding the same version.

```sh
npm run tauri build -- --ci --bundles app
bash scripts/dmg.sh src-tauri/target/release/bundle/macos/AudioForge.app
```

**Intel build from Apple Silicon**. This uses a separate Intel package directory to avoid changing the host dependencies. The prepare script checks the binaries against the pinned manifests before bundling.

```sh
rustup target add x86_64-apple-darwin
npm install --prefix .tools/intel --force --ignore-scripts @seankit/ffmpeg-darwin-x64@9.0.2 @seankit/ffprobe-darwin-x64@9.0.2
node scripts/sidecars.mjs darwin-x64 .tools/intel/node_modules
npm run tauri build -- --target x86_64-apple-darwin --ci --bundles app
bash scripts/dmg.sh src-tauri/target/x86_64-apple-darwin/release/bundle/macos/AudioForge.app
```

**Windows x64**. On a Windows MSVC development machine, after setup and tests, run the following in PowerShell.

```powershell
npm run tauri build -- --ci --bundles nsis
```

The output appears under `src-tauri/target/release/bundle/nsis/`. The first build downloads NSIS components and Microsoft's offline WebView2 installer. The WebView2 installer increases package size. The optional manual workflow in `.github/workflows/windows.yml` runs those same checks on a Windows runner if you use this folder as the repository root. It is independent of the installed application.

For the experimental Mac-to-Windows build, the LLVM MinGW toolchain, NSIS and Rust's x86_64-pc-windows-gnullvm target must be installed. The workspace-local script below expects the isolated tools and Windows packages in this workspace. This target requires the WebView2 loader DLL in the app directory. The separate configuration adds it during bundling. The native MSVC build links its loader statically.

```sh
source scripts/local-rust.sh
bash scripts/windows-cross.sh
```

**Distribution notes**. The FFmpeg and FFprobe packages contain GPL builds. Matching license text, configuration and source references are bundled under `binaries/notices`. For use beyond a personal build, review redistribution obligations for all components, provide corresponding source as applicable, and use your own signing and notarization process. The local DMG script replaces signatures on its staging copy and is for personal builds only.

## Implementation and test guide

Each row identifies the implementation files, the responsibility of that phase and a focused verification step. Run the commands from the project root. The Cargo filters below assume you first change to `src-tauri`.

| Phase | Files and behavior | Check and common failure |
|---|---|---|
| 1. Desktop shell | `package.json`, `package-lock.json`, `.npmrc`, `vite.config.ts`, `tsconfig.json`, `index.html`, `src-tauri/{Cargo.toml,Cargo.lock,build.rs,tauri.conf.json,src/main.rs,src/lib.rs,capabilities/main.json}` configure build, commands, local IPC and window lifecycle. | Run `npm run tauri dev`. If the watcher fails, check desktop permissions and port 1420. |
| 2. Interface | `src/{main.tsx,App.tsx,styles/app.css,services/api.ts}`, `src/components/{Wave,SourcePreview,History}.tsx`, `public/audioforge.svg` and generated `src-tauri/icons/` implement the dark converter UI and typed IPC. | Run `npm test`. Switch formats and resize to 620 × 620. Use the native app for file pickers. |
| 3. Conversion | `scripts/sidecars.mjs` and `src-tauri/src/services/{mod,metadata,audio_converter}.rs` stage tools, inspect media, validate settings and write audio. | Run `cargo test --release all_formats`. Missing tools usually mean optional npm packages were skipped. Run `npm ci` and `npm run prepare`. |
| 4. Links | `src-tauri/src/services/media_source.rs` parses URLs and requests limited metadata from fixed provider endpoints. | Run `cargo test --release media_source` then the optional live test. A blocked preview can indicate private content, provider rate limits or network failure. |
| 5. Job control | `src-tauri/src/{commands,services/process}.rs` coordinate one worker, read progress and drain stderr concurrently. Closing the window during encoding requests cancellation before exit. | Run `cargo test --release cancel_during_encoding`. Very short files may finish before Cancel can be clicked. |
| 6. History | `src-tauri/src/services/history.rs` stores each attempt via parameterized SQLite queries. | Run `cargo test --release persistence_and_deletion`. If history is unavailable, check the app data folder and disk space. |
| 7. Reliability | `src-tauri/src/errors.rs` centralizes messages. Filename sanitization and no-clobber publishing live in `audio_converter.rs`. | Run `cargo test --release reliability`. A duplicate requires a different destination or renaming the existing file. |
| 8. Tests | `tests/app.test.tsx`, `src-tauri/tests/ipc/mod.rs` and Rust service test modules exercise the UI, real conversions, URL restrictions, failure recovery and IPC. | Run the full verification commands above. The IPC test injects a generated sample in place of a native file picker. |
| 9. Packaging | `src-tauri/tauri.windows.conf.json`, `src-tauri/tauri.gnullvm.conf.json`, `scripts/{local-rust,dmg,windows-cross}.sh` and `.github/workflows/windows.yml` support installable builds. | On each target, install, launch offline, convert a short file, open its folder, relaunch and clear history. Check the architecture and app signatures if launch fails. |

## Verification for 0.1.0

The workspace build passed the strict frontend build, five UI tests, Rust formatting and Clippy, and eight offline Rust tests on Apple Silicon and Intel under Rosetta. The live provider test retrieved public titles and thumbnails for both services. The Apple Silicon release launched and initialized its SQLite database. Native visual inspection was unavailable. Both ad hoc signed Mac packages passed disk image verification. The cross-built Windows setup archive passed a 7-Zip test, including inspection for the application, both media tools, DLL and offline WebView2 runtime installer. Installation and execution on Windows and physical Intel hardware remain unverified.
