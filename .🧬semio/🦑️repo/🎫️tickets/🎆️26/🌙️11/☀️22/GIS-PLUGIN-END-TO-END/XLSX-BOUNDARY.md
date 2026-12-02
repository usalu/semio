# XLSX Model Source Boundary

The model exceeded source admission at 4128/4000 active lines. The SpreadsheetML vocabulary is a cohesive XML traversal and coordinate module; it is now its own Rust crate and is re-exported at the existing `schema::vocabulary` path. Its implementation and existing language-neutral fixtures are unchanged.

## Files

- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🗣️vocabulary/📦️packages/🦀️rust/Cargo.toml`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/📦️packages/🦀️rust/🦀️.rs`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/📦️packages/🦀️rust/Cargo.toml`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/Cargo.toml`
- `✏️s/🔌️plugins/🌿️vcs/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/🌿️vcs/🗿️artifacts/🌿️vcs/Cargo.lock`
- `✏️s/🔌️plugins/🎪️demonstrator/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/🎪️demonstrator/🗿️artifacts/🎪️playground/Cargo.lock`
- `✏️s/🔌️plugins/🏛️architect/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/🏛️architect/🗿️artifacts/🏛️program/Cargo.lock`
- `✏️s/🔌️plugins/📋️forms/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/📋️forms/🗿️artifacts/📋️forms/Cargo.lock`
- `✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/Cargo.lock`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/Cargo.lock`
- `✏️s/🔌️plugins/🪐️space/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/🪐️space/🗿️artifacts/🏠️home/Cargo.lock`
- `✏️s/🧑‍💻dev/🧹️fixture-sweep/Cargo.lock`

## Verification

- `repo limits` on both crate directories: exit 0; model 3834/4000 active lines, zero units over limit.
- `repo limits` on the XLSX workspace and Space bridge manifests: exit 0.
- Locked Cargo metadata was canceled while waiting for machine capacity to avoid competing with the Space retry; no compiler or focused test was run.

## Hub Follow-Up

- Updated `🌎️hub/Cargo.lock`; a scan outside `✏️s` found no other Cargo lock containing the model. Hub references the model as an external path dependency, so the vocabulary is resolved transitively through its own XLSX workspace and needs no Hub membership.
- `repo limits 🌎️hub/Cargo.toml --lang=en`: exit 0.
- Independent `smol-toml` parsing confirmed the actual model dependency path, vocabulary library path, and Hub lock dependency graph. The library resolves to the same original vocabulary file, SHA-256 `d30eca2b1f474830576e0b6bc7d58a46bd574434d94935761203b53a98090fc1`; the source was not copied or modified by this split.
- The independent `saxes` XML parser matched all 5 attribute cases and 8 workbook cases in the existing language-neutral vocabulary fixture. This validates the fixture against an independent parser; it does not execute the Rust implementation.

## Selected Dependency Failure Follow-Up

The later Space boot logged `cargo:selected-dependencies failed (101)` but omitted Cargo stderr. The implementation runs workspace update followed by locked fetch. On the current tree, native Cargo with compiler version probes enabled and no build, using the repository registry home `.cache/b/r/m/cargo/home`, passed `cargo update --workspace --dry-run --offline` against the exact Space component manifest with zero lock changes and `cargo fetch --locked --offline` against that same manifest. A locked online fetch against Hub in the default Cargo home also passed. XLSX workspace update dry-run passed with zero changes. These checks do not establish the historical 101 cause; it was not reproducible after the Hub lock update.

## Mutations Boundary Follow-Up

The settled Space retry reached the mutation crate and refused its production source closure at 268,546/262,144 bytes. A concurrent fleet change relocated cell-address logic into the existing inferences crate; it was preserved. The mutation module explicitly re-exports its prior public address names and keeps the five helper imports crate-private. OPC relationship and content-type diff logic was separated into `🧬️schema/🧬️mutations/🔗opc-layer/🧱️diff/🦀️.rs` and its `📦️packages/🦀️rust` crate, with former public and internal visibility maintained at the mutation API.

Files changed for this follow-up: `🧬️schema/🧬️mutations/🦀️.rs`, `🧬️schema/🧬️mutations/📦️packages/🦀️rust/Cargo.toml`, `🧬️schema/🧬️mutations/🔗opc-layer/🦀️.rs`, `🧬️schema/🧬️mutations/🔗opc-layer/🧱️diff/🦀️.rs`, `🧬️schema/🧬️mutations/🔗opc-layer/📦️packages/🦀️rust/Cargo.toml`, `🧬️schema/🧬️mutations/🔗opc-layer/📦️packages/🦀️rust/🦀️.rs`, the XLSX workspace Cargo.toml, and the following locks (paths relative to repository root):

- `✏️s/🔌️plugins/🌿️vcs/🗿️artifacts/🌿️vcs/Cargo.lock`
- `✏️s/🔌️plugins/🎪️demonstrator/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/🎪️demonstrator/🗿️artifacts/🎪️playground/Cargo.lock`
- `✏️s/🔌️plugins/🏛️architect/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/🏛️architect/🗿️artifacts/🏛️program/Cargo.lock`
- `✏️s/🔌️plugins/📋️forms/🗿️artifacts/📋️forms/Cargo.lock`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/Cargo.lock`
- `✏️s/🔌️plugins/🪐️space/🏭️bridge/Cargo.lock`
- `✏️s/🔌️plugins/🪐️space/🗿️artifacts/🏠️home/Cargo.lock`
- `✏️s/🧑‍💻dev/🧹️fixture-sweep/Cargo.lock`
- `🌎️hub/Cargo.lock`

Using the actual `readRustSourceClosureV1` analyzer via the ticket script `xlsx-source-closure.ts` and representative wasm cfg, the current mutation production closure is 28 files, 240,001 bytes, and 3,544 active lines. The OPC diff unit is 2 files, 8,903 bytes, 125 lines; inferences is 15 files, 49,366 bytes, 745 lines; model is 30 files, 199,757 bytes, 3,820 lines; base is 20 files, 149,270 bytes, 2,472 lines. Cargo update dry-runs for Hub and XLSX both found zero lock changes; independent `smol-toml` parsing verified all 11 mutation-containing lock graphs. `saxes` matched all 13 existing neutral XML vocabulary cases. No Rust build was run.

Host-test caveat: `repo limits --json` measured the mutation test closure at 3,846 active lines and 33 source files; admission limits files to 32. The normal wasm closure is 28 files. If a native test hits that boundary, the 120-line `🧮️recalculation/🧪️tests/🦀️.rs` module is a candidate for an explicit integration target: it calls public mutation, model, and recalculation APIs, uses no private recalculation functions, and can retain fixture-relative paths. Replace its `use super::*` with explicit imports; remove its in-module test mount. The calculation-properties module instead uses private `properties`.

## Array Mutation Codec Follow-Up

The Space compiler reported `E0004` in the mutation text printer for `ReplaceArrayCells`, `UpdateArrayFormula`, and `CreateArrayFormula`. Added explicit print and parse forms for each variant, matching productions in the text grammar, and a language-neutral JSON fixture plus Rust text/binary round-trip tests including non-empty cells, cached values, restore payloads, and malformed inputs. The fixture was independently checked with AJV and JavaScript hex/JSON decoding. The production mutation closure measured 29 files, 255,125 bytes and 3,690 active lines under representative wasm cfg after the changes. No Rust test/build was run for these changes; the next Space retry performs the compiler check.

Files: `🚪️io/📝️text/🧬️mutations/🦀️.rs`, `🚪️io/📝️text/🧬️mutations/📖️.grammar.semio`, `🚪️io/📝️text/🧬️mutations/🧪️tests/🔣️.json`, `🧬️schema/🧬️mutations/🧪️tests/🔬️unit/🦀️.rs` under the XLSX base subset.

## Editor Compiler Follow-Up

Pinned run `wTwM9iq` compiled the repaired XLSX mutation units and reported `E0425` because the main window uses `xlsx_array_groups_in_part` across a sibling module, plus two `E0599` clipboard variant errors. Updated `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/🦀️.rs` to make the helper `pub(crate)`, matching the adjacent `xlsx_array_range` and the existing component glob re-export. The live framework already defines `ClipboardError::Refused(Fault)`; `semio_plugin` re-exports `semio_framework::*`, whose kernel facade re-exports that enum, and `Fault::new` accepts the static code string. The pinned snapshot predates that live API, so no clipboard code was changed.

`repo limits` on the XLSX base package passed: 3,414/4,000 active host-test lines and 32 files. This is a source and API inspection, not a fresh compile; the next current-source Space build must verify the live dependency.
