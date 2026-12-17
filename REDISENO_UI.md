# Rediseño de la interfaz — bitácora de traspaso

> Archivo vivo. Quien trabaje en el rediseño (persona o IA) debe **leerlo
> entero antes de tocar código** y **actualizarlo al terminar cada paso**:
> qué cambió, en qué archivos y qué queda pendiente.

## Objetivo

Dar un lavado de cara a la ventana principal de Tori Wallpaper para que sea
visualmente atractiva y coherente con la marca:

- Negro `#0B0A0F` como base y morado `#8B5CF6` como acento (ver `diseño.md`).
- Simple, geométrico y limpio. Esquinas redondeadas (12–18 px).
- Los fondos de pantalla son los protagonistas: miniaturas grandes.

## Contexto técnico (léelo antes de empezar)

- UI en Rust con **libcosmic** (fork de iced). Vistas en `src/ui/*.rs`,
  estado y mensajes en `src/app.rs` (`ToriApp`, `Message`, `view()`,
  `header_start()`, `header_end()`).
- Colores de marca: `src/theme/colors.rs` (`TORI_*`).
- Tema de marca: `theme::brand_theme()` en `src/theme/mod.rs`; se aplica en
  `src/main.rs` cuando el escritorio **no** es COSMIC. En COSMIC la app sigue
  el tema del sistema (para que se vea el auto-tema).
- Textos: `src/i18n.rs` (español e inglés, una función por texto).

## Cómo probar y hacer capturas sin escritorio

```bash
sudo apt-get install -y xvfb xdotool libxkbcommon-x11-0 adwaita-icon-theme
cargo build
Xvfb :99 -screen 0 1600x1000x24 &
export DISPLAY=:99 HOME=/tmp/tori-home XDG_CONFIG_HOME=/tmp/tori-home/.config XDG_CACHE_HOME=/tmp/tori-home/.cache
mkdir -p $XDG_CONFIG_HOME/tori/wallpapers   # copia aquí unos .jpg/.mp4 de prueba
dbus-run-session -- ./target/debug/tori &
# redimensiona: xdotool windowsize <id> 1440 900  (id con: xdotool search --name "")
xwd -root | convert xwd:- -crop 1440x900+0+0 captura.png
```

Los tests: `cargo test` (deben pasar todos antes de hacer commit).

## Plan

| # | Paso | Estado |
|---|------|--------|
| 1 | Iconos visibles fuera de COSMIC (tema de iconos del sistema) | hecho |
| 2 | Cabecera: logo + nombre + contador como «pill» | pendiente |
| 3 | Biblioteca: título de sección, filtros tipo chip, búsqueda | pendiente |
| 4 | Tarjetas: miniatura grande redondeada, insignia Vídeo/Imagen, favorito, estado activo en morado | pendiente |
| 5 | Barra inferior «reproduciendo»: tarjeta con miniatura, título y controles centrados | pendiente |
| 6 | Estado vacío atractivo (sin fondos) | pendiente |
| 7 | Capturas nuevas en `docs/screenshots/` y README | pendiente |

## Registro de cambios

_(lo más reciente arriba)_

- **Paso 1 — Iconos fuera de COSMIC.** libcosmic busca los iconos en el
  tema «Cosmic»; en KDE, GNOME, etc. no existe y los botones salían vacíos.
  Nuevo `theme::system_icon_theme()` en `src/theme/mod.rs` (KDE: lee
  `[Icons] Theme=` de `kdeglobals`, por defecto `breeze`; resto: `gsettings
  … icon-theme`, por defecto `Adwaita`). Se aplica en `src/main.rs` con
  `settings.default_icon_theme(...)` solo fuera de COSMIC. Test:
  `test_kde_icon_theme_reads_icons_group_only`.
  Captura de referencia previa al rediseño: `docs/rediseno/antes-biblioteca.png`.
- **Paso 0** — Creada esta bitácora.
