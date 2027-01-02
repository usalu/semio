# SVG HSL hue angle import

SVG fill, stroke and gradient colors using HSL hue angles in turns, gradians, or radians were rejected by both style parsers and imported with fallback color and a style notice. The Rust and TypeScript parsers now interpret these CSS angle units alongside existing degree and unitless values; they reduce by the unit period before conversion to avoid overflow.

The shared `📄️document/🧪️tests/🧫️fixtures/🌈️hue.json` covers three new units, negative angles, degree suffix, wrapping and alpha. TypeScript tests assert parser results and actual document-imported fill, then compare pixels with Sharp/librsvg. The native test checks the same fixture against the Rust parser.

Red test: 20270101T090554403Z-17312-eg4gyh. Green real-import/Sharp test: 20270101T090634360Z-67452-cjnvfh. Complete SVG importer Bun suite: 113 passed, 0 failed, 20270101T090641238Z-76646-mlwpid. Scoped `repo limits`: zero over-limit rows. Native selector `svg_hsl_angle_units_match_shared_colors` has not been run; native builds remain capacity constrained.

Production source paths are `📄️document/🎨️style/🦀️.rs` and `📄️document/🎨️style/🟦️.ts` within the SVG 1.1 importer. Tests are `📄️document/🧪️tests/🔬️unit/🦀️.rs` and `📄️document/🧪️tests/🔬️unit/🟦️.ts`.
