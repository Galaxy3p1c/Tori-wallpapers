#!/usr/bin/env bash
set -e

# ==============================================================================
# Flux - Desinstalador
#
# Uso:
#   ./uninstall.sh            Desinstala de ~/.local
#   ./uninstall.sh --system   Desinstala de /usr/local (requiere sudo)
#   ./uninstall.sh --purge    Elimina también ~/.config/flux y ~/.cache/flux
# ==============================================================================

MODE="auto"
PURGE=0
for arg in "$@"; do
    case "$arg" in
        --system) MODE="system" ;;
        --user) MODE="user" ;;
        --purge) PURGE=1 ;;
        -h|--help)
            echo "Uso: ./uninstall.sh [OPCIONES]"
            echo ""
            echo "Opciones:"
            echo "  --user     Desinstalar de ~/.local (por defecto)"
            echo "  --system   Desinstalar de /usr/local (requiere root / sudo)"
            echo "  --purge    Borrar también la configuración y la caché"
            echo "  --help     Mostrar esta ayuda"
            exit 0
            ;;
    esac
done

remove_runtime_files() {
    # Detiene el motor y elimina sockets/PID temporales de la sesión.
    local runtime="${XDG_RUNTIME_DIR:-/tmp}"
    rm -rf "${runtime}/flux" 2>/dev/null || true
    rm -rf "${HOME}/.cache/flux/ipc" "${HOME}/.cache/flux/run" 2>/dev/null || true
}

remove_from_prefix() {
    local P="$1"
    local REMOVED=0
    for file in \
        "${P}/bin/flux" \
        "${P}/bin/mpvpaper" \
        "${P}/share/applications/io.github.flux.Flux.desktop" \
        "${P}/share/icons/hicolor/scalable/apps/io.github.flux.Flux.svg" \
        "${P}/share/metainfo/io.github.flux.Flux.metainfo.xml"; do
        if [ -f "$file" ]; then
            rm -f "$file"
            REMOVED=1
        fi
    done

    if [ "$REMOVED" -eq 1 ]; then
        command -v update-desktop-database >/dev/null 2>&1 && update-desktop-database "${P}/share/applications" 2>/dev/null || true
        command -v gtk-update-icon-cache >/dev/null 2>&1 && gtk-update-icon-cache -f -t "${P}/share/icons/hicolor" 2>/dev/null || true
        echo "Flux desinstalado de ${P}"
    else
        echo "No se encontró una instalación de Flux en ${P}"
    fi
}

remove_runtime_files

# Autostart (siempre pertenece al usuario actual).
AUTOSTART_DIR="${XDG_CONFIG_HOME:-$HOME/.config}/autostart"
rm -f "${AUTOSTART_DIR}/io.github.flux.Flux.desktop" 2>/dev/null || true

if [ "$MODE" = "system" ]; then
    if [ "$(id -u)" -ne 0 ]; then
        echo "La desinstalación de /usr/local requiere root. Ejecuta:" >&2
        echo "  sudo ./uninstall.sh --system" >&2
        exit 1
    fi
    remove_from_prefix "/usr/local"
elif [ "$MODE" = "user" ]; then
    remove_from_prefix "${HOME}/.local"
else
    if [ "$(id -u)" -eq 0 ]; then
        remove_from_prefix "/usr/local"
    fi
    remove_from_prefix "${HOME}/.local"
fi

if [ "$PURGE" -eq 1 ]; then
    rm -rf "${XDG_CONFIG_HOME:-$HOME/.config}/flux" 2>/dev/null || true
    rm -rf "${XDG_CACHE_HOME:-$HOME/.cache}/flux" 2>/dev/null || true
    echo "Configuración y caché de Flux eliminadas."
fi

echo ""
echo "Desinstalación de Flux completada."
