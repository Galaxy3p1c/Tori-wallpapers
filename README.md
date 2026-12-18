<div align="center">

<img src="docs/assets/img/logo.png" alt="Tori Wallpaper" width="100" height="100" />

# Tori Wallpaper

### Fondos animados para Linux. En cualquier escritorio.

**Vídeo en el escritorio, temas dinámicos y pausa inteligente con 0 % de GPU — en Wayland y X11.**

[![Release](https://img.shields.io/github/v/release/Galaxy3p1c/Flex-Live-wallpapers?style=for-the-badge&logo=github&color=blue)](https://github.com/Galaxy3p1c/Flex-Live-wallpapers/releases)
[![Wayland](https://img.shields.io/badge/Wayland-Layer--Shell-1E3A8A.svg?style=for-the-badge&logo=wayland&logoColor=white)](https://wayland.freedesktop.org/)
[![X11](https://img.shields.io/badge/X11-xwinwrap-orange.svg?style=for-the-badge&logo=x&logoColor=white)](#-compatibilidad)
[![Smart Pause](https://img.shields.io/badge/Smart_Pause-0%25_GPU-success.svg?style=for-the-badge)](#-pausa-inteligente-0-gpu--cpu)
[![License](https://img.shields.io/badge/License-GPL--3.0-blue.svg?style=for-the-badge)](LICENSE)

<br/>

### ⚡ Instalación rápida

```bash
curl -fsSL https://raw.githubusercontent.com/Galaxy3p1c/Flex-Live-wallpapers/main/install.sh | bash
```

*Un solo comando. Detecta tu distribución y tu escritorio, e instala solo todo lo que falte (te pedirá la contraseña de `sudo`).*

</div>

---

<p align="center"><img src="docs/screenshots/library.png" alt="Biblioteca de Tori Wallpaper" width="860" /></p>

## ✨ Características

- **Tu biblioteca, tus archivos**: añade tus propios vídeos e imágenes con *Añadir vídeo* o carpetas completas con *Añadir carpeta*. Tori no descarga nada de internet ni depende de catálogos externos.
- **Multi-escritorio real**: COSMIC, KDE Plasma, GNOME, Xfce, Cinnamon, MATE, LXQt, Hyprland, Sway, River, Wayfire, Labwc, Niri y sesiones X11 genéricas.
- **Wayland layer-shell**: vídeo a 60 FPS sin tearing mediante `mpvpaper` en cualquier compositor que exponga `zwlr_layer_shell_v1`.
- **X11 nativo**: fondos animados con `xwinwrap` + `mpv` cuando no hay layer-shell.
- **Modo estático universal**: si tu escritorio no permite vídeo (por ejemplo GNOME Wayland), Tori extrae un fotograma con `ffmpeg` y lo aplica con el setter nativo de tu escritorio.
- **Pausa inteligente (0 % CPU / 0 % GPU)**: detiene la reproducción al cubrir el escritorio con ventanas, al abrir juegos a pantalla completa o al usar la batería.
- **Auto-tema dinámico**: extrae la paleta del fondo y ajusta acentos en COSMIC, KDE Plasma y GNOME.
- **Multi-monitor**: fondo, escala (Fit/Fill/Stretch) y disposición independientes por pantalla, con hotplug.
- **HUD Quick Switcher**: selector flotante con tres estilos (Honeycomb, Cinematic, Classic), invocable con un atajo global.

---

## 🖥️ Compatibilidad

Tori detecta la sesión al arrancar y elige el mejor backend disponible. Consulta siempre el resultado real con:

```bash
tori status
```

| Escritorio / sesión | Vídeo en el escritorio | Imágenes estáticas | Backend |
|:---|:---:|:---:|:---|
| **COSMIC** (Wayland) | ✅ | ✅ | `mpvpaper` |
| **KDE Plasma 6** (Wayland) | ✅ | ✅ | `mpvpaper` + `plasma-apply-wallpaperimage` |
| **KDE Plasma 5 / X11** | ✅ con `xwinwrap` | ✅ | `xwinwrap` + `mpv` |
| **GNOME** (Wayland) | ❌ | ✅ | `gsettings` + fotograma de `ffmpeg` |
| **GNOME** (X11) | ✅ con `xwinwrap` | ✅ | `xwinwrap` + `mpv` |
| **Hyprland / Sway / River / Wayfire / Labwc / Niri** | ✅ | ✅ | `mpvpaper` + `swaybg` |
| **Xfce / Cinnamon / MATE / LXQt** | ✅ en X11 con `xwinwrap` | ✅ | setter nativo del escritorio |
| **Otros wlroots** | ✅ si hay layer-shell | ✅ | `mpvpaper` + `swaybg` |

### Dependencias por escritorio

| Necesitas | Wayland layer-shell | X11 | Solo estático |
|:---|:---|:---|:---|
| Motor de vídeo | `mpvpaper` + `libmpv` | `xwinwrap` + `mpv` | — |
| Miniaturas / fotogramas | `ffmpeg` | `ffmpeg` | `ffmpeg` (recomendado) |
| Fondo estático | — | `feh` / `xwallpaper` / `hsetroot` | setter nativo (`gsettings`, `xfconf-query`…) |

El instalador oficial incluye el binario de `mpvpaper` y ofrece instalar automáticamente las librerías multimedia de tu distribución.

> **Nota para X11:** `xwinwrap` dibuja el vídeo sobre la ventana del escritorio, por lo que los iconos del escritorio pueden quedar ocultos mientras hay un fondo animado activo. Es una limitación de X11, no de Tori. Al detener el vídeo con `tori stop`, los iconos vuelven a mostrarse.

---

## 🚀 Instalación

### Instalador de un solo comando (recomendado)

```bash
curl -fsSL https://raw.githubusercontent.com/Galaxy3p1c/Flex-Live-wallpapers/main/install.sh | bash
```

El instalador detecta tu distribución (Arch, Debian/Ubuntu, Fedora, openSUSE, Void, Alpine, Solus) y tu escritorio, e instala automáticamente las dependencias que falten (`mpv`/`libmpv`, `ffmpeg`, `xrandr`, `swaybg`, `feh`…). Solo te pedirá la contraseña de `sudo`. Si prefieres instalarlas tú, añade `--no-deps`:

```bash
curl -fsSL https://raw.githubusercontent.com/Galaxy3p1c/Flex-Live-wallpapers/main/install.sh | bash -s -- --no-deps
```

Para instalar en `/usr/local`:

```bash
curl -fsSL https://raw.githubusercontent.com/Galaxy3p1c/Flex-Live-wallpapers/main/install.sh | bash -s -- --system
```

### Paquete precompilado

Descarga `tori-v2.1.0-x86_64-linux.tar.gz` desde [GitHub Releases](https://github.com/Galaxy3p1c/Flex-Live-wallpapers/releases):

```bash
tar -xzf tori-v2.1.0-x86_64-linux.tar.gz
cd tori-v2.1.0-x86_64-linux
./install.sh          # usuario (~/.local)
./install.sh --system # sistema (/usr/local)
```

### Compilar desde el código fuente

Requisitos: Rust estable, `pkg-config`, `libxkbcommon`, cabeceras de Wayland/X11 y las dependencias de `libcosmic`.

```bash
git clone https://github.com/Galaxy3p1c/Flex-Live-wallpapers.git
cd Flex-Live-wallpapers
cargo build --release
install -m 755 target/release/tori ~/.local/bin/tori
```

Dependencias de compilación por distribución:

```bash
# Arch / CachyOS
sudo pacman -S --needed base-devel rust pkgconf libxkbcommon wayland wayland-protocols \
  fontconfig freetype2 libx11 libxext mesa

# Debian / Ubuntu
sudo apt install build-essential pkg-config libxkbcommon-dev libwayland-dev \
  wayland-protocols libfontconfig1-dev libfreetype-dev libx11-dev libxext-dev \
  libegl-dev libgl1-mesa-dev

# Fedora
sudo dnf install gcc gcc-c++ make pkgconf-pkg-config rust cargo libxkbcommon-devel \
  wayland-devel wayland-protocols-devel fontconfig-devel freetype-devel \
  libX11-devel libXext-devel mesa-libEGL-devel
```

### Paquetes de distribución

Hay recetas en `packaging/`:

- `packaging/arch/PKGBUILD` — Arch / CachyOS / Manjaro
- `packaging/fedora/tori.spec` — Fedora / Nobara (RPM)
- `packaging/debian/` — Debian / Ubuntu (`debuild`)
- `packaging/flatpak/` — Flatpak (limitado: el sandbox puede impedir layer-shell)

---

## 📁 Añadir tus fondos

Tori solo usa los archivos que tú le das:

- **Añadir vídeo**: elige uno o varios archivos (`mp4`, `webm`, `mkv`, `mov`, `avi`, `jpg`, `png`, `webp`).
- **Añadir carpeta**: Tori vigila la carpeta y muestra todo lo que contenga.
- **Carpeta propia**: copia tus fondos a `~/.config/tori/wallpapers` o a `~/Imágenes/Wallpapers` / `~/Vídeos/Wallpapers`; se detectan solos.
- **Desde la terminal**: `tori apply ~/Vídeos/mi-fondo.mp4`.

---

## ⌨️ Atajos y CLI

| Acción | Comando | Atajo sugerido |
|:---|:---|:---|
| **HUD Quick Switcher** | `tori switcher` | <kbd>Super</kbd> + <kbd>Alt</kbd> + <kbd>W</kbd> |
| **Siguiente fondo** | `tori next` | <kbd>Super</kbd> + <kbd>W</kbd> |
| **Fondo anterior** | `tori prev` | <kbd>Super</kbd> + <kbd>Shift</kbd> + <kbd>W</kbd> |
| **Pausar / Reanudar** (0 % GPU) | `tori toggle-pause` | <kbd>Super</kbd> + <kbd>P</kbd> |
| **Aplicar archivo** | `tori apply <archivo>` | Integración con gestor de archivos |
| **Detener fondo** | `tori stop` | Terminal / script |
| **Estado del sistema** | `tori status` | Comprueba escritorio, backend y motor |

Configura los atajos en los ajustes de tu escritorio (KDE → Atajos, GNOME → Teclado, Hyprland → `bind`, Sway → `bindsym`…).

---

## 🎨 Auto-tema por escritorio

| Escritorio | Acento | Claro / Oscuro |
|:---|:---|:---|
| **COSMIC** | Configuración nativa de COSMIC | ✅ |
| **KDE Plasma** | `plasma-apply-colorscheme -a` | Solo esquemas Breeze (respeta esquemas personalizados) |
| **GNOME** | `gsettings accent-color` | `gsettings color-scheme` |
| **Otros** | — | — |

---

## 🎮 Pausa inteligente: 0 % GPU y CPU

- **Oclusión de ventanas**: pausa cuando una ventana cubre el escritorio.
- **Juegos a pantalla completa**: libera el 100 % de GPU y CPU.
- **Ahorro de batería**: detiene el vídeo al desconectar el cargador.
- **Audio**: control de volumen y silencio instantáneo.

---

## 🖼️ Capturas

| Ajustes | Acerca de |
|:---:|:---:|
| <img src="docs/screenshots/settings.png" width="420" /> | <img src="docs/screenshots/about.png" width="420" /> |

---

## 📊 Rendimiento

*Medido en Linux / COSMIC y KDE Plasma (AMD Ryzen 5 4500U, Radeon Graphics, Wayland layer-shell):*

| Métrica | Tori (Rust) | Herramientas Python/GTK |
|:---|:---:|:---:|
| **Arranque en frío** | **< 20 ms** | ~1.120 ms |
| **CPU en pausa / ocluido** | **0,00 %** | 3,5 % – 8,0 % |
| **GPU en pausa** | **0,0 %** | 4,0 % – 10,0 % |
| **Framerate del escritorio** | **60+ FPS** | 24 – 45 FPS |

---

## 🛠️ Solución de problemas

**No hay vídeo en el escritorio**

```bash
tori status
```

Comprueba que el backend detectado sea `mpvpaper (layer-shell)` o `xwinwrap + mpv`, y que las dependencias aparezcan como listas.

**GNOME Wayland solo muestra imágenes**

Es lo esperado: GNOME no implementa `zwlr_layer_shell_v1`. Tori usa el fotograma estático del vídeo. Para vídeo real necesitas KDE, COSMIC, Hyprland, Sway u otro compositor con layer-shell.

**KDE no cambia el acento**

Tori solo cambia el modo claro/oscuro en esquemas Breeze para no sobrescribir temas personalizados (por ejemplo WhiteSur). El acento sí se aplica siempre.

**El HUD no aparece en GNOME/X11**

El HUD usa layer-shell cuando está disponible y, si no, una ventana fullscreen always-on-top. En algunos compositores puede requerir permisos de ventana.

---

## Licencia

Tori Wallpaper es software libre bajo **GNU General Public License v3.0** (GPL-3.0). Consulta [LICENSE](LICENSE).

Construido con [libcosmic](https://github.com/pop-os/libcosmic), [mpvpaper](https://github.com/GhostNaN/mpvpaper) y [mpv](https://mpv.io/). Parte del código deriva de Aura (© antwny), también GPL-3.0.
