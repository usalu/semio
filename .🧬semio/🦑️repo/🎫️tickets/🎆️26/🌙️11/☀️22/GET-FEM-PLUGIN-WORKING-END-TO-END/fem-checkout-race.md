# FEM Checkout Race (2d.ckp.checkout, 2d.ckp.switch-alternative)

Status 11-30 10:30: switch-alternative READY (TS live). checkout READY FOR WASM for the never-silent guard; the original silent loss is still unlocated (see 4b, 4d).

## 1. 2d.ckp.switch-alternative: harness read was wrong, UI is right
- Live DOM probe (`matrix-v3/ck2-alt-probe.mjs`): the alternative row is `div[role=treeitem]`, textContent `AlternativeCurrent · Branched by ...`. Label and description are concatenated with no separator, so `/\bCurrent\b/` never matched.
- The UI exposes the state accessibly: the label button is `aria-describedby` the `[data-slot=tree-description]` span ("Current · ..."), plus the check icon. Not changed.
- Fix: `matrix-v3/checks-core.mjs` `alts()` now reads `/^Current\b/` on the row's `tree-description` slot.
- Live run `node run.mjs 2d --only ckp.checkout,ckp.switch-alternative --out ...ckp2/1`: switch-alternative PASS (`alternative -> trunk current after 9 ms`).
- Optional hardening (needs wasm + UI schema): a first-class `aria-current` on the current alternative row. Not done.

## 2. 2d.ckp.checkout: NOT a fast-click race
Evidence (live wasm, probes `ck2-click-probe.mjs`, `ck2-fast-probe.mjs`, run `ckp2/1`):
- Clean document (commit, edit, checkout): Checkout applies after about 5 s (deferred replay), a `Checkout Checkpoint` row appears, `Check In` clears, Nodes 14 -> 13. Passes with 0 ms settle after the edit, even with a direct row click right after the edit settles.
- Document that already has an alternative (trunk current after a switch back, or the alternative current): the click reaches the DOM (pointerdown/mouseup/click on the row), no console output, no notice (polled every 200 ms for 5 s), no command row, Nodes stay 14 for over 60 s, `Check In [1]` stays. Reproduced 3 of 3 with an alternative, 0 of 3 without.
- The original run failed because `ckp.switch-alternative` runs before it and leaves an alternative in the document. The 8 ms "enabled" probe and the missing settle are not the cause.
- Not TS: the row is enabled (`aria-disabled` absent), the click activates the row's control. TS retries `interactive-job.stale` up to 8 times and shows typed notices for faults, so a fault would be visible; none was.

## 3. Static trace of the checkout path
TS: row click -> `treeItemToTreeData.onClick` -> `dispatchTrigger(activatableControl,"activate")` -> `emitIntent` -> shell `onAction` -> `dispatchProgramAction` (`program-dispatch`, stale retry lane, notices on fault) -> wasm `dispatch_action` -> `is_framework_reserved_action_id` -> `dispatch_framework_reserved_action` -> reserved commit stages (`reserved-routes`): `Validate` (`validate_framework_reserved_commit`: refusal, cancel, `interactive-job.stale`) -> `Route` -> `commit_framework_history_route("checkoutCheckpoint")`.
Rust: `current_checkpoint_id` -> `ArtifactCommand::CheckoutCheckpoint{id}` -> `store.dispatch` (`cursor-admission-dispatch` l.322) -> `checkout_local_checkpoint` (`history-lane-commands-and-outbound`) -> line resolution -> `move_head` -> `defer_local_step` -> `reproject` / deferred `step_reprojection_turn`. The native state-machine twin is `history/replay/checkout.rs` (phases 20-22 line search, 2-12 replay, publish).

Candidate branches that can drop the command when an alternative exists (to confirm with the law):
1. **Line resolution** (`checkout_local_checkpoint`, and phase 20/21 of `checkout.rs`): `current` is the synthesized trunk id, which is never in `vcs.alternatives`; the fallback picks the FIRST alternative whose chain contains the checkpoint, else `unwrap_or(current)`. Wrong line -> `move_head` to a head equal to the current one.
2. **"Same as current" shortcut** (`defer_local_step`): `fold.supersessions == live.supersessions && applied_edit_ids.starts_with(&fold.applied)` returns the step for a synchronous adopt; if the fold for (line, checkpoint) already equals the applied prefix the move is a no-op with `Ok`.
3. **Benign empty outcomes in the route** (`commit_framework_history_route`): `NothingToUndo | NothingToRedo | ForeignEdit | EMPTY_CHECKPOINT_MESSAGE` answer an empty success without a row or notice (`Pins{changed:false}` or empty result with `UiDirtyScope::None`). Any history verb reaching these is silent.
4. **Parked with `Ok(None)`**: `dispatch_command` starts with `if self.host_events.resumes.in_flight() { return Ok(None) }`, and the typed-command admission returns `Ok(None)` while a prior original command is pending; a stuck pending state leaves the click without result or notice.
5. **Deferred local step refused** (`advance_reprojection` -> `refuse_local_step`): the row is dropped (`deferred_history_row.take().filter(stepped.is_ok())`). The refusal is shown via `reprojection_fault`, but the failing screenshot shows no reprojection section, so this is unlikely.
6. **Native checkout admission** (`OriginalCheckpointCheckout::admit`): `local_step_pending()` or an open transaction raises a typed invariant fault (visible).

## 4. Laws (native, all green) and what they eliminate
Private dir `C:	\ckrace` (seeded from a peer's warm dir copy, own dir; delete when done).
- `checkout_checkpoint_returns_to_the_current_checkpoint_on_every_line_of_a_branched_document` (crate `semio-os-store-tests-04`, bin-04 checkpoint/alternative laws): 1 passed. Eliminates candidates 1 and 2 (line resolution, same-as-current) for the synchronous store path, both lines.
- `deferred_checkout_on_a_branched_document_adopts_or_refuses_never_silently` (same file): 1 passed with `defer_local_replays(operations(1))`, stepping the reprojection to the end on both lines. Eliminates candidate 5 (deferred step refused/dropped) at store level.
- `checkout_checkpoint_with_an_existing_alternative_is_never_silent` (crate `semio-plugin-tests-14-2`, part-4 archive laws; strict: checkout must succeed and restore the count): 1 passed. Eliminates candidate 3 (benign empty outcome in the history route) for the fixture app through the real reserved route.
- Side fix: `bin-04/.../document-text-metadata-conflict-and-preview-wire-laws` line 29 needed `.into()` (crate did not compile at HEAD).

Conclusion: store, replay, and the generic plugin route all perform the checkout with an alternative. The loss is therefore outside them: FEM-specific composition/extension (child cascade pins, `reserved_action_refusal`, `host_events.resumes.in_flight()` parking, candidate 4) or the bridge. A diagnostics-armed boot hung, so the wasm-side branch is still unobserved; a postMessage probe (does the click reach the worker at all) was started.

## 4b. Coordinator hypothesis test: wait for settle, then Checkout (07:40 request)
Probes `matrix-v3/ck2-click-probe.mjs 2d alt conv` (fresh boot, edit, commit, createAlternative, edit, wait, then click Checkout):
- Waited 240 s (regex caption wait) and again up to 300 s (`x.solved()`); the results caption could not be read from the History panel (empty string both times), so "Converged" was NOT confirmed. After over 4 minutes of idle the click still did nothing: no row, no notice, Nodes unchanged. A transient backlog is therefore not the cause.
- Against a global wedge: after the alternative exists, `addNode` and `commitCheckpoint` still execute and record rows (matrix run `ckp2/1`: Commit Checkpoint row, Create node rows). Only Checkout is lost. A never-terminating superseded solve holding cancellation custody would park every command, not one verb.
- Compatible with a checkout-specific precondition that edits and commits do not have: `OriginalCheckpointCheckout::admit` waits on `ensure_durable_group_idle()` and `local_step_pending()` and an open transaction (candidate 6), or `resumes.in_flight()` parking (candidate 4). If the superseded solve keeps a durable writer or transaction open, that blocks Checkout alone. This stays unproven: it needs the results agent's wedge fix, then a rerun of this probe.
- Not recorded as "blocked on superseded-job termination" yet; evidence is suggestive only. Recommended: after the wedge fix is published, rerun `node run.mjs 2d --only ckp.checkout,ckp.switch-alternative`. If still failing, add a native FEM-composition law (checkout with children and an alternative) and make `admit`'s waiting states return a typed, visible EN+DE refusal instead of staying pending.

## 4c. Never-silent guard (08:05 request), implemented
Product change in `reserved-routes/🦀️.rs` (`commit_framework_history_route`, `checkoutCheckpoint` only):
- `checkout_wait_refusal(transaction_open, writer_busy, local_step_pending)` (re-exported as `semio_plugin_instance_app::checkout_wait_refusal`) is checked before the dispatch and answers a typed `Fault` instead of a drop: `history.checkout-waits-for-transaction`, `history.checkout-waits-for-writer` ("Checkout waits for the running analysis to finish" / "Der Checkout wartet, bis die laufende Analyse beendet ist"), `history.checkout-waits-for-replay`. The refusal is a typed notice; the user presses Checkout again once the condition clears (no queued re-dispatch).
- After an accepted dispatch, a checkout that changed neither the applied edit count nor the viewer head, with no step pending, answers `history.checkout-unchanged` ("The document already shows this checkpoint" / "Das Dokument zeigt diesen Checkpoint bereits").
- Notice rows registered in the three twins: Rust `FRAMEWORK_FAULT_NOTICE_LABELS` (`kernel/📜️history/🦀️.rs`, 105 -> 109), TS `FRAMEWORK_FAULT_NOTICE_LABELS` (`kernel/🏷️notice-labels/🟦️.ts`), fixture `kernel/🧪️tests/🧫️fixtures/🧫️framework-notices/🔣️.json`. TS shows them through the existing `appFaultNoticeV1`/framework table path of `dispatchProgramAction`.
- Laws (crate `semio-plugin-tests-14-2`, part-4 archive laws): `checkout_wait_states_each_name_their_typed_refusal` (priority order, all four codes carry distinct EN and DE text) and `checkout_checkpoint_of_a_composed_document_with_an_alternative_restores_or_names_its_refusal` (children + alternative, FEM-shaped). Honest gap: the three waiting states are covered through the pure classifier plus the real store accessors the guard reads; no law drives the store into a genuinely busy writer or an open transaction, because the fixture app has no handle to open either.
- Status of the loss itself: unchanged. If the lost click never reaches the route (not proven), the guard cannot answer it either; rerun the matrix row after the wasm publish.

## 4d. Final native results (all green, private dir `C:	\ckrace`, deleted)
- `semio-plugin-tests-14-2 --lib -- checkout_`: 5 passed, 0 failed: `checkout_checkpoint_without_any_checkpoint_is_a_typed_refusal`, `..._without_an_id_returns_to_the_current_checkpoint`, `..._with_an_existing_alternative_is_never_silent` (strict), `checkout_checkpoint_of_a_composed_document_with_an_alternative_restores_or_names_its_refusal` (parent + child + alternative; accepts only a restored parent or child, or a `history.checkout-*` refusal), `checkout_wait_states_each_name_their_typed_refusal`.
- `semio-os-store-tests-04 --lib`: `checkout_checkpoint_returns_to_the_current_checkpoint_on_every_line_of_a_branched_document` and `deferred_checkout_on_a_branched_document_adopts_or_refuses_never_silently`: both passed.
- `cargo check -p semio-plugin-instance-app`: Finished, no errors, with the guard, classifier and re-export in place (a peer write had removed the guard once; re-applied 09:45).
- Notice twins: the four codes live in `HISTORY_NOTICE_LABELS` (Rust 9 -> 13, TS twin, fixture `kernel/🧪️tests/🧫️fixtures/🧫️history-notices/🔣️.json`). A scripted comparison confirms 13/13/13 rows, identical order, identical EN/DE text. The kernel crate is not a workspace member, so its own Rust/TS notice laws could not be run natively here; the plugin law proves the Rust lookup (`history_notice`).
- Not covered: no law drives a store into a genuinely busy writer, open transaction or pending replay (the fixture app offers no handle); those states are covered through the classifier and the real store accessors.
- Not reproduced natively: the silent loss itself (store, deferred, plugin and composed fixtures all restore). It remains a browser-only observation with an alternative present.

## Final verdicts
- 2d.ckp.switch-alternative: READY (TS live).
- 2d.ckp.checkout: READY FOR WASM (typed, visible EN+DE refusals instead of silence; coordinator publishes wasm). It will only turn PASS if the lost command reaches the route; if the live row still fails after the publish, the loss is upstream of `commit_framework_history_route` (parked admission or the bridge) and needs the postMessage/diagnostics probe on the new wasm.
## 5. Required end state and planned guard
Checkout with an existing alternative either performs the checkout or shows a typed EN+DE notice, never silent. Once the law identifies the branch: fix the resolution (candidates 1/2), and in the route turn any benign empty outcome of `checkoutCheckpoint` (candidate 3) into a typed fault with an EN+DE notice registered in `kernel/📜️history/🦀️.rs` and `notice-labels/🟦️.ts`.

## Verdicts
- 2d.ckp.switch-alternative: READY (TS live).
