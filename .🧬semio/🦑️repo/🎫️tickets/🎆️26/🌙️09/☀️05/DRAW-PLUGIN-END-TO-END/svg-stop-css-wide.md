# SVG gradient stop CSS-wide keywords

Explicit CSS-wide declarations on SVG gradient stops were treated as literal colors or invalid opacity. For example, a red gradient with `stop-color:inherit;stop-opacity:inherit` imported its stop as opaque black. Rust and TypeScript now resolve explicit `inherit`, `initial`, and `unset` for stop color and opacity from the definition tree. These two properties are non-inherited by default, so unspecified and unset values use SVG defaults; explicitly inherited values are cached per gradient. Inherited `currentColor` is resolved at the defining ancestor.

Shared fixture `📄️document/🧪️tests/🧫️fixtures/🌈️stop-wide.json` exercises inherited red at half opacity and initial/unset opaque black. Rust and TypeScript tests read it. The TypeScript test imports the SVG, serializes the actual resulting scene through the existing SVG writer, and compares Sharp/librsvg pixels against an explicit equivalent (two channel values tolerance). Installed Chrome independently confirms the CSS values: 20270101T092214337Z-70594-d8jten. Initial failing test: 20270101T092244745Z-12230-mk1aua. Full importer suite including actual writer: 115 passed, 0 failed, 20270101T092406997Z-21849-s0bkh6. Scoped `repo limits`: zero over-limit rows.

Native regression `svg_gradient_stop_css_wide_keywords_keep_shared_colors` was added but has not run due to shared native build capacity. The browser CSS oracle used the local Chrome channel; Sharp is the explicit-equivalence raster oracle because its renderer ignores some CSS-wide keywords.

Production source paths: SVG import `📄️document/🦀️.rs`, `📄️document/🟦️.ts`; shared test fixture and `📄️document/🧪️tests/🔬️unit/🦀️.rs`, `📄️document/🧪️tests/🔬️unit/🟦️.ts`. No SVG writer changes.
