# FEM inline execution of bounded one-shot commands and inline interaction verbs (2026-12-10)

Native only (lane `C:\t\ia`, `-j 4`, no wasm, no browser). Scripts: `ia-test.sh`. Host grant 64 items / 1 MiB copy per turn, demo document, debug build.

## State found
A peer had already landed the typed `BoundedOneShot` route for the document edits (add/patch/remove, `ArtifactBoundedOneShotInputs`, `run_bounded_one_shot`, `PendingBoundedEmission`, ceilings 8 turns). Not covered: window-config tools (setCamera, option toggles) and the framework-reserved interaction verbs (select, hover, clear, select all, selection mode, granularity), which still ran a spawned job plus a commit queue round trip.

## Changes (framework, shared by every app)
1. **Window config in the one-shot route.** `ArtifactBoundedOneShotInputs.window_config`; the registry accepts the `WindowConfig` lane for `BoundedOneShot`; `capture_window_config_authority` (extracted from `capture_typed_command_roots`, shared by worker mount and one-shot) captures the targeted partition; `PendingBoundedEmission` carries the authority into the mounted direct emission (staleness check against the live partition is the worker route's own).
2. **Caller-loan regression fix (coordinator report `fem-regr-1300-build`).** The direct emission was mounted with `identity: None`, so it published through the continuation's own `identity`, which in the shard host holds no caller loan (`original work requires its original caller loan`, instance terminal). `run_bounded_one_shot` now admits the authoring receipt at the pending command (cancellation-aware observer, `max_output_bytes` plus one-item maximum, as the worker mount) and the mount carries it as `identity: Some(receipt)`; `borrows_original_emission_authority()` is false, so publication goes through `with_mounted_publication_authoring`, which resumes that receipt under `MountedIdentityWork` (the loan of the turn). Root-cause fix, no flag.
3. **Inline interaction verbs.** `dispatch_framework_reserved_action` applies `INTERACTION_ACTION_IDS` in the dispatch turn (`dispatch_inline_interaction_action`): no permit/lease admission (about 8 turns), no `SpawnJob`, no job steps, no commit queue. The reply is the dispatch result (`output.interactionView` plus refresh scope), which the shell already applies for direct dispatch results (`program-dispatch` `applyLeftoverInteractionView(response.output)`). Rationale: the verb touches only the session interaction snapshot (never the document) and nothing suspends between admission and apply, so no revision can move and no cancel can land (the same argument the existing guest-fold path documents). `apply_interaction_verb(permit)` became `apply_interaction_verb(host: bool)`; the `X::reserved_action_refusal` check stays; the hover latest-wins supersession (`superseded_reserved_interaction`, `retire_pending_reserved_latest_wins`) is dead and removed; `commit_framework_shared_host_route` lost its interaction arm. The interaction job factories (`FrameworkInteraction*Job`) stay registered as declared proofs (not run any more; removing them is a follow-up).
4. **Editors (3D and 2D).** `setCamera`, `setResultDisplay`, `focusEntity`, `setTransformGumballFlag` join `FEM{3,2}D_ONE_SHOT_TOOL_IDS`; `fem{3,2}d_retained_reduce` takes `window`/`view` instead of the job context.

## Before and after (3D; 2D within a few percent, same code)
| Command | turns before | after | host turns before / after | items before / after | bytes before / after |
| --- | --- | --- | --- | --- | --- |
| setCamera | 47 | 17 | 232 / 112 | 4,312 / 1,123 | 1,345,342 / 973,549 |
| setCamera, first write of a window | 95 (2D) | 66 (2D, includes partition birth) | - / 318 | 7,295 / 4,163 | 2,802,827 / 2,435,673 |
| select node (warm) | 26 + 4 reserved | 10 + 0 | 200 / 116 | 523 / 326 | 193,516 / 157,124 |
| addNode / patchNode / removeSelection | 19 (before the peer's one-shot) | 7 | 120 / 72 | 1,016-1,102 / 542 | 592-610 KB / 685 KB |
Interaction verbs selectAll/clearSelection: reply in the dispatch turn, empty effect list, interactionView in the output, 73 host turns end to end of which about 70 are the fixture's fixed action-source admission (identical for every command; not changed here).
The edit rows are the peer's earlier one-shot numbers (19 turns) versus now; the peer's own ceiling was 8 turns / 83 host turns, now met with 7 / 72. Bytes rose slightly versus the 19-turn path because the per-turn fixed tax now spreads over fewer turns.

## Laws (native, `cargo test -p semio-s-artifact-fem-{3,2}d-editor --test editor_app`)
- 3D `editor_app`: **127 passed, 0 failed** (125 + 2 new). 2D `editor_app`: **148 passed, 0 failed** (146 + 2 new). Includes all `command_cost::` laws.
- Tightened ceilings (measured + about 15 percent), both editors: camera 20 turns / 130 host / 1,300 items / 1.13 MB (2D 1.10 MB), selection 12 / 135 / 415 (2D 430) items / 188 KB (2D 192 KB), document edit 8 / 83 / 630 items / 779 KB.
- New: `an_interaction_verb_answers_in_its_dispatch_turn_without_a_job` (select, selectAll, clearSelection: no reserved turns, empty effects, `interactionView` in the reply, at most 90 host turns; re-measured after the peer's store publication batching: 73) and `a_one_shot_edit_publishes_under_a_continuation_identity_without_a_caller_loan` (dispatch with the fixture identity, settle with a bare `EntityIdentityAuthority::new` that has no work lender, the way the shard continuation is driven; the node must land).
- Honest limit: I did not rebuild the previous code to watch the new loan law fail (a cold rebuild is about an hour); by construction the old route authored through the bare continuation identity, which is the refused path. The browser acceptance is yours: `run.mjs 3d --only hist.undo-key,del.key-canvas`, `run.mjs 2d --only hist.undo-key`, plus `2d.sel.*`, `3d.sel.*`, `util.direct-click`.
- Risk to watch in the browser: interaction replies now arrive as the dispatch's own reply (correlated frame), no longer as the in-reply-to-0 job completion leftover; `applyLeftoverInteractionView(response.output)` handles both, but selection and hover overlays are the first thing to look at.

## Files (relative to `C:/semio/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin` unless absolute)
- `📜️declaration/👷️job/🎯️completion-and-owned-context/🦀️.rs`, `📜️declaration/👷️job/🧾️bounded-proof-and-factory-registry/🦀️.rs`
- `🎮️command/📥️admission/🦀️.rs`
- `🧵️instance/📨️dispatch/📥️staging/⌨️typed-command/🦀️.rs`
- `🧵️instance/🧾️typed-operations/📥️staging/📬️publication/🖱️inline-interaction-and-latest-wins/🦀️.rs`
- `🧵️instance/🧷️command-routes/📥️staging/🧊️reserved-routes/🦀️.rs`, `🧵️instance/🧷️command-routes/📥️staging/🚦️actions/🦀️.rs`, `🧵️instance/👷️jobs/📥️staging/🧷️command-routes/🦀️.rs`
- `🧵️instance/🖼️render/📥️staging/🧭️interaction/🦀️.rs`
- `C:/semio/✏️s/🔌️plugins/🏗️fem/🗿️artifacts/{🧊️3d,◻️2d}/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/` : `🗃️retained-commands/🦀️.rs` (3D), `🧾️retained-command-contracts-and-work/🦀️.rs` (2D), `🧪️tests/⏱️command-cost/🦀️.rs` (both)
- Ticket input: `ia-test.sh`.

## Round 2 (after the coordinator's browser findings, wasm 17:54 and 19:58)

### 1. Interaction verbs still refused in the shard host (root cause)
The shard guest hands every turn a *forwarded* `EntityIdentityAuthority` (`with_actor_operation_authority` / `forwarded`): it has an allocation port to the host but no Work lender, so any `store.dispatch` authored through it refuses with `original work requires its original caller loan` (`OriginalWorkAction::prepare`, recipient `None`). The native fixture identity (`fixture_identity()`) installs a lender, which is why every native law stayed green. `dispatch_inline_interaction_action` therefore no longer uses the identity it is handed: it admits its own receipt (`NativeEncodeControl::new(max_output_bytes).pause()`), resumes it under `MountedIdentityWork(cx.native_encoder_work())` (the loan of the dispatch turn, exactly what the reserved commit unit did), applies the verb, follows derivable children, pauses the receipt and spends the fuel. `dispatch_framework_reserved_action` lost its `identity` parameter (both callers updated).
Native laws now dispatch through a bare `EntityIdentityAuthority::new` (no lender), which is what the shard hands the guest: `an_interaction_verb_answers_in_its_dispatch_turn_without_a_job` (select, selectAll, clearSelection) and `a_one_shot_edit_publishes_under_a_continuation_identity_without_a_caller_loan` (dispatch and settle with the bare identity). Both fail by construction on the previous code (it authored through that identity).

### 2. Refused one-shots surfaced nothing (wasm 19:58)
The inline mount carried a refusal (`Emit(Err)`) as a plain publication: no `terminal_fault`, no cancelled lease, `ui_pending` true. The worker route sets `terminal_fault` and cancels the lease (`finish_mounted_reserved_completion`), which is what makes the operation file no command row, keeps `record_typed_operation_lane` from claiming the last store edit, and mints the Fault page as the cancelled result. The mount now does the same: `ui_pending` only for `Emit(Ok)`, `terminal_fault` from the bounded refusal, lease cancelled.
New law `a_refused_one_shot_reports_its_refusal_and_files_no_command_row` (3D: unknown node on `addSupport`, referenced material on `removeSelection`; 2D: unknown node on `addSupport`; the 2D referenced-removal refusal is pinned by `remove_selection_mounted_publication_is_atomic_for_selected_and_unselected_referrers`). Each asserts the refusal code reaches the caller, the document is unchanged and the command log gains no row. Honest limit: the refusal text reaching the caller already held natively before the fix; the history-row assertion is what distinguishes the mount, and I did not rebuild the old code to watch it fail.

### 3. Ceilings re-measured
The selection settle after the store-publication batching and the owned authoring identity is 21 turns / 160 host turns (was 10 / 116): selection ceiling is now 25 turns / 185 host turns / 415 items (2D 430) / 188 KB (2D 192 KB). Camera, edit and verb ceilings unchanged.

### Test status (final tree)
- 3D `editor_app`: **130 passed, 0 failed** (includes `command_cost::`: camera, selection, edit, interaction verb, bare-identity one-shot, refused one-shot, peer's action-admission law).
- 2D `editor_app`: **150 passed, 1 failed**: `model_window::the_model_body_draws_the_gumball_its_window_config_describes` ("gumball meta layer" missing in a pure `render_with_progress` unit render; no command, no one-shot involved; the model-window render path is a peer's area, the test file was last touched 19:06). Everything else, including all `command_cost::` laws, is green.
- An intermediate run failed the selection settle with `maximum_items: 0` (a peer's in-flight `close_step` chaining); it passed again once that landed (3D `command_cost` 7 passed at 20:50).

### Extra files changed this round
`🧵️instance/🧷️command-routes/📥️staging/🧊️reserved-routes/🦀️.rs`, `🚦️actions/🦀️.rs` (identity parameter removed), `🧵️instance/🧾️typed-operations/📥️staging/📬️publication/🖱️inline-interaction-and-latest-wins/🦀️.rs` (refusal mount), both `⏱️command-cost` test files.

## Round 3 (2026-12-11): refusals invisible in the browser (wasm 05:44), found in the browser first

### Reproduction (real browser, live 6087 server)
`node matrix-v3/run.mjs 3d --only act.unknown-reference-refusals` fails ("no effect before timeout", alerts `[]`). Probe `matrix-v3/rf-probe.mjs` (init-script tap on `Worker.postMessage` and worker `message` events, decoding typed-operation pages inside `send-message:shell` effects; outputs under `🗑️generated/rf/probe/tap.txt`, `all.txt`):
- The guest publishes the refusal correctly: one `PAGE lane=11 (Fault) op=960 seq=0 {"origin":"app","code":"fem3d.reference.node-unknown","message":"'ghost' is not in this document",...}` in the very turn whose ingress status is `command-complete`, then goes idle. The guest-side native law through the shard entry (below) agrees.
- So the refusal is lost in the shell, not the guest.

### Root cause 1 (shell, TypeScript): two tellings of one fault
A refusal page that arrives after the owning call returned (the worker route) goes through the fault fan-out and `settledFaultNoticeV1` (declared notice, else "The operation was refused (code): cause"). The inline one-shot publishes its page inside the dispatch call's own turn, so `consumeTypedOperationEffects` throws it to the dispatch, whose `catch` told it with `appFaultNoticeV1` only: `null` for a code the app declares no notice for, so only the generic refusal (no id) showed and the harness found no alert.
Fix: `typedOperationFaultError` now returns a `TypedOperationFaultError` (subclass of `SemioFaultError`, same `name`), `isTypedOperationFault` tells it apart, and `dispatchFaultNoticeV1(fault, app, terminology, typedOperation)` (route-and-chrome) tells a typed-operation refusal exactly as `settledFaultNoticeV1`, anything else as `appFaultNoticeV1`. Both dispatch `catch` sites in `program-dispatch` use it. Law (bun): `fault-notices.test.ts`, 17 pass (new: a refusal page inside the owning call arrives tagged, and the dispatch notice contains the code and `'ghost'` in en and de where `appFaultNoticeV1` is `null`).
Browser after this fix: `act.addSolid-unknown-material` PASS (177 ms), `act.unknown-reference-refusals` PASS in 3D and 2D, text "The operation was refused (fem3d.reference.node-unknown): 'ghost' is not in this document".

### Root cause 2 (Rust): the inline mount paged a lossy fault
`del.inspection-loadCase/section/material` expect the app's declared notice ("Nothing was removed: the material 'steel' is still used by ..."), which fills `{id}` and `{referrers}` from `Fault.params`. The page the inline mount published had no `params` (and no `causes`): `ArtifactCompletionFault::new` builds its report with `borrowed_report(origin, code, severity, message, retryable)`, while the worker route pages `ArtifactBoundedToolFault::from_fault` (the canonical fault encoding). Seen in the tap: the page ends `...,"scope":{},"retainedProgress":{...},"retryable":false}` with nothing between message and scope, and the browser told the undeclared fallback.
Fix: `run_bounded_one_shot` keeps the reducer's `Fault`, computes `ArtifactBoundedToolFault::from_fault(&fault)` and carries it in `PendingBoundedEmission.refusal`; the refusal mount uses it as `terminal_fault`.
Laws: 3D `a_refused_one_shot_reports_its_refusal_and_files_no_command_row` now asserts the referenced-material refusal carries `referrers`; the 2D twin does the same for its referenced-material refusal (added to the 2D law; the 2D unit test I also edited lives in a crate the agent route cannot run, so it is unverified).

### Native law through the shard host path
`🌎️hub/🧩️compositions/🏗️fem/🧪️tests/🔬️page-ingress/🦀️.rs`: `a_refused_one_shot_publishes_its_fault_page_through_the_shard_entry` drives `poll_kernel_owned` with real command pages (typed `CommandInvocation`, app owner), decodes every typed-operation page the guest sends the shell (`SendMessage` to `Shell`, magic, lane tag 11) and acknowledges each as the shard does. Accepted `addNode`: pages artifact (0), ui (8), terminal (10), settles in 90 turns, no fault page. Refused `addSupport ghost`: exactly one Fault page naming `fem3d.reference.node-unknown`, settles in 5 turns. Run: `ia-hub.sh page_ingress` (package `semio-hub-fem`, `--lib`). The shell side (which the guest law cannot see) is the bun law above.

### Test status (final tree, lane `C:\t\ia`, `-j 3`)
- 3D `editor_app`: **130 passed, 0 failed** (includes the refusal law with the `referrers` assertion).
- 2D `editor_app`: **150 passed, 2 failed**, neither from this work: `command_cost::a_plain_click_costs_one_pick_and_its_release_is_a_no_op` (a peer's new law: `canvasPointerDown` is a host-only worker-route command, 18 turns and 815 items against the peer's ceiling of 430; it is not in the one-shot list because the registry admits only the document, config, draft and window config lanes for `BoundedOneShot`, and its design is the peer's) and `model_window::the_model_body_draws_the_gumball_its_window_config_describes` (failing before this work). All 2D `command_cost` laws of this work pass, including the 2D refusal law with the new referenced-material block.
- Hub `semio-hub-fem --lib page_ingress`: my law passes (the refused page now carries `params`, `{"id":"ghost"...}`); 2 peer tests of the same file fail (`a_2d_click_through_the_command_page_shares_the_host_view_and_its_release_is_a_no_op`, `click_route_profile_2d`, a peer's in-flight 2D click additions at the file's line 244).
- Bun `fault-notices.test.ts`: 17 pass.
- Matrix (browser, TS live, wasm 05:44): `act.addSolid-unknown-material` and `act.unknown-reference-refusals` PASS in 3D, `act.unknown-reference-refusals` PASS in 2D. `del.inspection-loadCase/section/material` still fail in the 05:44 wasm because they need the Rust fix of root cause 2 (page params): re-run after the next wasm: `run.mjs 3d --only del.inspection-loadCase,del.inspection-section,del.inspection-material` and the same on `2d`.

### Files changed this round
- TypeScript (live): `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/📬️typed-result/🟦️.ts` and `fault-notices.test.ts`; `🛠️ShellHelpers/🛣️route-and-chrome/🟦️.tsx`; `🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🚀️program-dispatch/🟦️.ts`.
- Rust (needs wasm): `🔌️plugin/🎮️command/📥️admission/🦀️.rs` (`PendingBoundedEmission.refusal`), `🔌️plugin/🧵️instance/📨️dispatch/📥️staging/⌨️typed-command/🦀️.rs`, `🔌️plugin/🧵️instance/🧾️typed-operations/📥️staging/📬️publication/🖱️inline-interaction-and-latest-wins/🦀️.rs`.
- Tests: `🌎️hub/🧩️compositions/🏗️fem/🧪️tests/🔬️page-ingress/🦀️.rs`; both `⏱️command-cost` files; the 2D remove-selection unit test (unverified: its crate is not reachable by the agent route).
- Ticket inputs: `ia-hub.sh`, `matrix-v3/rf-probe.mjs`, `matrix-v3/rf-probe-del.mjs`.

READY FOR WASM

