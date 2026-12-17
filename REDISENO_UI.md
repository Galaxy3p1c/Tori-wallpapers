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
| 2 | Cabecera: logo + nombre + contador como «pill» | hecho |
| 3 | Biblioteca: título de sección, filtros tipo chip, búsqueda | hecho |
| 4 | Tarjetas: miniatura grande redondeada, insignia Vídeo/Imagen, favorito, estado activo en morado | hecho |
| 5 | Barra inferior «reproduciendo»: tarjeta con miniatura, título y controles centrados | hecho |
| 6 | Estado vacío atractivo (sin fondos) | hecho |
| 7 | Capturas nuevas en `docs/screenshots/` y README | hecho |
| 8 | Ajustes agrupados en tarjetas | hecho |

## Registro de cambios

_(lo más reciente arriba)_

- **Pasos 7 y 8 — Ajustes en tarjetas y capturas finales.**
  - `src/ui/settings.rs`: cada sección va dentro de `style::panel()` (los
    `col.push(widget::container(<sección>)…)`), títulos de sección con
    `title4` y margen derecho para la barra de desplazamiento.
  - Capturas actualizadas en `docs/screenshots/` (library, settings, about),
    que usan el README, la web (`docs/index.html`) y la metainfo; nueva
    `docs/assets/img/og-image.png/.jpg`. Copia en
    `docs/rediseno/paso7-ajustes.png`.

### Ideas pendientes (siguiente sesión)

- **Pantallas** (`src/ui/monitors.rs`): aplicar `style::card()` a cada
  monitor y usar la miniatura del fondo de esa pantalla.
- **Acerca de** (`src/ui/about.rs`): meter la ficha (desarrollador,
  licencia) en `style::panel()`.
- **Barra lateral**: libcosmic dibuja el `nav_bar`; se podría añadir el
  logo arriba o un pie con la versión.
- **Selector rápido** (`src/ui/switcher.rs`, `tori switcher`): revisar que
  sus colores encajen con la marca.
- Traducir `backend_name()` de `src/desktop/env.rs` (sale en inglés en la
  barra inferior: «static wallpapers», «xwinwrap + mpv»…).
- El título de Ajustes dice «Ajustes del Sistema»; quizá solo «Ajustes».

- **Pasos 2, 5 y 6 — Cabecera, barra de reproducción y estado vacío.**
  - **Cabecera** (`header_start` / `header_end` en `src/app.rs`): logo SVG de
    26 px + «Tori» + contador en pastilla morada suave
    (`style::badge_accent(true)`; se quitan los paréntesis del texto de
    `header_wallpapers_count`). Botones: «Añadir carpeta» (secundario, icono
    `folder-new-symbolic`) y después «Añadir vídeo» (principal, morado).
  - **Barra inferior** (`src/ui/bar.rs`): tarjeta `style::panel()` en tres
    zonas. Izquierda: miniatura 80×45 del fondo en uso (o icono si no hay),
    «REPRODUCIENDO» en morado, nombre y pantallas («*» se muestra como «Todas
    las pantallas»). Centro: anterior, play/pausa grande y circular
    (`style::play_button()`, tamaño `medium`), siguiente, volumen con
    deslizador de 90 px y detener (ya sin rojo). Derecha: escritorio y motor
    reales (`DesktopEnv::family_name()` + `backend_name()`) en lugar del
    texto fijo «Wayland Layer-Shell», y aceleración GPU. Texto nuevo:
    `bar_now_playing`.
  - **Estado vacío** (`src/ui/library.rs`): tarjeta centrada con el logo a
    112 px, título «Tu biblioteca está vacía», descripción y botones
    «Añadir carpeta» / «Añadir vídeo».
  - Capturas: `docs/rediseno/paso5-biblioteca-activa.png` (con un fondo en
    uso y dos favoritos) y `docs/rediseno/paso6-vacio.png`.
  - Para simular un fondo activo en las capturas, escribe
    `~/.config/tori/config.json` con `"current"` y `"wallpapers": {"*": ...}`
    apuntando a un archivo de la biblioteca (ver campos en `src/config.rs`).

- **Pasos 3 y 4 — Biblioteca y tarjetas.**
  - Nuevo **`src/ui/style.rs`**: estilos reutilizables que leen los colores
    del tema activo (funcionan con el tema de marca y con COSMIC, claro u
    oscuro): `card(active)`, `panel()`, `badge()`, `badge_accent(soft)`,
    `chip(selected)`, `overlay_button(on)`, `play_button()`, `muted_text()` y
    constantes `CARD_RADIUS` (16), `THUMB_RADIUS` (12), `PILL_RADIUS`.
  - **`src/ui/library.rs`**: cabecera de sección (título «Biblioteca» +
    resumen «N fondos · X vídeos · Y imágenes»), búsqueda de 300 px y botón
    de orden como icono; filtros como chips (icono + texto + contador,
    morado sólido si está seleccionado); «Abrir carpeta» pasa a icono a la
    derecha. Banner de favoritos dentro de `style::panel()`.
  - Tarjetas: la rejilla rellena todo el ancho (columnas de ≥ 250 px que se
    reparten el sobrante). Miniatura 16:9 con esquinas de 12 px y
    `ContentFit::Cover`, clic en la miniatura = aplicar. Encima (con
    `iced::widget::Stack`): insignia «Vídeo/Imagen» a la izquierda y botones
    redondos de quitar (solo archivos añadidos a mano) y favorito (morado si
    ya es favorito). Pie: nombre (recortado a 26 caracteres) + tamaño, y
    botón «Aplicar» tipo chip o etiqueta morada «En uso». La tarjeta activa
    lleva borde morado de 2 px y resplandor.
  - Textos nuevos en `src/i18n.rs`: `library_summary`, `library_kind_video`,
    `library_kind_image`, `library_remove_from_library`,
    `library_open_folder_tip`.
  - Captura: `docs/rediseno/paso3-biblioteca.png`.

- **Paso 1 — Iconos fuera de COSMIC.** libcosmic busca los iconos en el
  tema «Cosmic»; en KDE, GNOME, etc. no existe y los botones salían vacíos.
  Nuevo `theme::system_icon_theme()` en `src/theme/mod.rs` (KDE: lee
  `[Icons] Theme=` de `kdeglobals`, por defecto `breeze`; resto: `gsettings
  … icon-theme`, por defecto `Adwaita`). Se aplica en `src/main.rs` con
  `settings.default_icon_theme(...)` solo fuera de COSMIC. Test:
  `test_kde_icon_theme_reads_icons_group_only`.
  Captura de referencia previa al rediseño: `docs/rediseno/antes-biblioteca.png`.
- **Paso 0** — Creada esta bitácora.
