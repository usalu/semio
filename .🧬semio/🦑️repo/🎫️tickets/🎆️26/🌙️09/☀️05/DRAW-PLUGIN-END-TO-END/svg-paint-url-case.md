# SVG paint-server function casing

CSS function names are ASCII case insensitive. Draw formerly recognized only lowercase `url(` in fill and stroke values, so ordinary `URL(#paint)` and `Url(#paint)` fell back to a solid paint. The Rust and TypeScript importers now recognize all ASCII casings while retaining the exact case of the referenced asset ID. The shared `🌈️url-case.json` fixture exercises lowercase, uppercase, and mixed case on gradient fills and strokes. The same paint-server path handles patterns.

The targeted TypeScript importer regression failed on the uppercase fill before the fix (`20270101T110647557Z-94629-3r2up3`) and passed after it (`20270101T110703716Z-96136-gimyw0`). The fixture compares imported gradient geometry and stops across cases, and Sharp independently rasterizes each source and verifies that it matches the lowercase equivalent. The full importer suite passed 128 tests (`20270101T110738938Z-99491-y9fpt8`). The corresponding Rust fixture test was added but native compilation and execution remain unverified due to constrained admission.

Unpositioned text spans with different paints still require glyph advances to split into independently painted layers without shifting subsequent text. This change does not claim that broader text-model support.
