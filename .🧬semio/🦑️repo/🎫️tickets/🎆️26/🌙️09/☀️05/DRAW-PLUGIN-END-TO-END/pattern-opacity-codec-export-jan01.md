# SVG, PDF and EPS pattern opacity

The SVG importers preserve non-unit `fill-opacity` and `stroke-opacity` as independent optional pattern opacity values, and no longer record a style loss for that supported case. The SVG writers emit those values on their respective paint operations. Neither shared tile bytes nor layer/group opacity are modified. The shared SVG fixture uses one partly transparent tile, fill 0.25, stroke 0.75, element 0.6 and group 0.8. The previous ticket oracle failed faithful mode before this change and passes with exact Sharp pixels in run 20270101T064139639Z-78523-bqztwe. The existing SVG Bun suite passed 110 tests in 20270101T064233214Z-49343-38tczt, including 0 and 1 opacity edges.

PDF produces separate fill and stroke graphics states after both the new-image and reused-image paths. It keeps the same original image and its intrinsic soft mask; the new shared fixture exercises both paths. The targeted PDF.js/Sharp test passed in 20270101T064836643Z-16544-k60vt5, allowing an 8/255 per-channel difference for independent pattern interpolation; the existing mixed-opacity graphics-state test passed in 20270101T064804532Z-73885-aj6mbf. EPS detects fractional pattern paint independently of tile pixel alpha and sends it through its existing scoped flattening raster path. The focused Sharp/interpreter comparison passed in 20270101T064836628Z-16545-8tjyun and 21 existing EPS cases passed in 20270101T064804532Z-73884-4kmyhg. Both new tests failed before their respective changes. Rust tests were added but no native build was run as requested.

Production paths, relative to `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io`:

- `📥️import/🧩️deserializers/🗿️artifacts/🎨️svg/🔖️1.1/✳️any/📄️document/{🦀️.rs,🟦️.ts}`
- `📤️export/🧵️serializers/🗿️artifacts/🎨️svg/🔖️1.1/✳️any/🧵️write/{🦀️.rs,🟦️.ts}`
- `📤️export/🧵️serializers/🗿️artifacts/📖️pdf/🔖️1.4/✳️any/🧵️write/🦀️.rs` and `🎟️work/🟦️.ts`
- `📤️export/🧵️serializers/🗿️artifacts/📜️eps/🔖️3.0/✳️any/🧵️write/{🦀️.rs,🟦️.ts}`

Tests and fixtures: the SVG document `🧪️tests/🔬️unit/{🦀️.rs,🟦️.ts}` and `🧫️fixtures/🌈️pattern-opacity.json`; SVG writer `🧪️tests/🦀️.rs`; PDF and EPS writer `🧪️tests/{🦀️.rs,🟦️.ts}`; and shared `📤️export/🧵️serializers/🧪️tests/🧫️fixtures/🧱️pattern-opacity/🔣️.json`. The ticket oracle defaults to faithful mode; `--expect-gap` remains available for the original revision.
