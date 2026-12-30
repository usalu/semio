# WFC source-boundary census

Read-only normalized wasm32-wasip2 production cfg sample used the repository `readRustSourceClosureV1` and `rustSourceCountsV1`, with no features specified, over 82 WFC-named/owned library roots and 69 first-order workspace dependencies enumerated from their manifests. All 151 closures resolved with no missing input. The WFC run `20261227T063410121Z-82027-w7dbkq` and neighbor run `20261227T063607263Z-84557-c5ozyn` used no compiler. Candidates below exceed default 32 authored files, 262144 authored bytes, or 4000 active lines; embedded inputs are separately counted by the evaluator. Neighbor sample has no candidates.

| Package | Files | Bytes | Active lines | Manifest directory |
| --- | ---: | ---: | ---: | --- |
| `semio-s-artifact-wfc-3d-wfc3d` | 19 | 262226 | 4168 | `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust` |
| `semio-s-artifact-wfc-grid3d-mut-family` | 40 | 89176 | 1716 | `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧱️grid3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/⚖️change-tile-weight/📦️packages/🦀️rust` |
| `semio-s-artifact-wfc-grid3d-editor` | 13 | 265617 | 3900 | `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧱️grid3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust` |
| `semio-s-artifact-wfc-bitmap-bitmap` | 37 | 380483 | 5885 | `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🖼️bitmap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust` |
| `semio-s-artifact-wfc-2d-pin-slot` | 42 | 109628 | 2177 | `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/📌️pin-slot/📦️packages/🦀️rust` |
| `semio-s-artifact-wfc-2d-v1` | 32 | 399923 | 6710 | `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/◻️2d/🏅️standards/🔖️1/📦️packages/🦀️rust` |
| `semio-s-artifact-wfc-grid2d-tests-cuts-pinned-corner` | 22 | 256646 | 4482 | `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🕳️mask-cell/🧪️tests/🕳️cuts/📦️packages/🦀️rust` |
| `semio-s-artifact-wfc-grid2d-create-tile` | 36 | 79989 | 1495 | `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🌱️create-tile/📦️packages/🦀️rust` |

The repository source policy defaults to 32/262144/4000. Its exact unit override requires manifest, package, target and kind to match; the eight WFC candidates have no matching manifest/package override and no manifest metadata tightening. A unit-specific boundary can only tighten the selected limits. The pinned-corner test crate is a library root in this sweep, not evidence that the actual production graph selects it. The sample is advisory: actual Cargo graph membership, selected features, target/kind, generated-owner accounting and concurrent source changes can alter the result. In particular admission may stop at the 33rd file even when an uncapped census measures more.

## Grid2D source ownership follow-up

The tile-property mutation modules now have their own `semio-s-artifact-wfc-grid2d-tile-changes` owner; create-tile reexports those original types. The existing editor board and cell presentation modules now have a `semio-s-artifact-wfc-grid2d-board` owner, reexported by cuts. No source was copied and no limits were changed.

The normalized WASI production census reports create-tile 24 files / 1,108 active lines, tile-changes 13 / 422, cuts 20 / 3,696 and board 3 / 803. All four production and test source closures resolve. The test-enabled cuts closure has 35 files, so production closure success does not establish that a separately bounded test target will fit. Grid2D Cargo.lock was generated successfully offline; bridge lock is owned by the release coordinator. A brokered Rust check is in progress; these observations do not establish type correctness.
