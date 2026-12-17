# Justfile for Tori - Live wallpaper manager for every Linux desktop

# Default recipe: build release binary
default: build

# Run Tori
run *args="":
    cargo run -- {{args}}

# Build release binary
build:
    cargo build --release

# Build debug binary
build-debug:
    cargo build

# Check code for errors and lints
check:
    cargo check

# Run automated tests
test:
    cargo test

# Validate desktop entry and AppStream metainfo
validate:
    @command -v desktop-file-validate >/dev/null 2>&1 && desktop-file-validate resources/io.github.tori.Tori.desktop || echo "desktop-file-validate not found"
    @command -v appstreamcli >/dev/null 2>&1 && appstreamcli validate --pedantic --no-net resources/io.github.tori.Tori.metainfo.xml || echo "appstreamcli not found"

# Format source code (if installed)
fmt:
    @command -v rustfmt >/dev/null 2>&1 && cargo fmt || echo "rustfmt not installed; skipping format"

# Run Clippy linter (if installed)
lint:
    @cargo clippy --help >/dev/null 2>&1 && cargo clippy -- -D warnings || echo "clippy not installed; skipping clippy"

# Clean build artifacts
clean:
    cargo clean

# Install Tori binary, desktop file, icon, and AppStream metainfo for current user
install: build
    install -d "${HOME}/.local/bin"
    install -m 755 target/release/tori "${HOME}/.local/bin/tori"
    @if [ -f "packaging/mpvpaper" ]; then install -m 755 packaging/mpvpaper "${HOME}/.local/bin/mpvpaper"; elif [ -f "/usr/bin/mpvpaper" ]; then install -m 755 /usr/bin/mpvpaper "${HOME}/.local/bin/mpvpaper"; fi
    install -d "${HOME}/.local/share/applications"
    install -m 644 resources/io.github.tori.Tori.desktop "${HOME}/.local/share/applications/io.github.tori.Tori.desktop"
    sed -i "s|^Exec=.*|Exec=${HOME}/.local/bin/tori|" "${HOME}/.local/share/applications/io.github.tori.Tori.desktop"
    cd resources/icons/hicolor && for icon in */apps/io.github.tori.Tori.*; do install -Dm644 "$icon" "${HOME}/.local/share/icons/hicolor/$icon"; done
    @command -v update-desktop-database >/dev/null 2>&1 && update-desktop-database "${HOME}/.local/share/applications" 2>/dev/null || true
    @command -v gtk-update-icon-cache >/dev/null 2>&1 && gtk-update-icon-cache -f -t "${HOME}/.local/share/icons/hicolor" 2>/dev/null || true
    install -d "${HOME}/.local/share/metainfo"
    install -m 644 resources/io.github.tori.Tori.metainfo.xml "${HOME}/.local/share/metainfo/io.github.tori.Tori.metainfo.xml"
    @echo "Tori successfully installed to ~/.local"

# Install system-wide to /usr/local (requires root privileges)
install-system: build
    install -d "/usr/local/bin"
    install -m 755 target/release/tori "/usr/local/bin/tori"
    @if [ -f "packaging/mpvpaper" ]; then install -m 755 packaging/mpvpaper "/usr/local/bin/mpvpaper"; elif [ -f "/usr/bin/mpvpaper" ]; then install -m 755 /usr/bin/mpvpaper "/usr/local/bin/mpvpaper"; fi
    install -d "/usr/local/share/applications"
    install -m 644 resources/io.github.tori.Tori.desktop "/usr/local/share/applications/io.github.tori.Tori.desktop"
    sed -i "s|^Exec=.*|Exec=/usr/local/bin/tori|" "/usr/local/share/applications/io.github.tori.Tori.desktop"
    cd resources/icons/hicolor && for icon in */apps/io.github.tori.Tori.*; do install -Dm644 "$icon" "/usr/local/share/icons/hicolor/$icon"; done
    @command -v update-desktop-database >/dev/null 2>&1 && update-desktop-database "/usr/local/share/applications" 2>/dev/null || true
    @command -v gtk-update-icon-cache >/dev/null 2>&1 && gtk-update-icon-cache -f -t "/usr/local/share/icons/hicolor" 2>/dev/null || true
    install -d "/usr/local/share/metainfo"
    install -m 644 resources/io.github.tori.Tori.metainfo.xml "/usr/local/share/metainfo/io.github.tori.Tori.metainfo.xml"
    @echo "Tori successfully installed to /usr/local"

# Uninstall user installation
uninstall:
    rm -f "${HOME}/.local/bin/tori"
    rm -f "${HOME}/.local/share/applications/io.github.tori.Tori.desktop"
    rm -f "${HOME}"/.local/share/icons/hicolor/*/apps/io.github.tori.Tori.*
    rm -f "${HOME}/.local/share/metainfo/io.github.tori.Tori.metainfo.xml"
    @command -v update-desktop-database >/dev/null 2>&1 && update-desktop-database "${HOME}/.local/share/applications" 2>/dev/null || true
    @command -v gtk-update-icon-cache >/dev/null 2>&1 && gtk-update-icon-cache -f -t "${HOME}/.local/share/icons/hicolor" 2>/dev/null || true
    @echo "Tori uninstalled from ~/.local"

# Package binary and assets for release
package version="2.0.0": build
    @rm -rf "target/package/tori-v{{version}}-x86_64-linux"
    @mkdir -p "target/package/tori-v{{version}}-x86_64-linux"
    cp target/release/tori "target/package/tori-v{{version}}-x86_64-linux/"
    cp resources/io.github.tori.Tori.desktop "target/package/tori-v{{version}}-x86_64-linux/"
    cp resources/icons/hicolor/scalable/apps/io.github.tori.Tori.svg "target/package/tori-v{{version}}-x86_64-linux/"
    mkdir -p "target/package/tori-v{{version}}-x86_64-linux/icons"
    cp -r resources/icons/hicolor "target/package/tori-v{{version}}-x86_64-linux/icons/"
    cp resources/io.github.tori.Tori.metainfo.xml "target/package/tori-v{{version}}-x86_64-linux/"
    cp LICENSE "target/package/tori-v{{version}}-x86_64-linux/"
    @if [ -f "packaging/mpvpaper" ]; then cp packaging/mpvpaper "target/package/tori-v{{version}}-x86_64-linux/"; elif [ -f "/usr/bin/mpvpaper" ]; then cp /usr/bin/mpvpaper "target/package/tori-v{{version}}-x86_64-linux/"; fi
    @if [ -f "packaging/xwinwrap" ]; then cp packaging/xwinwrap "target/package/tori-v{{version}}-x86_64-linux/"; elif [ -f "/usr/local/bin/xwinwrap" ]; then cp /usr/local/bin/xwinwrap "target/package/tori-v{{version}}-x86_64-linux/"; elif [ -f "${HOME}/.local/bin/xwinwrap" ]; then cp "${HOME}/.local/bin/xwinwrap" "target/package/tori-v{{version}}-x86_64-linux/"; fi
    cp packaging/install.sh "target/package/tori-v{{version}}-x86_64-linux/install.sh"
    cp packaging/uninstall.sh "target/package/tori-v{{version}}-x86_64-linux/uninstall.sh"
    chmod +x "target/package/tori-v{{version}}-x86_64-linux/install.sh"
    chmod +x "target/package/tori-v{{version}}-x86_64-linux/uninstall.sh"
    tar -czf "target/package/tori-v{{version}}-x86_64-linux.tar.gz" -C "target/package" "tori-v{{version}}-x86_64-linux"
    (cd target/package && sha256sum "tori-v{{version}}-x86_64-linux.tar.gz" > "tori-v{{version}}-x86_64-linux.tar.gz.sha256")
    @echo "Package created at target/package/tori-v{{version}}-x86_64-linux.tar.gz"

# Build an AppImage (requires linuxdeploy + appimagetool)
appimage version="2.0.0":
    bash packaging/appimage/build.sh {{version}}

# Build an Arch package (requires makepkg)
arch-package:
    cd packaging/arch && makepkg -si

# Show the detected desktop backend
status: build
    ./target/release/tori status

