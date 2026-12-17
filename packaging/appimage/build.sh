#!/usr/bin/env bash
# Builds an AppImage for Tori.
#
# Requirements: cargo, linuxdeploy, appimagetool, patchelf, and the same
# libraries needed to compile Tori.
#
# Usage: packaging/appimage/build.sh [version]
set -euo pipefail

VERSION="${1:-$(grep -m1 '^version' Cargo.toml | cut -d'"' -f2)}"
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
APPDIR="$ROOT/target/appimage/Tori.AppDir"
TOOLS="$ROOT/target/appimage/tools"

mkdir -p "$TOOLS" "$APPDIR/usr/bin" \
    "$APPDIR/usr/share/applications" \
    "$APPDIR/usr/share/icons/hicolor/scalable/apps" \
    "$APPDIR/usr/share/metainfo"

cd "$ROOT"
cargo build --release --locked

install -m 755 target/release/tori "$APPDIR/usr/bin/tori"
install -m 644 resources/io.github.tori.Tori.desktop \
    "$APPDIR/usr/share/applications/io.github.tori.Tori.desktop"
for icon in resources/icons/hicolor/*/apps/io.github.tori.Tori.*; do
    install -Dm644 "$icon" "$APPDIR/usr/share/icons/hicolor/${icon#resources/icons/hicolor/}"
done
install -m 644 resources/io.github.tori.Tori.metainfo.xml \
    "$APPDIR/usr/share/metainfo/io.github.tori.Tori.metainfo.xml"

# AppImage entry points.
cat > "$APPDIR/AppRun" <<'EOF'
#!/bin/sh
HERE="$(dirname "$(readlink -f "$0")")"
exec "$HERE/usr/bin/tori" "$@"
EOF
chmod +x "$APPDIR/AppRun"

ln -sf usr/share/applications/io.github.tori.Tori.desktop \
    "$APPDIR/io.github.tori.Tori.desktop"
ln -sf usr/share/icons/hicolor/scalable/apps/io.github.tori.Tori.svg \
    "$APPDIR/io.github.tori.Tori.svg"

if ! command -v linuxdeploy >/dev/null 2>&1; then
    echo "linuxdeploy no está instalado; descárgalo desde https://github.com/linuxdeploy/linuxdeploy/releases" >&2
    exit 1
fi
if ! command -v appimagetool >/dev/null 2>&1; then
    echo "appimagetool no está instalado; descárgalo desde https://github.com/AppImage/appimagetool/releases" >&2
    exit 1
fi

# Bundle non-system libraries (libcosmic/wayland/etc. are expected on the host).
linuxdeploy --appdir "$APPDIR" --executable "$APPDIR/usr/bin/tori" \
    --desktop-file "$APPDIR/usr/share/applications/io.github.tori.Tori.desktop" \
    --icon-file "$APPDIR/usr/share/icons/hicolor/scalable/apps/io.github.tori.Tori.svg" \
    --output appimage

echo "AppImage creado en target/appimage/ (versión ${VERSION})"
