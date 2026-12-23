# wfc merge: live tree reconciled with g1-m20

All sides are g1-m20 versions from the replica journal (`/Volumes/semio-store/v1/origins/*/segments`). `.lost.json` `origin`/`hlc` name the writer of the *incoming* change; a lost folder can hold either the held-back incoming bytes (then they equal the journal entry of that hlc) or the replaced local bytes. Most held g1-m20 bytes were newer than live, so "newest" was kept. Times are Dec local.

`✳️any` paths are written in full. Checks: parse check of all wfc `.rs`, JSON parse, every `#[path]`/`include_str!` target exists, test imports and `job.` methods resolve in their host files. No build ran.

## Open

- The two bitmap `📥️route` files are deleted here (g1-m20's deletion of 07:46 was still the newest journal entry and nothing mounted them).
- g1-m14 (this machine) published two regressions of g1-m20 work: `◻️2d` host inferences at 13:52 (dropped `closing` and `WFC_2D_PARTIAL_MAXIMUM_TEXT_BYTES`) and the `🔲️grid2d` unit test at 13:55 (dropped the service tests). Both were overwritten with g1-m20's version at 13:57. Writer: the replica's own three-way merge, see below.
- Previously listed as missing and now present: `WFC_2D_PARTIAL_MAXIMUM_TEXT_BYTES`, `is_searching()`, the `◻️2d` `⏱️relay-crossing-grant-law.json`. Nothing else is waiting for a g1-m20 batch.

| file | sides | kept | still missing |
|---|---|---|---|
| `⚙️engine/💼️job/🧪️tests/⏱️bench/🦀️.rs` | live was g1-m20 23 00:41 / g1-m20 23 12:08 | newest (written) | — |
| `⚙️engine/💼️job/🧪️tests/🔬️unit/🦀️.rs` | live was g1-m20 22 21:53 / g1-m20 23 12:09 | newest (written) | — |
| `⚙️engine/💼️job/🧪️tests/🚶️walk/🦀️.rs` | not in live / g1-m20 23 12:14 | newest (written) | — |
| `⚙️engine/💼️job/🧪️tests/🧫️fixtures/🚶️walk/🔣️.json` | not in live / g1-m20 23 12:14 | newest (written) | — |
| `◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/✋️manual-collapse/🦀️.rs` | live was g1-m20 23 03:38 / g1-m20 23 12:32 | newest (written) | — |
| `◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/✋️manual-collapse/🧪️tests/🔬️unit/🟦️.ts` | live was g1-m20 22 23:08 / g1-m20 23 12:32 | newest (written) | — |
| `◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/✋️manual-collapse/🧪️tests/🔬️unit/🦀️.rs` | live was g1-m20 23 03:38 / g1-m20 23 12:32 | newest (written) | — |
| `◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/✋️manual-collapse/🧪️tests/🧫️fixtures/✋️manual-collapse.json` | live was g1-server 22 19:07 / g1-m20 23 12:32 | newest (written) | — |
| `◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/👁️preview/🦀️.rs` | held copy / g1-m20 23 03:15 | live already newest | — |
| `◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/👁️preview/🧪️tests/🔬️unit/📦️packages/🦀️rust/🦀️.rs` | local line / g1-m20 23 00:17 | g1-m20's file plus local `pub use Wfc2dSnapshot` | — |
| `◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🔍️inspection/🦀️.rs` | live was g1-m20 23 03:15 / g1-m20 23 12:32 | newest (written) | — |
| `◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🚀️editor-assembly/🦀️.rs` | live was g1-m20 23 09:27 / g1-m20 23 12:32 | newest (written) | — |
| `◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧭️dispatch-and-artifact-editor/🦀️.rs` | live was unpublished / g1-m20 23 12:32 | newest (written) | — |
| `◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🦀️.rs` | live was g1-m20 22 23:10 / g1-m20 23 12:32 | newest (written) | — |
| `◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/📌️pin-slot/🔺️diff/🦀️.rs` | live was g1-m04 20 13:24 / g1-m20 23 12:32 | newest (written) | — |
| `◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🔁️replace-content/🔺️diff/🦀️.rs` | live was g1-m20 22 23:52 / g1-m20 23 12:32 | newest (written) | — |
| `◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧲️set-slot-pins/🔺️diff/🦀️.rs` | live was g1-m20 22 23:19 / g1-m20 23 12:32 | newest (written) | — |
| `◻️2d/🔨️modules/🏠️host/💡️inferences/🦀️.rs` | live was unpublished / g1-m20 23 13:01 | newest (written) | — |
| `◻️2d/🔨️modules/🏠️host/💡️inferences/🧪️tests/🔬️unit/🦀️.rs` | held copy / g1-m20 23 13:01 | live already newest | — |
| `◻️2d/🔨️modules/🏠️host/💡️inferences/🧪️tests/🧫️fixtures/⏱️relay-crossing-grant-law.json` | not in live / g1-m20 23 12:10 | newest (written) | — |
| `🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs` | held copy / g1-m20 23 13:03 | live already newest | — |
| `🔲️grid2d/🔨️modules/🏠️host/💡️inferences/🦀️.rs` | live was unpublished / g1-m20 23 12:55 | newest (written) | — |
| `🔲️grid2d/🔨️modules/🏠️host/💡️inferences/🧪️tests/🔬️unit/🦀️.rs` | live was unpublished / g1-m20 23 12:55 | newest (written) | — |
| `🔲️grid2d/🔨️modules/🏠️host/💡️inferences/🧪️tests/🧫️fixtures/⏱️relay-crossing-grant-law.json` | not in live / g1-m20 23 12:11 | newest (written) | — |
| `🖼️bitmap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/✋️hand/🦀️.rs` | live was g1-server 22 19:07 / g1-m20 23 12:32 | newest (written) | — |
| `🖼️bitmap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/✋️hand/🧪️tests/🔬️unit/🦀️.rs` | live was g1-m20 22 21:39 / g1-m20 23 12:32 | newest (written) | — |
| `🖼️bitmap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/✋️hand/🧪️tests/🟦️.ts` | live was g1-m20 22 20:55 / g1-m20 23 12:32 | newest (written) | — |
| `🖼️bitmap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🖼️input/🦀️.rs` | local lines / g1-m20 23 09:02 | g1-m20's file plus local `describe()` texts and `with_pointer_meta` | — |
| `🖼️bitmap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📌️pin-solution/🦀️.rs` | live was g1-m20 22 16:06 / g1-m20 23 12:32 | newest (written) | — |
| `🖼️bitmap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🔍️inspection/🦀️.rs` | live was g1-m20 22 23:44 / g1-m20 23 12:32 | newest (written) | — |
| `🖼️bitmap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📝️artifact-editor/🦀️.rs` | live was g1-m20 22 23:57 / g1-m20 23 12:32 | newest (written) | — |
| `🖼️bitmap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs` | live was g1-m20 22 23:44 / g1-m20 23 12:32 | newest (written) | — |
| `🖼️bitmap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🧪️brush-tool/🦀️.rs` | live was g1-m20 23 09:30 / g1-m20 23 12:32 | newest (written) | — |
| `🖼️bitmap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧵️retained-commands/🦀️.rs` | live was g1-m20 22 23:50 / g1-m20 23 12:32 | newest (written) | — |
| `🖼️bitmap/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🖱️hand-selection/🔣️.json` | live was g1-server 22 19:10 / g1-m20 23 12:32 | newest (written) | — |
| `🖼️bitmap/🔨️modules/🏠️host/💡️inferences/📥️route/🦀️.rs` | this machine's copy / g1-m20 deleted it 23 07:46 | file left in place, no longer mounted by the host | deletion not applied (names `bitmap_inference_metadata`, `entropy_bits` are stale) |
| `🖼️bitmap/🔨️modules/🏠️host/💡️inferences/📥️route/🧪️tests/🦀️.rs` | this machine's copy / g1-m20 deleted it 23 07:46 | file left in place, no longer mounted by the host | deletion not applied (names `bitmap_inference_metadata`, `entropy_bits` are stale) |
| `🖼️bitmap/🔨️modules/🏠️host/💡️inferences/🦀️.rs` | live was unpublished / g1-m20 23 09:58 | newest (written) | — |
| `🖼️bitmap/🔨️modules/🏠️host/💡️inferences/🧪️tests/🔬️unit/🦀️.rs` | live was unpublished / g1-m20 23 09:08 | newest (written) | — |
| `🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🔍️inspection/🦀️.rs` | live was g1-m20 22 20:23 / g1-m20 23 12:32 | newest (written) | — |
| `🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🔍️inspection/🧪️tests/🔬️unit/🦀️.rs` | live was g1-m20 23 08:32 / g1-m20 23 12:32 | newest (written) | — |
| `🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🔗️graph-view-and-editor/🦀️.rs` | live was g1-m20 22 23:27 / g1-m20 23 12:32 | newest (written) | — |
| `🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🦀️.rs` | live was unpublished / g1-m20 23 12:32 | newest (written) | — |
| `🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧺️batch-commands/🦀️.rs` | live was g1-m20 23 08:32 / g1-m20 23 12:32 | newest (written) | — |
| `🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧺️batch-commands/🧪️tests/🔬️unit/🦀️.rs` | live was g1-m20 22 23:12 / g1-m20 23 12:32 | newest (written) | — |
| `🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧺️batch-commands/🧪️tests/🧩️batch/🟦️.ts` | live was g1-m20 22 23:00 / g1-m20 23 12:32 | newest (written) | — |
| `🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧺️batch-commands/🧪️tests/🧫️fixtures/🧺️batch.json` | live was g1-m20 22 23:00 / g1-m20 23 12:32 | newest (written) | — |
| `🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧩️mutate-wfc3d-1/🐍️.py` | live was g1-m20 22 23:35 / g1-m20 23 12:32 | newest (written) | — |
| `🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/💡️inferences/⏱️relay-crossing-grant-law.json` | not in live / g1-m20 23 11:58 | newest (written) | — |
| `🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🦀️.rs` | live was g1-m20 22 22:43 / g1-m20 23 11:54 | newest (written) | — |
| `🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🔁️replace-content/🔺️diff/🦀️.rs` | live was g1-m20 23 00:45 / g1-m20 23 12:32 | newest (written) | — |
| `🧊️3d/🔨️modules/🏠️host/💡️inferences/🏭️factory-and-solve/🦀️.rs` | live was g1-m20 23 09:06 / g1-m20 23 11:53 | newest (written) | — |
| `🧊️3d/🔨️modules/🏠️host/💡️inferences/📜️contract-and-request/🦀️.rs` | live was g1-m20 23 08:38 / g1-m20 23 11:53 | newest (written) | — |
| `🧊️3d/🔨️modules/🏠️host/💡️inferences/🔁️job-lifecycle/🦀️.rs` | live was g1-m20 23 08:38 / g1-m20 23 11:53 | newest (written) | — |
| `🧊️3d/🔨️modules/🏠️host/💡️inferences/🦀️.rs` | live was unpublished / g1-m20 23 09:06 | newest (written) | — |
| `🧊️3d/🔨️modules/🏠️host/💡️inferences/🧪️tests/🔬️unit/🦀️.rs` | live was unpublished / g1-m20 23 12:59 | newest (written) | — |
| `🧊️3d/🔨️modules/🏠️host/💡️inferences/🧮️job-core/🦀️.rs` | live was g1-m20 23 08:38 / g1-m20 23 11:53 | newest (written) | — |
| `🧱️grid3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🎯️cell-selection/🦀️.rs` | live was g1-m20 23 03:15 / g1-m20 23 12:31 | newest (written) | — |
| `🧱️grid3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🎯️cell-selection/🧪️tests/🔬️unit/🦀️.rs` | live was g1-m20 23 02:56 / g1-m20 23 12:31 | newest (written) | — |
| `🧱️grid3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🔍️inspection/🦀️.rs` | live was g1-m20 22 20:22 / g1-m20 23 12:31 | newest (written) | — |
| `🧱️grid3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🔍️inspection/🧪️tests/🔬️unit/🦀️.rs` | live was g1-m20 23 02:56 / g1-m20 23 11:53 | newest (written) | — |
| `🧱️grid3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🗿️artifact/🧪️tests/🔬️unit/🦀️.rs` | live was g1-m20 23 03:00 / g1-m20 23 11:53 | newest (written) | — |
| `🧱️grid3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs` | live was g1-m20 23 09:06 / g1-m20 23 12:31 | newest (written) | — |
| `🧱️grid3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🦀️.rs` | live was g1-m20 23 09:50 / g1-m20 23 12:31 | newest (written) | — |
| `🧱️grid3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🔣️.json` | live was unpublished / g1-m20 23 08:05 | newest (written) | — |
| `🧱️grid3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🔁️replace-content/🧬️schema/🔣️.json` | live was g1-m20 23 03:01 / g1-m20 23 11:53 | newest (written) | — |
| `🧱️grid3d/🔨️modules/🏠️host/💡️inferences/🦀️.rs` | live was g1-m20 23 09:51 / g1-m20 23 11:53 | newest (written) | — |
| `🧱️grid3d/🔨️modules/🏠️host/💡️inferences/🧪️tests/🔬️unit/🦀️.rs` | live was unpublished / g1-m20 23 11:53 | newest (written) | — |

## Follow-up 1: who wrote the two regressions

My writes since 13:31, in order: layout snapshot (13:31, live text plus our two blocks), 2d unit test (13:50, the lost copy = g1-m20 13:01), then from 13:57 the wfc files from journal blobs. None of them wrote the 2d host or the grid2d unit test before 13:57.

The 2d host was written by the replica: the lost copy of the replaced file is born in the same second as the live file (13:52:30); the published text `f8db1c5e` is byte for byte `git merge-file` of g1-m20 13:01 and the stale local file over base `19e8df6d` (09:28); `🔁️replica/🛬️materialise` (`mergeLocal`) does exactly that, using "the content last applied" as base although the local file never held it, so the stale file reads as removals. For the grid2d test (`b09c3dff`) no pair of known texts reproduces it; the same cause is likely, not proven.

## Follow-up 2: non-wfc conflicts rechecked against the journal

| file | newest of the other machine | lines of ours | result |
|---|---|---|---|
| flow app-assembly | g1-m22 04:28 | `x`, `y`, `label`, `field` pattern | live already right |
| flow patch-flow-widgets | g1-m22 04:33 | `FIELD_PATTERN` with `color` | live already right |
| layout create-layout-app | g1-m17 10:10 | `pickImage` description, six destructive exports (lost at 10:36) | re-applied now |
| layout snapshot | g1-m17 13:07 | receiving derive and module | live already right |
| paired-apps laws | g1-m20 08:34, made from g1-m21's | none | live already right |
| schema-parity test | g1-m21 06:26 | `TURN_EFFECT_REQUESTS` | live already right |
| original-session.rs | g1-server 10:57 | one `eprintln!("[TRACE-RX] …")`, published by g1-m14 13:15 | left; a debug print its author should remove |
| live-cleanup-scheduling-cases.json | g1-m18 12:28 | `steps` | live holds both |

## Follow-up 3: keep-edits.py

A lost copy is now looked up in the journal by sha256 before it counts as ours. A base first published after our copy was written is no longer used for merging (the fault above). One journal pass takes 25 to 50 s, so a verdict is that much later. Dry run over all kept copies at 14:45: no traceback, nothing would be written from another machine's copy, 3 `HELD`. The running guard is still the old one.

## Follow-up 5: the 174 put-back files

| group | files | already newest | newest written (saved text was an older version of another machine) | ours kept |
|---|---|---|---|---|
| norm | 53 | 37 | 16 | 0 |
| stdio | 37 | 37 | 0 | 0 |
| other | 84 | 72 | 10 | 2 |

## Still needs something

- `derive/🗂️schema-document-index/…/🔋️energy.json` and `mcp/📡️stdio/🎟️capacity/🧪️tests/flight.json`: the newest entry only resets them to the commit; our text stays, the replica may refuse it.
- wfc `◻️2d` host inferences and `🔲️grid2d` unit test: live is right, but the fleet head is this machine's merge regression, so the replica refuses them as stale and others can receive the regression. They publish only as a text never published before.

## Conflicts from 14:50 (judged 17:00)

| lines | result |
|---|---|
| actor hub link, actor socket types (g1-m01) | merged: live keeps the append-only save path, plus g1-m01's `drop_payload_frames()` call and `payloads` field. The rest of g1-m01's push of 15:29 had not arrived; the 46 files of it that were absent were written from the journal, among them `actor/🫥️actor-payloads`, the payload-reference test, hub `referenced-payload` and, unrelated to the conflict, remodel/jpg/tool-run/cache files of the same push. Parse and JSON checks pass, no build. |
| storage-apply.py | g1-m01's part stays out of set 2: it needs files that are not in the copy. The script's hunks carry only the save-path lines (`--check`: anchors hold). |
| `store/🚪️io/📝️text/📇️head` (HELD) | live kept: this machine's redesign of 16:06 over g1-m21's 15:17; unpublished. |
| raster editor app (g1-m18) | live already holds g1-m18's 14:54 text plus our test; its 16:56 version had not arrived yet. |
| cas packed schema, spawned-jobs (`wrote newer`), grid3d (`stale copy`) | live is the newest entry. |
| norm lines of guard-local.log | live equals the fleet head; the saved texts are old g1-m08 versions. |
| `🔋️energy.json` | the replica put it back to the commit (16:06); our schema-index text is gone from live; it is a generated file. |

Pending, not yet a conflict: g1-m21's 16:11 batch splits `lifted_sync` into a crate `semio-os-store-sync-folder` that has not arrived. It touches `actor/🦀️.rs`, `📥️lifted/🔄️sync/🦀️.rs` (copied whole by storage-apply.py, and changed here at 15:41), the native `Cargo.toml` and unit tests.

## Batch of 18:16 (judged 19:00; parse checks only, no build)

| file | other machine's change | result |
|---|---|---|
| `plugin-app-impl` (g1-m18) | `follow_document_edits` result returned directly | live holds it and all of set 2 |
| staging `actions` (g1-m02) | resolves an action through `addressed_action` / `address_fault` | live holds it and all of set 2 |
| custody `manifest`, `ingress` (g1-m21) | charges decoder work (`charged`, `charge_decoder`); drops the `mounted_origin` test | live holds it and all of set 2 |
| `channel-adapter`, `handle-contract` (g1-m21) | `readAppDocumentArchive` takes `signal` and `progress` | theirs had replaced set 2 (`agentGuestPortsV1`, `readAppChildHeads`, `readSnapshotPack`); re-applied |
| `replay/supersession` (g1-m11, 18:48) | fixes the shadowed `refusal` binding | same fix as ours; nothing to do, the store agent's plan is unaffected |
| flow `patch-flow-widgets` (g1-m02) | defines its own `FIELD_PATTERN` with a fixture | theirs kept |
| generation2d editor (g1-m02) | refactor; declares the same hidden arguments itself, command enum moved to `🎮️dispatch` | theirs kept |
| brep evaluation `request.json`, process3d preview `request.json` (g1-m02) | artifact bound by the gateway, `document` removed | theirs; `measure`, `inputs`, `resolvedUpTo` put back in process3d (the Rust request has them) |
| step `📐️geometry` (g1-m02) | large rewrite; crate drops `semio-framework-job` for `diagnostic` | `StepSessionDelivery` mounted again and `semio-framework-job` added back |
| `shell-frame-pumps/Cargo.toml` (g1-m21) | one dependency | our three dependencies added back |
| norm `viewport3d` test (g1-m20) | removes eight lines | the guard had put our older text back over it; their change applied |
| norm vdi3805, raster, generation3d `Cargo.toml` | dependency lines | already right |

Not from this batch and not in live yet: g1-m21 native-build admission schema, fixed storage and carried-source (build tooling), and its `lifted_sync` crate split (left for after the integrator's copy).

## `lifted_sync` crate split (g1-m21)

Most of it was in live already. Added to `📥️lifted/🔄️sync/🦀️.rs` the two header changes (module text, `#[cfg(test)]`); today's append-only changes stay in that file, now crate `semio-os-store-sync-folder`. The crate got the dev-dependency `semio-framework-value` (`testkit`), which the durability laws use. Not built.

## Cargo.lock

`check-locks.py` (reads only) compares each lock with the manifests; `add-lock-edges.py --write` adds what is missing.

| | count |
|---|---|
| locks | 284 |
| incomplete before | 188 |
| missing edges before (distinct) | 5278 (502) |
| edges added to existing entries | 5278 |
| entries added for workspace packages the lock did not have | 1783 |
| locks taken from the fleet first | 0 |
| versions changed, registry packages added, edges removed | 0 |

Still missing because the lock lacks a registry package (not invented): `resvg 0.45.1` and `hayro 0.4.0` (generation2d), `tobj 4`, `stl_io 0.8`, `ply-rs 0.1` (lowpoly), `ureq 2` (cad), `base64 0.22` (norm iso16757, which also keeps back its two edges to step geometry and the semio session). The locks also hold about 2450 edges no manifest declares; left as they are. No cargo run has confirmed the locks.

## Publication check (19:47, 20:19, 20:25)

`check-published.py` over `kept-files.txt` and `unpublished-edits.jsonl` (2678 paths). `publishGround` stayed `ok`.

| class | 19:47 | 20:19 | 20:25 |
|---|---|---|---|
| published as here | 1135 | 1117 | 1172 |
| ours newer, not published | 1488 | 1471 | 1464 |
| another machine's newer version, ours differs | 55 | 90 | 42 |
| deleted elsewhere | 0 | 0 | 0 |

At 20:22, 48 files that held an earlier published text where the newest entry is the committed text got the newest entry (one in the framework), and the lowpoly `Cargo.lock` was merged. The rest of `theirs` are g1-m20 and g1-m11 changes that the replica has not applied yet. Unpublished framework and hub files are listed in `unpublished-critical.txt`; the replica's reason is `held-back` for nearly all, and `health.json` no longer names `stale-base-write`. Older text than 48 h is not in the journal index, so some "ours" may be an older published text.

## Held-back files after the receive-only window (20:34)

168 unpublished framework and hub files: 35 have another machine's newest entry (the replication report counted 32), 133 have none (`held-back-ours.txt`: 124 equal the set 2 copy, 9 differ). Nothing needed writing: every foreign line is already in live, partly combined with ours on one line or moved (`agentGuestPortsV1`). Where the newest entry is the committed text (11), there is nothing foreign to merge.

| foreign file | newest | state in live | set 2 copy lacks (lines) |
|---|---|---|---|
| `🌎️hub/🧩️compositions/🏭️process/🗃️apps/✏️process-editor/🦀️.rs` | g1-m04 20 13:45 | head is the committed text (older than our change); live=copy | — |
| `🌎️hub/🧩️compositions/🏭️process/🗃️apps/✏️process-editor/📦️packages/🦀️rust/Cargo.toml` | g1-server 21 22:12 | head is the committed text (older than our change); live=copy | — |
| `🧰️framework/🛍️products/💻️os/🎚️config/🏭️bridge/Cargo.lock` | g1-m21 23 16:52 | foreign change, live already holds it; live≠copy | — |
| `🌎️hub/🧩️compositions/🪵️sourcing/Cargo.lock` | g1-m21 23 16:56 | foreign change, live already holds it; live≠copy | — |
| `🧰️framework/📦️packages/🦀️rust/🦀️.rs` | g1-m11 23 19:04 | foreign change, live already holds it; live≠copy | 9 |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🖥️native/📥️lifted/🔄️sync/📦️packages/🦀️rust/Cargo.toml` | g1-m02 23 17:25 | foreign change, live already holds it; not in copy | — |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🖥️native/📥️lifted/🔄️sync/🦀️.rs` | g1-m21 23 16:11 | foreign change, live already holds it; live≠copy | 1 |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🚰️shell-frame-pumps/📦️packages/🦀️rust/Cargo.toml` | g1-server 23 08:03 | foreign change, live already holds it; live≠copy | — |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🔗️channel-adapter/🟦️.ts` | g1-m21 23 16:28 | foreign change, live already holds it; live≠copy | 7 |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🧷️handle-contract/🟦️.ts` | g1-m21 23 16:28 | foreign change, live already holds it; live≠copy | 4 |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🔌️plugin-app-impl/🦀️.rs` | g1-m18 23 16:30 | foreign change, live already holds it; live≠copy | 13 |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🖥️native/📥️lifted/🔄️sync/📖️archive-source.rs` | g1-m21 23 14:02 | foreign change, live already holds it; live=copy | — |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🖥️native/🎭️actor/🔌️actor-socket-types-bootstrap-control-and-folder-endpoint/🦀️.rs` | g1-m18 23 17:30 | foreign change, live already holds it; live≠copy | 20 |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🏃️runtime/🔄️exchange/🔀️plugin-exchange/🦀️.rs` | g1-m01 23 17:39 | foreign change, live already holds it; live≠copy | 2 |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🧷️command-routes/📥️staging/🚦️actions/🦀️.rs` | g1-m02 23 16:46 | foreign change, live already holds it; live≠copy | 2 |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🖼️render/📥️staging/🧭️interaction/🦀️.rs` | g1-m21 23 15:06 | foreign change, live already holds it; live≠copy | 5 |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🧳️carried-source/🧬️schema/🔣️.json` | g1-m21 23 16:53 | foreign change, live already holds it; not in copy | — |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🧳️carried-source/🟦️.ts` | g1-m21 23 16:53 | foreign change, live already holds it; not in copy | — |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🧳️carried-source/📤️send/🟦️.ts` | g1-m21 23 16:41 | foreign change, live already holds it; not in copy | — |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🧳️carried-source/🧪️tests/🟦️.test.ts` | g1-m21 23 16:53 | foreign change, live already holds it; not in copy | — |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🧳️carried-source/🧪️tests/🐍️.py` | g1-m21 23 17:28 | foreign change, live already holds it; not in copy | — |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🧳️carried-source/🧪️tests/🔣️.json` | g1-m21 23 16:53 | foreign change, live already holds it; not in copy | — |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🖥️native/🎭️actor/🔗️actor-hub-link-and-bootstrap/🦀️.rs` | g1-m18 23 17:31 | foreign change, live already holds it; live≠copy | 11 |
| `🌎️hub/🧩️compositions/🖍️draw/🧩️component/🔣️.json` | g1-m10 20 13:40 | head is the committed text (older than our change); live≠copy | — |
| `🌎️hub/🧩️compositions/🖍️draw/🧩️component/🛂️.descriptor.semio` | g1-m10 20 13:46 | head is the committed text (older than our change); live≠copy | — |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🔀️post-turn-relay/🎟️unit/🏷️job.rs` | g1-m04 20 12:58 | head is the committed text (older than our change); live=copy | — |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🔀️post-turn-relay/🎟️unit/🦀️.rs` | g1-m04 20 12:58 | head is the committed text (older than our change); live=copy | — |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🔀️post-turn-relay/🌱️native-admission/🔐️query-lease-tests.rs` | g1-m17 22 07:01 | foreign change, live already holds it; live=copy | — |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🔀️post-turn-relay/🎟️unit/🌱️canonical.rs` | g1-m17 22 07:00 | foreign change, live already holds it; live=copy | — |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🔀️post-turn-relay/🎟️unit/📥️input.rs` | g1-m17 22 07:00 | foreign change, live already holds it; live=copy | — |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📡️stdio/🎟️capacity/🧪️tests/flight.json` | g1-m07 21 09:06 | head is the committed text (older than our change); live=copy | — |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🔔️wake/🧪️tests/🦀️.rs` | g1-m04 20 12:58 | head is the committed text (older than our change); live=copy | — |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🏠️workspace/📨️plugin-artifact-channel/🔀️extension-router/🧪️tests/🧫️fixtures/🔣️.json` | g1-m04 20 13:14 | head is the committed text (older than our change); live=copy | — |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🏠️workspace/📨️plugin-artifact-channel/🔀️extension-router/🧬️schema/headless-evaluation.json` | g1-m04 20 09:49 | head is the committed text (older than our change); live=copy | — |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🥬️tests-05-4/📦️packages/🦀️rust/Cargo.toml` | g1-server 22 13:28 | head is the committed text (older than our change); live=copy | — |

## Release of the held-back files (prepared 20:4x, not run)

- The nine files that differ from the set 2 copy: live is intended (coordinator and integrator): six are `editPast` (not in set 2, comes after the wave), the remote-operation client is the fleet's newer version, the two builder-contract tests carry `PeerPresence`'s new `label`.
- Read in live: `PeerPresence` has `label: Option<String>`. `shared_compiled_component` is not unused: it moved from budgets-and-limits to `🧊️compiled-components` and is called by `📂️documents-and-backbone` and `🗂️guest-document-codec`.
- `release-held-back.py` with `release-held-back.json`: all 168 (133 without a foreign version, 24 merged, 11 whose newest entry is only the committed text), written again with the same bytes, only after note of set 2 has opened a document and the gateway with `editPast` is checked, and only on the coordinator's signal. The five `editPast` files among them go all or none; the three new `editPast` module files are already published (unused until those five go out).
- Files changed after the listing are not written; the script names them for a decision (`--include <part of a path>`).
