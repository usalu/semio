# 📓️ note-native (newest first)

## 2026-12-24 compile fixes and review (builds queued, results below once run)
- io test helpers (`document`, `every_native_kind`) moved to `🚪️io/🧪️tests/🧰️samples/🦀️.rs`, mounted in the render crate and the v1 crate (fixes the 6 E0433).
- wgpu ink canvas test imports `ink_clipboard_flavour`.
- `ink-apply-events` (now owned by `note-editor`, changed before the split): `addBlock` of an existing id or into a missing / non-group parent faults instead of vanishing; `updateBlock` whose `block.id` differs from `blockId` faults instead of deleting the block. Test `host_events_that_would_lose_a_block_fault`.
- `NoteWidgetRegistry::import` skips candidates whose blocks their own kind cannot read (state beyond the schema limits showed as an unreadable placeholder).
- SQLite reader rebuilt on admitted allocations and controlled schema validation (`full_concrete_backing`); new `RetainedOrderedMap::admitted_from_sorted_entries` with a test in `semio-framework-value`.

## Text marks, paragraph kinds, indexed table leaves (written, not compiled or run)
- Runs: `strike?`, `code?` (bool), `color?`, `highlight?` (four channels 0..1). Paragraphs: `kind?` = `bullet` | `numbered` | `check` | `heading1` | `heading2` | `heading3`, `checked?`.
- Covered: declarations (JSON, proto, GraphQL, TS, leaf form), derive codecs and text grammar, SQLite (Rust, TS, SQL), text bridge (`code` only), SVG/PNG/PDF drawing, Markdown and HTML export, Markdown (`~~`, backticks) and HTML (`s/strike/del`, `code/kbd/samp/tt`, `mark`, `style` colour) import.
- Leaves `insert-/remove-table-row/column`: `index?`; `table_leaves` emits one indexed leaf per inserted or removed line. Fixtures: `inline-edits.json` `structural`.
- Open: Markdown/HTML lists and headings still import as before (literal markers, heading blocks), not as paragraph kinds; the wgpu canvas does not paint the new marks or kinds; the React canvas is the canvas lane's.

## Paragraph kinds on import and in the wgpu canvas (written, not compiled or run)
- Markdown and HTML: list items import as `bullet`/`numbered`/`check` paragraphs, headings as `heading1..3`; a heading or list and the flow after it form one text block. Nested lists flatten; numbering restarts at 1.
- Round trip: `🧫️fixtures/structure.json` with `lists_and_headings_round_trip_through_markdown_and_html`. Updated `basic.md.json`, `hostile.html.json`.
- wgpu `ink-text`: strike, code (mono), colour, highlight, list markers, heading sizes.

## Stepped PNG and PDF export (written, not compiled or run)
- New: `pixels` `ZlibStream`/`PngStream`, rasterizer `rasterize_band`, `PngExport`/`PdfExport` beside the one-shot writers with byte-identity tests, `NoteExportWork` (png/pdf `saveDownload`, base64 chunks, progress, cancel, en/de notice when the picture is reduced to 4096 px).
- Not mounted yet: run `python3 🐍️mount-note-export.py` from the ticket when the coordinator says so.
- Open: remove the one-shot bodies once the identity tests pass (interchange serializers then drive the stepped writers); assembling the PDF file and laying out the scene are still single steps.

## Paged ink-canvas surface, part A (staged, not applied, no cargo)
- Stage: scratchpad `ink-lanes/` with `apply.py` (copies only onto unchanged live files).
- Guest: `InkCanvasScene` splits `blocks`, `assets`, `findItems`, `insertables` out of `documentJson`; block and asset lanes are cut between elements; note windows publish through resource pages when the client takes them, else inline; a refusal answers an en/de notice.
- React: ink lane table and splice, paging capability, the last complete document stays up while pages arrive, finished lanes are shared between windows by hash.
- wgpu: inline lanes only, an incomplete document is not shown; a note beyond the inline capacity (about 1.5 MB) shows the notice there.
- Ran: plain node check of the splice and completeness on the fixture, 38 KB and 4.9 MB. Not run: Rust tests, vitest, type check.
- Not done: draft lane, per-block JSON cache, per-segment client cache (every edit of a paged lane reloads that whole lane; the previous document stays visible meanwhile).

## Paged ink-canvas surface, part B (staged in scratchpad `ink-lanes-b/`, needs part A, not compiled)
- Guest: per-block projection cache (JSON and find items), `draft` overlay lane for an open gesture (changed blocks, order only when it differs; above 100 KB the whole preview is sent as before). Bench test `a_gesture_step_in_a_large_note_publishes_a_small_draft` in the editor unit tests prints cold, warm and step times.
- React: draft laid over the committed blocks, segment texts cached by digest and length (64 MB).
- Ran (node, 5,000 blocks, 5 MB): splice of a drag step median 0.49 ms, p95 0.67 ms, first 7.2 ms, host `JSON.parse` of the result 2.4 ms. The segment cache has no test run.
- Still per frame in the guest: lane split, hashing and segment cutting of the whole document; not measured.

## Native test order (by value)
1. `semio-s-artifact-note-note-v1` (compiles the note tree; io, editor, mutation and ink tests).
2. `semio-ui-scene-plane` (ink lanes: split, merge, segments) after part A.
3. `semio-s-artifact-note-note-schema` (codecs with the new text fields, SQLite reader, `full_concrete_backing`).
4. The widget crates (kit, canvas, planning, registry).
5. `semio-framework-value` (admitted ordered-map build).
6. `semio-renderer-wgpu-scene-ink` (marks, paragraph kinds).
7. After the export mount: `semio-framework-pixels` (stream identity) and `semio-s-artifact-note-note-render` (stepped PNG and PDF).

## Part A after review (staged)
- Stale edits: whole-block `updateBlock` from an older document could overwrite newer fields, so a paged canvas now holds edits back while its document is incomplete (`inkCanvasAdmitsAction`: camera moves, aborts and the rest of a gesture begun on a complete document pass). Node check passed; test in `ink-lanes.test.ts`.
- Inline publication (no page requests) is refused up front when the carriers would exceed the window body node budget, and shows the notice.
- Part B re-staged on the corrected part A, with the `--apply` guard. `apply.py` was not run.

## Drag record, PDF writer, crate limits (not compiled)
- `ink-apply-events/🦀️.rs` was broken in the tree (`note_gesture_block_ids` recursed, `note_gesture_yields` gone); restored as `note_gesture_record`, `note_gesture_yields`, `note_batch_yields`. Cases: `host-events.json` `gestures`, test in `inline-edits-tests.rs`.
- `scratchpad/after-pdf/apply.py` regenerated: `written_document` + rename `lower_document` -> `lower_document_minted` (all callers are in stdio pdf and drawing), lopdf test for the drawing exporter, start hashes, `--apply`. Staged subset streams are source objects: lowering copies the program without the marker, so the old `retain` was not needed.
- Drawing exporter drops `DrawNode::Image` silently; `DrawNode` has no link node, so the test cannot cover a link.
- New crate `semio-s-artifact-note-note-interop` (`🚪️io/🔁️interop`): serializers, deserializers, content export, bridge, interchange, DWG blocks. v1: 16 files / 186 KB lib, 22 files / 214 KB with tests. Cargo.lock of the note, root and `✏️s` workspaces needs `update --workspace --offline`.

## Photos and export losses (not compiled)
- `saveDownload` discarded every loss. It now adds `Effect::Notify` with an en/de summary (`loss_notice`).
- New reports: unreadable picture data (scene), picture format SVG cannot show (`svg_losses`), missing picture file in Markdown and HTML.
- Test `a_photo_is_kept_or_its_loss_is_reported` covers PDF, PNG, SVG, Markdown, HTML.
- Landing order: scratchpad `LAND.md`.

## Fixed size limits of one change (analysis 25 Dec, fix staged in scratchpad `limits/`, not compiled)

Limits, in the order a gesture meets them:
1. Command wire `NOTE_RETAINED_RAW_BYTES` = 65,536 (`✏️editor/🧵️retained/🦀️.rs:18`; refused in `🔌️plugin/📜️declaration/👷️job/🎮️command/🧬️op-binary/🦀️.rs` "command wire exceeds its declared maximum"). Framework ceiling is 8,388,608 (`⏱️trace/🧮️memory/🦀️.rs:67`). Seen live: `verify/large-text/console.txt` (paste of 100 KB), `large-assets` (1.1 MB picture never arrives). Hits pictures over about 48 KB, long text, about 1,000 canvas deletes (`removeBlock` per block), about 180 duplicated or pasted blocks. A drag sends only ids and fits to a few thousand blocks.
2. Selection units `NOTE_RETAINED_MAXIMUM_UNITS` = 4,096 (same file): `deleteSelection`/`duplicateSelection` on more blocks faults `note.retained.extent`.
3. Store rows: `ArtifactStoreOneItemFootprint::for_leaf` declares `inverse_rows()+1` (`🏪️store/🎮️one-item/🦀️.rs:50`); undeclared `x-semio-inverse-rows` means 1 (derive `🪪️mutation-leaf-attrs-and-schema-index/🦀️.rs:184`); no note leaf declared it. The staged edit is refused as `mutation.too-large` when inverse+forward rows exceed it (`⚙️engine/🧳️bundle/🦀️.rs:366`). `delete-blocks`, `group-blocks`, `reorder-blocks`, `ungroup-block` yield more: group, ungroup, reorder of 2+, and replacing a note with 2+ blocks (example/template/JSON load) fail. Seen live: `verify/arrange` (mod+g), `verify/undo-redo`. The 65,536 ceiling itself is not reached by note (about 2 rows per block). The existing fixture law `mutation_inverse_rows_failures` (`📡️spr/🧮️fold/🦀️.rs:96`) already covers all four leaves and would fail in the mutations crate test.
4. Store payload: the 1 MiB `ARTIFACT_STORE_ONE_ITEM_MAXIMUM_BYTES` is NOT applied to note's document payload (`ColdMutationApplyFactory` without bounds, `📬️paged-one-item/❄️cold-apply/🦀️.rs:160` declares it as the footprint and compares nothing).
5. Behind these, unverified because nothing large gets past (1): canonical edit 16 MiB (`🧵️canonical-edit/🦀️.rs:46`; a replace or delete holds the old picture too); document backbone payload 256 KiB per operation (`📡️replication/.../🔗️causal/🦀️.rs:139,145`, `🔗️backbone/📤️atomic-actor-send.rs:48`), which applies when a backbone is attached. Pictures are stored inline as data URLs, not paged.

Staged: row bounds in the four leaf schemas; ungroup's inverse is create group + one `delete-blocks` (2 rows; `mut-family-5` gains a dependency on `delete-blocks`); command envelope = framework ceiling (photo up to about 6 MB; `INK_IMPORT_MAX_BYTES` still says 8 MB); 32,768 selection units; envelope test with fixture; `load_document_json_replaces_document` and the `reset_document_effect` docstring corrected. No other note test expects `LoadDocument` from `loadDocumentJson`.

## Announced-operation guard (staged `scratchpad/guard/`, not compiled)
- Cause (code reading): note publishes before announcing; `flush_outbound` had already drained its queue when `push_actor_backbone_outbound` refused (over 256 KiB, or queue full), so the operation was lost. `replace_pending_report_retained` and the two report takes also discarded anything still queued.
- Fix: unsent batches are requeued (full queue is backpressure, retried at the next flush or pump) and survive report replacement; an edit whose envelope (or summed operation ids, for its undo) exceeds 256 KiB − 1 KiB is refused before it applies (`mutation.too-large`); note splits large `delete-blocks` at 128 KiB; notice text says the change was not made.
- Cost: one extra envelope encode per published row plus one op encode per mutation; not measured.
- Open: a refusal raised during member publication reached the browser as `actor.poll.failed` with the raw message, not as the localized notice, and looks terminal (`verify/arrange`). The early per-mutation check takes the designed refusal route, but it only sees the forward payload; grouping or ungrouping enough blocks to pass 256 KiB still ends on the late path.

## Refusals that kill the editor (25 Dec; staged `refusal-ts/` and `refusal/`, nothing compiled or run)
- Dead place: the browser shim marks a guest turn that fails with tag `semantic` terminal (`🌉️component-bridge-source/🟦️.ts`, `terminalPollErrors.add`); the shard worker sets `terminalPoll` (`🧵️shard-worker-source/📨️message-handler/🟦️.ts:266`) and throws `actor-poll.terminal` on every later turn (lines 118, 224). Nothing recreated the actor.
- Routes into it: any `Err` leaving the guest turn: command-wire production (`op-binary`, `command wire exceeds its declared maximum`), publication refusals (`VcsError` in `publish_mounted_typed_operation_unit`: TooLarge, HistoryFull, HistoryReplaying, TransactionOpen, UnknownTransaction, UnitSpansDocuments, Rejected, MutationApply), and the checks before admission, including the guard's early check (it was on this route too).
- Designed non-terminal route: `terminal_fault` plus cancelled lease (as `cancel_stale_publication` does), which ends the operation with a fault page the shell tells as a notice.
- `refusal/` (Rust, after guard and limits): publication refusals and the pre-admission checks take that route; identifier bound (64 per row) checked early; test `a_late_refusal_drops_the_edit_and_the_note_stays_usable`.
- `refusal-ts/` (TypeScript, can land first): a terminal actor is disposed and handed to the existing lost-instance recovery (`handlePluginShardLost`), which reopens the primary editor from the stored document; en/de notice. Spawned secondary editors are not reopened by that listener.
- Not done: command-wire refusals are still terminal in the guest (now followed by the reopen); the shell knows only the framework's 8 MiB ceiling, not a tool's declared `max_raw_wire_bytes` (not in the manifest). After limits, note declares that ceiling.

## After the recovery fix (25 Dec)
- Tests: shard-client command-ingress pages 10/10; plugin-runtime suite 154/161 (the 7 failures are job-driving and one dispatch test, none in shard loss or boot; not traced); terminal-actor transport test 2/2 (bun); reopening test 3/3 (staged).
- Type check found one real error in the live fix (`activations.dispose` is not on the role; runtime works). Fix staged in `refusal-ts-tests/` with the tests, the extracted `reopenLostEditorV1` and a truer notice text. 40 other errors in that program are outside these files.
- Lost at reopening: what had not left the actor. The guest hands its backbone messages to the host only in the effects of a turn that succeeds (`plugin_drain_document_backbones`, `🌀️poll-kernel-turn/🦀️.rs:132`), so operations still queued, or published in the failing turn itself, are gone with the actor; also actor-only state such as the selection. Typically the change that was just being made; no host-side salvage exists. Hence "check your most recent changes".
- Many blocks (limit 261,120 / 64 = 4,080 operations per edit; code reading): move by drag and nudge are one `drag-blocks`, fine. Delete (canvas and command), duplicate (canvas and command), paste or load of more than 4,080 blocks, hit it; per-block property changes (lock, hide, align) presumably too, not checked. `many-blocks/` makes canvas delete, command delete and command duplicate few operations. Left: paste, load and canvas duplicate need a `create-blocks` leaf.

## History limit (25 Dec; reader part staged in `history-limit/`, not compiled; shortening not staged)
- Reader: `🗄️document-archive-load/🦀️.rs:48-65`, 16 MiB and 8,192 SPR frames, every frame counted (`📐️format/🔎️verification/🦀️.rs:218`). Edit, undo, redo: 2 frames each (record + new-strings frame); camera, selection: none. About 4,000 edits or about 80 inline 190 KB pictures. The writer enforces neither.
- The archive's `parent_pack` is the genesis snapshot (`print_document_pack`), so opening without history loses content.
- Staged: 131,072 frames (about 65,000 edits), 64 MiB (about 340 pictures); identity scan handles many prior records per step instead of one.
- Writer rule: header 32 bytes, then frames `LEB128 length L | L body bytes | 8 trailer bytes`; count frames; refuse or warn above the reader's current numbers until the change lands.
- Cost estimate, unmeasured: the identity scan is quadratic, about 32 million comparisons at 8,000 edits (under a second) and 1.25 billion at 50,000 (tens of seconds), before replaying the operations. Memory per record unmeasured.
- Shortening plan: reserved verb answering `Effect::LoadDocument { pack: current snapshot, spr: empty_document_spr }` (the catalogue-example route does this), called by the shell right after opening above 8,000 edits or 16 MiB; the storage worker writes the new record beside the old one, reads it back, compares, swaps; never after a failed open, never for hub documents. Also raise `DOCUMENT_BACKBONE_HELD_BOUNDS.document` (16 MiB, `🏪️store/👷️worker/⚙️constants/🟦️.ts:7`). Keeping recent edits needs rebasing ids and transitions; not proposed now.

## History shortening: what is staged, the writer contract, what is missing (25 Dec)
Staged in scratchpad `history-limit/`: 64 MiB / 131,072 records from one JSON (`📡️spr/📜️history/🧬️schema/📏️read-limits.json`, Rust test compares); worker held-document bound from the same JSON; a 4 KiB Bloom filter so identity checks skip the scan (near-linear up to about 16,000 edits, not for 65,000); `👷️worker/📏️history-shortening` (frame count, threshold, read → baseline → stage → read back → compare → swap over a port; 6 bun tests).

Contract for the writer (`👷️worker/📁️folder`), all per document key, one in flight:
1. `read()` -> `{pack, spr, generation}` or none. `generation` is a number stored with the record, raised by every write.
2. `discard()` removes a side record; called first, so a crash leftover is harmless.
3. `baseline(stored)` -> the guest's `{pack: current content, spr: empty history, same document id}`.
4. `stage(next)` writes the side record under its own key (never the live one), `generation = stored.generation + 1`; `staged()` reads it from storage, not from memory.
5. `content(doc)` -> canonical pack bytes of the replayed content (guest), for both records.
6. `swap(expected)` in ONE IndexedDB transaction: live.generation == expected ? live := side, delete side, true : false.
Failures: any throw before `swap` leaves the live record; quota on `stage` -> discard, keep, notice; `mismatch` -> discard and report; `superseded` -> another tab wrote, do nothing.
Lineage (second tab, old copy): every write request carries the generation its tab loaded; the writer refuses any other generation and the tab reloads. Events are never merged into a record of another generation, so the old history cannot come back. Shorten only under an exclusive `navigator.locks` lock for the document; local documents only (no hub binding).

Missing, not staged:
- The guest command. Plan: reserved verb `shortenHistory` whose commit answers `Effect::LoadDocument { pack: snapshot.encode_pack(), spr: empty_document_spr }` through `dispatch_emit` (stamps the identity), as `dispatch_catalogue_example` does (`🧊️reserved-routes/🦀️.rs` ~530). It must be registered beside `recordTutorial` in: `👷️job/🏛️reserved/🦀️.rs` (job macro ordinal 15, factory, route table, reserved predicate), app builder `try_build_definition`, the tool proof JSON, the law inventory. Since the writer contract needs a `{pack, spr}` answer rather than a load effect, a pure codec function `(pack, spr) -> (pack, spr)` beside `genesis`/`printMirror` in the guest codec is the better shape; decide before writing it.
- The shell call: after open and before first input, `needsShortening(spr)` then `shortenStoredHistory`; it belongs where the archive is read for loading (`💽️browser-documents`, editor lane).

## Shortening, core function (staged in `history-limit/`)
`shorten_document_pair(pack, spr, producer) -> (pack, spr)` in `🏪️store/🚪️io/📝️text` with a 5,000-edit law (bin-05). Not exported to the browser. The export needs: `codec.wit` (new func), the actor-input operation (`🎟️actor-input` Rust, schema, fixtures), `🎭️actor/🧬️codec` (TS and schema), `ArtifactCodec`/`ArtifactCodecTableV1` field and its constructors, runtime `ops/📄️document`, both export halves in `📣️macros/⚛️wp4-reactor`, the browser bridge `codecExports`. Replay path: history parse and ownership fold are map-based; `EditReplay` cost per edit not audited. Opening estimate at 16,000 edits, unmeasured: 1 to 3 s.

## History read caps the writer does not know (2026-12-25, by reading, not built)

Reader of a document archive (`🗄️document-archive-load`): 64 MiB, 131,072 records and fields, text 1 MiB, binary 64 MiB, origin JSON 1 MiB / 65,536 items / depth 64, cumulative decode allocation 128 MiB.
Writer (`ProtocolLimits`): 64 GiB file, 256 M records. No writer path refuses at the reader's bounds except the 256 KiB per-publication guard and, in the browser, the worker's 64 MiB held bound.

Writable but not readable:
1. A long history over 64 MiB or over 131,072 frames (about 65,000 edits, or about 50,000 at 1.3 KiB per edit). Real for note.
2. Possibly: a history under 64 MiB whose decode allocates more than 128 MiB cumulatively (many small records). Not measured.
3. Member stores (`SEMIO_MEMBER_HISTORY_LIMITS`: 8,192 records, 128 fields, 1 MiB frame; same numbers in `space_members!`): about 4,000 edits, an edit or check-in commit naming more than 128 operations, or one edit over 1 MiB. Note declares no member store; semio apps with members are affected.
4. Window config (`📦️typed-pack-load:521`): records 262,144 (not 8,192), fields 128, binary 1 MiB, file = SPR length. Every committed camera change is a new edit that is never compacted (about 2 frames each, so about 130,000 changes). An edit collecting more than 128 ops in one transaction would not load; whether note's pan does that is not verified.
5. Tool-run `history` limits (`🎟️limits:27`): no reader of the field was found; the ledger is not persisted with the document.
Not reachable for note: text 1 MiB (operations are binary; only ids, timestamps, lane, verb, line, message and checkpoint texts are text), origin JSON (tiny), dictionary entries (about 1 per edit, capped by records), supersede payload 256 KiB (checked by the writer's validate).

## General law

`📡️spr/🧪️tests/⚖️protocol-laws/🎲️seeded-generators` already builds seeded `HistoryLog`s (SplitMix64) for round-trip laws, but through the unbounded decoder. Extension: in `🗄️document-archive-load`, encode generated logs and drive `document_archive_history_decoder` over the bytes, with profiles at each bound (frames, fields, text, allocation). The law "whatever the store publishes, the archive opens" needs the writer to refuse at the same `📏️read-limits.json` numbers, as `refuse_unannounceable_edit` does for 256 KiB.

### Decode allocation per history byte (estimate from struct sizes and growth, not measured)

Edits sit in pages; per edit the decoder allocates a `HistoryEdit` (about 300 B), `Vec`s of `OpPayload` (48 B) and `HistoryOpMeta` (about 360 B per operation, capacity doubles), and every identifier as its own string (a 2 to 3 byte dictionary reference becomes 20 to 45 B).
About 2 bytes per history byte for edits with large operations, about 4 for small one-operation edits, about 8 for edits with many small operations.
Against the 128 MiB cumulative ceiling: op-dense histories fail from about 16 MiB, not 64 MiB; small-edit histories reach the 131,072-frame cap first; large-operation histories are borderline at 64 MiB.
Member stores have an 8 MiB ceiling, so about 1 to 4 MiB of history.

### Round 2 set

`scratchpad/round2/set` (25 files, `apply.py --apply`, coordinator only, README there). Not compiled.

## Reopen cost per history byte (2026-12-25, by reading)

Route: ingress pages (`📦️archive/🛬️ingress/🦀️.rs:200-235`: page push per byte, SHA-256) -> admission (`🗄️document-archive-load:651-700`: lengths and members only, no History decode) -> `DecodeParent` once (`🦠️envelope/…/🪜️maintenance-ladder:251-285`): framing verification (`🛬️decode/🗂️file/📚️frames`, `📐️format/🔎️verification:117-183`: per byte `byte_at` through `dyn`, one-byte BLAKE3 and CRC updates), then one record field per step (`🧾️operation`, `🧵️edit`, about 6 steps a field, copies up to 4 KiB; identity check one character and one earlier record per step) -> hydration (op decode, apply) -> revision digest per edit (`📒️ledger:175-190`: value tree, JSON text, SHA-256).
One step is one maintenance unit: `advance_covering_lifecycle` (`🏇️mounted-owner:206`) runs ONE unit, and each costs a job step plus about five pump events and several clock reads (`🔁️cleanup-turns:110-140`); a turn runs at most 32 pumps (`🔄️turn/🪜️entry-lifecycle-and-retirement:125`) inside 2 ms and 8 ms slices.
The linear passes add up to a few microseconds a byte at most, so they do not explain 60 to 80; the profile (`verify/reload-12p-0t`) has 32 s in unnamed wasm, 6.6 s in the component glue and 1.8 s in the clock import.

Candidates: (1) batch ladder units inside one maintenance job step until its slice ends, as `advance_close_batch` (`🏇️mounted-owner:242`) does for close; (2) fewer steps in the decoder (whole identity per step is in the round 2 set, earlier-record scan by the Bloom filter; a field in one step when it fits the grant is open); (3) verify framing over slices instead of one byte at a time.

## Larger load steps (2026-12-25)

Stage A (in `scratchpad/round2/set`, not compiled): the envelope maintenance ladder's `DecodeParent` arm calls `decoder.step` repeatedly within its granted loan; clock and Cancel every 4 steps. `scratchpad/round2/hydrate-loop` does the same for `HydrateParent` and can be left out.

Stage B (after the release, not written):
- One action per call is the shape of `RetainedHistoryDecode::step` (`📡️spr/📜️history/🦀️.rs`): it enters the native decode control, funds one `RetainedHistorySourceDecode::step`, takes its receipt (the child is `Blocked` while a receipt is held) and returns. Loop inside the funded scope, draining receipts into one, and settle once.
- In `🛬️decode/🧵️edit` a field takes about 6 steps (admit, allocate, copy, ready, take, drop); do a field in one step when it fits the grant.
- Framing verification takes one `byte_at` and one one-byte hash update per byte; feed slices.
- `document_archive_target` scans 64 slots from a cursor that has just passed the live one; keep the live slot's index.
- Missing law: same result when cut at 1 item, 64 KiB and everything.

## Strings above the release share (524,288 B) under retirement (2026-12-25, by reading)

`Bytes` (`♻️retirement/🦀️.rs:336-360`) frees a `String`/`Vec<u8>` in one step quoting its capacity; a smaller release grant answers `BudgetExhausted` every turn.

- Not retired, only dropped: export text and effects (`take_typed_operation_effect`, close ladder `drop(effect)`), PNG/PDF bytes and scene of `NoteExportWork`; its base64 output goes in chunks. Archive pack and SPR are paged.
- Command owners (retired): `importContent` / `loadDocumentJson` arguments reassembled from a staged import can exceed the share (`NOTE_IMPORT_MAX_BYTES` is 8 MiB, the command wire 524,288). This is the hang PDF found, and it applies to note. With the round 2 set the refusal is settled but `retire_refused_dispatch` would then wait for ever on the same owner (no worse than before). Test in a browser: File, Import of a 600 KB picture.
- Snapshot and mutation asset strings: only reach the store through a command, so stay below the wire cap.
- Scene `documentJson`: paged or refused by `fits_inline`; UI values retire page by page (not traced further).

Cure in the retirement itself: not staged. Quoting or reporting less than the capacity breaks the accounting law that releases equal allocations (`♻️retirement/🧪️tests/🔬️unit:746-757`, 2 MiB); shrinking in parts reallocates, copies and counts as births. Smaller options: check the argument size before the command is born, so no oversize owner exists (preferred; the refusal is already typed); or let the one retiring step cover an indivisible block up to the turn's release stock (1 MiB only).

### Cure in the round 2 set: one turn releases up to 16 MiB

`INTERACTIVE_COMPONENT.maximum_release_bytes` 16,777,216; `turn_release_share` is now capped at 524,288, so ingress parse limits, the command-ingress schema, the host cap and `NOTE_RETAINED_RAW_BYTES` are unchanged. Not covered: a single string above 16 MiB (a staged import may carry 24 MiB of data URL), and a host turn grant below the string. Argument check before birth remains the guard for both, next round.
A refused `Bytes` step records no work (the grant check precedes `record_retirement_work`); the rising counter is counted elsewhere and was not located.

## Follow-ups noted by the coordinator (after the release round)
- Host grant (🎭️actor/🎟️retained-turn/🟦️.ts:98) is a stock per operation, 64 MiB release, drawn down by receipts: law for "stock left smaller than one release step, above the low-water mark" (today only the starvation rule helps).
- Host depth 64 against 4,096 in the mounted policy: the smaller one applies; check deeply nested data.
- Size check of assembled staged-import arguments (up to 24 MiB) before a command is created.
- What raises the work counter during PDF's endless 1 MB attachment is unexplained.

## Paged archive load without a paged Pack receiver (2026-12-25)

- Cause: `🪜️maintenance-ladder` HydrateParent called `PagedArchiveParent::advance` for every paged load; `📥️paged-parent.rs` then
  asks `paged_snapshot_birth_demand()`, which only CAD declares, so every other app faulted once the History or Pack was paged.
- Cure (staged in scratchpad `round2/set`, not applied, not compiled): the receiver is used only when the snapshot declares
  it; otherwise `RetainedPersistedDocumentHydration::from_pack` takes the Pack, inline or paged. Its ScanPack reads pages in
  steps and DecodePack calls `decode_pack_from_source`, which every representation must implement.
- No assembly buffer and no 16 MiB refusal were added. Representations that need one buffer assemble it inside the codec.
  DecodePack is still one step for the whole Pack, as on the contiguous route.
- Law: plugin-test part-4 `an_app_without_a_paged_receiver_loads_large_histories_and_large_packs`.

## Reload cost per edit after admission (2026-12-25, by reading, not measured)

- HydrateParent is about 6 to 8 steps per edit (covered by `hydrate-loop`). The rest of the measured ~70 receipts per edit
  is the replay initializer of the store replacement, which `hydrate-loop` does not touch.
- `ArtifactStoreReplayInitializer::turn` yields after every unit; each yield is a job outcome, and `drive_initializer`
  needs a hand-back, a resume and a pump for it: about three host turns per unit.
- Retiring the replaced snapshot is one unit per step (`settle`), so receipts per edit grow with the document.
- Staged in `round2/set`: `run_ahead` on the initializer authority, called by the plugin job before `step`, with a law.
- `run_ahead` stops quietly once half of the issued loan or fuel is spent or the next quoted floor no longer fits, so a unit never meets a loan the units before it used up (read, not run).

## Replay work per edit (2026-12-25, read, not run)

- The item-wise retirement of the replaced state in `adopt_native_next` is the walk over the document per operation.
  Staged: the cold producer's replaced state is dropped whole; the one clone per operation stays.
- No state digest is stored in the history (`Change`, `Checkpoint` carry ids, edit ids, times, pins; revision digests come
  from the edit ledger), so a load never checks the replayed state against anything except the genesis Pack.
- Live edits (`ArtifactStoreOneItem`) still clone and retire item by item.

## A refused operation in the middle of a replay (2026-12-25, read, not run)

Record and continue, unchanged by the staged replay change; no test added and no change of semantics.

- `cold-apply/🦀️.rs:567,579` returns `SemanticEditStep::Refused` (diff not admitted, or apply failed on the replay's clone).
- `replay/🎮️operation/🧬️native/🦀️.rs:156` marks it refused with an empty inverse; `Stage::Share` publishes no next state.
- `replay/🎮️operation/🌱️derived/🦀️.rs` (mode `HistoryPrefix`) retires the messages, so
  `initialization/replay/🧬️native/🦀️.rs` sees no unsettled field, takes no next state, adopts nothing: the current
  state stays and the next operation runs.
- The messages the replay computed are discarded. I did not check where a message shown after a reload comes from.
- The live path refuses before recording (`cold-apply/🦀️.rs:236`), so such an operation only reaches a history through
  concurrent edits merged from others or a rewritten (superseded or withdrawn) earlier input.
