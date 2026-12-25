# File > Import Document refused every non-empty document (24 Dec)

P = `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin`

## Cause
1. The host sends `LoadDocumentArchive`. The files and the TypeScript side are fine.
2. The guest's command decoder (`📡️spr/🧵️channel/🧩️command-decode/🎟️original`) keeps a parent field above 1 MiB in pages: `DecodedAppCommandOwner::archive_parent_pages`. The command itself then has an empty `parent_spr` (and an empty `parent_pack` when that is large too).
3. In the source of the browser build (`~/.rb/pg`, `~/.rb/rm`), `P/⚛️reactor/🏃️runtime/🔄️exchange/🔀️plugin-exchange/🦀️.rs` passed `None` instead of `owner.archive_parent_pages_mut()` to `arm_load_document_archive`. **The pages were dropped here**: admission took the contiguous path, saw `spr_len == 0` and answered `plugin.document-load.incomplete`.
4. Behind it, a second defect in the same copies: the paged parent asked the app for a stepped Pack receiver (`paged_snapshot_birth_demand`), which only raster and CAD declare. Passing the pages alone would have refused a remodeling document with `UnsupportedOwner`. (Read from the code, not run.)

Live already had both fixes. They are ported as they are.

## Changed
- `~/.rb/rm` (backups in `~/.rb/work/reopen/rm-backup`): the exchange line; `📥️paged-parent.rs` (live); new `📥️whole-pack.rs` (live); `paged_snapshot_expansion` in `🏪️store/🚪️io/🦀️.rs`; the law in `📦️document-archive-commands/🧪️tests/🪪️documentless/🦀️.rs`.
- Live: the law in the same test file.
- `T/🧪️remodel-live-journey/📜️journey.mjs`, step `document`: imports into a fresh page, requires the counts to appear there and fails on any alert notice. Syntax checked, not run (no browser).
- `T/🐍️document-reopen-law.sh`: builds and runs the law before and after the fix.

## Law
`a_large_document_with_history_loads_through_the_real_exchange` (crate `semio-plugin-tests-12-2`): twenty 60 kB edits give a small Pack and a history above 1 MiB (the shape of the browser archives). The archive goes through `encode_app_command`, the paged decoder, `plugin_exchange`, admission and hydration into a second app, which must answer Ready and archive the same content and a history above 1 MiB.
`~/.rb/pg` is not edited (Rust; the next build is cut from `rm`).

## What ran
Built and run on `~/.rb/rm` in one turn on the build lock (test profile, native):

| Exchange line | Result |
|---|---|
| `None` (as in the browser build) | failed: `plugin.document-load.incomplete`, "archive parent pair must hold its content and its history" |
| `owner.archive_parent_pages_mut()` | passed, 1 of 1, 151 s; command of 294 pages admitted after 294 turns, history 1,202,348 B |

The other fix parts (receiver fallback, store trait) were present in both runs.

The law moved from the documentless test (crate `semio-plugin-tests-12-2`) to
`P/🧪️tests/🔬️plugin-runtime-plugin-builder-contract-part-6/📥️large-document-load/🦀️.rs` (crate `semio-plugin-tests-11-2`): in `rm`, `tests-12-2` cannot build, because its dependency `semio-plugin-tests-01` does not compile (and `tests-02` has errors too). The admission law already in that crate (`paged_archive_parent_reaches_real_exchange_admission`) therefore never ran there.

## Not verified
- The live copy of the law is not compiled.
- No browser run. The next browser build from `rm` has to confirm the import with the `document` step.
- Speed: `rm` hydrates one step per ladder call. Live batches steps and opens from a history head (`HYDRATION_BATCH_SLICE_US`, `DecodeHead` in the maintenance ladder); neither is ported. 151 s for the whole law in the unoptimised build does not say how long a 3.3 MB history takes in the browser (not split, not measured). If the import is slow there, port those next.
- `~/.rb/work/reopen/new/` holds the applied copies; its `documentless/🦀️.rs` is a stale draft.

## Speed-ups staged for the second component build (not applied, not compiled)
Staged in `~/.rb/work/reopen-speed/{base,new}`; `base` is the file in `~/.rb/rm` at staging time. Scripts: `T/🐍️document-reopen-speed-stage.py` (regenerates), `…-speed.py check|apply|restore`, `…-speed.sh build|run`.

- Batched hydration steps: maintenance ladder, `LoadIdleWatch`, `progress_mark`, `replay_done`; `semio-framework-trace` added to the `🏪️stores` crate.
- Opening from the history head: spr head record (writer and reader), `pending_chain_hash`, text head module, store head seal in `snapshot_pack`, hydration `SeedHead`, replay `covered`/`head_snapshot`, ladder `DecodeHead`.
- One change live does not have (decided by the coordinator, keep it): `document_archive` exports through `snapshot_pack()`, so an exported file carries the head and opens fast. In `rm` it is `🗃️document-load/🦀️.rs`; live prints in `🧵️instance-root/🦀️.rs`, staged apart in `~/.rb/work/reopen-speed/live/{base,new}` together with the extended law. Land it after it has compiled with `T/🐍️document-reopen-speed-land.py check|land` (three-way).
- `📇️head-seeding/🦀️.rs` is in the staged set; `T/🐍️document-reopen-speed-targets.py` found all 51 `#[path]`/`include` targets of the staged sources in `new` or `rm`.
- Law: two sizes (20 and 55 edits, about 1.2 and 3.3 MB), time and turns per phase (receive, admit, each load phase), open document unchanged while loading, one load cancelled in parent hydration.
- Not ported: live's replay batching in the store replacement (`turns()`, `ARTIFACT_STORE_REPLAY_TURNS_PER_STEP`). Port it if the split shows the `(replay)` phases dominating.
- Unchecked: the unit laws of the ladder batch and the idle watch are staged but `tests-11-2` does not run them.

## `plugin.document-load.history-invalid`: edits of more than 128 operations (fixed 24 Dec 17:55)
The retained history reader (`📡️spr/📜️history/🛬️decode/🧵️edit`) bounded an edit's forward and inverse operation counts by `maximum_fields` (128, a bound on fields); the writer allows `ProtocolLimits::max_op_count_per_edit` (100,000). The reader now uses that constant. Nothing is allocated from the count: the record index grows by doubling, one paid step at a time, only as records are read.
- Affected before the fix: every load through the retained reader (document import, folder reload and read-back, checkpoint restore, cold pair, undo across a document load) of a document holding such an edit. Writing (export, autosave) and in-session undo were not.
- This morning's browser archive has one edit of 64 operations: under the old bound.
- Written to `~/.rb/rm` (first build) and live; backup `~/.rb/work/reopen-history/rm-backup`. Law (live only): `P/🧪️tests/🔬️tool-run-part-1/💾️finalized-run-reload` (finalized run of 200 operations, export, load, same content, one undo). Nothing compiled or run.
- Still bounded at 128: metadata dependencies, messages per operation, message targets and conflicts.
- Not covered: an edit large enough that doubling its operation-metadata index exceeds one turn's capacity grant (16 MiB, tens of thousands of operations).

## Where hydration spends its time (24 Dec 18:54, sampled, no rebuild)

Binary: the law binary built 18:42, run at nice 10, `sample <pid> 20 5` back to back. It passed again: 1.26 MB Ready after 54.8 s (HydrateParent 45.3 s), 3.37 MB Ready after 109.2 s (HydrateParent 105.0 s).

- 92 % of the maintenance samples are under `persisted_document_hydration::original_mutation`: receiving the edits' binary mutations.
- `memmove`/`memcpy` are about 42 % of the hydrating thread's samples. They come from moving outcome values of up to 3 040 bytes through `NativeDecodeControl::with_effect` and the job decoder's receiving wrappers. This is an unoptimised build; how much of it survives optimisation is not measured.
- The cause of the volume: a string is received one character at a time (`Token::StringChar`, two actions per character), and `OriginalOperationReceiving` neither batches the record phase (`record.step`, never `record.advance`) nor overrides `step_batched`. Hydration calls `step`. So every character pays one hydration iteration, one native receiving scope and one `with_effect`. The pack-value receiver next to it already batches.

Staged, never compiled: `~/.rb/work/reopen-hydrate/{base,new}` (5 files; `staged-set.py reopen-hydrate check|apply|restore`; script `🐍️reopen-hydrate-stage.py` regenerates the three source edits but not the fixture or the large-document law).

- `OriginalOperationReceiving` advances the record under the offered Work and implements `step_batched`.
- Hydration offers at most 2^14 Work (half the fuel left, not below 2^8) and half the turn's copy grant, and calls `step_batched`.
- Law `a_batched_turn_receives_a_long_text_as_the_single_steps_do` (dsl receiving tests, fixture `🧺️batched.json`): same operation as the codec, at least 100 times fewer turns. Whether the dsl test crate builds in `rm` is not checked.
- The large-document law now also asserts that hydration opened from the saved history head.

Open risk: the batched quote goes through `with_native_receiving_exact`. If the turn's stock cannot pay the wider quote, the turn does nothing; only running the large-document law shows that no load stalls. Expected gain is large but unmeasured.
