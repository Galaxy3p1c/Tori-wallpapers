#!/usr/bin/env bash
set -e

# ==============================================================================
# Tori - Instalador web rápido
#
# Uso:
#   curl -fsSL https://raw.githubusercontent.com/Galaxy3p1c/Flex-Live-wallpapers/main/install.sh | bash
#   curl -fsSL https://raw.githubusercontent.com/Galaxy3p1c/Flex-Live-wallpapers/main/install.sh | bash -s -- --system
#
# Compatible con cualquier distribución Linux y con COSMIC, KDE Plasma,
# GNOME, Xfce, Hyprland, Sway y sesiones X11.
# ==============================================================================

BOLD="$(tput bold 2>/dev/null || printf '')"
GREEN="$(tput setaf 2 2>/dev/null || printf '')"
BLUE="$(tput setaf 4 2>/dev/null || printf '')"
YELLOW="$(tput setaf 3 2>/dev/null || printf '')"
RED="$(tput setaf 1 2>/dev/null || printf '')"
RESET="$(tput sgr0 2>/dev/null || printf '')"

echo "${BLUE}${BOLD}🌌 Tori — Instalador de fondos animados para Linux${RESET}"
echo "────────────────────────────────────────────────────────────"

OS="$(uname -s)"
ARCH="$(uname -m)"

if [ "$OS" != "Linux" ]; then
    echo "${RED}Error: Tori solo es compatible con Linux.${RESET}"
    exit 1
fi

case "$ARCH" in
    x86_64|amd64)
        PKG_ARCH="x86_64"
        ;;
    aarch64|arm64)
        echo "${RED}Error: por ahora solo se publican binarios x86_64.${RESET}"
        echo "Puedes compilar Tori desde el código fuente: https://github.com/Galaxy3p1c/Flex-Live-wallpapers"
        exit 1
        ;;
    *)
        echo "${RED}Error: arquitectura no soportada ($ARCH).${RESET}"
        exit 1
        ;;
esac

if command -v curl >/dev/null 2>&1; then
    DOWNLOAD_CMD="curl -fsSL"
elif command -v wget >/dev/null 2>&1; then
    DOWNLOAD_CMD="wget -qO-"
else
    echo "${RED}Error: se requiere 'curl' o 'wget'.${RESET}"
    exit 1
fi

MODE="auto"
NO_DEPS=0
TARGET_VERSION=""
for arg in "$@"; do
    case "$arg" in
        --system) MODE="system" ;;
        --user) MODE="user" ;;
        --no-deps) NO_DEPS=1 ;;
        --version=*) TARGET_VERSION="${arg#*=}" ;;
        -h|--help)
            echo "Uso: curl -fsSL https://raw.githubusercontent.com/Galaxy3p1c/Flex-Live-wallpapers/main/install.sh | bash [OPCIONES]"
            echo ""
            echo "Opciones:"
            echo "  --user          Instalar en ~/.local (por defecto si no eres root)"
            echo "  --system        Instalar en /usr/local (requiere sudo)"
            echo "  --no-deps       No instalar dependencias (por defecto se instalan solas)"
            echo "  --version=X.Y.Z Instalar una versión específica"
            echo "  --help          Mostrar esta ayuda"
            exit 0
            ;;
    esac
done

# Resolver la última versión.
if [ -z "$TARGET_VERSION" ]; then
    echo "🔍 Buscando la última versión de Tori…"
    LATEST_TAG=""
    # Método 1: API de GitHub (más fiable)
    if command -v curl >/dev/null 2>&1; then
        LATEST_TAG=$($DOWNLOAD_CMD https://api.github.com/repos/Galaxy3p1c/Flex-Live-wallpapers/releases/latest 2>/dev/null | grep '"tag_name":' | head -n 1 | sed -E 's/.*"([^"]+)".*/\1/')
    fi
    # Método 2: Redirección de /releases/latest (fallback)
    if [ -z "$LATEST_TAG" ] || [[ "$LATEST_TAG" == http* ]]; then
        if command -v curl >/dev/null 2>&1; then
            LATEST_TAG=$(curl -fsSL -o /dev/null -w "%{url_effective}" https://github.com/Galaxy3p1c/Flex-Live-wallpapers/releases/latest 2>/dev/null | sed 's|.*/tag/||')
        fi
    fi
    # Validación final: si sigue siendo una URL, está vacío o es 'latest', usar default
    if [ -z "$LATEST_TAG" ] || [[ "$LATEST_TAG" == http* ]] || [ "$LATEST_TAG" = "latest" ]; then
        LATEST_TAG="v2.1.0"
    fi
    VERSION="${LATEST_TAG#v}"
else
    VERSION="${TARGET_VERSION#v}"
    LATEST_TAG="v${VERSION}"
fi

echo "📦 Versión seleccionada: ${GREEN}v${VERSION}${RESET}"

# Verificación proactiva de la existencia del release
if command -v curl >/dev/null 2>&1; then
    if curl -sSf "https://github.com/Galaxy3p1c/Flex-Live-wallpapers/releases/download/${LATEST_TAG}/tori-v${VERSION}-x86_64-linux.tar.gz" > /dev/null; then
        : # El archivo existe
    else
        echo "${YELLOW}${BOLD}⚠️  No se encontró una versión precompilada en GitHub Releases.${RESET}"
        echo "Esto es normal si el proyecto es nuevo o no tiene versiones publicadas."
        echo "Puedes instalar Tori compilándolo desde el código fuente siguiendo las instrucciones del README.md"
        echo ""
        exit 0
    fi
fi

TMP_DIR="$(mktemp -d -t tori-install-XXXXXX)"
trap 'rm -rf "$TMP_DIR"' EXIT INT TERM

TARBALL="tori-v${VERSION}-x86_64-linux.tar.gz"
DOWNLOAD_URL="https://github.com/Galaxy3p1c/Flex-Live-wallpapers/releases/download/${LATEST_TAG}/${TARBALL}"
CHECKSUM_URL="https://github.com/Galaxy3p1c/Flex-Live-wallpapers/releases/download/${LATEST_TAG}/${TARBALL}.sha256"

echo "⬇️  Descargando ${TARBALL}…"
if command -v curl >/dev/null 2>&1; then
    DOWNLOAD_OK=0
    curl -fL --progress-bar "$DOWNLOAD_URL" -o "${TMP_DIR}/${TARBALL}" || DOWNLOAD_OK=$?
else
    DOWNLOAD_OK=0
    wget -O "${TMP_DIR}/${TARBALL}" "$DOWNLOAD_URL" || DOWNLOAD_OK=$?
fi
if [ "$DOWNLOAD_OK" -ne 0 ]; then
    echo "${RED}Error: no se pudo descargar ${DOWNLOAD_URL}${RESET}"
    exit 1
fi

if command -v curl >/dev/null 2>&1 && curl -fsSL "$CHECKSUM_URL" -o "${TMP_DIR}/${TARBALL}.sha256" 2>/dev/null; then
    EXPECTED_SHA=$(awk '{print $1}' "${TMP_DIR}/${TARBALL}.sha256")
    ACTUAL_SHA=$(sha256sum "${TMP_DIR}/${TARBALL}" | awk '{print $1}')
    if [ "$EXPECTED_SHA" = "$ACTUAL_SHA" ]; then
        echo "🔒 Checksum SHA-256 verificado."
    else
        echo "${YELLOW}Advertencia: el checksum SHA-256 no coincide.${RESET}"
    fi
fi

echo "📂 Descomprimiendo…"
tar -xzf "${TMP_DIR}/${TARBALL}" -C "$TMP_DIR"

EXTRACTED_DIR="${TMP_DIR}/tori-v${VERSION}-x86_64-linux"
if [ ! -d "$EXTRACTED_DIR" ]; then
    EXTRACTED_DIR="$TMP_DIR"
fi

echo "⚙️  Instalando Tori…"
DEPS_MISSING_FLAG=0
# Usa el instalador interno más reciente de main (instala las dependencias
# automáticamente) salvo que se haya pedido una versión concreta.
if [ -z "$TARGET_VERSION" ] && command -v curl >/dev/null 2>&1; then
    if curl -fsSL "https://raw.githubusercontent.com/Galaxy3p1c/Flex-Live-wallpapers/main/packaging/install.sh" -o "${TMP_DIR}/install-latest.sh" 2>/dev/null \
        && bash -n "${TMP_DIR}/install-latest.sh" 2>/dev/null; then
        cp "${TMP_DIR}/install-latest.sh" "${EXTRACTED_DIR}/install.sh"
    fi
fi

if [ -f "${EXTRACTED_DIR}/install.sh" ]; then
    chmod +x "${EXTRACTED_DIR}/install.sh"
    cd "$EXTRACTED_DIR"
    INSTALL_ARGS=""
    if [ "$MODE" = "system" ]; then
        INSTALL_ARGS="--system"
    else
        INSTALL_ARGS="--user"
    fi
    if [ "$NO_DEPS" -eq 1 ]; then
        INSTALL_ARGS="${INSTALL_ARGS} --no-deps"
    fi
    SUDO_PREFIX=""
    if [ "$MODE" = "system" ] && [ "$(id -u)" -ne 0 ]; then
        SUDO_PREFIX="sudo"
    fi
    # shellcheck disable=SC2086
    $SUDO_PREFIX ./install.sh ${INSTALL_ARGS}
    if [ -f "${EXTRACTED_DIR}/.deps_missing" ]; then
        DEPS_MISSING_FLAG=1
    fi
else
    echo "${RED}Error: no se encontró el instalador interno en el paquete.${RESET}"
    exit 1
fi

# Detección ligera para el mensaje final.
DESKTOP_LABEL="${XDG_CURRENT_DESKTOP:-${DESKTOP_SESSION:-Linux}}"
SESSION_LABEL="${XDG_SESSION_TYPE:-desconocida}"

echo ""
echo "${GREEN}${BOLD}✨ ¡Tori v${VERSION} instalado!${RESET}"
echo "────────────────────────────────────────────────────────────"
echo "🖥️  Escritorio: ${DESKTOP_LABEL} (${SESSION_LABEL})"
echo ""
echo "🚀 Para abrir Tori:"
echo "  • Desde la terminal: ${BOLD}tori${RESET}"
echo "  • O búscalo como '${BOLD}Tori${RESET}' en el lanzador de aplicaciones"
echo ""
echo "🌌 Comandos útiles:"
echo "  • Ver estado y backend:  ${BOLD}tori status${RESET}"
echo "  • Cambiar de fondo:      ${BOLD}tori next${RESET}"
echo "  • Pausar/Reanudar:       ${BOLD}tori toggle-pause${RESET}"
echo "  • Aplicar un archivo:    ${BOLD}tori apply <ruta>${RESET}"

if [ "$DEPS_MISSING_FLAG" -eq 1 ]; then
    echo ""
    echo "${YELLOW}${BOLD}⚠️  No se pudieron instalar todas las dependencias.${RESET}"
    echo "Arriba tienes el comando para instalarlas a mano."
    echo "Sin ellas, Tori usará fondos estáticos en lugar de vídeo."
fi
echo ""
