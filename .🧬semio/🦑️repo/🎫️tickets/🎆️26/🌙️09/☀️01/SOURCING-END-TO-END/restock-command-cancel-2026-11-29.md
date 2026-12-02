# Restock command row and Cancel control (2026-11-29)

## 1. Command panel row "Stock From Catalogue" (surfaces, editing, history transfer)
Root cause (live probe on 6081): the unlabeled `command.category.list` section of the Command panel is a collapsible with no `defaultOpen`. As soon as a staged form (e.g. Set Active Example, left open by the palette step) is expanded above it, the list becomes a sortable section with a header that is closed by default; the rows (Stock From Catalogue, Curation Set Count) exist in the DOM with `display:none`. It is not a registration problem and not Restock related.
Second, independent cause of the editing/history cascade: `commandKit.open` (journey-kit) clicked the category tab unconditionally; clicking the already selected tab toggles the panel closed, so the next open failed ("not listed", "click timeout"). With the rows hidden by the first cause the journeys could never recover.

Fix:
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🎛️command-registry/🟦️.tsx`: `defaultOpen: true` on the `command.category.list` section (product fix, TS served from source, no wasm).
- `$T/journey-kit.ts` `commandKit.open`: click the category tab only when neither the row nor the staged form is visible (idempotent selection; no assertion weakened, the row/form must still be listed).
Verified on 6081 (build 11): `journey-surfaces.ts en` all steps pass incl. "Restock button, palette command, drag hint and action descriptions are localized"; `journey-editing.ts en` steps "Stock From Catalogue", "Curation Set Count…", "Set Active Example…" pass; `journey-history.ts en` STEPS="import document" passes. `de` not rerun.
Note: a revert experiment showed the editing regression reported after rebuild 10 is not caused by `defaultOpen` (same failure without it); it needs both changes.

## 2. Cancel control while Restock runs
Native: `restock_*` 5/5 pass in `editor_commands` (job lists monotone progress, publishes the whole merge; cancel after first checkpoint leaves the document unchanged, no fault). The earlier native failure was the peer genesis fault, not the job; no change to the stock job was needed for it.
Browser (live MutationObserver probe, build 11, 15 ms poll): the progress group `window:sourcing-pool/framework.operations` IS rendered, added at +725 ms after the click and removed at +810 ms, i.e. visible for ~85 ms; the table has 13 rows at +1175 ms. So dispatch goes through the resumable stock factory, the host lists the operation and the shell renders it, but the whole job lives ~85 ms between its first checkpoint and its terminal (3 installed modules, each step is a few microseconds; every step fits in one or two host frames). The journey (`[id^="framework.operation."][id$=".cancel"]`, then reads text, types, focuses Cancel, Enter) cannot catch an 85 ms window: the control legitimately appears and vanishes. Time before the first checkpoint (~700 ms: dispatch, admission, construction) and after the last step (~400 ms: LoadDocument publication) is not listed.
Not fixed. Options for the coordinator (all need a wasm rebuild):
1. Framework: list an operation from dispatch (`progress == None` as 0 units) and keep it cancellable through admission; gives a ~700 ms window, still tight for the journey.
2. Make Restock genuinely long per step (real per-module work or a bounded pacing per module in `StockFromCatalogueWork::step`), which is artificial for 3 modules.
3. Retarget the operations journey to a deterministically long operation (product moved: Restock is cheap).
No journey assertion was changed.

## 3. Native test runs
- `editor_commands --test-threads=1 restock_`: 5 passed (this run, shared target dir /Users/ueli/t/src-e2e, under `repo capacity run`; two earlier runs were killed by the memory warden with SIGTERM on rustc).
- Whole crate (`editor_commands`, `editor_actions`, `editor_windows`, `editor_app`): see the bottom line of this file.

## Files
- Changed: command-registry `🟦️.tsx` (above), `$T/journey-kit.ts`.
- Scripts kept: `$T/restock-command-cancel-cargo.sh`, `-retry.sh`, `-crate.sh`, `-journeys.sh`. Probes deleted. Logs under `$T/🗑️generated/restock-command-cancel-*`.
- Wasm: not needed for section 1; needed for any fix of section 2.

## 4. Follow-up rounds (Cancel in the browser)
- Dispatch-time listing (framework): `operation_progress_snapshot` lists resumable operations from dispatch, including pending ones (`latest_wins_commands`) at 0 units; dispatch and retirement set the progress-changed flag; `dispatch_operation_cancellation` cancels a pending operation (`PendingLatestWinsCommand.cancel_requested`, applied the moment its lease is issued); a pre-mount user cancel retires on the `Terminal` lane (it was published on the `Fault` lane as an admission rejection). Files: `…/⏳️operation-progress/🦀️.rs`, `…/⌨️typed-command/🦀️.rs`, `…/♻️retirement/🦀️.rs`, `…/🎮️command/📥️admission/🦀️.rs`, `…/🖱️inline-interaction-and-latest-wins/🦀️.rs`.
- Reveal grace and the `operationRevealDelay` preference: by the coordinator's other agent (`reveal-delay-preference-2026-11-29.md`).
- Journey `journey-operations.ts`: the cancel step sets the preference to 0 through Settings, arms a MutationObserver before clicking Restock (captures group text, Cancel name, focuses it) and presses Enter; a new step asserts that with the default 400 ms a fast Restock renders no progress group and completes. The Cancel selector is now `[id*="framework.operation."][id$=".cancel"]` because window bodies scope the DOM id (`window:sourcing-pool/framework.operation.<hex>`); the old `^=` selector could never match. Verified on 6081 (build 14): default-delay step passes; with delay 0 the control appears (about 655 ms to 2208 ms), is focusable and Enter reaches it.
- Browser bug found: Cancel from a window-hosted progress group failed with "operation cancellation requires exact operationId and generation". The shell adds `windowId` to the arguments of every window-originated action; `decode_operation_cancellation` demanded exactly two fields. Fix: it now accepts exactly one optional `windowId` besides the two identities (still refuses any other field); neutral fixture cases `window context` (valid) and `window context with a foreign field` (invalid) added to `…/⏳️operation-progress/🧪️tests/🧫️fixtures/🔣️.json`, read by the existing Rust law. Needs a wasm rebuild; then rerun `journey-operations.ts` en+de.
- Native: editor-tests runs were repeatedly cancelled by the memory warden, hit a full disk and then a wiped shared build cache; the last confirmed counts: editor_windows 36/36, editor_commands 17/18 before the Terminal-lane fix (restock mounted tests and the strict listing test pass; the pre-mount-cancel test was the failing one), editor_actions 29/30 (`saveArtifactFile is declared as a command`, not mine), editor_app 15/23 (unknown-key faults, not mine). A fresh run with the Terminal-lane fix is compiling.

## 5. Final native counts (shared target dir, `repo capacity run`, one target per cargo run)
- `editor_commands`: 20 passed, 0 failed (restock job progress/cancel laws, strict listing from dispatch, pre-mount cancel with Terminal lane and terminal-empty state, cancel twice and after completion as benign no-ops, restock after a cancelled restock).
- `editor_actions`: 30 passed, 0 failed. `editor_windows`: 36 passed, 0 failed. `editor_app`: 15 passed, 8 failed (`interactive-job.unknown-key` on `setFilterModule` and `setFilterMinAvailability`, not Restock related; assigned to the editor-app agent).
- Benign Cancel: `dispatch_operation_cancellation` returns an empty success for a target that is gone, terminal or already cancelling; a foreign actor, instance or generation is still refused.
- Browser results for the final build (16) are the coordinator's all-journeys run; mine are not rerun. Wasm: needed for every framework change above (build 16 contains them).

## 6. Swallowed Cancel (build 16 browser run) - state at the end of my session
- Browser timeline (probe, en, delay 0): Cancel keydown/click at +1 ms after the control was seen, control unmounted at +525 ms, table 13 rows at +661 ms: the click reached the page but the restock still committed.
- Native finding (per-turn tests `a_cancel_listed_after_N_turns_wins`, N = 1,2,3,4,6,8,12,16,24,40): the first run gave 27 passed, 3 failed (N = 2, 3, 4): a Cancel sent while the worker session admission was still pending ended in a Fault `interactive-job.admission-capacity` ("refused by the process-wide session capacity"). Cause: `full-operation/🦀️.rs` retired the refused session with that fault even when `user_cancel_requested` was set.
- Fix in the source (not yet confirmed by a native run): a user-requested cancel in that branch records no capacity fault (publishes on the Terminal lane); `progress_pending` is also set when a resumable operation turns terminal, so the control is removed in the next render.
- NOT done: en/de "already finished" notice for a Cancel after the publish committed; native tests for cancel right before publish and cancel after commit as separate laws (the per-turn tests cover the former only partially); browser verification on a rebuilt wasm (needed: framework Rust changed).
- Blockers met: peer compile breaks (`window-kits-rich`, `3d-brep-representation`), the memory warden, a full data volume twice, a wiped shared cache. The last native retry wrapper ended without a result (capacity queue and interrupted builds). To finish: `repo capacity run --memory=3500 --cpu=1 -- env TARGETS=editor_commands ./restock-command-cancel-crate.sh` and read `🗑️generated/restock-command-cancel-crate-editor_commands.log`.
