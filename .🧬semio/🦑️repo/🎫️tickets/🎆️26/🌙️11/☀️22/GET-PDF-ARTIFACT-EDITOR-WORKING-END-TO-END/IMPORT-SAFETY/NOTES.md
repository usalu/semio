# Import safety: notes (2026-12-23)

**Not compiled, not run.** Framework edit, on hold.

## Files and apply order
1. `import-safety.patch` (package A; previous version `import-safety.v1.patch`). `git apply --check` passes alone and with `SMALL-FUEL/small-fuel.patch`.
2. `view-only-pdf.patch`, after 1 (page editor files belong to another agent).
3. `receipt-race.patch` (package B), after 1 and 2 (it edits the shared test file and `poll-kernel-turn`).

The landing check (now `LANDING-ALL/land.py`) is green for package A. `host-fault-effect`, `small-fuel`, 1, 2, 3 also apply in this order on a copy without fuzz.

Paths below: `P` = `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin`. Line numbers are of the current live tree.

## Pristine test
`media.birth_revision == Some(store.content_revision_now())`, recorded at the end of both constructors (`P/🧵️instance/📥️staging/🚪️ingress/🦀️.rs`, `P/🧵️instance/🧱️construction/🧺️sources/🦀️.rs`), i.e. after `A::genesis()` mutations.
Why it is sound:
- `CursorRevisionAccumulator::new` hashes envelope id, schema and genesis digest (`🏪️store/📒️ledger/🦀️.rs:154`); `revision` adds applied chain and length, redo chain and length, checkpoint (`:324-329`).
- The birth id is a fresh `time_ordered_id()` (`P/🧵️instance/📥️staging/🚪️ingress/🦀️.rs:76`), so a loaded document cannot match; an edit, also an undone one, changes a chain.
- Generation was rejected: genesis mutations and replacements both move it.
The instance is omitted only while importing AND pristine; its `task_restarts` are dropped with it (otherwise `restore_now` fails on `instance_actor` of an unknown id, `P/⚛️reactor/🦀️.rs:306ff`).

## Restore, timers, missing instance
- `restore` creates only recorded instances; `restore_now` seeds metadata only from `pack.instances()`.
- Timers are bare ids without an owner. `restore_now` already refuses any checkpoint with armed timers (`plugin.timer-restore-owner-missing`). Unchanged.
- A later host event naming the missing id fails with `unknown instance: N` (`P/⚛️reactor/🏃️runtime/🧰️ops/🛡️wire-limits/🦀️.rs:16`). Only `InstanceOpen` and `restore` call `plugin_create_app_with_id`, so nothing recreates it silently. Not traced: whether that error fails the whole turn on every event path, and what the shell does with it.

## Waiting changes
- Ordinary and atomic frames share one FIFO, the channel's inbound queue (`poll` already stops before an atomic frame, `🏪️store/🔗️backbone/🦀️.rs:385`). A held atomic frame stays in `binding.atomic.original`; later frames queue behind it.
- `advance_atomic_document_backbone` skips an importing document (no busy turns, no starvation), cancels its import at half a limit, and folds afterwards. `plugin_document_work_is_runnable` (renamed, shorter; keeps `semio-plugin-reactor-turn` from growing) keeps the turn loop going until the queue is empty.
- **The sender does not wait for consumption.** The host serialises `deliver` (`ActorDocumentMessagePortV1.receive`, `🧰️framework/🔨️modules/🛰️backbone/🔗️binding/🟦️.ts:361-378`), but `deliver` resolves when the turns settle or yield to a queued command, not when the frame is folded. A second atomic frame was therefore refused; it is queued now.
- **A refused delivery is lost and closes the document.** The throw rejects `port.receive`, and `receiveDocumentBackbone` calls `failDocumentBackbone`, which closes the document (`…/🏛️ShellHost/🔒️identity-document-ports/📎️hub-port-and-document-backbone/🟦️.ts:160-186`); while a replacement is pending the failure is ignored and the message is silently gone. No redelivery exists in this path; recovery depends on the source replaying on reopen (not verified). Host limits equal the guest's: 64 messages, 1 MiB.
- Cancellation fault: code `interactive-job.stale` (existing EN/DE notice "The document changed while this action was being applied — try again."), retryable. A dedicated text would be better and is missing: EN "Too many changes from others are waiting. Import the file again.", DE "Zu viele Änderungen von anderen warten. Importiere die Datei erneut."
- While only pages arrive or the mount is reserved there is no operation to cancel; the check repeats each turn and cancels once mounted.

## View-only verbs
- While importing, only `INTERACTION_ACTION_IDS`, operation cancel and `view_only` pass; undeclared verbs are refused. Archive loads behave as before. App verbs of kind `Interaction` and `historyEditCancelReplay` are now refused during an import.
- Forwarded actions carry no document version; see the follow-up below.
- 14 PDF verbs carry the flag. `go-to-target` does not (it can open an external address). A view-only verb may forward only another view-only verb: `set-query` and `toggle-match-case` forward the `set-query` search continuation. Stated in the flag's docstring and the roster laws.
- Regenerate the manifest types: `repo run @semio-tech/framework-rs:generate`. The source of the generated TS is `🧬️schema/📽️projection/🧾️rows-a-h/🦀️.rs` (patched). Descriptor snapshots (`component.json`) will gain `"viewOnly": false` when regenerated; not included.

## Follow-up (not in this package): document version on forwarded actions
Problem: a forwarded action is admitted against whatever document is there when it arrives, so it can edit a document that was replaced after its command read it.
Today: `ActionMeta.expected_document_revision` (`P/📜️declaration/📨️emission/🦀️.rs:794`, checked by `admit_document_revision` below it) is filled only from a wire `ActionInvocation.expectedDocumentRevision`; `Effect::DispatchAction` has `req, action, args, delay_ms`.
Also decide first: the check compares the full content revision, which every edit moves. "Refused only if replaced" needs a replacement counter, which does not exist.
Files:
- `🧰️framework/🔨️modules/🎠️kernel/🦀️.rs` (effect), `…/🎠️kernel/📤️return/🔤️json/🎠️kernel/🦀️.rs` (mirror), `…/🎠️kernel/⚡️effect/🟦️.ts`, `🧰️framework/🔨️modules/🎭️actor/🖼️wire-turn/🟦️.ts`
- `P/🧬️schema/📜️effects.wit`, `P/⚛️reactor/🧬️wit-bridge/🪢️bridge/🦀️.rs`, `P/🖥️host/🔗️wit-bindings/🔀️conversion/🦀️.rs`, `P/🖥️host/📥️imports/🦀️.rs`
- `P/🖥️host/⚡️effects/🎛️async-effect-executor/🦀️.rs`, `…/🌉️router-effect-handler-and-jobs/🦀️.rs`, `P/🌐host/🦀️.rs`, `P/📬️completion/♻️effects/🦀️.rs` (they rebuild the effect field by field)
- `P/🌐️browser-bundle/🌐️host/🟦️.ts`
- `…/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⚡️host-effects/🔁️dispatch-media-and-extension-effects/🟦️.ts` and `…/🛠️ShellHelpers/🎞️media-import/🟦️.ts` (`scheduleDispatchAction`): copy the version into the invocation
- the constructors of the effect: `grep -rn "DispatchAction {"` over `🧰️framework` and `✏️s`

## Errors found in v1 and fixed
1. `natural_source_awaited` and `import_reserving` were missing from `original_empty_fields!` in `MediaTransfers`: the in-place constructor left two bools uninitialised.
2. `import_reserving` stayed set after an abandoned mount, so every later reserved command counted as an import. Cleared when natural or picker cleanup finds nothing left.
3. The shell's folder write (after a delivered or published batch) reads the archive, is refused during an import, and `failDocumentBackbone` closes the document. It now asks again every 250 ms, at most 10 minutes, stops when the document closes, and tells the user (`ui.sync.folderSaveWaitedTooLong`, EN/DE) when it gives up; the next change saves then (`🔸️open-document/⏳️archive-wait`).
4. An import cancelled with a fault counted as ended while it was still being retired.

Borrow, `.into()` and visibility were checked by reading only. Not verified either: an abandoned `advance_original_reserved_media` caller outside natural and picker; fixtures that assert `MediaTransfers` size or field counts; whether a fault result page of a cancelled import can reach `deliver` as an `Error` frame (that would close the document).

## Tests
All new, none compiled or run.

| Law | Test | Host |
| --- | --- | --- |
| cancel (user, backlog), checkpoint of one app | `natural_file_route_releases_the_document_after_every_cancelled_import` | PDF natural-route |
| password retry | `natural_file_route_retries_a_protected_file_with_its_password` | same |
| edit running at the mount | `natural_file_route_refuses_an_edit_that_was_running_at_the_mount` | same |
| runtime checkpoint and restore, two instances, with and without content | `natural_file_route_checkpoints_a_runtime_while_one_instance_imports` | same, real runtime |
| waiting changes after publication, failure, cancellation; ordinary and atomic frame; merge report | `natural_file_route_applies_waiting_changes_after_every_outcome` | same, real runtime |
| view-only declaration and gate (patch 2) | `natural_file_route_admits_only_view_only_verbs_during_an_import` | same |
| view-only verbs emit nothing else (patch 2) | `natural_file_route_view_only_verbs_emit_nothing_but_view_only_verbs` | same |
| order, atomic frame from the front only, half limit, full port | `waiting_document_changes_keep_their_order_and_the_full_port_refuses` (`🏪️store/🔗️backbone/🧪️waiting-changes`) | `semio-os-store-backbone` |
| folder write waits | `⏳️archive-wait/🧪️tests` | bun |
| receipt held over 1,000 turns, both ready, window closed while owned (patch 3) | `natural_file_route_holds_a_source_receipt_only_while_a_command_is_owned` | PDF natural-route, real runtime |

An operation stays unsettled after `handle_action`: the harness dispatches and settles in two calls (`…/✏️editor/🧪️tests/🔬️unit/🧰️harness/🦀️.rs:628-640`), so the running-edit law uses the helper without the settle.

**Assumptions a first run may break** (read, not compiled):
- Restored instances have no guest lifetime; the law drives them with ordinary shard turns.
- A peer's `SetLanguage` against the pre-import document applies cleanly onto the imported one. If publication makes it "ahead of its causal frontier" (atomic) the law fails, and that is a finding about imports on shared documents, not a test error.
- A transaction with tool `…#original-media` on a plain `dispatch` produces atomic frames (asserted in the law).
- Two instances in one runtime may share `activation_generation` 41 and `request_sequence` 8 (`shard_open_instance`).
- Effects of view actions reach `receipt.effects` or `requested_effects`.

**Not covered:** nothing of the store law had to stay behind; the behaviour that needs an app is `natural_file_route_applies_waiting_changes_after_every_outcome`. The port law has no third-party oracle.

## Writes refused for good, reads until later
Every refused write keeps code `document.loading` and its EN/DE notice but is `retryable: false`: gate (verbs, actions, commands, `input_refusal`), emit, incoming operations, transaction prepare and commit, child and archive loads, second import, the running edit refused at publication. Reads for saving stay retryable: archive, archive window, document pack and text, child packs, child head packs, media export. The archive-load gate is unchanged. Fixture `🔒️import-safety` has `write` and `read` expectations.

Consumers of `retryable` with this code:
| Consumer | Effect |
| --- | --- |
| `…/⚡️host-effects/🔁️dispatch-media-and-extension-effects/🟦️.ts:46` → `dispatchAfterDocumentLoadV1` | retries only when retryable: a forwarded action refused by an import is no longer sent again |
| `…/🔸️open-document/⏳️archive-wait/🟦️.ts` (new) | waits on the retryable read refusal |
| `…/🖱️shell-actions/🧭️input-funnel/🟦️.ts:324` | uses the code only for its own `queue-full` refusal; reads no `retryable` |
| `⏯️tool-run` publication (`📤️publication-and-member-refresh`, `🧹️member-retirement-and-close`, `🪆️children/…/⏯️tool-run`) | generic `retryable` checks over member-store faults, not over this refusal; a tool run whose emit is refused now faults instead of looping until the import ends |
| wgpu, MCP | no consumer of this code found (searched `document.loading`, `DOCUMENT_LOADING_CODE`); MCP's `retryable` checks are hub and lifecycle errors |

## Does a refused input fail the turn and the import?
**Refuted for an input that arrives during the import; true by reading for a dispatch already under way (fixed).**
- A command page's action or command passes `input_refusal` on its first pass and settles as a typed `Err` outcome, one `Error` frame (`P/⚛️reactor/🏃️runtime/🎞️command/📥️custody/🛂️manifest/🦀️.rs:392,405,411`, `…/🔄️exchange/🔀️plugin-exchange/🦀️.rs:177`).
- `begin_dispatch` allows that check once (`…/🛂️manifest/🦀️.rs:126`). A dispatch still pending when an import mounts meets the gate inside `handle_action`, the error leaves through `.await?`, the command becomes `FailedDecoded`, and `retire_command_ingress` returns it as a turn failure (`…/⚛️reactor/🔄️turn/🔌️extension-invocation-and-command-ingress/🦀️.rs:327ff`) unless it is the revision refusal. That is what the load-gate comment describes.
- Fix: `advance_manifest_step` settles a `document.loading` error of a begun dispatch as the same typed outcome. It is in the guest manifest receiver, not in `semio-plugin-reactor-turn`. 
- Retirement: the fault is taken only from `OriginalTurnFailure::plain_refusal` (`🧰️framework/🔨️modules/🧵️job/⚠️failure/🦀️.rs`), which spent and retained nothing and carries no receipt, context or work refusal, so dropping it owes nothing and nothing is debited. Precedent: `P/🧵️instance/🧷️command-routes/📥️staging/🧊️reserved-routes/🦀️.rs:218`. Any other failure is returned whole.
- Deterministic law: `natural_file_route_refuses_a_command_caught_mid_dispatch_by_a_load` (PDF natural-route; fixture `midDispatch`), for a file import and an archive load, with `set-info-field`. It catches the state without a new accessor: the app holds command sources (`maintenance_source_terminal_is_empty` false), no operation is mounted (`has_pending_typed_operations` false) and no status is answered, so the dispatch has begun and is unfinished. It asserts that this state was reached.
- Why it fails without the fix: `input_refusal` ran only on the first pass (`…/🛂️manifest/🦀️.rs:126,411`); the next pass meets the gate in `dispatch_command` (`P/🧵️instance/🧷️command-routes/📥️staging/🚦️actions/🦀️.rs:354`), `.await?` returns it, the exchange keeps it as `FailedDecoded`, `retire_command_ingress` returns it, and `shard_turn` panics on the failed turn. **Read, not run.**
- Cleanup is asserted with `maintenance_source_terminal_is_empty`, `has_pending_typed_operations`, `live_typed_operation_slots == 0` (diagnosed by `typed_operation_diagnostic`), then an ordinary edit. No synchronous drain was added: the failed-command drain pumps the same maintenance source the turns pump. If the law reports leftovers, that drain belongs in the fixed path.
- Unknown until run: whether the load can mount while the command holds its sources (the law would stop at "the import mounts"), and whether `set-info-field` leaves a turn boundary inside its dispatch (the law would report it settled too early).
- Law: `natural_file_route_completes_an_import_that_refused_inputs_reach_at_any_point` (command, action, forwarded; after mount at 0/1/4/16 turns, one turn before publication, and dispatched before the mount). It drives the real runtime but was **not run**; it does not prove that the before-mount points catch a dispatch mid-way.
- `ApplyEnvelopes` already answers an ingest refusal with a frame (`…/🎯️document-and-child-commands/🦀️.rs`).
- The comment in `⏳️document-load-gate/🟦️.ts` is corrected in the patch.

## Package B: receipt race
A turn answers one ingress status. While `retained_command_ingress_occupancy(state) != 0`, `natural_source::drive` keeps a pending receipt and leaves a natural-source control event unconsumed. No counter, no turn bound. `drive_raw_media` takes the occupancy where it took an unused identity. `semio-plugin-reactor-turn`: +33 bytes on top of package A's −34, so it ends 1 byte smaller than today; nothing is renamed.

### Why ownership ends
Two lanes (live and retiring) can own; `retained_command_ingress_occupancy` counts them (`…/🔌️extension-invocation-and-command-ingress/🦀️.rs:427`). In `…/⚛️reactor/🔄️turn/⌨️command-ingress-turn/🦀️.rs` unless said otherwise:
- **settled:** generic command `put_state(None)` at `:252`, presence at `:185`; `finish` (`:348-349`) then drops the empty entry.
- **refused:** a failed decode is retired at `:213` (with the revision refusal below it); a command that stops progressing is faulted at `:233` and retired the same way; an invalid page answers `Fault` and `finish` drops the empty entry.
- **window closed:** `resume` adds an instance whose lifetime changed to the closing set (`:151`); `cancel_for_close` (`:156-160`) retires the owner and answers `plugin.command-cancelled-by-close`; `close_instance_command_origin` (`:106`) then returns its Source; `next_natural_source_poll(closing)` never selects a closing or dead instance (`…/⚛️reactor/🚪️lifetime/🦀️.rs:640-644`), so nothing waits for it.
- **superseded:** another command of the same instance parks the owner in the retiring lane (`:263`), which every turn steps (`:136`).

**One case does not end by itself:** a multi-page command whose host never sends the next page, sends no other command for that instance and leaves the window open stays owned, and the receipt with it. The host drives every admitted command to its end, so this needs a host fault; I did not prove the host cannot do it.
**Also not verified:** that the host gives an import a page-free turn after every gap call (stated in the docstring as instructed). Natural-source command pages are not held; returning them unconsumed would hand them to command ingress.

### Build gate (ticket wrapper, from the PDF plugin directory as in `run-round2-fixes.sh`)
```
sh ./native-cargo.sh test -p semio-s-artifact-stdio-pdf-pdf17-natural-route-tests -- natural_file_route natural_source_route
sh ./native-cargo.sh test -p semio-os-store-backbone -- waiting_document_changes
sh ./native-cargo.sh check -p semio-plugin-runtime-ops-raw-media
sh ./native-cargo.sh test -p semio-framework-manifest-actions
sh ./native-cargo.sh check -p semio-os-store-backbone -p semio-plugin-runtime-ops-document -p semio-plugin-reactor-turn -p semio-plugin-reactor-surfaces -p semio-plugin-reactor-app -p semio-plugin-instance-jobs -p semio-plugin-instance-docs -p semio-plugin-instance-docs-envelope -p semio-plugin-instance-dispatch -p semio-plugin-instance-commands -p semio-plugin-instance-typed-ops -p semio-plugin-instance-members -p semio-plugin-instance-app -p semio-plugin-instance-construction -p semio-framework-schema-projection
```
TypeScript: `bun test "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🗄️shell-uri-documents/🔸️open-document/⏳️archive-wait"` (through `repo`), and the typecheck of the renderer and UI i18n. The wrapper and filters were not run. Also run the manifest app-label and fixture laws where they are hosted.

## Crate sizes (before from `measure-named-crates.ts`; after = before + patch delta of added minus removed lines/bytes, approximate)
| Crate | lines before → after | bytes before → after |
| --- | --- | --- |
| `semio-framework-manifest-actions` | 1391 → 1395 | 82871 → 83238 (31.8%) |
| `semio-framework-schema-projection` | 2339 → 2339 | 127191 → 127210 (48.5%) |
| `semio-os-store-backbone` | 1636 → 1672 | 113118 → 114930 (43.8%) |
| `semio-plugin-instance-app` | 2723 → 2769 | 217958 → 221072 (84.3%) |
| `semio-plugin-instance-commands` | 1548 → 1548 | 139069 → 139191 (53.1%) |
| `semio-plugin-instance-construction` | 403 → 404 | 56510 → 56605 (21.6%) |
| `semio-plugin-instance-dispatch` | 2135 → 2161 | 203261 → 205432 (78.4%) |
| `semio-plugin-instance-docs` | 1313 → 1342 | 147294 → 149294 (57.0%) |
| `semio-plugin-instance-docs-envelope` | 2210 → 2213 | 183438 → 183897 (70.2%) |
| `semio-plugin-instance-jobs` | 2505 → 2540 | 250755 → 253065 (96.5%) |
| `semio-plugin-instance-members` | 917 → 920 | 78090 → 78300 (29.9%) |
| `semio-plugin-instance-typed-ops` | 2472 → 2475 | 249033 → 249284 (95.1%) |
| `semio-plugin-reactor-app` | 1196 → 1209 | 99618 → 100542 (38.4%) |
| `semio-plugin-reactor-surfaces` | 632 → 633 | 34177 → 34419 (13.1%) |
| `semio-plugin-reactor-turn` | 3108 → 3108 | 257295 → 257261 (98.1%) |
| `semio-plugin-runtime-ops-document` | 872 → 912 | 85022 → 88437 (33.7%) |
| `semio-plugin-runtime-ops-raw-media` | 814 → 816 | 54853 → 55005 (21.0%) |

All stay inside 4000 lines, 262144 bytes, 32 files (no new source files). `replication-history`, `document-media`, `decl-surface` are untouched; `reactor-turn` shrinks.

Package B on top: `runtime-ops-raw-media` a few lines and under 1 KiB; `reactor-turn` +33 bytes. The store law adds one test file to `semio-os-store-backbone`, outside its library closure.
`semio-plugin-runtime-ops` (manifest receiver) +8 lines, +1167 bytes.
