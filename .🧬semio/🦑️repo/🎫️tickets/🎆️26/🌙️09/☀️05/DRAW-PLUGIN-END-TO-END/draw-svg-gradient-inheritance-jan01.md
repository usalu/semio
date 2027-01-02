# SVG gradient stop inherited color

An SVG stop using `stop-color="currentColor"` previously read only declarations on that stop and became black when the color came from its definition ancestors. Draw SVG import now resolves the `color` property from the actual stop ancestry using the existing stylesheet cascade in both Rust and TypeScript. The same resolution is used for the stroke fallback color. Explicit `inherit`, `unset`, `initial`, and `currentColor` on `color` are handled. Stop color and opacity themselves retain their existing non-inherited semantics.

The shared fixture places color on `defs`, explicitly inherits it on the gradient, and uses `currentColor` at the stop. The original implementation failed the fixture in run 20270101T061028309Z-20215-qdpa1g. The complete existing Bun SVG import suite passed 108 tests with Sharp raster comparison in run 20270101T061218832Z-33992-4qfwh8; after adding explicit inheritance to the fixture the targeted Sharp comparison passed in 20270101T061251140Z-63894-smzndz. The matching Rust test was added but native compilation was not run per the no-heavy-work constraint.

Production paths:

- `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/🎨️svg/🔖️1.1/✳️any/📄️document/🟦️.ts`
- `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/🎨️svg/🔖️1.1/✳️any/📄️document/🦀️.rs`

Tests and fixture under the same `📄️document/🧪️tests` tree: `🔬️unit/🟦️.ts`, `🔬️unit/🦀️.rs`, and `🧫️fixtures/🌈️inherited-stops.json`.


## Reference and ancestry audit

The shared fixture now also tests a derived gradient whose referenced stops belong to a blue definition tree while the derived gradient has red `color`. The imported output matches Sharp: the stop keeps the source tree’s blue, rather than inheriting the referring gradient’s red. A separate asymmetric cubic object-bounding-box gradient matches Sharp as well; no additional bounded Bézier defect was established in this audit.

The first implementation recomputed ancestor styles for every stop, even for ordinary literal colors. Both codec implementations now skip ancestry entirely unless a stop uses `currentColor` and lacks its own resolved color, and share the first resolved parent color among sibling stops of one gradient. Each independently resolved gradient still traverses its own source ancestry once, bounded by the existing SVG depth limit of 256; stylesheet matching remains bounded by existing rule limits. No global retained cache or new dependency was introduced.

The full Bun SVG suite passed 109 tests in run 20270101T061756855Z-4389-7ds4ey. Rust twin tests include the href case but were not built. Changed paths in this follow-up are the same two production codec sources and both test files listed above, plus the same `🌈️inherited-stops.json` fixture.
