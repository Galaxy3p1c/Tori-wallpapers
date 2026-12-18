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
#   ./install.sh --no-deps    No instala las dependencias (por defecto se instalan solas)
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
            echo "  --no-deps  No instalar dependencias (por defecto se instalan solas)"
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

# ==============================================================================
# Dependencias: se detectan las que faltan y se instalan automáticamente
# con el gestor de paquetes de la distribución (pide la contraseña de sudo).
# ==============================================================================

# Privilegios para el gestor de paquetes.
SUDO=""
CAN_INSTALL=1
if [ "$(id -u)" -ne 0 ]; then
    if command -v sudo >/dev/null 2>&1; then
        SUDO="sudo"
    elif command -v doas >/dev/null 2>&1; then
        SUDO="doas"
    else
        CAN_INSTALL=0
    fi
fi

LDCONFIG=""
for candidate in ldconfig /sbin/ldconfig /usr/sbin/ldconfig; do
    if command -v "$candidate" >/dev/null 2>&1; then
        LDCONFIG="$candidate"
        break
    fi
done

has_cmd() { command -v "$1" >/dev/null 2>&1; }

# Devuelve 0 si la biblioteca está instalada (o si no se puede comprobar).
has_lib() {
    [ -z "$LDCONFIG" ] && return 0
    "$LDCONFIG" -p 2>/dev/null | grep -q "$1"
}

# Traduce una dependencia lógica a los paquetes de cada distribución.
pkgs_for() {
    case "$1:$PKG_MGR" in
        ffmpeg:dnf) echo "ffmpeg-free" ;;
        ffmpeg:*) echo "ffmpeg" ;;

        libmpv:pacman) echo "mpv" ;;
        libmpv:apt) echo "libmpv2" ;;
        libmpv:dnf) echo "mpv-libs" ;;
        libmpv:zypper) echo "libmpv2" ;;
        libmpv:xbps) echo "libmpv" ;;
        libmpv:apk) echo "mpv-libs" ;;
        libmpv:*) echo "mpv" ;;

        mpv:*) echo "mpv" ;;

        xrandr:pacman) echo "xorg-xrandr" ;;
        xrandr:apt) echo "x11-xserver-utils" ;;
        xrandr:*) echo "xrandr" ;;

        xkbcommon:apt|xkbcommon:zypper) echo "libxkbcommon0 libxkbcommon-x11-0" ;;
        xkbcommon:apk|xkbcommon:eopkg) echo "libxkbcommon" ;;
        xkbcommon:*) echo "libxkbcommon libxkbcommon-x11" ;;

        wayland:pacman|wayland:xbps) echo "wayland libglvnd" ;;
        wayland:apt) echo "libwayland-client0 libwayland-egl1 libegl1" ;;
        wayland:dnf) echo "libwayland-client libwayland-egl libglvnd-egl" ;;
        wayland:zypper) echo "libwayland-client0 libwayland-egl1 libEGL1" ;;
        wayland:apk) echo "wayland-libs-client wayland-libs-egl mesa-egl" ;;
        wayland:*) echo "wayland" ;;

        swaybg:*) echo "swaybg" ;;
        feh:*) echo "feh" ;;
    esac
}

# Comprueba si el repositorio ofrece el paquete (evita fallos por nombres
# que no existen en versiones antiguas de la distribución).
pkg_available() {
    case "$PKG_MGR" in
        pacman) pacman -Si "$1" >/dev/null 2>&1 ;;
        apt)    [ -n "$(apt-cache policy "$1" 2>/dev/null | grep 'Candidate:' | grep -v '(none)')" ] ;;
        dnf)    dnf -q list "$1" >/dev/null 2>&1 ;;
        zypper) zypper -q info "$1" 2>/dev/null | grep -q '^Name' ;;
        xbps)   xbps-query -R "$1" >/dev/null 2>&1 ;;
        apk)    [ -n "$(apk search -qe "$1" 2>/dev/null)" ] ;;
        *)      return 0 ;;
    esac
}

# Rellena MISSING con las dependencias lógicas que faltan para este escritorio.
MISSING=""
collect_missing() {
    MISSING=""
    has_lib "libxkbcommon.so.0" && has_lib "libxkbcommon-x11.so.0" || MISSING="$MISSING xkbcommon"
    has_cmd ffmpeg || MISSING="$MISSING ffmpeg"

    case "$BACKEND" in
        wayland)
            has_lib "libwayland-client.so.0" && has_lib "libwayland-egl.so.1" && has_lib "libEGL.so.1" || MISSING="$MISSING wayland"
            has_lib "libmpv.so.2" || MISSING="$MISSING libmpv"
            ;;
        x11)
            has_cmd mpv || MISSING="$MISSING mpv"
            has_cmd xrandr || MISSING="$MISSING xrandr"
            # Colocador de fondo estático para cuando no haya vídeo activo.
            has_cmd feh || has_cmd xwallpaper || has_cmd hsetroot || has_cmd nitrogen || MISSING="$MISSING feh"
            ;;
        static)
            case "$FAMILY" in
                sway|hyprland|river|wayfire|labwc|niri|wlroots) has_cmd swaybg || MISSING="$MISSING swaybg" ;;
                x11) has_cmd feh || has_cmd xwallpaper || has_cmd hsetroot || MISSING="$MISSING feh" ;;
            esac
            ;;
    esac
}

# Comando para instalar los paquetes dados (también se muestra si falla).
install_cmd_for() {
    local p="$SUDO${SUDO:+ }"
    case "$PKG_MGR" in
        pacman) echo "${p}pacman -S --needed --noconfirm $*" ;;
        apt)    echo "${p}env DEBIAN_FRONTEND=noninteractive apt-get install -y $*" ;;
        dnf)    echo "${p}dnf install -y $*" ;;
        zypper) echo "${p}zypper --non-interactive install $*" ;;
        xbps)   echo "${p}xbps-install -Sy $*" ;;
        apk)    echo "${p}apk add $*" ;;
        eopkg)  echo "${p}eopkg install -y $*" ;;
        emerge) echo "${p}emerge --noreplace $*" ;;
        *)      echo "" ;;
    esac
}

detect_distro
detect_desktop

echo ""
echo "Distribución detectada: ${DISTRO_NAME}"
echo "Escritorio detectado:   ${DESKTOP_NAME} (${SESSION_TYPE})"

DEPS_MISSING=0
MANUAL_CMD=""

if [ "$CHECK_DEPS" -eq 1 ]; then
    collect_missing

    if [ -n "$MISSING" ]; then
        PKGS=""
        for dep in $MISSING; do
            PKGS="$PKGS $(pkgs_for "$dep")"
        done
        # shellcheck disable=SC2086
        set -- $PKGS
        echo ""
        echo "Faltan dependencias:$MISSING"

        if [ "$PKG_MGR" = "nix" ] || [ "$PKG_MGR" = "unknown" ] || [ "$PKG_MGR" = "emerge" ]; then
            echo "  No se instalan automáticamente en ${DISTRO_NAME}."
            CAN_INSTALL=0
        elif [ "$CAN_INSTALL" -eq 0 ]; then
            echo "  No hay sudo ni doas: no se pueden instalar automáticamente."
        fi

        if [ "$CAN_INSTALL" -eq 1 ]; then
            echo "Instalando dependencias automáticamente (puede pedirte la contraseña)…"
            # sudo necesita la terminal para pedir la contraseña aunque el script
            # llegue por una tubería (curl | bash).
            TTY_IN="/dev/stdin"
            if (exec </dev/tty) 2>/dev/null; then
                TTY_IN="/dev/tty"
            fi
            if [ "$PKG_MGR" = "apt" ]; then
                $SUDO apt-get update -qq <"$TTY_IN" || true
            fi
            AVAILABLE=""
            for pkg in "$@"; do
                if pkg_available "$pkg"; then
                    AVAILABLE="$AVAILABLE $pkg"
                else
                    echo "  [AVISO] '${pkg}' no está en los repositorios; se omite."
                fi
            done
            if [ -n "$AVAILABLE" ]; then
                # shellcheck disable=SC2086
                CMD="$(install_cmd_for $AVAILABLE)"
                echo "Ejecutando: ${CMD}"
                if eval "$CMD" <"$TTY_IN"; then
                    echo "✅ Dependencias instaladas."
                else
                    echo "⚠️  No se pudieron instalar todas las dependencias."
                fi
            fi
            collect_missing
        fi
    fi

    # Resultado final.
    if [ -z "$MISSING" ]; then
        echo "  [OK] Todas las dependencias están instaladas."
    else
        DEPS_MISSING=1
        PKGS=""
        for dep in $MISSING; do
            PKGS="$PKGS $(pkgs_for "$dep")"
        done
        # shellcheck disable=SC2086
        MANUAL_CMD="$(install_cmd_for $PKGS)"
    fi

    # El motor Wayland incluido necesita libmpv.so.2 para arrancar.
    if [ "$BACKEND" = "wayland" ] && [ -x "${BIN_DIR}/mpvpaper" ] && has_lib "libmpv.so.2"; then
        echo "  [OK] Motor de vídeo Wayland (mpvpaper)"
    fi
fi

echo ""
echo "✅ Tori instalado en ${BIN_DIR}/tori"

if [ "$DEPS_MISSING" -eq 1 ]; then
    echo ""
    echo "════════════════════════════════════════════════════════════════════════"
    echo "⚠️   FALTAN DEPENDENCIAS (${DISTRO_NAME})"
    echo "────────────────────────────────────────────────────────────────────────"
    echo "No se pudieron instalar:${MISSING}"
    if [ -n "$MANUAL_CMD" ]; then
        echo ""
        echo "Instálalas a mano con:"
        echo "    ${MANUAL_CMD}"
    else
        echo "Instálalas con el gestor de paquetes de tu distribución."
    fi
    echo ""
    echo "Sin ellas Tori puede usar fondos estáticos en lugar de vídeo."
    echo "════════════════════════════════════════════════════════════════════════"
    # Marcador para el instalador web.
    touch "${SCRIPT_DIR}/.deps_missing" 2>/dev/null || true
else
    rm -f "${SCRIPT_DIR}/.deps_missing" 2>/dev/null || true
fi

echo ""
