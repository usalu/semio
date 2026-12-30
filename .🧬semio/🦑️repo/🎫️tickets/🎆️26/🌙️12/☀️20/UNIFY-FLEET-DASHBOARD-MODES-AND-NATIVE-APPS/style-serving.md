# Dashboard Style Resources

| Route | Repository source | Response |
| --- | --- | --- |
| `/style/palette.css` | `🧰️framework/🔨️modules/🖱️ui/🎨️styling/🎨️palette/🎨️.css` | CSS with the generated palette and font faces |
| `/style/ui.css` | `🧰️framework/🔨️modules/🖱️ui/🎨️styling/🖌️ui/🎨️.css` | CSS with the shared semantic style rules |
| `/style/semio.svg` | `🧰️framework/🔨️modules/🖼️assets/🪧️logos/🛡️emblem/🌘️dark-round/🖋️vector.svg` | SVG with the official dark round Semio emblem |
| Palette-declared `/🖼️assets/🔤️fonts/…` paths | The same relative font paths in the workspace asset catalog | WOFF2 fonts including Anta, Share Tech Mono, Kelly Slab and Noto Emoji |

The two stylesheet routes project Tailwind theme declarations as browser-visible root custom properties. The page links to the palette separately. Build-only imports, plugin and source directives are removed before serving. Browser-native rules remain available directly from the shared stylesheet.

Logo and font data load from the workspace catalog at startup. The canonical asset directory must belong to the canonical workspace, and each asset must resolve within that directory. The font handler indexes only the exact palette URLs and validates the WOFF2 signature. Public asset URLs use explicit media types, caching, and inline-content protection. The dashboard CSP permits styles, images, and fonts from its own origin.

The runtime logo and font catalog requires a workspace checkout. A missing catalog yields 404 for those resources while the two stylesheet routes remain available.

An independent check confirmed that all 21 palette font URLs map to bounded WOFF2 assets and that the official emblem source is an SVG. The Rust regression test covers the browser projection of the navbar, font, and UI-spacing custom properties.
