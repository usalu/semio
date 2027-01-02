# Positioned SVG span whitespace

Independently positioned SVG tspans previously inherited only the text root whitespace mode. A positioned `xml:space=preserve` span lost its repeated spaces, and a later default span could keep an unwanted leading space. Rust and TypeScript now resolve the XML mode for each new positioned run, preserve whitespace-only runs, and trim default-mode boundaries at a new absolute x text chunk. A span at the beginning of an empty run also supplies its mode.

Shared fixture `📄️document/🧪️tests/🧫️fixtures/📝️span-space.json` contains an explicitly preserved span, a preserved whitespace-only span, and a default span at separate positions. Both language tests consume it. TypeScript verifies the imported layer contents and compares Sharp/librsvg pixels to independently positioned explicit text. Initial red: 20270101T102403639Z-1069-a674vm. Targeted green: 20270101T102540884Z-32047-nk0yzm. Full importer suite: 123 passed, 0 failed, 20270101T102619762Z-85177-p9fniq. Scoped repo limits report zero over-limit rows. Chrome independently exposes `pre` for the preserved span and `nowrap` for the default span: 20270101T102322125Z-44680-dxjhy2.

Mixed whitespace mode changes within one unpositioned run remain outside this repair: placing separate Draw layers would require measured glyph advances, and Chrome/librsvg disagree on some cross-span boundary rendering (20270101T101420627Z-34123-851ea6 and 20270101T101428017Z-41739-ttmles). Native test `positioned_svg_spans_keep_shared_whitespace_modes` was added but not executed due to shared native build capacity.

Production source paths: SVG importer `📄️document/🦀️.rs`, `📄️document/🟦️.ts`. Test paths: `📄️document/🧪️tests/🔬️unit/🦀️.rs`, `📄️document/🧪️tests/🔬️unit/🟦️.ts`, and the shared fixture above.
