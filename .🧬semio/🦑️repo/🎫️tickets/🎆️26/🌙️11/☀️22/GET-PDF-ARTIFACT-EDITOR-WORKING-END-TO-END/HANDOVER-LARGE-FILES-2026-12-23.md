# Handover: large PDF files, image sharing, preview channel (2026-12-23)

`T` = this ticket folder, `R` = `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf`, `B` = `R/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base`, `V` = `🧰️framework/🔨️modules/🌱️value`.
Read with `LARGE-FILES-DESIGN.md`, `LARGE-FILES-RESULT-2026-12-23.md`, `EXPORT-COPY-ANALYSIS.md`, `PREVIEW-CHANNEL/DESIGN.md`.

## Files changed and state
Tested green unless noted (`lf-all3`, `lf-value`).

| File | Change | State |
| --- | --- | --- |
| `B/🚪️io/📥️import/🔁️controlled/🦀️.rs` | deferred lift stepping, ceiling 100 MiB, `typed_output_ceiling`, German refusal sentence, `share_stream_bodies`, document-root refusal, tests | green; afterwards the `SEMIO_PDF_TRACE` print was removed and the test `the_copied_bytes_of_a_thesis_open_are_measured_per_phase` added: **not compiled** (`lf-copy`) |
| `B/🚪️io/📥️import/🦀️.rs` | `admit_document_root`, later-of header/catalog version | green |
| `B/🚪️io/📥️import/🗃️original-custody/🦀️.rs` | `Arc` pages, one test | now owned by the save agent |
| `B/✏️editor/💾️native-save/{🌊️graph-writer.rs,📤️producer.rs,🧱️program.rs}` | hand whole custody pages to output | handed to the save agent |
| `B/🧪️tests/🧫️fixtures/{🩺️malformed-open,🐢️deferred-constructs,🧮️output-ceiling}/🔣️.json` | fixtures | green |
| `B/🔨️modules/⬇️lift/…/🧭️controlled/🧪️tests/🔬️unit/🦀️.rs`, `B/🔨️modules/🖼️images/🧪️tests/🔬️unit/🦀️.rs` | test repairs | green |
| `B/🧬️schema/🧪️testkit/📦️packages/🦀️rust/Cargo.toml` | dev-dependency `semio-framework-io-base64` | green |
| `V/📦️paged/🦀️.rs` (+ unit test, `🧪️tests/🧫️fixtures/🤝️shared.json`), `V/📋️list/🦀️.rs` (`empty_like`), `V/🧬️retained-clone/📦️paged/🦀️.rs` | reference-counted `PagedBytes` | green |
| `🧰️framework/…/🔌️plugin/👷️job/🏛️reserved/natural-source-limits.json`, `📜️declaration/…/🪪️registration/🦀️.rs`, `🧵️reserved-tool-job/🦀️.rs`, TS `natural-source-exchange.ts` + test | ceiling law and re-exports | Rust green, `bun test` 24 pass |

Half-finished: nothing in source except the unrun measurement test above. `repo-test`-style companion run of `borrowed_projected_pack` (`-p semio-framework-pack-record-encode-cursor-tests`) never ran.

## Test commands (from the repo root)
```
sh "$T/cargo-gate.sh" lf-all3 test --lib --no-fail-fast --manifest-path 'R/Cargo.toml' -p semio-s-artifact-stdio-pdf-pdf17-natural-route-tests -p semio-s-artifact-stdio-pdf-pdf17-save-route-tests -p semio-s-artifact-stdio-pdf-testkit -p semio-s-artifact-stdio-pdf-mut-family-11 -- controlled_real_world images::tests component::controlled media_route_opens registered_pdf_over_the_output_ceiling --nocapture
sh "$T/cargo-gate.sh" lf-value test --lib --no-fail-fast --manifest-path 🧰️framework/Cargo.toml -p semio-framework-value-paged
SEMIO_PDF_COPY_MEASURE=1 sh "$T/cargo-gate.sh" lf-copy test --lib --no-fail-fast --manifest-path 'R/Cargo.toml' -p semio-s-artifact-stdio-pdf-mut-family-11 -- component::controlled --nocapture
```
Logs: `T/🗑️generated/cargo/<name>.log`. Large image measurement: `SEMIO_PDF_LARGE_PAGES=<n>` with filter `a_large_image_file_opens_and_is_measured` (26 pages fits under the cap; 33 is now refused).

Results so far: `lf-value` 9/9; `lf-all3` mut-family-11 10/10, testkit 21/21, save-route 1/1, natural-route 0/1.

## What `lf-copy` will tell (queued, priority 5, leave it)
Whether the test and trace removal compile, and `copy <phase>: N bytes in M turns` for the thesis through decode, lift, publish, then `copy pack-export: …`. It omits SPR export, adopt genesis and host per-turn overhead, so its sum need not reach the save agent's 485 MB. It runs with an unlimited test stock. If its receiving or export setup is wrong, only this test fails.

## Stall at turn fuel <= 512 (natural-route test)
512 and 256 never settle (118,673 host turns, about 4.3 KB of copy stock per turn); 192 and 128 stall at intake; lower fuels never run because the harness then cannot fund its cleanup (`caller.rs:113`). The decoder is not the loop (its trace never reached call 4096). No restart-from-the-beginning was found in the export step. Three unproven candidates:
1. Export `advance`: `PagedListReservationOutcome::Denied => return Ok(Default::default())` spends fuel, records nothing, may repeat forever (reservation work quote is about 108, which argues against).
2. Cursor `segment_run` / `advance_batch`: an action with `last_work = 0` returns without progress.
3. A step outside the export (adopt genesis, publish, host overhead).
Next: trace stage, demand and progress in the natural-file job (framework edit; wait for the launch agent `ae691c3fb6f8079f1`'s second frozen copy). Then a regression test where every fuel settles and the thesis copies a small stated multiple of its size. A browser turn grants 50,000,000 fuel afresh.

## Image pixel sharing (not started)
Plan: `PdfImageBody::Samples { packed: Vec<u8> }` becomes a shared, contiguous, copy-on-write byte owner (an `Arc<Vec<u8>>` newtype with `Deref<Target=[u8]>`, so readers compile unchanged). `PagedBytes` does not fit: readers need one contiguous `&[u8]`. The newtype needs the derives' traits (`RetireOwned`, last owner only as in `into_last_retained_bytes`; `NativeReceive`; `RetainedClone`; `CanonicalJsonTree`; the `pack::value::bytes` with-functions) with unchanged serialized bytes. Construction sites need `.into()`. Tell the page editor owners first (`a3be29e9918f723d2`, `aa19333857d229117`, `ad92261b9b16ae072`). One change, compiled and tested by itself.

Files that mention `PdfImageBody` or `packed` (some use `packed` for unrelated things; relative to `R`):
```
🏅️standards/4️⃣1.4/🪆️subsets/🧱️base/🚪️io/🧪️tests/🔬️unit/🦀️.rs
🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/📄️document/🖼️image-authoring/🦀️.rs
🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/📄️document/🖼️image-authoring/📌️dct-placement.rs
🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/📄️document/🖼️image-authoring/🏞️graph-placement.rs
🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/📄️document/🖼️image-authoring/📸️jpeg.rs
🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/💾️native-save/🧬️graph.rs
🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/💾️native-save/🔏️proof.rs
🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/💾️native-save/🧪️tests/🔬️original-save/🦀️.rs
🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/📋️clipboard/🦀️.rs
🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/🔆️image-preview/🦀️.rs
🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/🖱️object-edits/🦀️.rs
🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/🖱️object-edits/📦️packages/🦀️rust/🦀️.rs
🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/🧽️redaction/🦀️.rs
🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/🧽️redaction/📦️packages/🦀️rust/🦀️.rs
🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/🧪️tests/🔬️unit/🦀️.rs
🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/🧪️tests/🔬️unit/🧊️paint-cache/🦀️.rs
🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/🧪️tests/🔬️unit/🧽️redaction/🦀️.rs
🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🧪️tests/🔬️unit/🧰️harness/🦀️.rs
🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🧪️tests/🔬️unit/📝️registered-edit/🦀️.rs
🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🚪️io/📤️export/🧪️tests/🔬️unit/🦀️.rs
🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🚪️io/📦️foreign-artifacts/🦀️.rs
🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🚪️io/📦️foreign-artifacts/🔎️dct-lookup.rs
🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🚪️io/🪶️sqlite/📸️snapshot/🛂️admission/🖋️content/🦀️.rs
🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🚪️io/🪶️sqlite/📸️snapshot/🛂️admission/🖼️resource/🦀️.rs
🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🚪️io/🪶️sqlite/📸️snapshot/🖋️content/🦀️.rs
🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🚪️io/🪶️sqlite/📸️snapshot/🖼️resource/🦀️.rs
🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🔨️modules/🖋️content/🦀️.rs
🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🔨️modules/🗜️filters/🧾️ccitt/🦀️.rs
🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🔨️modules/🗜️filters/🧩️jbig2/🦀️.rs
🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🔨️modules/🖼️images/🦀️.rs
🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🔨️modules/🖼️images/🎞️controlled/🦀️.rs
🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🔨️modules/🖼️images/🌅️jpx/🦀️.rs
🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🔨️modules/🖼️images/🎭️sampled-alpha/🦀️.rs
🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🔨️modules/🖼️images/🧪️tests/🔬️unit/🦀️.rs
🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🔨️modules/🔤️lexer/🖼️inline-image-span/🦀️.rs
🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🔨️modules/⬇️lift/🧩️lifter-and-document/🧭️document-lift/🧭️controlled/🦀️.rs
🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🔨️modules/⬆️lower/🎛️options-and-lowering/🦀️.rs
🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🔨️modules/📝️writer/🦀️.rs
🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🔨️modules/🔗️xref/💧️stream/📦️object-stream/🧪️tests/🔬️unit/🦀️.rs
🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🧬️schema/🔺️diff/🧪️tests/🔬️unit/🦀️.rs
🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🧬️schema/📸️snapshot/📐️model/🦀️.rs
🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🧬️schema/📸️snapshot/📐️model/🌈️colour-and-graphics-state/🦀️.rs
🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🧬️schema/📸️snapshot/📐️model/🖋️content-operators/🦀️.rs
🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🧬️schema/📸️snapshot/📐️model/🖋️content-operators/📦️packages/🦀️rust/🦀️.rs
🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🧬️schema/📸️snapshot/📐️model/🖼️xobjects/🦀️.rs
```

## Memory: what is missing
The cap is `min(max(32 MiB, 4 × source), (budget − 2 × source) / 2)`, budget = 85 % of 512 MiB − 8 MiB stack − 64 MiB reserve. The two source and two output copy counts and the 64 MiB are estimates. Never measured in wasm: peak linear memory per phase of an open and a save, the plugin's baseline heap, whether custody and snapshot and Pack coexist. Only native figure: 103,823,645-byte file, 114,702,476 output bytes, 458,489,856 max RSS (debug, before sharing and the cap).
Goal from the coordinator: measure, drop the retained save copy if safe, raise the cap so a 100 MiB image file opens and saves. Today image files above about 86 MiB are refused.

## Archive members above 4 MiB (not started)
Refused on reopen: the reopen route is paged only when the archive has no members, and a cold pair reserves contiguously. Needs a paged member receiver in the framework. Do not grow `replication-history`, `reactor-turn`, `document-media`, `decl-surface` (above 97 % of the source size limit); use a sibling crate.

## Preview channel (designed, not implemented)
`PREVIEW-CHANNEL/`: design, event and page schemas, fixtures, `validate.ts` (Ajv: 6 event and 7 page cases, 0 failures). Approved. Start after the launch agent reports the editor served, as its own framework batch; ask it before editing the channel crate. Also open: damaged-xref / password files still decode in one step without progress or cancel.
