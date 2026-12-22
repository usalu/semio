# Blend modes and crop to selection (2026-12-22)

X = `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any`. No Rust was compiled or run.

## Confirmed

- Blend: `blend_mode` was a `String`. change-layer-blend-mode, patch-layer and create-layer accepted any name; only compositing refused it. The UI select already offered exactly the 16 and all EN/DE labels existed. The clipboard fragment carries no blend mode.
- Crop: the streamed producer resolved `cropToSelection`; `transform_image_leaf` did not and refused it. The command schema enum also lacked `cropToSelection`. The synchronous handler cannot be removed (`app_commands!` requires it). The mutation leaf stores the resolved `crop`, so it needs no change.
- Formulas: no case proves one of the 16 wrong. No formula changed.

## Changes

Blend (closed enum `RasterBlendMode`, `X/🧬️schema/📐️layer-model/🦀️.rs`):
- schema: layer-tree-helpers, asset-content-and-patch, diff apply/inverse/absorb, change-layer-blend-mode (leaf, diff, inverse), JSON/GraphQL/proto/TS leaves.
- io: composite, composite prepare, text snapshot record and paged transform, sqlite snapshot (Rust, TS), text mutation mirror, grammar/ebnf/g4, borrowed binary mutations.
- editor: patch-layer (unknown name refused with `raster.blend.mode-unknown`), inspection select built from `RasterBlendMode::ALL`, scene-helpers, flatten-layers work, reserved-import base64.
- host `🔨️modules/🏠️host/🧰️owned`: bounds-census, snapshot-clone (+demands), mutation-candidate (+demands, inverse); step phases renumbered because a layer has one string fewer.
- tests: literals converted; sqlite "arbitrary!" fixture is now "luminosity"; `composite_refuses_an_unknown_blend_mode_with_a_reason` removed (state no longer representable).
- new: `X/🧬️schema/🧬️mutations/🎨change-layer-blend-mode/🧪️tests/{🔣️.json,🟦️.ts}`; Rust test `blend_modes_form_a_closed_set_on_every_write_and_undo_exactly` in patch-layer unit tests.

Wire change: the text and binary encodings of the change-layer-blend-mode op and the `blend=` of a layer in create-layer are now an enum (bare tag, ordinal in binary), no longer a string. Snapshot encodings are unchanged.

Crop:
- `X/✏️editor/🎮️commands/🔄️transform-image/🦀️.rs`: `resolve_selection_crop`.
- `.../🔄️transform-image/🧬️schema/🔣️.json`: enum gains `cropToSelection`.
- `.../🖼️pixel-edit/🦀️.rs`: missing/empty selection reports `raster.selection.empty` (localized) instead of English prose.
- tests: one case and one refusal in `🖼️pixel-edit/🧪️tests/fixtures.json`; Rust test (with undo) in `🔄️transform-image/🧪️tests/🦀️.rs`; new `🔄️transform-image/🧪️tests/🟦️.ts`.

Formulas (`🧰️framework/🔨️modules/🔲️pixels/🧩️compositing/🧪️tests`): `blendMatrix` in the fixture (8 opaque, 7 partial-alpha pairs, 16 modes) with a Rust and a TS test.

## Oracle limits

- librsvg (`feBlend`, via sharp) covers all 16. Tolerance 2, but 5 for color-dodge and color-burn: librsvg works on premultiplied 8 bit and the division amplifies the rounding (up to 19 levels on pairs outside the fixture; a hand calculation of the 13-level color-burn case agrees with ours).
- libvips `composite` covers the 12 separable modes on opaque pairs only. With partial alpha it departs far from W3C (up to 128 levels, more for dodge/burn). At the endpoints black dodged by white and white burned by black it returns the opposite of W3C; the test states both values.
- The fixture's `expected` bytes were produced by our TS compositor and are validated by the two oracles.

## Untested

- All Rust, including the new tests and every changed signature.
- UI in a running playground.
- `X/🧪️tests/🖨️mutate-raster-1/🐍️.py` was not run.

## To compile and test

Crates: raster-model, diff, mutations (and layer-props), io, editor, editor-commands, editor-commands-2, clipboard, the host owned crates, framework pixels.
Tests: patch-layer unit, transform-image companion, pixel-edit companion (`command-whitebox-tests`), sqlite snapshot, text and binary mutation codecs, snapshot-clone, mutation-candidate, bounds-census, compositing.
