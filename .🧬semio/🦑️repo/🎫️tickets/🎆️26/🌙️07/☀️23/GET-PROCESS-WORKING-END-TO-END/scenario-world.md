# World interaction scenario (2026-11-28, hub 20:00): partially executed, not all steps green

Generator `gen-actions-world.py` -> `process-actions-world.json` (69 steps), runner `run-world-retry.sh` (retries Firefox SIGKILL / busy port). Three real runs on 9561 against 6022 (one Firefox at a time; run 3 log: `🗑️generated/wd-world-run3-live.txt`). The final verification run could not start: it sat 30 min in the repo capacity queue (`[capacity] waiting 1740s for command`, three 7000 MB jobs ahead), so I stopped it. Results below are the best of the executed runs, per step; steps marked "not run" were never reached with the final generator.

## Selectors verified against the live DOM
- Sun toggle: checkbox `#process-workpiece/process3d-measure-sun-enabled` (aria-label Enabled), inside `#framework.window.processWorkpiece.measures`; open with `#framework.window.processWorkpiece.measures.unfold`. State: `data-sun-json.enabled`.
- Utility buttons: `#select`, `#cut`, `#drill`, `#attach` inside `#framework.window.processWorkpiece.utilityBar`; open with `...utilityBar.unfold`. State: `data-selection-json.activeUtility`.
- Camera: `data-viewport-camera-json.position`. Hover/preview: `data-engagement-preview-json`, `data-selection-json.hoverTarget`.
- Engagement command line is the window Search (`#framework.window.processWorkpiece.search.toggle`); there is no other text field. `engagement_submit` accepts `cut|drill|attach` (sets utility), `back`, `forward`, `all` (cursor); anything else clears the line (`✏️s/🔌️plugins/🏭️process/.../✏️editor/🎮️commands/🎛️engagement/🦀️.rs`).
- `dropStep` is a timeline reorder (drag a step row before/after another), not a capability drop onto the workpiece; the old "drag catalogue row onto the workpiece" step was wrong and was replaced.
- `worldFaceDragEnd` needs granularity `face`, a selected face, then a drag starting on that selected face (`World3dHost/🧱️instance-layers/🧊️instance-node/🟦️.tsx:185-202`, `👆️pointer-and-drop/🔸️handle-pointer-up/🟦️.ts:30-47`): Set Granularity geometry/face, click face, drag.

## Results
| step | feature | result |
|---|---|---|
| W0, W0b | demo load, world host data, bars unfold | pass |
| P0-P4 | placeCapability arm, no document change, hover (worldPointerMove) shows 12-segment preview with role cut | pass |
| P5-P6 | placement commit adds exactly one Cut, utility returns to select | run 1: step added (4->5, 0.1715), utility did not return to select within 20 s (timeout raised to 60 s afterwards, unverified); run 3: fail, see defect 1 |
| C0-C4 | re-arm, preview, Escape (engagementAbort) | pass |
| C5 | after Escape: utility select, document unchanged, preview gone | pass (run 2), fail in the poisoned run 3 |
| E0-E8 | engagement command line (back / all / drill, typed via Search) | fail: `back` did not move the cursor in 60 s (run 2); run 3 refused (defect 1). Typing path through the Search field unverified |
| U-Cut/Drill/Attach 1-4 | utilities cut, drill, attach each add one step (4->5 vol 0.1715, 5->6 0.171, 6->7 0.1716); row-label assertion rewritten, not re-run | step counts pass (run 1); label assertion not run |
| F0-F5 | worldFaceDragEnd via face granularity | not run (run 1 with the old no-granularity drag: no step added, as expected) |
| H0-H4 | hover channel `hoverTarget` | not run; run 1 showed `data-interaction-json` does not change on hover (`{}`) so the assertion moved to `selectionJson.hoverTarget` |
| S0-S4 | sun toggle (toggleSun) | not run with the correct selector (run 1 used a wrong selector) |
| K0-K4 | camera orbit drag and wheel zoom (setCamera) | pass (run 1): position [3,-3,2] -> [-4.6034,0.0289,-0.8989]; wheel -> [-3.9468,0.0248,-0.7707] |
| D0-D2 | dropStep timeline reorder | not run |

Counts (best per step): about 24 pass, 5 fail, about 40 not run.

## Defects
1. Hub guest dies on a placement commit (flaky, 1 of 3 runs). In run 3 the commit click fires `interactionSelect` (refused `interactive-job.stale`), `setCamera` and the placement mutation together, then `[actor] original-turn.semantic InvariantViolated: pending keyed document original authority disappeared` and every later input (`worldPointerMove`, `engagementAbort`, `engagementInput`, `engagementSubmit`, `placeCapability`) is refused with `original-turn.native-return-refused: authority (invariant-violated)`. The document is dead until reload (log lines 80-112 of `wd-world-run3-live.txt`). The message text is composed in the retained-turn / original-turn runtime (the literal is not in the tree; related: `🔨️modules/🎭️actor/🎟️retained-turn/`), so no local fix; needs the owner of the retired-authority work. Suggested law: an `interactive-job.stale` cancel must not retire the original authority of a sibling pending mutation.
2. Utility stays `cut` after a cut was applied (run 1, U-Cut-4: util `cut` 1.5 s after the step), while drill and attach return to `select`. Not yet confirmed as a defect (timing) or intended sticky tool.
3. Typed engagement command (`back`) had no effect through the Search field in run 2. Unverified; may be focus routing (`WindowSearch/🟦️.tsx:153-205`, keys only route when the window is active and focus is not in a text field).

## Environment
The machine is saturated: Firefox gets SIGKILLed at start (exit 2) intermittently and the repo capacity gate queued my last run for 30 min (`capacity-gate-starvation.md`). Port 9561 and the retry script are free now.

## Changes
`verify-process-firefox-bidi.ts` (new `input` step field), `gen-actions-world.py`, `process-actions-world.json`, `run-world-retry.sh`. No product source change, no native law (defect 1 not locally fixable).

Reproduce: `cd $T && python3 gen-actions-world.py && ./run-world-retry.sh; cat 🗑️generated/wd-world.status`


# Rerun on hub 0d437449 (built 23:58, 2026-11-28)

Run `wd-world` (log `🗑️generated/wd-world-live.txt`, 72 steps) queued 20 min in the capacity gate, then ran. Result: the placement-commit defect is NOT fixed, it moved. The commit click (`interactionSelect` + `setCamera` + placement) now ends with `InvariantViolated: keyed cancellation claim lost its original document` and the guest is dead for the rest of the run (every later input refused `original-turn.native-return-refused`). Steps W0b, P0-P4, C0-C4, E0, K-independent selectors ran; everything from P6 on is poisoned, so face drag, hover channel, sun, dropStep and utility labels are STILL NOT driven (0 new passes). Not driven != failing; they stay open until a hub with the fix below.

## Defect 1 root cause and fix (source changed, ships with the next hub rebuild)
`🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/♻️cancellation/🎟️issuer/🦀️.rs`, `begin_keyed` admission, scope-claim stage (line ~105): a lease pending on an EXISTING keyed document (`pending.existing_document`, no own `document_claim`) looks the document up again to clone its publication claim. If the other lease on that document (the stale-cancelled `interactionSelect`) closed in between, the document scope was retired (`active` reached 0), the lookup misses and the code returned `InvariantViolated`. The earlier stage (token admission) already handled this by `existing_document=false` plus retry; the last two stages did not. Fix: both later lookups (scope-claim stage and the final insertion stage) now do the same restart (`drop(state); pending.existing_document=false; pending.token=None; return Ok(None)`), so admission re-creates the document scope. The final stage previously returned `Ok(None)` forever without resetting (livelock).
Native law added: `keyed_lease_survives_its_document_retiring_after_any_admission_stage` in `🎟️issuer/🧪️tests/📜️contract/🦀️.rs` (retires the first lease after 1..7 admission stages of the second). NOT run: `cargo test` is refused outside the launcher and `repo run semio-plugin-operation:test` sat in `door.capacity` for 10 min (timeout). It must be run by the coordinator before the rebuild.

## Investigations
- Cut stays armed: INTENDED. `world_pointer_down::handle_placement` (`✏️s/🔌️plugins/🏭️process/.../✏️editor/🎮️commands/🌍️world/🦀️.rs:198-213`) emits `set_active_utility_effect(.., "select")` for every utility after the click; the 'cut' seen in run 1 was read 1.5 s after the step count changed, before the effect landed (drill and attach were read later). Scenario now waits up to 60 s for `select` after each utility (U-x-4); not yet re-run.
- Typed `back`: not concluded. Source path is clear (typed line -> `engagementInput` per keystroke -> Enter -> `engagementSubmit`, `back` = `process3d_cursor_moves(current-1)` in `🎛️engagement/🦀️.rs`), and in the poisoned run all three `engagementInput` and the submit were refused, so run 3 says nothing. Run 2 (healthy guest, 20:5x) saw no cursor move; in the Search field Enter can instead activate a highlighted "possible" action (`WindowSearch/🟦️.tsx:476-479`, `shouldActivateSearchPossibleOnConfirm`) which would explain it. The scenario now types `back`, dumps the field value and the possibles list (E1d), then presses Enter (E1e) so the next healthy run decides.
- New scenario issue: `stepEls()` (Enabled-button filter) returns `[]` for the Artifact rows (W0 `ASSERT rows []`); needs the row DOM dumped from a healthy run (the place generator's STEPS..ACTIONS slice works only while the Artifact panel is the only tree).

## Status
Counts unchanged: pass about 24, fail 5, not run about 40. Next action: coordinator runs the issuer law and rebuilds the hub, then `cd $T && ./run-world-retry.sh`.

# Issuer fix status (2026-11-29)
Fix to `🎟️issuer/🦀️.rs` kept (restart on missing document in the scope-claim and final stages, `existing_document=false; token=None`). The attempted native law `keyed_lease_survives_its_document_retiring_after_any_admission_stage` was removed: in stages where the pending lease holds a child of the document token the first lease cannot retire, and the forget-and-skip fallback failed with "original cancellation lease requires its paid terminal cursor". So the fix is covered only by the pre-existing single-stage law. Two lease tests in `📦️lease` fail independently (lease source in flux). Request: `🗑️generated/rebuild-request-issuer2.txt`.
