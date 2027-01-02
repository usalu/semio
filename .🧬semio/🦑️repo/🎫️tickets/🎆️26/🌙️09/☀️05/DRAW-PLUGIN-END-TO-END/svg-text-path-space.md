# SVG text-path whitespace

The editable SVG text-on-path importer retained literal leading, trailing, and repeated spaces even when SVG default whitespace normalization applied, shifting text on its guide. Both Rust and TypeScript now use the same nearest XML whitespace-mode lookup as ordinary imported text. Default-mode textPath content collapses and trims XML spaces; preserve mode retains the authored spacing, including inherited mode and a local default override. The existing guide and text-path reference are unchanged.

Shared fixture `📄️document/🧪️tests/🧫️fixtures/📝️path-space.json` covers default mode, direct and inherited preserve, default override, and tabs/newlines in default mode. Rust and TypeScript tests read it. The TypeScript test compares source raster with a normalized explicit textPath through Sharp/librsvg. Red: 20270101T103233795Z-72443-hcocv0. Five-case green: 20270101T103406437Z-82084-o19p8d. The full importer suite passed 124 tests before the final fixture-only extra case: 20270101T103341720Z-79314-m1xx9h. Chrome independently reports identical path-text length and start position for default whitespace and the normalized text: 20270101T103336126Z-78825-jf095w. Scoped repo limits reported zero over-limit rows.

Native test `svg_text_path_normalizes_shared_whitespace_mode` was added but not executed due to shared native build capacity. The importer already treats only direct text children in its textPath branch; nested mixed styled spans and ancestor XML-space behavior differences among browsers are outside this repair.

Production source paths: SVG importer `📄️document/🦀️.rs`, `📄️document/🟦️.ts`. Test paths: `📄️document/🧪️tests/🔬️unit/🦀️.rs`, `📄️document/🧪️tests/🔬️unit/🟦️.ts`, and the shared fixture above.
