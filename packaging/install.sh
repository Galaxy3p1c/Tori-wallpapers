#!/usr/bin/env bash
set -e

# ==============================================================================
# Tori - Instalador autónomo
#
# Funciona en cualquier distribución Linux y detecta automáticamente el
# escritorio (COSMIC, KDE Plasma, GNOME, Xfce, Hyprland, Sway, X11…) para
# instalar las dependencias del motor de fondos adecuado.
#
# Uso:
#   ./install.sh              Instala en ~/.local (por defecto si no eres root)
#   ./install.sh --system     Instala en /usr/local (requiere root/sudo)
#   ./install.sh --user       Fuerza instalación de usuario
#   ./install.sh --no-deps    No comprueba ni instala dependencias multimedia
# ==============================================================================

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" 2>/dev/null && pwd)"
if [ -n "$SCRIPT_DIR" ] && [ -d "$SCRIPT_DIR" ]; then
    cd "$SCRIPT_DIR"
fi

# Si se ejecuta sin binarios preextraídos, delega en el instalador web.
if [ ! -f "tori" ]; then
    if command -v curl >/dev/null 2>&1; then
        exec bash -c "$(curl -fsSL https://raw.githubusercontent.com/Galaxy3p1c/Flex-Live-wallpapers/main/install.sh)" -- "$@"
    elif command -v wget >/dev/null 2>&1; then
        exec bash -c "$(wget -qO- https://raw.githubusercontent.com/Galaxy3p1c/Flex-Live-wallpapers/main/install.sh)" -- "$@"
    fi
fi

MODE="auto"
CHECK_DEPS=1
for arg in "$@"; do
    case "$arg" in
        --system) MODE="system" ;;
        --user) MODE="user" ;;
        --no-deps) CHECK_DEPS=0 ;;
        -h|--help)
            echo "Uso: ./install.sh [OPCIONES]"
            echo ""
            echo "Opciones:"
            echo "  --user     Instalar en ~/.local (por defecto si no eres root)"
            echo "  --system   Instalar en /usr/local (requiere root / sudo)"
            echo "  --no-deps  Omitir la comprobación de dependencias multimedia"
            echo "  --help     Mostrar esta ayuda"
            exit 0
            ;;
    esac
done

if [ "$MODE" = "system" ] || { [ "$MODE" = "auto" ] && [ "$(id -u)" -eq 0 ]; }; then
    if [ "$(id -u)" -ne 0 ]; then
        echo "La instalación en /usr/local requiere root. Ejecuta:" >&2
        echo "  sudo ./install.sh --system" >&2
        exit 1
    fi
    PREFIX="/usr/local"
    INSTALL_TYPE="sistema (/usr/local)"
    USER_INSTALL=0
else
    PREFIX="${HOME}/.local"
    INSTALL_TYPE="usuario (~/.local)"
    USER_INSTALL=1
fi

BIN_DIR="${PREFIX}/bin"
DATA_DIR="${PREFIX}/share"
APPS_DIR="${DATA_DIR}/applications"
ICONS_DIR="${DATA_DIR}/icons/hicolor/scalable/apps"
META_DIR="${DATA_DIR}/metainfo"

echo "Instalando Tori (${INSTALL_TYPE}) en ${PREFIX}…"

install -d "${BIN_DIR}" "${APPS_DIR}" "${ICONS_DIR}" "${META_DIR}"
install -m 755 tori "${BIN_DIR}/tori"

# Motor Wayland incluido en el paquete oficial (si existe).
if [ -f "mpvpaper" ]; then
    install -m 755 mpvpaper "${BIN_DIR}/mpvpaper"
fi

# Motor X11 incluido en el paquete oficial (si existe).
if [ -f "xwinwrap" ]; then
    install -m 755 xwinwrap "${BIN_DIR}/xwinwrap"
fi

# Limpieza de la marca anterior (Flux): binario, lanzador, iconos y autostart.
rm -f "${BIN_DIR}/flux" \
      "${APPS_DIR}/io.github.flux.Flux.desktop" \
      "${META_DIR}/io.github.flux.Flux.metainfo.xml" \
      "${DATA_DIR}/icons/hicolor"/*/apps/io.github.flux.Flux.* 2>/dev/null || true
if [ "${USER_INSTALL}" -eq 1 ]; then
    rm -f "${XDG_CONFIG_HOME:-$HOME/.config}/autostart/io.github.flux.Flux.desktop" 2>/dev/null || true
fi

# Icono (SVG escalable + PNG en todos los tamaños), AppStream y entrada de escritorio.
if [ -d "icons/hicolor" ]; then
    for icon in icons/hicolor/*/apps/io.github.tori.Tori.*; do
        [ -f "$icon" ] || continue
        rel="${icon#icons/hicolor/}"
        install -Dm644 "$icon" "${DATA_DIR}/icons/hicolor/${rel}"
    done
elif [ -f "io.github.tori.Tori.svg" ]; then
    install -m 644 io.github.tori.Tori.svg "${ICONS_DIR}/io.github.tori.Tori.svg"
fi
if [ -f "io.github.tori.Tori.metainfo.xml" ]; then
    install -m 644 io.github.tori.Tori.metainfo.xml "${META_DIR}/io.github.tori.Tori.metainfo.xml"
fi

if [ -f "io.github.tori.Tori.desktop" ]; then
    install -m 644 io.github.tori.Tori.desktop "${APPS_DIR}/io.github.tori.Tori.desktop"
    # Ruta absoluta para que los lanzadores no dependan del PATH de la sesión.
    sed -i "s|^Exec=.*|Exec=${BIN_DIR}/tori|" "${APPS_DIR}/io.github.tori.Tori.desktop"
    if grep -q "^TryExec=" "${APPS_DIR}/io.github.tori.Tori.desktop"; then
        sed -i "s|^TryExec=.*|TryExec=${BIN_DIR}/tori|" "${APPS_DIR}/io.github.tori.Tori.desktop"
    else
        sed -i "/^Exec=/i TryExec=${BIN_DIR}/tori" "${APPS_DIR}/io.github.tori.Tori.desktop"
    fi
fi

command -v update-desktop-database >/dev/null 2>&1 && update-desktop-database "${APPS_DIR}" 2>/dev/null || true
command -v gtk-update-icon-cache >/dev/null 2>&1 && gtk-update-icon-cache -f -t "${DATA_DIR}/icons/hicolor" 2>/dev/null || true

# Si ya había autostart, apunta al binario recién instalado.
AUTOSTART_FILE="${XDG_CONFIG_HOME:-$HOME/.config}/autostart/io.github.tori.Tori.desktop"
if [ -f "${AUTOSTART_FILE}" ]; then
    sed -i "s|^Exec=.*|Exec=${BIN_DIR}/tori --hidden|" "${AUTOSTART_FILE}"
    if grep -q "^TryExec=" "${AUTOSTART_FILE}"; then
        sed -i "s|^TryExec=.*|TryExec=${BIN_DIR}/tori|" "${AUTOSTART_FILE}"
    else
        sed -i "/^Exec=/i TryExec=${BIN_DIR}/tori" "${AUTOSTART_FILE}"
    fi
fi

# PATH para instalación de usuario.
if [ "$USER_INSTALL" -eq 1 ]; then
    case ":$PATH:" in
        *":$HOME/.local/bin:"*) ;;
        *)
            MODIFIED=0
            for rc in "$HOME/.bashrc" "$HOME/.profile" "$HOME/.zshrc"; do
                if [ -f "$rc" ] && ! grep -q '\.local/bin' "$rc"; then
                    printf '\n# Added by Tori installer\nexport PATH="$HOME/.local/bin:$PATH"\n' >> "$rc"
                    MODIFIED=1
                fi
            done
            if [ "$MODIFIED" -eq 1 ]; then
                echo ""
                echo "Se añadió ~/.local/bin al PATH en tus archivos de shell."
                echo "Ejecuta 'source ~/.bashrc' o abre una terminal nueva."
            fi
            ;;
    esac
fi

# ==============================================================================
# Detección de distribución y escritorio
# ==============================================================================

DISTRO_NAME="Linux"
PKG_MGR="unknown"

detect_distro() {
    local id="" id_like=""
    if [ -f /etc/os-release ]; then
        # shellcheck disable=SC1091
        . /etc/os-release
        id="${ID:-}"
        id_like="${ID_LIKE:-}"
    fi

    if command -v pacman >/dev/null 2>&1 || [ "$id" = "arch" ] || [ "$id" = "cachyos" ] || [ "$id" = "manjaro" ] || [ "$id" = "endeavouros" ] || [[ "$id_like" == *"arch"* ]]; then
        DISTRO_NAME="Arch / CachyOS / Manjaro"; PKG_MGR="pacman"
    elif command -v apt-get >/dev/null 2>&1 || [ "$id" = "ubuntu" ] || [ "$id" = "pop" ] || [ "$id" = "debian" ] || [ "$id" = "linuxmint" ] || [[ "$id_like" == *"debian"* ]] || [[ "$id_like" == *"ubuntu"* ]]; then
        DISTRO_NAME="Debian / Ubuntu / Pop!_OS / Mint"; PKG_MGR="apt"
    elif command -v dnf >/dev/null 2>&1 || [ "$id" = "fedora" ] || [ "$id" = "nobara" ] || [[ "$id_like" == *"fedora"* ]]; then
        DISTRO_NAME="Fedora / Nobara"; PKG_MGR="dnf"
    elif command -v zypper >/dev/null 2>&1 || [[ "$id_like" == *"suse"* ]] || [ "$id" = "opensuse-tumbleweed" ]; then
        DISTRO_NAME="openSUSE"; PKG_MGR="zypper"
    elif command -v xbps-install >/dev/null 2>&1 || [ "$id" = "void" ]; then
        DISTRO_NAME="Void Linux"; PKG_MGR="xbps"
    elif command -v apk >/dev/null 2>&1 || [ "$id" = "alpine" ]; then
        DISTRO_NAME="Alpine Linux"; PKG_MGR="apk"
    elif command -v emerge >/dev/null 2>&1 || [ "$id" = "gentoo" ]; then
        DISTRO_NAME="Gentoo"; PKG_MGR="emerge"
    elif command -v eopkg >/dev/null 2>&1 || [ "$id" = "solus" ]; then
        DISTRO_NAME="Solus"; PKG_MGR="eopkg"
    elif [ "$id" = "nixos" ]; then
        DISTRO_NAME="NixOS"; PKG_MGR="nix"
    fi
}

SESSION_TYPE="unknown"
DESKTOP_NAME="Linux"
FAMILY="unknown"
LAYER_SHELL="unknown"
BACKEND="static"

detect_desktop() {
    local xdg="${XDG_CURRENT_DESKTOP:-${DESKTOP_SESSION:-}}"
    local lower
    lower="$(printf '%s' "$xdg" | tr '[:upper:]' '[:lower:]')"

    case "${XDG_SESSION_TYPE:-}" in
        wayland|Wayland) SESSION_TYPE="Wayland" ;;
        x11|X11) SESSION_TYPE="X11" ;;
        *)
            if [ -n "${WAYLAND_DISPLAY:-}" ]; then
                SESSION_TYPE="Wayland"
            elif [ -n "${DISPLAY:-}" ]; then
                SESSION_TYPE="X11"
            fi
            ;;
    esac

    case "$lower" in
        *cosmic*) FAMILY="cosmic"; DESKTOP_NAME="COSMIC" ;;
        *kde*|*plasma*) FAMILY="kde"; DESKTOP_NAME="KDE Plasma" ;;
        *hyprland*) FAMILY="hyprland"; DESKTOP_NAME="Hyprland" ;;
        *sway*) FAMILY="sway"; DESKTOP_NAME="Sway" ;;
        *river*) FAMILY="river"; DESKTOP_NAME="River" ;;
        *wayfire*) FAMILY="wayfire"; DESKTOP_NAME="Wayfire" ;;
        *labwc*) FAMILY="labwc"; DESKTOP_NAME="Labwc" ;;
        *niri*) FAMILY="niri"; DESKTOP_NAME="Niri" ;;
        *xfce*) FAMILY="xfce"; DESKTOP_NAME="Xfce" ;;
        *cinnamon*) FAMILY="cinnamon"; DESKTOP_NAME="Cinnamon" ;;
        *mate*) FAMILY="mate"; DESKTOP_NAME="MATE" ;;
        *lxqt*) FAMILY="lxqt"; DESKTOP_NAME="LXQt" ;;
        *budgie*) FAMILY="budgie"; DESKTOP_NAME="Budgie" ;;
        *gnome*|*unity*|*pantheon*|*elementary*) FAMILY="gnome"; DESKTOP_NAME="GNOME" ;;
        *)
            if [ "$SESSION_TYPE" = "Wayland" ]; then
                FAMILY="wlroots"; DESKTOP_NAME="Wayland (wlroots)"
            elif [ "$SESSION_TYPE" = "X11" ]; then
                FAMILY="x11"; DESKTOP_NAME="X11"
            fi
            ;;
    esac

    # Comprobación real del protocolo layer-shell cuando sea posible.
    if [ "$SESSION_TYPE" = "Wayland" ]; then
        if command -v wayland-info >/dev/null 2>&1; then
            if wayland-info 2>/dev/null | grep -q "zwlr_layer_shell_v1"; then
                LAYER_SHELL="yes"
            else
                LAYER_SHELL="no"
            fi
        else
            case "$FAMILY" in
                cosmic|kde|hyprland|sway|river|wayfire|labwc|niri|wlroots) LAYER_SHELL="yes" ;;
                *) LAYER_SHELL="no" ;;
            esac
        fi
    fi

    if [ "$SESSION_TYPE" = "Wayland" ] && [ "$LAYER_SHELL" != "no" ]; then
        BACKEND="wayland"
    elif [ "$SESSION_TYPE" = "X11" ]; then
        BACKEND="x11"
    else
        BACKEND="static"
    fi
}

media_install_cmd() {
    case "$PKG_MGR" in
        pacman) echo "sudo pacman -S --needed mpv ffmpeg" ;;
        apt)    echo "sudo apt install -y mpv ffmpeg" ;;
        dnf)    echo "sudo dnf install -y mpv mpv-libs ffmpeg-free" ;;
        zypper) echo "sudo zypper install -y mpv ffmpeg" ;;
        xbps)   echo "sudo xbps-install -S mpv ffmpeg" ;;
        apk)    echo "sudo apk add mpv ffmpeg" ;;
        emerge) echo "sudo emerge --ask media-video/mpv media-video/ffmpeg" ;;
        eopkg)  echo "sudo eopkg install mpv ffmpeg" ;;
        nix)    echo "nix-shell -p mpv ffmpeg   # o añádelos a configuration.nix" ;;
        *)      echo "instala 'mpv' (o libmpv) y 'ffmpeg' con tu gestor de paquetes" ;;
    esac
}

static_install_cmd() {
    case "$PKG_MGR" in
        pacman) echo "sudo pacman -S --needed feh xwallpaper swaybg" ;;
        apt)    echo "sudo apt install -y feh xwallpaper swaybg" ;;
        dnf)    echo "sudo dnf install -y feh swaybg" ;;
        zypper) echo "sudo zypper install -y feh swaybg" ;;
        xbps)   echo "sudo xbps-install -S feh swaybg" ;;
        apk)    echo "sudo apk add feh swaybg" ;;
        emerge) echo "sudo emerge --ask media-gfx/feh gui-wm/swaybg" ;;
        eopkg)  echo "sudo eopkg install feh" ;;
        nix)    echo "nix-shell -p feh swaybg" ;;
        *)      echo "instala 'feh' o 'swaybg' con tu gestor de paquetes" ;;
    esac
}

detect_distro
detect_desktop

echo ""
echo "Distribución detectada: ${DISTRO_NAME}"
echo "Escritorio detectado:   ${DESKTOP_NAME} (${SESSION_TYPE})"

if [ "$CHECK_DEPS" -eq 0 ]; then
    DEPS_MISSING=0
    DEPS_NOTE=""
else
    DEPS_MISSING=0
    DEPS_NOTE=""

    case "$BACKEND" in
        wayland)
            MPVPAPER_BIN=""
            for candidate in "${BIN_DIR}/mpvpaper" "$(command -v mpvpaper 2>/dev/null || true)"; do
                if [ -n "$candidate" ] && [ -x "$candidate" ]; then
                    MPVPAPER_BIN="$candidate"
                    break
                fi
            done

            if [ -n "$MPVPAPER_BIN" ] && "$MPVPAPER_BIN" -h >/dev/null 2>&1; then
                echo "  [OK] mpvpaper + libmpv"
            else
                echo "  [FALTA] mpvpaper o libmpv"
                DEPS_MISSING=1
                DEPS_NOTE="mpvpaper"
            fi
            ;;
        x11)
            XWINWRAP_BIN=""
            for candidate in "${BIN_DIR}/xwinwrap" "$(command -v xwinwrap 2>/dev/null || true)"; do
                if [ -n "$candidate" ] && [ -x "$candidate" ]; then
                    XWINWRAP_BIN="$candidate"
                    break
                fi
            done
            if [ -n "$XWINWRAP_BIN" ] && command -v mpv >/dev/null 2>&1; then
                echo "  [OK] xwinwrap + mpv"
            else
                echo "  [FALTA] xwinwrap y/o mpv"
                DEPS_MISSING=1
                DEPS_NOTE="x11"
            fi
            ;;
        static)
            echo "  [INFO] Este escritorio usará fondos estáticos (sin vídeo en el escritorio)."
            DEPS_NOTE="static"
            case "$FAMILY" in
                gnome|cinnamon|mate) command -v gsettings >/dev/null 2>&1 || { DEPS_MISSING=1; DEPS_NOTE="static"; } ;;
                kde) command -v plasma-apply-wallpaperimage >/dev/null 2>&1 || { DEPS_MISSING=1; DEPS_NOTE="static"; } ;;
                xfce) command -v xfconf-query >/dev/null 2>&1 || { DEPS_MISSING=1; DEPS_NOTE="static"; } ;;
                lxqt) command -v pcmanfm-qt >/dev/null 2>&1 || { DEPS_MISSING=1; DEPS_NOTE="static"; } ;;
                sway|hyprland|river|wayfire|labwc|niri|wlroots) command -v swaybg >/dev/null 2>&1 || { DEPS_MISSING=1; DEPS_NOTE="static"; } ;;
                x11) command -v feh >/dev/null 2>&1 || command -v xwallpaper >/dev/null 2>&1 || command -v hsetroot >/dev/null 2>&1 || { DEPS_MISSING=1; DEPS_NOTE="static"; } ;;
            esac
            ;;
    esac

    if command -v ffmpeg >/dev/null 2>&1; then
        echo "  [OK] ffmpeg (miniaturas y fotogramas)"
    else
        echo "  [FALTA] ffmpeg (miniaturas de la biblioteca)"
        DEPS_MISSING=1
    fi
fi

INSTALL_CMD="$(media_install_cmd)"
STATIC_CMD="$(static_install_cmd)"

# Ofrece instalar las dependencias automáticamente en una terminal interactiva.
if [ "$CHECK_DEPS" -eq 1 ] && [ "$DEPS_MISSING" -eq 1 ] && [ -t 0 ] && [ -t 1 ]; then
    echo ""
    ATTEMPT_CMD=""
    case "$DEPS_NOTE" in
        x11) ATTEMPT_CMD="$INSTALL_CMD" ;;
        static) ATTEMPT_CMD="$STATIC_CMD" ;;
        mpvpaper)
            # El binario viaja en el paquete oficial; si falta, solo instalamos libmpv/ffmpeg.
            ATTEMPT_CMD="$INSTALL_CMD"
            ;;
    esac

    if [ -n "$ATTEMPT_CMD" ]; then
        read -r -p "¿Instalar ahora las dependencias con sudo? [S/n] " prompt_ans </dev/tty || prompt_ans="n"
        case "$prompt_ans" in
            [sS]|[yY]|"")
                echo "Ejecutando: ${ATTEMPT_CMD}"
                if eval "$ATTEMPT_CMD"; then
                    echo "✅ Dependencias instaladas."
                    DEPS_MISSING=0
                else
                    echo "⚠️  No se pudieron instalar automáticamente."
                fi
                ;;
            *) echo "Instalación de dependencias omitida." ;;
        esac
    fi
fi

echo ""
echo "✅ Tori instalado en ${BIN_DIR}/tori"

if [ "$DEPS_MISSING" -eq 1 ]; then
    echo ""
    echo "════════════════════════════════════════════════════════════════════════"
    echo "⚠️   ACCIÓN RECOMENDADA (${DISTRO_NAME})"
    echo "────────────────────────────────────────────────────────────────────────"
    case "$DEPS_NOTE" in
        mpvpaper)
            echo "Tori no encontró un motor de vídeo Wayland funcional."
            echo ""
            echo "• Usa el paquete oficial de Tori (incluye mpvpaper) o compílalo:"
            echo "    https://github.com/GhostNaN/mpvpaper"
            echo "• Asegúrate de tener libmpv instalada:"
            echo "    ${INSTALL_CMD}"
            ;;
        x11)
            echo "Tori no encontró xwinwrap y/o mpv para fondos animados en X11."
            echo ""
            echo "• Dependencias multimedia:"
            echo "    ${INSTALL_CMD}"
            echo "• xwinwrap (compílalo desde el código fuente):"
            echo "    https://github.com/ujjwal96/xwinwrap"
            echo "• Mientras tanto se usarán fondos estáticos con:"
            echo "    ${STATIC_CMD}"
            ;;
        static)
            echo "Este escritorio no admite fondos animados nativos."
            echo "Tori funcionará con imágenes estáticas. Para asegurarte de tener"
            echo "el colocador de fondos adecuado:"
            echo "    ${STATIC_CMD}"
            ;;
        *)
            echo "Instala las dependencias multimedia:"
            echo "    ${INSTALL_CMD}"
            ;;
    esac
    echo "════════════════════════════════════════════════════════════════════════"
    # Marcador para el instalador web.
    touch "${SCRIPT_DIR}/.deps_missing" 2>/dev/null || true
else
    rm -f "${SCRIPT_DIR}/.deps_missing" 2>/dev/null || true
fi

echo ""
