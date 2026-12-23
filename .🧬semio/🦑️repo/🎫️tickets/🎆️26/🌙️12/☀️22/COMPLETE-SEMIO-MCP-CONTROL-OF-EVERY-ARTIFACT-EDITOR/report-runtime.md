# 🧯️ Plugin runtime failures of round 54 (state 2026-12-23, about 06:25)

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
