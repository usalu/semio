# SVG CSS-wide paint keywords

The editable SVG importer treated `initial` and `unset` as paint values. A red inherited `fill:unset` could turn black and report an unsupported style. Both Rust and TypeScript computed-style implementations now resolve `initial`, `inherit`, and `unset` using the existing inherited-property table before translating paint and other supported styles.

Shared fixture `📄️document/🧪️tests/🧫️fixtures/🌈️wide.json` covers red inherited and initial black fills and inherited/initial fill opacity. Both language tests consume it. The TypeScript test imports real SVG and compares resulting colors to Sharp-rendered explicitly equivalent SVG. Initial red test: 20270101T091214392Z-90248-i1dbjt. Full importer suite: 114 passed, 0 failed, 20270101T091300776Z-48862-svryvk. Independent installed Chrome computed-style oracle confirmed initial black, unset inherited red, and initial opacity one: 20270101T091327334Z-81820-s2k14e.

Sharp/librsvg itself ignores `initial` in these examples (probe 20270101T091243894Z-26777-epytj3), so it is only the equivalent-color pixel oracle, not the CSS keyword oracle. Playwright default Chromium is absent, so the browser oracle used the installed Chrome channel; it is not part of the portable suite. Native test selector `svg_css_wide_paint_keywords_match_shared_colors` was added but not executed due to shared native capacity. Scoped repo limits reported zero over-limit rows.

Production files: SVG importer `📄️document/🦀️.rs`, `📄️document/🟦️.ts`; test files: `📄️document/🧪️tests/🔬️unit/🦀️.rs`, `📄️document/🧪️tests/🔬️unit/🟦️.ts`. SVG definition-stop style resolution is a separate path and was not changed in this batch.
