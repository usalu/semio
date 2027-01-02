# SVG tspan font-relative positions

The SVG importer resolved `x`, `y`, `dx`, and `dy` on every tspan using the root text font size, even when the tspan had a different computed size. Thus a 20-unit tspan within 10-unit text with `x=1em` started at 10 rather than 20. Both Rust and TypeScript now resolve the tspan position using its own computed font size, including inherited nested and percentage-derived sizes; root text positions still use the root text size.

Shared fixture `📄️document/🧪️tests/🧫️fixtures/📝️span-units.json` covers tspan `em` for all four coordinates, percentage-derived size, `ex`, and a nested inherited font size. Rust and TypeScript tests read it. The TypeScript regression checks the imported text coordinates and compares Sharp/librsvg rendering with an absolute-position equivalent. Red: 20270101T101518927Z-95853-a885le. Four cases green: 20270101T101623180Z-79796-o7qakr. Full importer suite: 122 passed, 0 failed, 20270101T101640939Z-4487-wkpen7. Independent Chrome position oracle confirms x=30, baseline=45 for the combined em case: 20270101T101630425Z-89322-imeov6. Scoped repo limits report zero over-limit rows.

The importer retains its existing `ex` approximation of half the font size; font-specific x-height may differ. Mixed XML whitespace within an individual tspan run remains outside this repair: experiments found Chrome and librsvg disagree at span boundaries. Native test `svg_tspan_positions_use_shared_computed_font_size` was added but not executed due to shared native build capacity.

Production source paths: `📄️document/🦀️.rs`, `📄️document/🟦️.ts`. Test paths: `📄️document/🧪️tests/🔬️unit/🦀️.rs`, `📄️document/🧪️tests/🔬️unit/🟦️.ts`, and the shared fixture above.
