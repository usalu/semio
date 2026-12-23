# Headless editing speed of the semio MCP gateway (note editor, 2026-12-23)

Measured with `perf-note.mjs` against `.cache/native-mcp/gateway-live` (`live-gateway.sh`) and the real `note` component, on an M4 that was also running builds (load average up to 20, so wall times vary by a factor of about 2; guest instruction counts do not vary).

## Numbers

| call | before | after |
|---|---|---|
| artifact_create | 2.2 to 3.7 s | 1.8 to 3.7 s |
| artifact_state, first read | 44 to 56 s | 29 to 53 s |
| artifact_state, later read | 1.6 to 1.8 s | 0.8 to 1.2 s |
| action_prepare `addBlock` | never settled (BUDGET_EXCEEDED after 60 s, instance discarded) | 5.3 to 5.6 s |
| action_invoke | not reachable | 2.3 s |
| history_get | 30 s after a failed edit, 0.9 s on a kept session | 1.3 s |
| archive load inside the first read | 31.5 s, 2.2e9 guest instructions | 12.9 s (idle machine), about 0.6e9 |
| guest instructions per turn while a command is pending | 52e6 | about 4e6 to 6e6 |

The "after" edit numbers are from one run (`perf/g1`), with temporary probes still in the guest and trace output on.

## Causes and fixes

1. The preview never settled. A live-cleanup job session can answer an old checkpoint without running the maintenance ladder; its `progress` field kept the last value, so every pump counted as "moved stock" and ran 160 empty events. From the 8th turn of a pending command the reactor repeats the pump up to 32 times a turn, which cost 52e6 instructions a turn while the command got one step.
   - The pump now consumes `progress` and `contended` once (`🔁️cleanup-turns`).
   - A turn repeats the pump only while the last step moved stock (`runtime_live_cleanup_repeats`), so a unit that quotes work it cannot do costs one step.
   - `plugin_live_cleanup_has_work` asks whether a maintenance unit quotes work, not whether the app is settled.
   - An idle pump (no job in flight, settled app) creates no job session.
2. The interpreter ran at opt-level 1 in the gateway used for live runs. `live-gateway.sh` now applies the per-package opt-level 3 list of the repository's prototype profile. Load time fell from 31.5 s to 17 s before the guest fixes.
3. Every guest load and store of the interpreter called `memmove` (about 20 % of the burst loop). It now uses fixed-width copies. In the gateway that produced the "after" numbers only if it was built after this change: not measured on its own.
4. Three gateway workspace tests failed with "cleanup items exceed operation currency": the test driver policy was smaller than the shipped operation policy. The long tests also passed guest instance 0.

## Where the first read still goes (not fixed)

- About 850e6 of 1.4e9 guest instructions are one turn: the guest decodes the document-backbone bind `Event::Message`, a payload of about 130 bytes sent as a JSON array (170 nodes), in 14 300 input steps, about n²/2. The retained JSON event decoding is quadratic in array length; command pages use the binary path and do not pay it. This is evidence from the host's step counters and the guest profile; the line that makes it quadratic is not identified. It sits in the framework's value-native receiving and needs a plugin rebuild.
- About 0.5e9 are the archive load itself (retained-job ladder, about 0.3e6 instructions per load unit, most of it return-budget accounting).
- Host time: about 19 000 poll-session drive steps per turn at tens of microseconds each, opening a 22 MB prepared actor image, and an unexplained pause of several seconds after the first `ReadState` chunk. All host-side.
- Targets (first read under 2 s, actions under 1 s) are not reached. Reaching them needs: linear event decoding, a far cheaper host drive step (batching scalar-progress acknowledgements), a much cheaper guest ledger, and possibly a warm opened instance per plugin in the gateway. The last one was not examined in detail.

## Later findings

- Backbone bind `Event::Message`: there is no binary path to route it through. The whole poll request is one JSON document and command pages are number arrays in it too (`🖥️host/🔁️poll/📥️events`); pages are cheap because the guest's `FixedCommandPage` has its own linear receiver. The fix is the guest decode, handed to agent `a6caca57115d75e5c` with the step counts.
- Later reads (sample during 25 reads of one kept session, load average 17, about 2 s each): the top CPU item is `memmove` inside the host's retained receiving of the guest's output (`value-native-owned` sequence receiver and `value-native-receiver-protocol` frames), about 4 times the interpreter's burst loop. Host-side, not changed.
- Warm template (one opened instance per plugin): not built. `artifact_create`, which includes the opening, takes about 2 s on an idle machine, so it would save at most that on a first read; the load and the decode above dominate.

## Verification state

- Measured end to end with the real note component: the edit settles; `action_prepare` + `action_invoke` twice, both blocks present (confirmed by the coordinator).
- Oracles: `📏️memory-widths.json` agrees with V8 WebAssembly; the authored-policy law passes under Bun.
- Compiled as non-test code by the gateway and note builds. NOT run: the Rust laws `live_cleanup_scheduling_laws` and `every_memory_access_width_agrees_with_wasmtime_whatever_the_window`, the policy law in `📥️first-response/🦀️.rs`, the changed gateway long tests. Command: `NATIVE_FIRST=1 NATIVE_MEMORY=2600 python3 "$T/test-each.py" perf-law semio-plugin-interpreter-core-laws semio-plugin-runtime-instances`.

## Load bookkeeping in the guest: what a second wave would bring (not changed)

Guest profile of a first read (`perf/g/2`, 3.0e9 instructions before the cleanup fix):
- 71 % run under the live-cleanup pump, 43 % inside the job-session step of one cleanup job. A load is about 1931 units; each pump cycle is 5 events (step, publish, acknowledge, resume, retire) around one unit.
- About 38 % is the SELF time of four functions of the return-budget ledger (return-escrow line 14 and `return-budget`; the other two carry no source location, so their identity is inferred from their callers, 250 to 3000 call sites each).
- Records walked: the maintenance ladder's units 14 (store replacement) and 24 (archive load) per unit; per event one job session, its escrow table and the return-budget snapshot.
- Candidate change: `OriginalReturnBudget::remaining()` builds a `snapshot()` (about 150 bytes, `u128` work, full conservation checks) on each query; `remaining_fuel()` next to it already answers without one. Answering `remaining()` the same way, and doing more than one pump event per job-session admission, are the two levers.
- Why not in the 14:00 wave: it is the accounting every plugin's budget verdicts rest on, the gain is unmeasured (my estimate: a tenth to a quarter of the load's instructions), and its laws could not be run in time.

## Host side, second round

Sample of 25 repeated reads of one session: every read parsed all 75 installed plugin descriptors (`installed_artifact_kinds`, through `history_subject`) and fetched the whole document back from the guest in `read_history` although the folder already holds that pair. Both are fixed: the kinds are kept per compiled catalog (folder workspaces), and a history read folds the persisted pair unless a shell owns the document. The rest of the CPU is the reflective decoding of each guest `TurnResult`, the same machinery as the quadratic decode.

## New gateway (history-gateway.sh, 12:24, with the two host fixes), no tracing, load 12 to 16

`perf-note.mjs … 4 7`: first read 49.5 s, later reads 0.94 to 1.20 s, `action_prepare` 6.9 to 14.3 s, `action_invoke` 2.7 to 5.7 s over 7 edits, `history_get` 1.8 s (before the host fixes, load 8 to 14: later read 1.2 s, prepare 4.6 to 6.6 s, invoke 1.6 to 6.3 s). Wall times at this load cannot show what the fixes gained; they need an idle machine.

## Cost grows with history (soak note, about 50 edits)

- A fresh instance cannot open it: 75 420 load units (empty note 1 931), stopped by the 300 s wall budget at 75 394. Read on a copy of the soak space (`perf-history.mjs`).
- The stored pair has no head snapshot: `print_document_pack` writes the GENESIS pack plus the history (`🏪️store/🚪️io/📝️text/…/🦀️.rs:294`), so the archive load (`🔌️plugin/🗃️document/🗄️document-archive-load`, phase `HydrateParent`, `RetainedPersistedDocumentHydration`) replays every edit. "Decode the current snapshot and keep the history as data" needs a head snapshot in the pair (format change) or a different replay path.
- Units are hydration steps plus decoded items; each takes a whole maintenance pass of one cleanup job, about 1e6 guest instructions, most of it job session and ledger.
- Per edit on a kept instance: every `ReadHistory` answers the full patch (+1.8 KB per edit; once in prepare, twice in invoke) although dispatch wants head edit id and cursor only; `persist_folder_guest` reads the whole pair back (+0.45 KB per edit) and appends it; the bytes come back through the reflective host decode at about 0.15 s per KB. The preview itself grows little (220e6 to 297e6 instructions over 7 edits).

## Append-only saving (live only, parse-checked, not compiled or run)

The folder log has a new record kind 5: the bytes `semio_os_spr::history_tail` appends to the history log of the newest full record. Readers concatenate; no reader needs the history codec to join them (the TS dev-server reader rebuilds only the archive container).

- Appends now: the gateway's document save (`write_snapshot_if_current`) and the folder actor (`append_archive_history`), when schema, pack and members stay and the history only grew. Anything else writes a full record.
- Paged readers (`open_pair_source`, `open_archive_source`, `archive_matches`) first fold appended records into one full record.
- Laws written: torn append at every byte (Rust and TS, fixture `appends.json`); bytes written per edit equal for 10 and 10 000 edits.
- Still writes a whole document: `write` / `write_if_current` (probe documents, codec factory), file bindings with an extension (`FolderTextStorage`), first save and seeding, the TS `appendArchive`, compaction.
- Not reduced: the plugin still prints the whole pair to the gateway, and each save reads and decodes the whole log (CPU grows with the document; written bytes do not).
- No head record is appended yet, so an open replays every appended edit; `history_head_tail` asked of the store agent.
- Build copy: it lacks `folder_record`/`readback` (newer in live), so these edits need a hand port before a check.

## Set 2 = app channel 27 (built by the reliability agent from this list)

A part enters the build copy only after its own green check. All guest halves must be in before the wave of 46.

| part | owner | guest half | gateway half | state |
| --- | --- | --- | --- | --- |
| version 26 → 27 | perf | constants, fixtures | constants | staged (`stage-channel-bump.ts`, `apply-channel-bump.py`), not applied; waits for `targets` CHECK-OK; 9 derived fixtures to recompute by their owners |
| `revision` state part | perf | history-view, plugin-app-impl | artifact-app-frames | in live and copy, check green |
| `targets` state part | gateway agent | interaction, plugin-app-impl | theirs | queued `targets-check.sh` |
| `records` state part, with the `history` digest of `revision` (kernel `history_digest`, fault `document.history-mismatch`) | perf (guest print: store agent) | plugin-app-impl arms; `print_history_records_from`; kernel digest | artifact-app-frames `read_history_since`, persist_folder_guest, channel-port code | live, parse-checked; waits for the store agent's print function; not checked, not in copy |
| head record | store agent | hydration, store | store | queued `head-check.sh` |
| append-only saving | perf | none | folder log record kind 5, actor, TS reader | live; queued `storage-check.sh` after `head-check`; TS law green (5 pass), Rust not compiled |

Records path, after review: a full print replaces the stored log only when it keeps every stored edit and transition, id and body, in order (`keeps_history`; the last edit may grow under its id). Otherwise nothing stored changes, the guest's pair is written to `.semio/recovery/`, the call answers `document.history-mismatch` and the guest is reseeded. The digest is compared before anything is written, so no append exists that a kill could leave unchecked. Guest digest: running FNV per list (`RunningIds`), rebuilt when the held last id left its place (hub retraction, document replacement) and recomputed while a tool transaction is open.

Wired (live, parse-checked): an acknowledged append whose full print carries a current head is followed by `append_history_head` on its own thread; compaction writes a document whose heads outweigh its edits as one record with only the current head, when the history is identical. Set 2 content is closed.

Heads on the records path (live, parse-checked, not compiled): after a save the gateway asks `history_head_due`; a courier thread builds the due head (`ReadState` part `head`, refusal `history.head-moved`) and appends it. No size limit. Expected build time = the document's last measured one, else stored pair bytes × 1 µs/byte (assumed, not measured). It waits for max(200 ms, 10 × expected) without a command; past 32 edits since the last head, for 2 × expected. A closing gateway builds due heads expected within 5 s at once. Any other refusal is remembered for that content.

Worst delay of a command: one head build (one uninterruptible guest call, its whole duration; about 1 s per MB assumed). Under steady traffic at most one such build per 32 edits; after quiet, a build only follows 10 × its expected time without commands. Quiet is gateway-wide, because one lock serialises all commands.

Trap safety: the limit that ends a state read is the command's wall budget, `COMMAND_RESUME_WALL_BUDGET` = 60 s (the instance is discarded; shipped instruction fuel per operation, 5e11, is far beyond it). A build expected above 30 s is never started. While a document is open only builds expected within 2 s run (pairs up to about 2 MB at the assumed rate); longer ones are built on close, where the 5 s close limit applies, so pairs above about 5 MB get none. None starts in a guest with a previewed or prepared action (an abandoned preview therefore holds heads back) or, in the guest, an open tool transaction. Any failure other than `history.head-moved` is treated as a trap: the guest is dropped and reseeded from the stored pair on the next command, and that content is not tried again. Laws: schedule cases only; the law with a really trapping guest (state, history and next edit afterwards) is NOT written.

## Release blocker (B): reopening a stored note (set 1, guest profiler on, machine load 10-20)

| edits | first history_get | load done | load units | guest instructions | turns |
| --- | --- | --- | --- | --- | --- |
| 0 | 24.9 s | 10.4 s | 1,931 | 1.42e9 | 47 |
| 1 | 60.6 s | 42.1 s | 10,650 | 2.96e9 | 185 |
| 2 | 171.8 s | 137 s | 19,971 | 4.75e9 | 358 |

Linear per edit (~9,000 units, ~1.7e9 instructions, ~190k per unit); no restart, no cancel. Not measured natively. Split of the 1-edit load: live cleanup pump ~51 % (job-session step 44 %), input event decoding ~24 %, ladder plus hydration step at most ~12 %. Scripts: `load-series/{run.sh,open.mjs,summary.py,wasm-functions.py}`.
Fix in live (parse-checked, law `hydration-batch.json`): the parent hydration takes steps until yield, cancel, grant end or an 8 ms-scaled slice instead of one step per ladder visit. Effect not measured.

Verbs on a 2-edit note: input event decoding is 48 % (filter) and 56 % (undo) of guest instructions; in undo one input takes 6,714 guest calls (~49k instructions each, 330e6 in all). Cause not yet found: probe build queued.

## Binary byte payloads in the actor input (set 2, live, parse-checked)

`Event::Message.payload` and `Event::Request.payload` carry `#[value(with="semio_framework_value::bytes")]`: the native receiving derive takes them as one base64 text (bulk string receiver, validated without allocation, decoded in place; a number array is refused). The host writes them with `JsonWriteNode::Octets`. Rust types stay `Vec<u8>`; no consumer changes. Laws: `message_payload_turns_do_not_grow_with_its_length` (0, 1, 2, 3, 500, 64 K), array refused, host borrowed-events test against the third-party `base64` crate. Not done: `RequestOutcome` (tuple variants lose the attribute in the enum derive) and the other inbound byte fields.

Files (merge as one unit):
- 🧰️framework/🔨️modules/🎠️kernel/🦀️.rs
- 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🔁️poll/📥️events/🦀️.rs
- 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🔁️poll/📥️events/🧪️tests/🦀️.rs
- 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🔁️poll/📥️events/📦️packages/🦀️rust/Cargo.toml
- 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🎟️context/🌉️call/📥️input/🧪️tests/📏️decode-turns/🦀️.rs
- 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🎟️context/🌉️call/📥️input/🧪️tests/📏️decode-turns/📨️payload.json
