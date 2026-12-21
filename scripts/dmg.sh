#!/bin/bash
# Package a local, personal-use macOS build. Never replace the input app signature.
set -euo pipefail
app=${1:?Pass the path to AudioForge.app}
arch=$(lipo -archs "$app/Contents/MacOS/audioforge")
case "$arch" in arm64|x86_64) ;; *) echo "Expected one Mac architecture"; exit 1;; esac
stage=$(mktemp -d "$PWD/.dmg-stage.XXXXXX")
trap 'rm -rf "$stage"' EXIT
ditto "$app" "$stage/AudioForge.app"
ln -s /Applications "$stage/Applications"
for tool in ffmpeg ffprobe; do
  binary="$stage/AudioForge.app/Contents/MacOS/$tool"
  lipo "$binary" -verify_arch "$arch"
  codesign --sign - --force "$binary"
done
codesign --force --sign - "$stage/AudioForge.app"
codesign --verify --strict --deep "$stage/AudioForge.app"
mkdir -p installers
image="installers/AudioForge-$(node -p 'require("./package.json").version')-$arch.dmg"
hdiutil create -volname AudioForge -srcfolder "$stage" -format UDZO "$image"
hdiutil verify "$image"
