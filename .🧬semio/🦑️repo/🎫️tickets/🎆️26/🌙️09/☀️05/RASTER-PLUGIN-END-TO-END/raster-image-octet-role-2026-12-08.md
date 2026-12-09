# Octet role for neutral image pixels and raster pixel regions (2026-12-08)

Paths are relative to `✏️s/🔌️plugins/` unless noted. `IMG` = `🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖼️image`, `RAS` = `🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any`.

## Finding that shapes the result
The framework's canonical Rust JSON still projects octets as a byte array (`🌱️value/🧬️bytes/🧬️schema` `Octets` = integer array; `ArtifactCanonicalOctets` is `Node::Array` plus the bulk `canonical_tree_octets` hint used by the publication pack-value path). `bytes::from_value` only accepted `Bytes` and `Array`. About 25 Rust leaf tests re-encode with `to_json_string` and compare to the committed fixtures, so I did NOT convert fixtures those tests re-encode (image mutation/snapshot/diff vectors, mutate-semio-image fixtures and harnesses, raster diff vectors, base/editor image fixtures). To let Rust read the base64 fixtures and schemas, I made `bytes::from_value` and `from_value_controlled` accept a base64 string. Follow-up decision for you: make the canonical JSON writer emit base64 for octets, and then convert the remaining array fixtures.

## Changed files
Rust:
- `IMG/🧬️schema/🧬️mutations/🎨️set-icc/🦀️.rs` (`bytes::optional` on `icc`)
- `IMG/🧬️schema/🧬️mutations/🖌️set-frame-pixels/🦀️.rs` (`bytes` on `rgba8`)
- `IMG/🧬️schema/🔺️diff/🦀️.rs` (`bytes::optional` on frame-diff `rgba8`; tri-state `icc: Option<Option<Vec<u8>>>` left as is, no helper exists)
- `IMG/🧬️schema/🦀️.rs` (artifact `icc`)
- `IMG/🧬️schema/📸️snapshot/🦀️.rs` (added `#[dsl(base64)]` on `rgba8` and `icc`)
- `RAS/🧬️schema/🧬️mutations/🔲write-pixel-region/🦀️.rs` (`samples`)
- `RAS/🧬️schema/🔺️diff/🧱️delta-model/🦀️.rs` (`RasterPixelRegion.samples`)
- `🧰️framework/🔨️modules/🌱️value/🧬️bytes/🦀️.rs` (base64 string input; framework path)
- Rust tests reading fixtures as base64: `IMG/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs`, `RAS/🚪️io/🧪️tests/🔬️unit/🦀️.rs`, `RAS/🧬️schema/🧬️mutations/🧪️tests/🔬️unit/🦀️.rs`, `RAS/✏️editor/🎮️commands/🧪️tests/🥣️companion/🎯️select-pixels/🦀️.rs`

Schemas (`type: string, format: base64`; `icc` stays nullable; x-semio-ui and x-semio-state kept):
- `IMG/🧬️schema/📸️snapshot/🔣️.json`, `IMG/🧬️schema/🔺️diff/🔣️.json`, `IMG/🧬️schema/🧬️mutations/🎨️set-icc/🧬️schema/🔣️.json`, `IMG/🧬️schema/🧬️mutations/🖌️set-frame-pixels/🧬️schema/🔣️.json`, `IMG/🧬️schema/🧬️mutations/➕️insert-frame/🧬️schema/🔣️.json`
- `RAS/🧬️schema/🧬️mutations/🔲write-pixel-region/🧬️schema/🔣️.json`, `RAS/🧬️schema/🔺️diff/🔣️.json`
- `RAS/🧬️schema/🧬️mutations/🔗️.graphql` and `RAS/🧬️schema/🔺️diff/🔗️.graphql` (`samples: String!`)
- Image graphql and proto already used `String`/`bytes`, so they are unchanged.

TypeScript:
- `IMG/🧬️schema/📸️snapshot/🟦️.ts`, `IMG/🧬️schema/🧬️mutations/🟦️.ts`, `IMG/🧬️schema/🔺️diff/🟦️.ts` (`Uint8Array`)
- `IMG/🚪️io/🪶️sqlite/📸️snapshot/🟦️.ts` and its `🧪️tests/🟦️.ts`
- `RAS/🧬️schema/🟦️.ts` and `RAS/🧬️schema/🔺️diff/🟦️.ts` (octet guards: base64 string or `Uint8Array` to `Uint8Array`)
- `RAS/🧬️schema/🧬️mutations/🟦️.ts` (`samples`)
- `RAS/🚪️io/🧪️tests/🧩️suite/🟦️.ts`
- `✏️s/🧪️tests/🏘️plugin-composition/🖨️raster-decoded-image/🟦️.ts`
- The bmp import and export TS already used `Uint8Array`, so they are unchanged.

Fixtures converted to base64 (parse-only consumers):
- `IMG/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/🎛️semantic.json` and `…/🎨️samples/🔣️.json`
- `RAS/🚪️io/🧪️tests/🧫️fixtures/` (`🪟️solid-3x2`, `🌈️gradient-5x3`, `📷️png-import`)
- `RAS/🧪️tests/🧫️fixtures/🔬️contract/🖼️decoded-image/🔣️.json`
- `RAS/🧬️schema/🔑️content-hash/🧪️tests/🔣️.json` and `🟰️equality.json`
- `RAS/🧬️schema/🧬️mutations/🧪️tests/🔬️unit/🔣️.json`
- `RAS/✏️editor/🎮️commands/🎯️select-pixels/🧪️tests/fixture.json`

Left alone: `IMG/🧪️tests/🖼️mutate-semio-image/🐍️.py` and the Rust harness (they read the array fixtures); `RAS/🚪️io/💾️binary/🧬️mutations/receiving.json` (it tests octets against base64 side by side).

## Not done
- `IMG/🧬️schema/📸️snapshot/🗺️record-spec/🔣️.json` is stale. `#[dsl(base64)]` should turn the `rgba8` and `icc` list shapes into `bytes64` and change `schemaHash`. Regenerate with `SEMIO_RECORD_SPEC_WRITE=1` on `🧿️semio/🧪️tests/🗺️record-spec/🦀️.rs`. The committed `IMG/🧪️tests/🧫️fixtures/🖼️mutate-semio-image/🎒️.pack.semio` probably changes with it.
- The Python record-document codec returns bytes as lists, which still fits the array fixtures.

## Test results
- Rust: none ran. Both `repo cargo … check` attempts (image schema crate) planned fine but the run died in the `ui-styling-tokens:generate` step: "The Nx step of this command asked for a fresh process admission (exit 76)" (log: `🗑️generated/image-schema-check.txt`, exit 2, after more than 45 minutes of capacity waits). Nothing compiled, so the Rust attrs, the `bytes::from_value` base64 path, the NativeReceive/DslRecord/RetainedClone derives, the record-spec regeneration and the image/raster mutation and diff Rust tests are unverified. The raster crates were not retried because they share the same step.
- `repo test-file` on the raster bmp parity suite (`RAS/🚪️io/🧪️tests/🧩️suite/🟦️.ts`): 8 pass.
- `repo test-file` on `RAS/🚪️io/💾️binary/🧬️mutations/receiving.test.ts`: 4 pass.
- `repo test-file` on the image sqlite test: 5 pass, 0 fail. I updated `semantic.json` `valueBytes` by hand (`full` 835 to 833, `metadataRetainingEmpty` 131 to 129). A plain-`Uint8Array` probe gives the same numbers, so the 2-byte drop comes from the new octet encoding, not from the fixture data. The Rust consumer of the same file (extent and `publicIo` valueBytes 877/875, 173/171) is unchecked and may need the same adjustment.
- plugin-composition `raster-decoded-image`: `repo test-file` exits 2 with no message. It is only run through the project's own script.ts, which runs the whole project. Not verified.
- Python: no Python changes, nothing run.


## Decisions applied
- The schema says base64 while canonical JSON keeps emitting octet arrays (like the wfc bitmap today). Array-form fixtures stay where Rust re-encodes and compares; base64 fixtures are parse-only consumers.
- The record-spec and `schemaHash` regeneration (`SEMIO_RECORD_SPEC_WRITE=1`) and the `🎒️.pack.semio` check are still pending, blocked on cargo.
