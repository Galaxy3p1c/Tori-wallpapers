# Tori Wallpaper — Diseño visual de la app

## 1. Identidad visual

- **Nombre de la app:** Tori Wallpaper (abreviado: **Tori**; binario `tori`, ID `io.github.tori.Tori`).
- **Tema:** oscuro.
- **Paleta de marca (2 colores):** negro `#0B0A0F` como base y morado `#8B5CF6` como acento.
- **Estética:** simple, geométrica y limpia.
- **Logo:** cuadrado negro con esquinas redondeadas y, dentro, un marco y unas montañas en línea morada. El nombre nunca va dentro del símbolo.

La interfaz debe transmitir tecnología y personalización, dejando que los fondos de pantalla sean los protagonistas.

### Archivos del logo

| Uso | Archivo |
|---|---|
| Fuente vectorial (app, Acerca de, instaladores) | `resources/icons/hicolor/scalable/apps/io.github.tori.Tori.svg` |
| PNG por tamaño (16–512 px) | `resources/icons/hicolor/<N>x<N>/apps/io.github.tori.Tori.png` |
| Web: favicon / logo 1024 px | `docs/favicon.svg`, `docs/assets/img/logo.png` |

Los PNG se generan desde el SVG; si cambia el logo, regenéralos con
`for s in 16 22 24 32 48 64 128 256 512; do rsvg-convert -w $s -h $s <svg> -o <png>; done`.

## 2. Paleta de colores

La identidad se construye solo con el negro y el morado de marca. Los tokens
de la interfaz son tintes o sombras de esos dos colores (ver `src/theme/colors.rs`).

| Token | HEX | Uso |
|---|---|---|
| `background` | `#0B0A0F` | Fondo general (negro de marca) |
| `surface` | `#15131C` | Tarjetas y paneles |
| `surfaceElevated` | `#1E1B29` | Menús y elementos elevados |
| `primary` | `#8B5CF6` | Botones y acciones principales (morado de marca) |
| `primaryPressed` | `#6D3FD9` | Botones pulsados |
| `secondary` | `#A78BFA` | Acentos suaves y estados activos |
| `textPrimary` | `#F4F2FA` | Títulos y texto principal |
| `textSecondary` | `#9893A8` | Descripciones y etiquetas |
| `border` | `#2A2636` | Separadores y bordes |
| `error` | `#FF5252` | Errores y alertas (solo uso funcional) |

## 3. Componentes y estilo

- **Botones:** esquinas redondeadas de 12–16 px.
- **Tarjetas:** esquinas de 12–18 px y bordes discretos.
- **Iconos:** lineales, simples y consistentes; morados cuando están activos.
- **Animaciones:** transiciones suaves de 180–250 ms.
- **Contraste:** mantener los textos legibles sobre fondos oscuros.

## 4. Reglas de uso del color

1. El negro `#0B0A0F` es la base; el morado `#8B5CF6` es el acento.
2. Reservar el morado para acciones, estados activos y detalles importantes.
3. Mantener aproximadamente un **80–90 % de superficies oscuras** y un **10–20 % de acentos**.
4. El logo usa exclusivamente los dos colores de marca.

## 5. Nombres futuros

Proyectos, herramientas o sub-marcas siguen una filosofía simple y se eligen de
uno de estos ejes: nombres de aves (español, inglés o japonés), palabras
japonesas cortas, raíces griegas breves, o mitología griega y nórdica.
*Tori* (鳥, «pájaro» en japonés) cumple dos de ellos.
