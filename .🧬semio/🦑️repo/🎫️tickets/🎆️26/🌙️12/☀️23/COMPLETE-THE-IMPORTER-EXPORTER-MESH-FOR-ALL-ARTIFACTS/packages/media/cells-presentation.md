# Presentation (`🎞️animate`) cells

State 2026-12-23. All cells are written, mounted, declared (`mesh-matrix.py`: presentation complete) and wired into the editor. **No Rust build or test has run yet**, so every cell is unverified. A fleet `cargo check` of the presentation workspace is waiting for a turn.

Tests: viewer crate `🚪️io/🔀️exchange/🧪️tests/🔬️unit/🦀️.rs` (fixture `🧫️fixtures/🔣️.json`; oracles zip + roxmltree, lopdf, pulldown-cmark, png, serde_json); host crate `✏️editor/🎮️commands/📤️media/🧪️tests/🔬️unit/🦀️.rs`.

| Cell | Leaf | Editor | Losses reported | Evidence |
|---|---|---|---|---|
| export pptx | stdio deck exchange | Export Deck: format | linked-only picture, deck losses | written, not run |
| import pptx | stdio deck exchange | picker and file drop | slides placed on a grid, deck losses | written, not run |
| export pdf | stdio deck exchange (replaces the old stub) | Export Deck: format | crops not kept, deck losses | written, not run |
| import pdf | stdio deck exchange (replaces the old stub) | picker and file drop | text only, crops not kept | written, not run |
| export md (outline) | stdio deck exchange | Export Deck: format | crops not kept, deck losses | written, not run |
| import md (outline) | stdio deck exchange | picker and file drop | crops not kept, deck losses | written, not run |
| export json | native | Export Deck: format | none | written, not run |
| import json | native | picker and file drop | none | written, not run |
| export txt | native DSL text | Export Deck: format | none | written, not run |
| import txt | native DSL text | picker and file drop | none | written, not run |
| export png per slide | framework PNG codec | Export Deck: format (asks for the source picture when only linked) | tiles outside the picture | written, not run |

Limits: PNG export needs a PNG source picture (embedded data URL, or picked in the file dialog). Importing md or pdf keeps slide names only; tiles are placed on a grid.
