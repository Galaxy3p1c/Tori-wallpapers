# Empaquetado de Tori

Esta carpeta contiene recetas para distribuir Tori en distintas distribuciones.
Todas asumen que el árbol de fuentes está en la raíz del repositorio.

| Ruta | Formato | Comando |
|:---|:---|:---|
| `arch/PKGBUILD` | Arch / CachyOS / Manjaro | `cd packaging/arch && makepkg -si` |
| `fedora/tori.spec` | Fedora / Nobara (RPM) | `rpmbuild -bb packaging/fedora/tori.spec` |
| `debian/` | Debian / Ubuntu (`.deb`) | `dpkg-buildpackage -us -uc -b` |
| `appimage/build.sh` | AppImage | `bash packaging/appimage/build.sh` |
| `flatpak/` | Flatpak | `flatpak-builder --user --install build packaging/flatpak/io.github.tori.Tori.yml` |
| `install.sh` / `uninstall.sh` | Instalador universal | `./install.sh --user` |

## Dependencias de ejecución

- **Wayland layer-shell**: `mpvpaper` + `libmpv` (el instalador oficial incluye `mpvpaper`).
- **X11**: `xwinwrap` + `mpv`.
- **Estático**: setter nativo del escritorio (`plasma-apply-wallpaperimage`, `gsettings`, `xfconf-query`, `swaybg`, `feh`…).
- **Miniaturas**: `ffmpeg`.

## Notas

- Las recetas de Fedora y Debian compilan con Cargo y descargan dependencias de red; para builds reproducibles en infraestructura de distribución hay que vendorizar las crates (`cargo vendor`) e incluir `libcosmic` (dependencia Git).
- El manifiesto Flatpak usa `com.system76.Cosmic.BaseApp` porque libcosmic necesita sus bibliotecas base. El sandbox de Flatpak puede impedir `zwlr_layer_shell_v1`; en ese caso Tori usa el modo estático.
- La versión de las recetas debe coincidir con `Cargo.toml` y la etiqueta `vX.Y.Z` de la release.
