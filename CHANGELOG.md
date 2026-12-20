# Changelog

Todos los cambios relevantes de Tori Wallpaper se documentan aquí.

El formato sigue [Keep a Changelog](https://keepachangelog.com/es-ES/1.0.0/)
y el proyecto usa [Semantic Versioning](https://semver.org/lang/es/).

## [Unreleased]

### Añadido
- **Nueva Galería**: el fondo seleccionado ocupa casi toda la ventana, con el nombre en grande, carrusel de miniaturas abajo y controles flotantes de cristal sobrio (sin desenfoque, con capas opacas donde hace falta leer). Elegir una miniatura solo cambia la vista previa; el escritorio no cambia hasta pulsar **Aplicar fondo**, en el monitor seleccionado.
- **Apariencia**: panel propio con tema Claro / Oscuro / Sistema, cinco acentos (menta por defecto, violeta del logo, rosa, arena y azul), galería Compacta o Amplia y **Reducir movimiento** (el HUD salta sin deslizamientos). Las preferencias se guardan en `config.json` con valores por defecto, sin migraciones.
- Teclado en la Galería: `←` / `→` cambian la vista previa y desplazan el carrusel; `Esc` cierra Apariencia.

### Cambiado
- La barra lateral empieza cerrada (botón de menú en la cabecera) y la barra de reproducción global se oculta en la Galería, que ya tiene sus propios controles.
- La barra superior de la Galería se adapta al ancho: sin contadores y, en la ventana mínima con la barra lateral abierta, con un desplegable para el tipo de fondo.
- **Instalador**: ahora instala automáticamente todas las dependencias que faltan (`mpv`/`libmpv`, `ffmpeg`, `xrandr`, `swaybg`, `feh`, `libxkbcommon`…) con el gestor de paquetes de la distribución, también con `curl … | bash`. Usa `--no-deps` para omitirlo.

## [2.1.0] - 2026-12-17

Primera versión de **Tori Wallpaper**.

### Añadido
- **Tu biblioteca, tus archivos**: fondos animados y estáticos a partir de tus propios vídeos, imágenes y carpetas. Sin catálogos online ni descargas.
- **Multi-escritorio**: COSMIC, KDE Plasma, GNOME, Hyprland, Sway, River, Wayfire, Labwc, Niri, Xfce, Cinnamon, MATE, LXQt y X11, con detección automática del mejor backend (`mpvpaper`, `xwinwrap` + `mpv` o fondo estático nativo).
- **Multi-monitor**: fondo y escala (Fit/Fill/Stretch) independientes por pantalla, con conexión en caliente.
- **Pausa inteligente**: 0 % de GPU/CPU con ventanas a pantalla completa, escritorio oculto o batería.
- **Auto-tema**: el acento y el modo claro/oscuro del escritorio siguen al fondo activo (COSMIC, KDE Plasma y GNOME).
- **Quick Switcher**: selector flotante (`tori switcher`) y control por terminal (`tori next`, `tori prev`, `tori apply`, `tori status`…).
- **Identidad propia**: logo de montañas en línea morada, paleta negro `#0B0A0F` + morado `#8B5CF6` en la interfaz y la web, e icono en SVG y PNG de 16 a 512 px.
- **Interfaz rediseñada**: biblioteca con tarjetas y miniaturas grandes, filtros tipo chip, barra de reproducción con miniatura del fondo en uso, estado vacío con el logo y ajustes agrupados en tarjetas.
- Iconos visibles en todos los escritorios: fuera de COSMIC se usa el tema de iconos del sistema.
- Paquetes para Arch, Debian/Ubuntu, Fedora, Flatpak y AppImage, e instalador de un solo comando.
