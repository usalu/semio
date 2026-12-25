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

## State at 2026-12-23 23:30 (handover)

### Set 2 against set 1, note
| row | set 1 | set 2 |
|---|---|---|
| load, 0 edits | load 10.4 s, 1,931 units, 1.42e9 instr, 47 turns | 15.4 s (load avg 10), 1,557 units, 912 Mfuel, 51 turns (note-set2-v2, gateway 21:48) |
| load, 1 edit | 42.1 s, 10,650 units, 2.96e9, 185 turns | 35.3 s, 8,161 units, 2,137 Mfuel, 191 turns, largest input 6,189 calls |
| load, 7 edits | no answer in 9 min | gateway 21:48: BUDGET_EXCEEDED after 302 s at 51,175 of 51,184 units (load wall budget); not repeated with the 23:20 gateway |
| history_get after 2 edits | 1.4 s | 1.3 to 1.5 s with gateway 23:20 (was 80 to 100 s: full reload) |
| action_prepare / action_invoke | - / 3.4 s | 5.9 to 10.9 s / 1.4 to 1.9 s (target prepare 3 s: missed) |
| filter / checkpoint / undo | 31.3 / 11.6 / 11.2 s | filter 79.1 s and its job FAILED; checkpoint and undo not measured to their end |

Every "20.0 s ok" reported earlier tonight for filter, checkpoint and undo was a job handle, not a result (`DEFERRABLE_CALL_WAIT`); `measure-verbs-answers.mjs` now follows the job with `job_get`.

Note written by set 2 (6 edits, gateway 21:48): reopen 63.4 s, 25,715 units; it holds a head record (store agent, by reading the file).

Where the time goes (two samples of the 7-edit load, gateway 21:48): 58 % host receiving the turn output, 34 % guest interpreter, 3 % acknowledge; self time 27 % memmove, 27 % interpreter burst.

### .cache/native-mcp/perf-src (host change, not in live, not in the copy)
- `value/decode/outcome/receiving`: `OriginalReceivingPrimary` = progress + one pointer to `OriginalReceivingCauses` (40 B, size assertion); `into_causes()`; move sites adapted in several crates.
- `plugin/host/poll`: while decoding a turn's output one drive step takes receiving steps until value, no change, yield/cancel or 8 ms.
- `actor-input decode-turns`: law `a_receiving_owner_holds_its_causes_behind_one_pointer`.
- Worker check of semio-os-mcp and semio-plugin-actor-input: GREEN. No test or law has run. No measured effect.
- Open laws: check-request `21-perf.json` (actor-input, value). When green: write `🗑️generated/editors/gateway-request/receiving` with the perf-src path; then apply the changed files to the live tree.

### Guest input loop (not in any build)
Live tree holds the corrected `advance_in_turn` and its laws in `plugin/reactor/context/call/input`; the copy holds the old body. Last law run (an earlier version): 15 of 17; red `every_item_grant_...` ("actor input changed its original Source or borrowed wire") and `first_note_input` (1,476 against 2,180 work units, red before the loop too). The newest version (three end cases, step bound) is uncompiled. State for the copy: `loop-slice-apply.py` / `loop-slice-remove.py`. It must pass all actor-input laws before it goes into a plugin build; otherwise take it out of the live tree again.

### Commands
- Loads alone: `sh $T/measure-loads.sh <model manifest> <out name> 0 1 7`
- Whole table: `MEASURE_MODELS=<manifest> sh $T/measure-set.sh built <out name>`
- Verbs to their end: `SCRIPT=measure-verbs-answers.mjs sh $T/jobs-live.sh <out folder> <manifest> <catalog> <gateway> 2`
- Laws of perf-src on a worker: `sh $T/law-perf.sh semio-plugin-actor-input`; check: `sh $T/check-perf.sh`
- Lean comparison: running detached (`lean-verdict.py`, waits for `note-lean ok`, writes `🗑️generated/editors/wave-link-profile`, table in `🗑️generated/measure/lean-verdict/table.txt`). Restart if the process is gone and the file is missing: `nohup python3 $T/lean-verdict.py &`

## Lean against thin LTO, decision of 2026-12-24 00:58 (coordinator)

note, set 2 gateway, guest fuel in M: load 0 edits 908.3 → 969.6 (+6.7 %), 1 edit 2130.6 → 2248.3 (+5.5 %); 7 edits fail with both. The agreed limit was 5 %, so lean misses it. Decided for lean all the same, for tonight's build only: the guest is about a third of the load time (about 2 % in total), the links take 35 s and 2.3 GB instead of 257 to 668 s and 4.5 to 6 GB, and one set of shared units suffices. To be decided again for the release. action_prepare and undo were not compared (the run was ended).

## 2026-12-24 02:40: why norm-eurocode cannot print an empty document

- Sweep (`🗑️generated/G/live-only`, gateway set2-succession): en1990 and en1991 `artifact_state` / `validate` end in BUDGET_EXCEEDED after 150 s (codec budget); the binary snapshot of the same document takes 0.8 to 1 s. note's `document-json` of an empty document takes 9.5 s.
- Two 10 s samples of the gateway during the en1990 print: the codec runs on the step interpreter `CoreInstance::execute_machine` (35 to 39 % self), which re-reads every instruction's immediates from the module bytes each time it executes it (`Decoder::u64` 11 to 13 %, `signed` 2 %), allocates and frees while executing (about 9 %) and checks value types (2 to 3 %). The actor's turns run on the pre-decoded `original_invocation::burst` core instead.
- Path: `interpreter/runtime/owned-runtime` `codec_call` / `codec_call_authored` -> `begin_owned_operation` / `resume_owned_operation_*` -> `CoreInstance::step`. It is HOST code: every codec operation of every plugin takes it (print-mirror, genesis, apply-ops, replay, pack-schema-hash).
- Root correction: run codec operations on the pre-decoded core (one interpreter for both). Not written: it changes the interpreter's operation resume and budget observation, needs its laws (same outputs, same fuel, cancellation), and is a gateway turn, not a second plugin build. The speed ratio is not measured; do not quote one.
- Not answered: whether the norm guests also do more work than they need (standards tables per print). `SEMIO_GUEST_PROFILE` does not sample the step interpreter (the four histograms of the run are the actor's create turns), and no fuel figure of the codec call is printed. Next measurement: print the codec call's fuel for note and en1990.
- Commands: `node $T/profile-state.mjs <out> <gateway> <catalog> <manifest> 's.norm-eurocode.en1990@1/*#editor'`, then `sample <gateway pid> 10` during `artifact_state`.

## 2026-12-24 02:45: codec operations on the burst (`.cache/native-mcp/codec-src`)

- Change: `step_bursting` (interpreter-instance) runs `burst::run` in front of `CoreInstance::step`, one single instruction for what the burst leaves; `OwnedSemioInstance::core_mut`; the codec resume loop (`interpreter/runtime/owned-runtime`, print, genesis, apply-ops, replay, describe) calls it. Cancellation is checked per resume call as before.
- Law: `step_bursting_matches_single_steps_exactly` (burst fixtures; values, fuel, memory at 1, 2, 3, 7, 64, unlimited fuel per call).
- Script: `codec-burst-apply.py --check [--to <root>]` (anchors hold on live and gateway-src; not applied there).
- State: not yet compiled or run. Fleet worker refused (content store full). Running locally: log `🗑️generated/measure/codec-laws.log`; queued too as `check-later/00b-codec-burst.json`.
- Next: both interpreter crates green, then the combined gateway build; measure `artifact_state` of an empty note (9.5 s before) and en1990 (> 150 s before).

## 2026-12-24 04:45: codec-burst verification

- Green with the change: interpreter-instance 15/15 (incl. `step_bursting_matches_single_steps_exactly`); interpreter-runtime 21 green, 3 red that are red without the change too.
- NOT RUN (open, not waived): `a_call_waiting_for_another_calls_assembly_relays_its_fuel_…`, `a_trapped_owned_instance_refuses_every_later_turn`, `codec_calls_answer_from_the_assembled_origin_…`, `descriptor_codec_probe_reuses_private_assembled_actor`. Reason: the memory warden cancelled the rustc of their test component (`semio-plugin-host-test-component`, wasm32-wasip2) while the machine was at 15.7 of 16 GB. Turn: `NATIVE_MEMORY=3700`, nothing else running; then `sh $T/codec-open-tests.sh` (direct test program).
- Instead, on gateway `final-trace` (from final-src, holds codec-burst): old/new gateway comparison of codec answers, good and bad cases, then times.

## 2026-12-24 07:00: what the drive steps of one turn are (note, load of 1 edit, `measure/final/open1/server.log`, `stage-profile` lines; 196 turns, 4,482 steps each)

| steps per turn | what | guest fuel |
|---|---|---|
| 2,402 (54 %) | stage 0: acknowledge the previous step (two per advance) | none |
| 818 (18 %) | stage 4, phase Poll: a slice of the guest's poll, about 9,400 instructions each | 1,515 M in total |
| 705 (16 %) | stage 10: applying the bootstrap history (guest relay currencies) | none |
| 228 (5 %) | stage 4, phase Encode | none |
| 80 (2 %) | stage 4, phase Input: a slice of the guest decoding the input | 428 M |
| ~250 | stage 29, closing phases (RetireCapture, CloseDecoder, Deliver) and others | 190 M (CloseOutput) |

Per poll the data is small (input about 490 bytes; output without patches). About three quarters of the steps run no guest instruction. Not yet known: why a guest slice ends after about 9,400 instructions (policy `turnExecutionFuel` is 1,000,000), and the host time per kind of step.

## 2026-12-24 07:20: 7-edit load on gateway-final-trace-2 (digest note), two 10 s samples

142.7 s, 36,210 units, 1,286 turns (110 ms each), 4,377 drive steps per turn. The serving thread computes all the time (no waiting).

| share | what | per turn |
|---|---|---|
| 53 % | guest VM: 9.2 M instructions (poll 7.5 M in 827 slices, close of the output 1.0 M, input 0.67 M) | about 58 ms |
| 35 % | host receiving the turn's output, a few KB, into values | about 39 ms |
| 3.5 % | ledger / issued history commits | |
| 2.3 % | acknowledgments (2,343 of the 4,377 steps) | |
| 2 % | wake driver dispatch; bootstrap apply and other: under 1 % each | |

- memmove fell from 27 % to 2 to 3 % (the small refusal type).
- Step counts are not time: acknowledgments and bootstrap apply are 70 % of the steps and about 3 % of the time.
- Inside receiving: the recursive demand quotes (`SharedFrame::demands`, `binding_demand`, `NativeReceiver::demands`) are 37 % inclusive, `has_no_retained_custody`, `validate_work`, `OriginalReceivingPrimary::is_empty` 3.5 to 5 % each.
- Commands: `sh $T/sample-load.sh 7 <gateway> <models> <catalog> <name> 30 40`, then `cat.py` (session scratchpad).

## 2026-12-24 07:45: turn length of a load, and the receiver left as it is

- A load turn ends by the count `LIVE_CLEANUP_PRESSURE_STEPS_PER_TURN` = 32 (guest, reactor entry); measured 28 units per turn. `turn-length/apply.py` (step in `final-source.sh`): a loading turn pumps until 250 ms of a fresh clock, yield, cancel or 512 pumps; others keep 32. Host limits: lifecycle ceiling 5 s, turn wall budget 2 s; 250 ms plus one pump stays inside both on a machine 5 times slower. Expected on 7 edits: per-turn share (about 45 %) under 10 %. Laws in `quiet-slice-turn` (rows `cleanupPumps`, `loadSlice`); compile and run queued: `🗑️generated/measure/turn-laws.log` (clone `turn-src`).
- Not done on purpose: quoting once per level in the receiver (10 to 13 % of a load today). It needs state or a trait change across some fifteen receiver kinds under exact accounting, and receiving is paid per turn: with longer turns it is a few percent of a load. Decide after measuring with the longer turns.

## Live list (coordinator 2026-12-24: nothing into the live source tree until the final merge)

- `codec-burst-apply.py` (default root is the live tree): apply to `gateway-src` only for now (`--to`), once `check-later/02-codec-deadline.json` is green.
- `turn-length/apply.py --root <live>`: at the final merge.
- Already in the live tree from before the rule, to decide at the merge: the guest input loop (`plugin/reactor/context/call/input/🦀️.rs` and its laws in `decode-turns`), not law-green as a whole and in no build.

2026-12-24: turn-length laws green (7 of 7 `quiet_slice`, `measure/turn-laws.log`), applied to `final-src`, step in `final-source.sh`; goes with the next note build. Effect unmeasured until then (measure: 7-edit load, units per turn, against 28).

## 2026-12-24: the 23-node / 321-byte event (by reading `.cache/native-mcp/live-next`, no build, no run)

- Event: `Event::Message { source: Shell }` carrying `DocumentBackboneBindingCommandV1::Bind`. The gateway sends it from `ensure_document_backbone`, called right after `load_session_document` in `🌉️mcp/🏠️workspace/🔀️routing-and-shell-routed`. Its turn ends `Idle` with one effect (the binding receipt), as logged.
- Cost (trace2/open0): 377 M instructions in the Input phase in 6,500 host steps, 3.0 s between the turn records (seq 29 to 30). A command input of 907 bytes costs 0.5 M.
- Why: the input owner has linear receivers for empty, wake, command-page, ordinary-open and lifecycle-ack Polls, none for a message Poll. A message goes to the generic retained JSON receiving (`OriginalJsonOutputSource<ActorInput>`). This happens at admission because the event is the input itself, not because anything is computed eagerly. The binding handling runs later, in the Poll phase.
- Document: independent for the bind (instance and actor label). The same path carries every inbound backbone batch (`receive_document_backbone`), so its cost there grows with the size of the remote edits. Whether it is linear or worse in bytes is not established.
- Correction: `message-poll/apply.py` (`--root`, `--check`; dry run passes on live-next, not applied, not compiled, no law run). A receiver for the canonical one-message Poll that validates and decodes the base64 text in bounded spans. Every other shape stays with the generic decoder. Laws: an independently encoded fixture (Python base64), and admission of a 16 KB wire in work linear in its bytes with the generic decoder unused, plus cancellation half way with balanced receipts.
- Expected: the bind turn from about 3 s to the normal few-step turn, once per document open. Not measured.
- Not covered: other events on the generic path (`UiIntent`, `PatchAck`, completions) keep the same per-byte cost. Its cause inside the generic receiving is not identified.

## 2026-12-24 11:21: the two heavy turns with names (note `batch`, 0 edits, gateway-final-trace-2, one run)

history_get 11.1 s; 14 turns; 757.8 M guest instructions (load average 4 to 5). Data: `🗑️generated/measure/batch-heavy` (server.log, names.txt from `load-series/names.py`).

| turn | guest instructions | phase | where |
| --- | --- | --- | --- |
| the 23-node / 321-byte bind | 372.7 M (49 % of the open) | input 369.6 M, 6,170 host steps | generic typed receiving: record machine 84 % inclusive, enum machine 74 %, field planning (`plan_field_stage`) 44 %; self `memcmp` 8.6 %, `NativeReceivingEffect::has_no_retained_custody` 8.4 % |
| the turn where the load turns Ready | 157.4 M | poll 155.9 M | `drive_turn_retirement` → `inst_cleanup_turns` → live cleanup pumps → the editor's close-maintenance ladder (76 % of the window that covers this turn); self `retained_grant_at`, `fuel_remaining`, ladder rungs |

The histogram windows are 200 M intervals, not turns: the per-turn split above is read from the turn's phase counters, and the windows only name the functions.

## 2026-12-24 11:23: agent calls on an open note (`batch`, 7 edits, gateway-final-trace-2, one run, load average about 5)

`node measure-interactions.mjs`; data in `🗑️generated/measure/interactions/run`.

| call | wall | guest turns | host drive steps | guest instructions |
| --- | --- | --- | --- | --- |
| open (first history_get) | 49.0 s | 121 | 3,175,341 | 5,212 M |
| history_get again | 0.38 s | 4 | 11,191 | 34 M |
| artifact_state (3 calls) | 5.3 / 1.65 / 2.3 s | 11 | 31,200 | 66 M |
| artifact_state after an action | 2.1 / 2.6 s | 11 | 35,100 to 40,300 | 119 / 205 M |
| action_prepare | 2.7 / 2.8 s | 43, of which 41 wake polls | 111,000 | 250 M |
| action_invoke | 1.0 / 0.6 s | 6 | 57,000 | 97 / 41 M |
| ui_state | 0.04 s | 0 | 0 | 0 |

- Against the targets (reads and actions well under 1 s): only history_get, action_invoke 2 and ui_state meet them.
- The generic receiving is not in these calls: their inputs are wake and command-page polls, which have linear receivers (input phase 2 to 22 M per call).
- action_prepare: 41 turns that each answer one wake and do about 6 M instructions. A turn ends long before its time slice; turn-length lets only a loading turn run on.
- artifact_state: 11 turns, about 2,800 host drive steps per turn for 6 M guest instructions, nearly all of them acknowledgement and bootstrap stages (s0, s4, s10). Guest execution is by estimate 0.4 to 0.6 s of the 1.65 s; the split of the rest is not sampled.

## The plugin build's gain, measured in one run

`sh measure-gain.sh <model manifest of the note built from live-next> <gateway> <catalog>` writes `🗑️generated/measure/gain/table.md`. Before (note `batch`, gateway-final-trace-2, 2026-12-24 11:12, load 2 to 4):

| edits | load units | seconds in the load | history_get |
| --- | --- | --- | --- |
| 0 | 1,110 | 3.5 | 8.5 s |
| 1 | 1,911 | 5.4 | 10.2 s |
| 7 | 9,007 | 34.2 | 39.0 s |
| 32 | 76,257 | 349.6 | 355 s |

To compare the plugin alone, run it with the same gateway if that one still speaks the new note's protocol; if the gateway has to be the one built from `live-next`, the difference is of both builds and the table says so.
