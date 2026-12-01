#!/bin/sh
set -eu

if [ "$#" -gt 1 ] || { [ "$#" -eq 1 ] && [ "$1" != "--appimage-only" ] && [ "$1" != "--windows-only" ]; }; then
  echo "Usage: $0 [--appimage-only | --windows-only]" >&2
  exit 1
fi

project_root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
cd "$project_root"

appimagetool=${APPIMAGETOOL:-appimagetool}
wix=${WIX:-wix}
windows_linker=${WINDOWS_LINKER:-x86_64-w64-mingw32-gcc}
appdir=$(mktemp -d "${TMPDIR:-/tmp}/Membrane81.AppDir.XXXXXX")
trap 'rm -rf "$appdir"' EXIT HUP INT TERM
chmod 755 "$appdir"

mkdir -p dist
target_dir=${CARGO_TARGET_DIR:-"$project_root/target"}
case "$target_dir" in
  /*) ;;
  *) target_dir="$project_root/$target_dir" ;;
esac

if [ "${1:-}" != "--windows-only" ]; then
  cargo build --release
  mkdir -p "$appdir/usr/bin" \
    "$appdir/usr/share/applications" \
    "$appdir/usr/share/icons/hicolor/512x512/apps"
  cp "$target_dir/release/membrane81" "$appdir/usr/bin/"
  cp -R assets "$appdir/usr/bin/"
  cp -R rom "$appdir/usr/bin/"
  mkdir -p "$appdir/usr/bin/licenses"
  cp LICENCE.mb "$appdir/usr/bin/licenses/Membrane81-LICENCE.txt"
  cp THIRD_PARTY_NOTICES.md "$appdir/usr/bin/licenses/"
  cp "The ZX81 ROM remains copyrighted material and is not covered by this project.md" \
    "$appdir/usr/bin/licenses/ZX81-ROM-NOTICE.md"
  cp vendor/z80/LICENSE "$appdir/usr/bin/licenses/z80-LICENSE.txt"
  cp vendor/miniquad/LICENSE-MIT "$appdir/usr/bin/licenses/miniquad-LICENSE-MIT.txt"
  cp vendor/miniquad/LICENSE-APACHE \
    "$appdir/usr/bin/licenses/miniquad-LICENSE-APACHE.txt"
  cp packaging/AppRun "$appdir/AppRun"
  chmod +x "$appdir/AppRun"
  cp packaging/Membrane81.desktop "$appdir/"
  cp packaging/Membrane81.desktop "$appdir/usr/share/applications/"
  cp packaging/membrane81-icon.png \
    "$appdir/usr/share/icons/hicolor/512x512/apps/Membrane81.png"
  cp packaging/membrane81-icon.png "$appdir/Membrane81.png"

  ARCH=x86_64 "$appimagetool" "$appdir" dist/Membrane81-x86_64.AppImage
fi

if [ "${1:-}" = "--appimage-only" ]; then
  exit 0
fi

CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER="$windows_linker" \
  cargo build --release --target x86_64-pc-windows-gnu
portable="$appdir/windows-portable"
mkdir -p "$portable"
cp "$target_dir/x86_64-pc-windows-gnu/release/membrane81.exe" "$portable/"
cp -R assets rom "$portable/"
mkdir -p "$portable/licenses"
cp LICENCE.mb "$portable/licenses/Membrane81-LICENCE.txt"
cp THIRD_PARTY_NOTICES.md "$portable/licenses/"
cp "The ZX81 ROM remains copyrighted material and is not covered by this project.md" \
  "$portable/licenses/ZX81-ROM-NOTICE.md"
cp vendor/z80/LICENSE "$portable/licenses/z80-LICENSE.txt"
cp vendor/miniquad/LICENSE-MIT "$portable/licenses/miniquad-LICENSE-MIT.txt"
cp vendor/miniquad/LICENSE-APACHE \
  "$portable/licenses/miniquad-LICENSE-APACHE.txt"
(
  cd "$portable"
  zip -qr "$appdir/Membrane81-Windows-Portable-x86_64.zip" .
)
mv "$appdir/Membrane81-Windows-Portable-x86_64.zip" dist/
"$wix" build -arch x64 -dcl mszip -pdbtype none \
  -d "ProjectRoot=$project_root" \
  -d "WindowsBinary=$target_dir/x86_64-pc-windows-gnu/release/membrane81.exe" \
  -o "$appdir/Membrane81-Setup.msi" \
  "$project_root/packaging/windows-installer.wxs"
mv "$appdir/Membrane81-Setup.msi" dist/
"$wix" build -arch x64 -dcl mszip -pdbtype none \
  -d "Portable=1" \
  -d "ProjectRoot=$project_root" \
  -d "WindowsBinary=$target_dir/x86_64-pc-windows-gnu/release/membrane81.exe" \
  -o "$appdir/Membrane81-Portable-Setup.msi" \
  "$project_root/packaging/windows-installer.wxs"
mv "$appdir/Membrane81-Portable-Setup.msi" dist/
