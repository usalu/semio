# 🧯️ Plugin runtime failures of round 54 (state 2026-12-23, about 06:25)

> **NEXT STEP (03:07, Dec 24):** the fold law is green (`00-fold`, 2 passed). Build the next gateway from `gateway-src` (fold v2), then `succession-proof.mjs <out> <gateway> 32 15` (set 2 note and catalog): both undos must succeed. Opening the `proof-120` workspace cold is no usable reproduction: the load of a 32-edit note needs 323,767 units and hits the 1800 s wall budget (store side).


## Batch 2 requeued by the coordinator (before the plugin wave)

Entry 1040 was ended (exit 143, nothing applied). `runtime-batch2/batch2.sh` is queued again with `NATIVE_NEXT=3` (pid 65777), after the gateway build and tests. The script now also:
- checks `semio-hub-trusted-catalog` (hub workspace) after the test build, and leaves the size changes out if `native-query.rs` breaks (`hub2.log`);
- prints `SIZE CHANGES LEFT OUT`, `EXCHANGE GUARD LEFT OUT` or `BATCH 2 TEST BUILD FAILS` into `batch2.out` when something is dropped, so a change that does not compile cannot reach the plugin builds.

The status lines below that call batch 2 "queued at 05:27" describe the earlier entry.

## Real results

One run has finished (`sh runtime-tests.sh`, log `🗑️generated/runtime/tests.log`), with batch 1 of the fixes.

| Suite | Round 54 | Run 1 |
|---|---|---|
| db io-driver, storage-log, storage-sqlite, storage-memory | 6 failed | 77 passed, 0 failed |
| semio-plugin (with snapshot builder) | 1 failed | 16 passed, 0 failed |
| plugin-extension | 3 failed | 14 passed, 2 failed |
| plugin-host lib and factory | 5 failed | 26 passed, 3 failed |
| host-wake (lib, public, root) | 3 failed | 16 passed, 3 failed |
| post-turn-relay | 7 failed | 12 passed, 7 failed |
| os-shell | 2 failed | 13 passed, 2 failed |
| plugin-tests-12 | 4 failed | 11 passed, 3 failed |
| plugin-tests-12-2 lib | 30 failed | 35 passed, 20 failed, 2 looped (killed) |

Without plugin-tests-12-2: 187 passed, 20 failed (that total includes the 2 publication-boundary tests).

## Batch 2: written, queued, NOT applied, NOT compiled, NOT run

`runtime-batch2/batch2.sh` holds a build turn, then changes live tree and copy, builds, and runs with a 420 s limit per suite (`--nocapture`, log `tests2.log`, `batch2.out`). It was queued at 05:27 behind the model build and four others (queue entry of pid 1040). If that process is gone, requeue it:

    NATIVE_FIRST=1 sh "$T/native-cargo.sh" --hold sh "$T/runtime-batch2/batch2.sh"

`DRY=1 python3 runtime-batch2/apply.py safe` checks that every replacement still finds its text (it did at 05:20). The size changes (`apply.py risky`) are undone automatically if the build fails; the hub crate that also uses `NativeIo` (`native-query.rs`) is not built by the script, so it stays unchecked.

## `artifact_create` fails on the built note model: `ReadState: unexpected real AppFrame variant Done` (07:15)

A defect in both current trees, on the host side only; not version skew and not the guest.

- Place: `📡️spr/🧵️channel/🎞️app-frame/📬️reply-prefix/🦀️.rs`, `app_frame_reply_prefix`. It classified frame tags 0 to 32. `State` is tag 35 (also missing: 33 and 34, the projection capture replies), so it answered `None`.
- The gateway then dropped the reply (`📨️plugin-artifact-channel/🔁️exchange-turns/🦀️.rs`, `admit_reply_frame`), saw the guest idle and stamped its own `Done` (`await_response`, `stamp_settled`).
- Evidence: with `SEMIO_LOAD_TRACE=1 SEMIO_LOAD_TRACE_RESULT=1` the completing turn of seq 1 publishes a frame starting `[35, 1, …]` (the state head with total and sha256) and then the command cursor completes.

Fix, live and copy: tags 33 to 35 are classified; a frame the gateway cannot classify now ends in `channel.not-wired` naming the tag instead of a synthetic `Done`.

Tests: the neutral fixture and schema cover all 36 tags, TypeScript oracle run with `repo test-file` (1 pass, 110 assertions). The Rust law `every_tag_the_frame_encoder_writes_has_a_reply_mode` compares the encoder's tags with the fixture (the same comparison, run in Python, matches); not compiled. The reactor end-to-end law (real exchange, `ReadState`, the host classification of every answer) is part of the queued batch 2; not run. **The repro has not been rerun: it needs a gateway build.**

Rebuild: **the gateway only** (`semio-os-mcp`). `app_frame_reply_prefix` has no other caller than the gateway, so no plugin needs a rebuild and the other plugin builds are not blocked. The touched channel crate is a dependency of the plugins, so a running model build may recompile it once.

## The looping documentless tests (coordinator's first item)

Cause: `plugin_exchange` is one-shot. It sets `state.applied` and leaves the decoded command with its caller, who must retire it (`⚛️reactor/🔄️turn/⌨️command-ingress-turn/🦀️.rs:230-258`). The tests called it until `command.is_none()`, which never happens, so the guest answered again on every call. The guest does reply.

Production is bounded: the reactor retires after `applied`, and the headless MCP channel ends in `budget.exceeded` (`🌉️mcp/🏠️workspace/📨️plugin-artifact-channel/🔁️exchange-turns/🦀️.rs`, `exchange_sequenced_scoped` and `await_response`).

Batch 2: a second exchange of an applied command returns a typed `InvariantViolated` error (it re-applied the command before); the three tests drive one bounded helper that retires the command like the reactor.

## Root causes

Fixed in batch 1, verified by run 1 (no longer in the failure list):
- snapshot builder: the law counted each disposed delta twice (`retire_cold` and `Drop`).
- runtime metrics: the registry fixture became a list of shapes in October; the law now rebuilds the generator's registry from a `fleet` case (profile totals computed with the TypeScript generator).
- sqlite writer lock: the fixture lacked the `sqlite` backend row.
- surface context laws: ported to the original-source contract (arena, retired views, retired surfaces).
- request context digest: the law read the function from its old file.

Fixed in batch 1, NOT verified (tests looped or their output was lost with the kill):
- paged document archive: the dispatcher passed `None` instead of the decoded parent pages (`🔀️plugin-exchange/🦀️.rs`, `LoadDocumentArchive` arm), so a large parent was refused as incomplete. Production bug, affects MCP loading large documents.

In batch 2 (unverified):
- agent lane: three fixture faults lacked `retainedProgress`, so their typed fault decoded as `app-owned-output`.
- document replacement: renewal waits for the cancelled leases to be closed, not only finished.
- reserved tool job: the law predates the separate release step of the retained operation.
- schema parity: 12 request effects are turn effects settled by later completion events (`respond`, the ack, ten `document-original-*`), none has a host-async import; the law names them.
- shell numbers: canonical form is RFC 8785 (no `.0` for integral numbers), written in the schema and fixtures; the Rust law compares canonical values. `TypeScript` side not run.
- host wake `(0,0) != (37,37)`: test packages build with `opt-level=3`, which removes the warm-up allocation; `black_box` keeps it. (The missing allocator link was batch 1.)
- host error layout 80 > 64: `PluginHostError::NativeIo(ValueError)`; the value is boxed.
- host factory: `GuestInstance` was about 138 KB (wrapper 133744 bytes, probe in run 1) because `MockInstanceState` holds `OriginalActorGuestEntry` inline; boxed.

## Open

- Reactor turn future: 334912 B against 65536 B. Not fixed. No type sizes were obtained (the diagnostic build was stopped for blocking the queue).
- post-turn-relay, 6 unit-flow laws: the encode stays in the `Job` phase with a 4096-byte copy grant. Likely `size_of` of `OwnedOriginalCallProgress` (holds `OriginalTurnFailure`) exceeding the grant; `probe2.py` prints the sizes in the batch 2 run. Not confirmed.
- post-turn-relay query lease: the law asks for more than its own Source stock.
- plugin-tests-12-2 still failing in run 1, not examined (messages lost with the kill): retained_latest_wins (6), ui_history_panel (5), mounted command history and child frame (3), checkpoint transient close, reserved job currency, close destructor, shared framework job, rejected and ephemeral completion, unproved command, documentless identity. Batch 2 prints them (`--nocapture`).
- describe freshness (2): committed descriptors do not decode until plugins are rebuilt; tests left as they are.
- inference (9 laws) and channel archive decode (2): not run or changed. Inference driver files are committed and unchanged since 22 December 15:26; report-A attributes them to their authors.

## Files

Batch 1 changes are in `kept-files.txt` (live and copy). Temporary probes were taken out of the copy (`runtime-batch2/unprobe.py`). Ticket tools added: `runtime-tests.sh`, `runtime-batch2/`.

Note: the session scratchpad is shared between agents. Another agent overwrote my `edit.py` there, and I wrote `apply.py` at its top level; if another agent had an `apply.py`, it was overwritten. My files then moved to `scratchpad/runtime-agent/`.

## Batch 2 run (230 passed, 33 failed, all packages compile)

Green: os-shell, plugin-host, host-wake, semio-plugin, the four db suites. Log: `🗑️generated/shared/runtime-batch.txt`.

Preview law correction: its tuple is (cleanup steps, steps without progress). `ActionIngress (42, 0)` means 42 steps that all progressed. No unit was idle; the preview returned `None` for 256 turns for a reason not yet shown (batch 3 records the silent gates).

## Batch 3 (queued, not compiled or run yet)

| Law | Wrong side | Root cause | Change |
|---|---|---|---|
| agent_lane_preview verdicts | product | `👷️job/🦀️.rs` `drive_agent_lane_preview`: a session that is not admitted refuses admission once cancelled (`🚪️session-admission`), so a lease cancelled before the run waits for the preview budget | cancelled before admission answers `interactive-job.cancelled` |
| retained_window_input…renewal | test | `active_operation_count` falls when the lease is retired, not on `finish()` | assert after `close_lease` |
| erased_dispatch_clone_release… | test | an unstepped job holds no `Operation`; a close step answers `Pending`, the next one `Complete` | steps corrected |
| unproved_command_fails_before… | test | a command verb sent on the action route is `unknown-key` | sent on the command route |
| draft_read_and_view_lane_apply… | test | instance inserted without actor authority | admits it |

Not diagnosed: `ui_history_panel_*` (4; arena still holds values at close, all have a revertible row), about 13 paid-close laws of tests-12-2 (retained_latest_wins_*, close/retention, mounted history), the 7 relay laws (query lease needs 14152 copy bytes from a 4096 stock; the unit flow stays in phase 0 for 4096 turns with `OwnedOriginalCallProgress` = 7152 B and `OriginalTurnFailure` = 7024 B against a 4096+birth grant — likely, not proven), turn future 334912 B (layouts recorded by batch 3 in `🗑️generated/runtime/type-sizes-tests12-2.txt`), 2 descriptor freshness laws (stale plugins).

## Batch 3 run (tests-12 and tests-12-2 only: 53 passed, 19 failed)

`semio_plugin_tests_12` 14/0. `semio_plugin_tests_12_2` 37/19: the draft/view lane law and the unproved-command law pass now. The batch 3 table above is verified by this run.

Preview law: turn 1 notes `typed-source#producer-advance-pending>typed-action#produce-pending`; the next 255 turns return `None` with no silent gate at all. Cleanup units all progress. So some `Ok(None)` path of `preview_addressed_command` → `finish_agent_lane_preview` → `advance_agent_lane_preview` → `drive_agent_lane_preview` waits without naming a gate. Which one is not yet known.

Turn future (334912 B), measured with `-Zprint-type-sizes` (`runtime-batch3/type-tree.py`):
- `poll_kernel_turn` → `drive_command_ingress` 331472 → `CommandIngressTurn::admit_page` 331120, which holds `Option<CommandIngressOwner>` 168496 as a local and awaits an exchange future of 162 KB that holds `Option<(u64, PluginCommandIngress)>` 151680 again.
- `OriginalDecodedPluginCommand` is 123360 B: `window_load` 72432, `receiving` 23888, `construction` 12880, `wire` 5920.
- `advance_original_receiving` is 105792 B on its own, so it also exceeds 65536.
- `AgentLanePreview<A>` is 381664 B inline (`producer` 152416, `children` 163152); its admission needs a copy grant of that size (the interactive component grants 1 MiB).

Proposed fix, not applied: hold the decoded owner as `Box<OriginalDecodedPluginCommand>` in `PluginCommandIngress` with the box birth paid from the decode turn's capacity grant (18 use sites), then reduce `advance_intents` (68864) and its two callers. Both are needed for the law to pass.

## Data loss found by the soak (2026-12-23)

Soak (`runtime-soak/soak.mjs`, real note, optimised gateway): after 29 acknowledged edits an `action_invoke` ran into the client timeout, the gateway abandoned the guest, and the note reopened empty. Every edit is still in `events.semio` (checked by the coordinator and with `runtime-soak/read-log.py`); record 30 is an empty put over the 29-edit record, later edits build a second line.

Cause (by reading, with the reliability agent): the reopened guest's load did not finish, the unloaded instance stayed open, and the persist after a mutating command saved its empty pair.

Guards: workspace side (reliability agent's files): only a seeded guest holding the session document is saved; a failed load discards the instance; a reseeded guest must hold the stored entries. Storage side (mine, `runtime-guard/`): a conditional save refuses to drop stored history (`document.history-shortened`); `dropped_history` returns the longer line of an already forked log; law and fixture `forked-log.semio` cut from the soak log.

Not verified: nothing of this is compiled or run yet; the kill/timeout tests in prepare, invoke, undo and save with a real guest are not written; the soak has not been repeated.

## Refused commands (preview and dispatch)

Verified natively (2026-12-23, `runtime-refusal.txt`): `semio_plugin_tests_12` 14/0 including the preview verdict fixture with a reducer refusal and a mid-run cancel; `a_refused_command_answers_a_typed_error_and_keeps_the_instance` passes. tests-12-2 38/19, the 19 are the earlier open laws. Not covered: a view verb refused by its reducer, preservation of selection, and the live note run (`moveBlock` with an unknown target).

## Actor succession (2026-12-23, evening)

**Cause of "original actor context renewed its physical source authority":** the per-command host renewal raised the host's grant while the guest context keeps `initial_grant − fresh_spent` over its tenure and refuses a larger one. Nobody issued a succession on the host, and the owned ABI (`admit_owned`, the path the gateway uses) knew none; only the WIT path did.

**Guest (`runtime-succession/apply.py`, v2, in live and in the build copy):** the owned input admission recognizes the JSON of `ActorInputWire::Succeed` and stashes it in the slot `take_succession` reads; `admit_owned` answers it over the owned header and adopts it after exposure; admissibility and adoption are shared with `succeed_step`. A test-only address truncation in `📤️receipt/🦀️.rs` lets a native law produce one header.

**Host (`runtime-succession/host.py`, v2, live):** offered before a new command once any guest, treasury or root currency is under half; admit epoch reserved; treasury, ledger and the root's own context renew only on guest `ready`. The per-command renewal is removed.

**Not verified:** nothing above was compiled or run by me. Laws written: `📤️receipt/🧪️tests/🔁️succession` (guest), `wake/🎟️root/🧪️tests` (`original_host_root_renews_its_own_source_for_a_thousand_commands`). Repeated owned successions can only be proven through the gateway with the built component (more than 100 edits, undo between, `SEMIO_ESCROW_TRACE=1`).

**Open, host only:** close and reopen a document before the 24 h deadline; report "not quiescent, running on the old stock" readably; an address encoder instead of the `cfg(test)` line.

## Guest instructions per load unit (first answer, 2026-12-23)

Source: `🗑️generated/measure/noloop/open7` (11.2e9 instructions, 51,184 units, 219k per unit). The component is stripped; unnamed functions were identified by their exact callers. Self time covers only the 12 busiest functions per 200M window (44 %).

| Self layer | share | per unit |
| --- | --- | --- |
| job ledger (snapshot, remaining, conserved) | 31 % | 68k |
| return-escrow table scans | 4 % | 9k |
| archive-load slot scan and ownership check | 4 % | 9k |
| store step, input decode, clock | 5 % | 11k |
| not listed | 56 % | 123k |

Inclusive: cleanup pump chain 59 %, input decode about 10 %, the unit's real work (hydration) 4 %. Cause of the largest layer: `retained_grant()` and `consume_retained()` rebuild a budget snapshot and re-derive the remaining stock on every call. Proposal: compute on the fields and cache; then several units per session admission; then bit masks instead of scans; then profile with the full function list.

## Workspace membership of tested crates (2026-12-23 22:30, corrects the first count)

The repository has several Cargo workspaces (root: 1,023 members, `🧰️framework`: 590, `🌎️hub`: 367, and a few single-crate ones). Against all of them together, **no** package under `🧰️framework` or `🌎️hub` that carries `#[test]` functions is left out (static count over 1,998 manifests, `runtime-members/audit.py`). The first count of 790 crates compared with the root workspace only and was wrong.

`semio-framework-job-return-budget` belongs to the `🧰️framework` workspace, not the root one: run its laws with `--manifest-path 🧰️framework/Cargo.toml -p semio-framework-job-return-budget`. Adding it to the root breaks root resolution ("member of the wrong workspace"); I did that in live at about 22:21 and removed it at 22:29.

## First succession proof (2026-12-23, 23:21 to 23:37): host fault

Gateway 23:20:56, note `set2-v2`. Three runs, all stop at the first succession (edit 15 with undo, edit 20 twice without): `succession offered` → no `succession renewed=` → `guest poll reached its wall budget before it settled (poll stage=0, loan header=None)` after 60 s → the gateway discards the instance (its reaction to any turn error) → `abandoned a guest that did not close within 5s`.

- **Host, not guest (by reading, not yet proven by a rebuilt gateway):** my succession round ended in `Phase::Complete` straight from `ReleaseBoot`. A decoder that never ran is not `terminal_is_empty` (it needs `closing`), so the poll never became terminal and the round never completed. v3 ends the round through `CloseDecoder`.
- Not explained: in the first run the guest escrow read `[471891, 16757573, 1048585, 63093666, 63561404]` right after the offer; in the other runs `[20, 2476, 21, 0, 0]`.
- `runtime-soak/acked.mjs` reported 19 of 20 edits lost: a false alarm, stored records append and it read only the newest one. Fixed; all 20 are stored.
- Unrelated to succession but seen: `abandoned a guest` also occurs in earlier runs without it.

## Succession proven (2026-12-24, 01:17)

**Cause of the hang:** the succession round went from `ReleaseBoot` to `Phase::Complete`; a decoder that never ran is not `terminal_is_empty`, so the poll never became terminal. Fixed in `host.py` v3 (end through `CloseDecoder`). v3 and v4 did not run until `gateway-d-succession`: clone builds answered "fresh" with another tree's units (fixed by the coordinator in `native-cargo.sh`).

**Proof:** set 2 note, 22 edits in one instance: `succession renewed=Some(true)`, spent 45.6M items / 7.64 GB copy / 1.65 GB release before, `[0, 0, 0]` after, guest answers `InputAdmission{ready}` and `Admission{ready: true}`, 0 lost, no reload. Run it: `runtime-soak/succession-proof.mjs <out> <gateway> [edits] [undo every]`.

**Open:** the `[succession]` trace prints several lines per step, keep it behind `SEMIO_ESCROW_TRACE` only; a document outliving the 24 h deadline must be closed and reopened; "not quiescent, running on the old stock" is not reported readably; a round that hangs costs the 60 s wall budget and a reload (no 2 s fallback); the laws (guest entry, root fuel) have not run.

## memory.grow that can never be funded (2026-12-24, open)

A first change compared the growth with the turn's issued capacity ceiling. That ceiling is per turn (`budget.retained` at context creation), not the largest any turn can get, so it would have trapped a guest that only had a small turn; it is reverted. The interpreter does not know the driver policy. Proposed: clamp the instance's `maximum_pages` at instantiation to the policy's largest `maximumCapacityBytes` per step (the growth then needs one block of the new total size), so the existing over-maximum path answers -1 at once; law: small turn now and a large one later waits and succeeds, above the maximum answers -1 without waiting.

## 120 edits in one instance (2026-12-24, about 01:40)

`gateway-d-succession`, set 2 note, no undo: 120/120 edits acknowledged, 0 lost, 7 successions renewed, 0 refused, no abandoned guest. Seconds per edit (prepare + invoke): edit 20 6.7 + 1.2, 60 8.5 + 1.0, 100 13.7 + 1.3, 120 13.5 + 1.0. Prepare grows with the history; invoke stays flat. Raw: `🗑️generated/runtime/proof-120-edits`.

## History fold and ledger law (2026-12-24, 02:30)

- Second undo failed (`retirement-physical-demand`): the cold fold quoted copy, release and depth at another body size than the owner checks. `runtime-fold/apply.py` now quotes from `next_demand(body)`. Its first version also set the wallet's work to `u128::MAX`, which overflows with the invocation reply and admitted no quote at all (every read failed); v2 uses `AuthoringWallet::self_funded()`. Laws (`📡️spr/📜️history/🧪️tests`, `cold_fold*`) queued as `check-later/00-fold.json`, **not yet run**; no gateway before they are green.
- Ledger accounting on the fields (`runtime-ledger`): night check `01-ledger-law.json` exit 0, 29 tests passed, 0 failed.

## Cold load of an edited note does not finish (2026-12-24, 03:00, gateway-d)

`history_apply` on a copy of `🗑️generated/runtime/proof-120/space` (32 edits): `the document load reached its wall budget before it settled (7523 polls in 1800 s, last status Running 323755/323767)`. For comparison 1 edit is 8,161 units and 7 edits 51,184: units grow faster than linearly with the history. An instance that made the edits itself is not affected. Store side and proposal 2 (units per turn).

## Cost per load unit on final-src (2026-12-24, 04:45)

Traced note from `final-src`, `gateway-set2-succession`, profiler on, 1 edit: 38.9 s, 174 polls, 169 turns, 8,157 units, 2.03e9 guest instructions (raw `🗑️generated/measure/final-trace`). 7 edits: `INTERNAL` after 109.6 s (`Fault 19903/19916`), not analysed.

- **Per unit the marginal cost is lower than the 219k quoted:** about 0.91e9 of the instructions are the load of 0 edits, so the edit costs (2.03e9 - 0.91e9) / 8,157 = about 137k instructions per unit. Per poll: 224 ms, 11.7M guest instructions, 47 units.
- **Ledger is still the largest identified self cost, about a quarter of all instructions**, although accounting now computes on the fields: return-budget `remaining` (299/304) 7 %, one 697-byte function without calls reached from the ledger operations (`f360868`, 299 call sites, probably `StepLedger::retained_grant`) 9 %, two neighbours 5 %, escrow table scan 4 %. My fix removed the snapshot copy inside `remaining`, not the number of calls: every `retained_grant()` and `consume_retained` re-derives the stock.
- **Unit batching shows no effect:** units per turn were 43 before (8,161 / 191) and 48 now. A turn ends by its own budget, so fewer outcome round trips do not raise the units; whether the batch runs more than one unit at all cannot be read without the guest's `[load-units]` lines.
- **Self times cover only the 12 busiest functions per window** (this gateway predates the wider sampler), and host receiving against guest execution was not measured in this run; the last samples (set 2) said 58 % host receiving, 34 % interpreter.
- **Not corrected.** Next candidates, in order: count calls of `retained_grant` per unit (a guest counter); cache the visible stock in the ledger, recomputed when a post changes it; then look at hydration and replacement steps once the per-phase counts exist.

## final-src loads, fault, undo acceptance (2026-12-24, 05:10)

- Four 7-edit cold loads succeed (gateway-set2-succession, profiler off): traced note 221.9 s / 218.2 s, old note 312.6 s / 287.8 s (two different 7-edit pairs, about 59k units each).
- The earlier `INTERNAL` at `19903/19916` came once in three identical runs (the mixed catalog and the profiler were not the cause). Its message was cut off by `load-series/open.mjs` (300 characters; now 4000): the gateway does print the guest's reason.
- **Undo acceptance passed** on `gateway-final-trace`: 32/32 edits in one instance, 2 undos, 0 lost, 2 successions renewed, 0 refused.
- Running: `load-series/until-fault.sh 8` (pause it by creating `🗑️generated/runtime/pause-runs`).

## Fault hunt (2026-12-24, 05:12 to 05:33)

`load-series/until-fault.sh 8` (traced note, sets/2 catalog, profiler on; run 1 gateway-final-trace, runs 2-8 final-trace-2): **no fault in 8 runs**, all 59,137 units, 141.8 to 205.9 s. With the two earlier repeats the fault is 1 in 11 of this configuration. The faulting run (about 04:32) ran while the gateway `final-trace` was compiling (finished 04:58); the passing runs did not have that load, or less of it. Hypothesis, untested: the fault depends on time (a turn under CPU pressure). Test: the same load with other processes occupying the cores.

## 24 Dec: the intermittent load fault, reproduced and corrected

### Reproduction
7-edit cold load, gateway-final-trace-2, the gateway's own process stopped with SIGSTOP (`load-series/paused.py`).

| Pause | At units | Result |
|---|---|---|
| 35 s | 3 097 | loaded |
| 35 s | 17 088 | `INTERNAL`: document archive load made no progress for 35352009us (ceiling 30000000us): its store replacement owner never answered |
| 10 s | 3 203 | loaded |
| 10 s | 17 088 | loaded |

The 2 s pauses were not run. The 1e9-instruction turn of the original failure also appears here: it is the turn that faults, not the cause. In the original run that turn lasted 32 s while the final-trace gateway was compiling; that the process was paused or starved then is an inference.

### Cause
`StallWait` (status polls and ladder turns) and `LoadIdleWatch` measured the time from the first sight of an unchanged witness to now. One long interval between two observations was therefore counted as the owner's silence. `store_initializer_worker_idle_is_dead` did the same.

### Guest correction (`runtime-stall/apply.py`, live and final-src, step in `final-source.sh`)
One interval between two observations counts at most 5 s (`STALL_WAIT_CREDIT_US`). Case vectors changed on purpose: stalls that expired after two observations 30 s apart now need seven observations 5 s apart.

### Host correction (`host-awake/apply.py`, live and gateway-src)
The native process clock and every host deadline in the MCP gateway read an awake clock: one interval between two readings (a ticker reads four times a second) counts at most 2 s. The guest reads this clock too in the native gateway, so its limits see awake time there.

Both use one case file, `🧰️framework/🔨️modules/⏱️trace/🧫️fixtures/⏸️pauses/🔣️.json` (2 s, 35 s, 1 h).

**Not verified:** nothing of either correction is compiled or tested yet (queued: `00-runtime-stall`, `00-host-awake-1-check`, `00-host-awake-2-law`), and no live pause run was made with a corrected binary.

### Wall-clock limits on the way of a call
| Limit | Value | A pause counted as | Now |
|---|---|---|---|
| Archive load wait (polls, ladder turns) | 30 s / 64 polls | silence, load faulted | credit 5 s |
| Load idle watch | 30 s | silence | credit 5 s |
| Store initializer worker idle | 30 s | silence | credit 5 s |
| Guest lifecycle turn ceiling | 5 s per turn | used time; turn refused as `plugin.reactor-turn-deadline`, host retries lifecycle turns (read, not run) | awake clock in the native host only |
| Guest slices and lane walls | 1–8 ms | ends one turn early | unchanged |
| Runtime cleanup stall credit | 8 ms per observation | already credited | unchanged |
| Job overrun quarantine | consecutive overruns | one overrun (threshold not checked) | unchanged |
| Codec call | 150 s + 100 µs/B | used time | awake |
| Turn deadline, job deadlines, interpreter total wall | 2 s and per job | used time | awake |
| Document load wall, progress grace, hard wall | 210 s, 30 s, 1 800 s | used time | awake |
| Command resume, instance open, deferred open, close | 60, 210, 600, 5 s | used time | awake |
| Spawned job, compiled-component lock, export | 600 s, 30 s | used time | awake |
| Inference run stall and lifetime | pace constants | silence | awake |
| `DEFERRABLE_CALL_WAIT` | 20 s | the call becomes a job handle, nothing dies | unchanged (real time) |
| Grant renewal and succession | funds, no clock | not counted | unchanged |
| Approval wait and grace | policy | used time, expiry intended | unchanged |
| Idempotency TTL, actor lifetime | 24 h | used time | unchanged |
| Shell channel and shell command answers | 5 s and per command | silence | awake (not compiled yet) |
| Hub relay, remote binding, asset waits | per request | used time, the request is retried by its caller (read, not run) | unchanged |
| Plugin host wasmtime watchdog, lane ceilings, timer wheel (native worker pool clock) | 30 s, 2–120 s | used time | awake (not compiled yet) |

System sleep: as I understand Rust's `Instant`, it does not advance during sleep on macOS and Linux and does on Windows; a stopped or swapped-out process counts everywhere. Not verified.

## Replacement units: where the instructions go (2026-12-24)

Source: the 7-edit run `🗑️generated/measure/final-trace/open7`, the stretch from 4,000 to 16,500 units (11 windows, 2.2e9 guest instructions, about 176k per unit), note component of 04:20, functions named by `load-series/wasm-functions.py`. This gateway printed only the 12 busiest self and 60 busiest inclusive functions.

| Self | Share |
| --- | --- |
| retained-grant derivation (`f360868`; its signature and offsets match `retained_grant_at`; 299 call sites) | 13 % |
| return-escrow table scan | 6 % |
| Source `remaining` and `retained_grant` around it | 10 % |
| `remaining_fuel`, `record_work` | 5 % |
| ladder, ownership and others among the 12 | 16 % |

Inclusive: reactor turn 66 %, cleanup turns and pumps 53 %, job-worker session 50 and 42 %, worker authority 40 %. No store replay function reaches the 60th inclusive entry (7 %), so the replay of a record itself is **under 7 %** of its unit; the rest is wrapping around it. A finer split needs the wide sampler (now also in `gateway-src`, it had 12/60): run one profiled 7-edit load on the next gateway.

## Cached visible Source stock: expected gain is small, not written

The measurement corrects my proposal. The Source's `remaining` is about 5 % of instructions; a cache replaces it by a load on reads but recomputes on every post, so the net gain is at most 5 % and likely near 3 %. It touches the admission path: a stale cache over-admits. The larger item (13 %, the turn-level derivation) is plain field arithmetic without calls; the cache does not touch it and rewriting it would gain little. What is worth it is calling it less often, and fewer wrapped steps per record. Recommendation: do not write the cache; decide after the wide profile. I will write it with the comparison law if you want it anyway.

## Why prepare slows down during a session (2026-12-24)

Runs: `runtime-soak/prepare-profile.mjs`, gateway-final-trace-2, traced note, 40 edits.

| Edit | 5 | 10 | 25 | 40 |
| --- | --- | --- | --- | --- |
| prepare, edits that add a block | 5.0 | 3.1 | 4.7 | 8.0 |
| invoke, same run | 1.8 | 0.6 | 0.9 | 0.9 |
| prepare, edits that keep the document size (`setGridSpacing`) | 2.6 | 2.6 | 2.4 | 4.0 (succession) |

**The growth follows the size of the document, not the length of the history.** With a document of constant size prepare stays at 2.4–2.7 s through 35 edits.

**Where:** one turn of the 33 in prepare (the third) grows: 1.2 s at edit 5, 2.2 s at 25, 4.6 s at 40; 90, 303 and 462 million instructions; 3 893, 7 882 and 16 036 unit exchanges (about 300 per added block). In the profile the extra work is under the live cleanup pumps (45 % to 69 % inclusive), and the store's retirement of displaced snapshots rises from 1 % to 9 %. My reading: the whole snapshot displaced by the previous edit is taken apart item by item before the next command answers. That it is the previous edit's snapshot and not the preview's own is inferred from its place in the turn order, not proven. That turn also runs far past the 2 s turn budget, like the faulting turn of the load.

**Why prepare is 2.5 s even when nothing grows:** it takes 33 guest turns (about 70 ms each) against 6 for invoke. No second instance and no reload: the preview runs on the live instance with an empty head. It dry-runs the command as a job, one `MoreWork` turn after another. `ReadHistory` costs only the revision.

**Corrections proposed, both guest, neither written:**
1. Snapshots that share unchanged blocks, so that retiring a displaced snapshot costs the changed part (store and artifact model; large).
2. Smaller and earlier: displaced-owner retirement must not stand in front of a command's answer (bounded share per turn, the rest afterwards). This bounds latency, not total work.
3. For the constant 2.5 s: let the preview job run its steps within one turn instead of one turn per step.

## Child loans of exactly one item or byte (2026-12-24)

Pattern search (`one-item-loans/lint.py`, baseline beside it; exit 1 on a new one): 125 sites in 75 files of the store, plugin, job and value modules, `file line:function`, `os/` = `framework/products/os/modules`, `fw/` = `framework/modules`. A loan hurts where the caller runs it once per ladder or job unit instead of looping; which of these callers loop was **not** checked. Fixed today: the displaced queue (`close_unit`). Found tonight: the two edit digests (jobs agent).

```
125 sites in 75 files
fw/🌱️value/♻️retirement/🏭️factory 194:close_step_controlled 195:close_original_step 208:close_step
fw/🌱️value/♻️retirement/📦️aliases 53:advance_step 62:advance_step
fw/🌱️value/♻️retirement/🛤️frontier/🎮️core 223:step_original_birth
fw/🌱️value/📸️snapshot/👁️read 352:artifact_retirement_admit_owned 385:artifact_retirement_admit_shared_lease
fw/🌱️value/🧬️retained-clone/🔗️source/🧯️compact-close 98:birth_step
os/🏪️store/⚙️engine/📥️lifted/🏪️store/🌱️runtime-seed-construction-and-owned-close 404:close_owned_store_inner
os/🏪️store/🎮️one-item/📨️diagnostics 230:close_step
os/🏪️store/🎮️one-item/📬️publication/📥️lifted/🧵️canonical-edit 344:advance 426:close_ladder
os/🏪️store/🎮️one-item/📬️publication/📥️lifted/🧵️operation-wire/🧳️receiving/🔢️binary 55:advance_turn
os/🏪️store/🎮️one-item/📬️publication 748:close_ladder
os/🏪️store/🏗️initialization/🏃️runtime/📥️lifted/🏪️store 454:close_step
os/🏪️store/🏗️initialization/🏠️owners/📥️lifted/🏪️store 124:close_inner 140:close_inner
os/🏪️store/🏗️initialization/🏠️owners 553:close_uninstalled_owners_step 568:close_uninstalled_owners_step 623:close_step
os/🏪️store/🏗️initialization/🔁️replay 739:close_original
os/🏪️store/👥️presence/♻️retirement 59:close_step
os/🏪️store/👥️presence/👥️presence-store-and-peers-publication 97:close_step 100:close_step
os/🏪️store/👥️presence/🚫️rejection 109:close_step
os/🏪️store/👥️presence 260:close_step
os/🏪️store/📒️ledger/♻️retirement 252:close_step
os/🏪️store/📒️ledger 476:close_step
os/🏪️store/📦️codec/🧬️owned-schema/📄️decode-page-state-and-authority 289:close_granted 328:close_granted 346:close_granted
os/🏪️store/📦️codec/🧬️owned-schema/🔬️fresh-vcs-active-and-verifier 118:close_step
os/🏪️store/📦️codec/🧬️owned-schema/🚫️decode-rejections-and-erased-retirement 80:close_step 118:close_step 192:close_step
os/🏪️store/📦️codec/🧬️owned-schema/🧱️fields/📥️lifted/🧬️owned-schema/🎟️field-decoder-registry-and-empty-array-authority 384:close_step
os/🏪️store/📦️codec/🧬️owned-schema/🧷️fresh-record-target-and-field-decoder 385:close_step
os/🏪️store/📦️prepared/♻️retirement 56:stage
os/🏪️store/📬️one-item-owners/📥️lifted/📬️publication 160:close_original_step 167:close_step 304:close_step 460:close_original_step 714:close_step
os/🏪️store/📬️paged-one-item/📬️owners 241:close_ladder
os/🏪️store/📬️paged-one-item 386:close_ladder 575:advance_effect 682:advance_direct 858:advance
os/🏪️store/🔁️replay/🎮️operation 270:close_step
os/🏪️store/🔁️replay/🛑️cancel 121:close_original_inner 271:close_original_inner
os/🏪️store/🔗️read/♻️retirement 39:step
os/🏪️store/🔗️read/📖️derived-snapshots-replays-and-history-read-plan 430:close_raw_replay
os/🏪️store/🔗️read/🗑️envelope-genesis-and-displaced-snapshot-retirements 160:close_step 337:close_unit
os/🏪️store/🔗️read/🧮️cursor-ledger-and-vcs-retirements 81:close_step 179:close_step 316:close_step
os/🏪️store/🧩️composition/🗄️durable-group/📜️wire/📥️lifted/🗄️durable-group/🏗️staged-root-retirement-and-commit-phases 104:close_step
os/🏪️store/🧩️composition/🚪️open/🏭️operation/📥️lifted/🚪️open 146:close_step
os/🏪️store/🧩️composition/🚪️open/🏭️operation 189:close_owned_field 209:close_owned_field 220:close_owned_field 233:close_owned_field 305:begin 418:begin_local
os/🏪️store/🧬️snapshot-clone/♻️custody 29:step
os/🏪️store/🧬️snapshot-clone/✏️config-apply 108:close_clone 114:close_clone 170:advance
os/🏪️store/🧬️snapshot-clone/📦️assembly 78:advance 120:close_step
os/🏪️store/🧬️snapshot-clone 419:build_sealer 420:build_sealer 459:seal_turn 486:advance_local 731:advance_with_turn_ceiling
os/🏪️store/🧵️canonical-edit/📖️reader 101:close_action
os/🏪️store/🧵️canonical-edit/🔏️borrowed-digest 39:advance_units
os/🏪️store/🧵️operation-wire/🧳️replacement 47:advance_native
os/🏪️store/🧾️document/📜️history/💧️hydration/🧬️hydration-types-constructors-and-drive 560:admit_active
os/🏪️store/🧾️document/📜️history/💧️hydration/🧹️hydration-retirement-drop-and-completion 128:close_step
os/🏪️store/🫧️ephemeral/🌫️transient-and-interaction-stores 450:close_inner
os/🏪️store/🫧️ephemeral/📢️publication/🧩️preparation 209:close_inner
os/🏪️store/🫧️ephemeral/📤️ephemeral-one-item-publication 262:close_inner 267:close_inner 269:close_inner 272:close_inner
os/🔌️plugin/⏪️time-travel/♻️retirement 95:session_retirement_step 160:original_retirement_step_with_control 163:original_retirement_step_with_control 164:original_retirement_step_with_control 168:original_retirement_step_with_control
os/🔌️plugin/⏯️tool-run/⏱️limits-and-job-slot 166:close_step
os/🔌️plugin/♻️lifecycle 378:close_step
os/🔌️plugin/⚛️reactor/🎟️context/🌉️call 159:close_jobs_step 171:close_causes_step
os/🔌️plugin/⚛️reactor/💼️jobs 317:close_original
os/🔌️plugin/⚛️reactor/🔄️turn/📥️receiving/📦️completed 79:pack_step 107:through
os/🔌️plugin/⚛️reactor/🔄️turn/🔌️extension-invocation-and-command-ingress/🛑️control-response 233:publish_control_frame_using
os/🔌️plugin/🏛️ownership/⚠️failure 177:plugin_effect_turn
os/🔌️plugin/👥️peer 82:close_step
os/🔌️plugin/👥️presence/♻️retirement 133:close_step
os/🔌️plugin/📜️declaration/👷️job/🎯️completion-and-owned-context/📖️original-wake.rs 26:admit
os/🔌️plugin/📜️declaration/📨️emission/🛬️lifted/📦️preparation 93:close_step 338:retire_one 433:close_granted
os/🔌️plugin/📜️declaration/📨️emission 410:close_one 640:close_child_original
os/🔌️plugin/🕹️interaction/📡️live 199:close_step
os/🔌️plugin/🖥️host/🧵️shard/🎟️grant/📨️event 73:close_mesh_in_effect
os/🔌️plugin/🧩️composition/📬️publication/🤝️group/📦️owner 210:close 706:close_step
os/🔌️plugin/🧩️composition/📬️publication/🤝️group 168:close_step
os/🔌️plugin/🧩️composition/📬️publication/🤝️group/🪆️child 143:close_granted
os/🔌️plugin/🧩️composition/📬️publication/🤝️group/🪟️mounted/📦️owner 92:close_step
os/🔌️plugin/🧩️extension/📨️invoke/⚠️failure 110:advance
os/🔌️plugin/🧩️extension/🚪️retirement 155:close_step 419:close_step
os/🔌️plugin/🧵️instance/🪆️children/📥️staging/🤝️group 94:close_private_child_group_operation_granted
os/🔌️plugin/🪜️maintenance-ladder/📥️staging/🔒️close-ladder 57:child_grant
os/🔌️plugin/🪟️window/🎚️config/📥️retained/📦️typed-pack-load/🛬️native 28:retire_native
os/🔌️plugin/🪟️window/🎚️config/🔒️epoch 61:close_step
```

## Replay turns per job step (2026-12-24)

**Why the unit batch gained nothing** (read, not measured): it batches ladder units, but one job step of `ArtifactStoreReplayInitializer` ran one replay turn, and the owner needs three units per job step (pump, acknowledge, resume), each fully wrapped.

**Change** (`replay-batch/apply.py`): the job step takes replay turns until one of: no progress, not a yield, a failure, cancellation, the step's own deadline or fuel, fewer than two items of grant, 256 turns, or 4 ms of the step clock.

**The worker's own limit:** the job steps on the caller's context, so there is no separate worker deadline. What binds is the overrun watchdog: a step over `INTERACTIVE_STEP_CEILING_US` (8 ms) is an overrun and four in a row quarantine the session, which is a fault. The batch therefore ends by itself at half the ceiling; ending early only ends the batch, the next step goes on.

**What "one operation per turn, never batched" protected, and what does now** (read from the law and the job protocol): short steps, so that cancellation and progress are answered between them and no step trips the watchdog; and a heap receipt checked turn by turn. Now: the 4 ms slice and the cancellation check before every turn bound the step, progress is read after every step (law `a_job_step_ends_at_its_time_slice_and_every_step_shows_progress`), and `turn()` is still one operation: the accounting laws run with one turn per step, unchanged.

**Cost of the slice:** at the measured guest speed one wrapped unit is about 4 ms, the work inside it under 7 %. A 4 ms step therefore holds on the order of 15 to 20 turns. The ten times fewer instructions per turn is an expectation until the native profile.

**Open, next build: the watchdog is a wall-clock fault.** Four job steps in a row over 8 ms quarantine the session (`⏱️trace/📒️overrun-ledger`), and the callback verdict is taken from elapsed time. 8 ms are about 400 000 guest instructions, so a busy, swapping or profiled machine can turn ordinary steps into a fault. It was not in the table of wall-clock limits above, which called it "threshold not checked". Correction, not written: judge an overrun in work (fuel or instructions), let elapsed time only shorten the next batch, and quarantine only a step that does not end, on the awake clock; the batch limit then comes from fuel and grows on a fast machine. Law: the pause cases plus every step five times slower than normal, and work goes on.

## The quadratic part of a replay (2026-12-24)

**By reading:** the copy of the document before each replayed edit is one step (`source.get().clone()`), the retirement of the replaced snapshot is one node per replay turn (the initializer's `close_active`). The n² units are therefore expected to be retirement; `replay-count` has to confirm it.

**Change** (`replay-close/apply.py`, clone `retire-src` only, not compiled): `keep_closing` closes the retiring owner a grant's worth per settlement (release-only steps on the same effect, at most 64), used by the current-snapshot and the returned-read settlement. Law `close_batch_laws` (row `replay-close` in batch-3): the same receipts as single steps for owners of 1 to 4 000 nodes, at most one settlement per 64 nodes, and an interrupted settlement stays retirable. It does **not** release a snapshot in one step, and it does not prove the units per edit of a whole load: the replay laws are red on the old transfer refusal.

**Other per-node loops in a replay turn:** the fold's `finish` also closes one step per turn of the input projection, the history source, the next-snapshot ticket and the derived operation. By reading they hold what belongs to one edit, not the document, so they are linear in the history.

**In place, one working snapshot — noted, not written:** 2–3 days with the compile turns. The preparation machine shared by all producers hands the edit a `before` and a separate `post` and takes the base into its own custody, so it needs a second path through operation, derived operation, runtime, cold apply and request type. It would serve the editors on `ColdMutationApplyFactory` (22 files) and remove the copy itself.
