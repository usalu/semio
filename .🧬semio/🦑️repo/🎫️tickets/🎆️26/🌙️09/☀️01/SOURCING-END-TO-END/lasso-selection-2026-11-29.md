# Lasso selection: three kinds stay selected (2026-11-29)

## Root cause
Not the lasso. Against 6081 the polygon drag draws one polygon, `activeUtility` is `selectLasso` and exactly the three enclosed kinds (KVH, IPE, casement) are selected, so containment is right. The failing precondition is the clearing of that selection afterwards.

The React shell's Escape ladder (`ShellHost/document-transfer-tabs/document-transfer-ref`, `handleAppKeydown`) first returns when `controlOwnsKeyboardEvent(event)` is true. That guard (`ShellHelpers/window-panes/keyboard-chords`) let any focused `button`, `[role=radio|checkbox|switch|tab]` own every ordinary key, Escape included. The journey arms the utility by clicking a toggle button, so focus stays on the Lasso/Select toggle and Escape never reached the ladder (end armed utility, then clear selection). Probe on 6081: Escape with the Select toggle focused left `activeUtility:"select"` and the three kinds selected. Step 3 failed for the same reason (selection leaked from step 2). A keyboard user who just armed a tool could not leave it with Escape: an accessibility bug.

The wgpu shell is not affected (its Escape handling does not use this guard).

## Fix
- `🛠️ShellHelpers/🪟️window-panes/⌨️keyboard-chords/🟦️.ts`: `controlOwnsKeyboardEvent` yields Escape (`controlYieldsEscape`) unless the target is inside a widget that closes itself: combobox, listbox, option, menu, menuitem*, dialog/alertdialog, `aria-modal`, `aria-expanded="true"` trigger, audio/video controls. Editable targets still own Escape (checked earlier). All other keys unchanged.
- `🌐️World3dHost/🎯️marquee-and-bridges/🟦️.tsx`: `pointInMarqueeRegion` exported (was private) so containment is testable.

## Tests
- NEW `🧪️tests/⌨️escape-ownership/🟦️.ts` (own jsdom window, no DOM runner): toggle, button, radio, checkbox, tab yield Escape; they still own Enter, Space, arrows, letters; input, combobox, menuitem, dialog content, expanded trigger keep Escape. `repo test-file`: 3 pass, 0 fail.
- NEW `World3dHost/🧪️tests/🧩️component/lasso-containment.test.ts`: polygon encloses exactly the right points, a polygon around no point selects nothing, concave notch excluded, rectangle method ignores the path. `bun test`: 4 pass, 0 fail.
- Existing DOM-runner tests that call `controlOwnsKeyboardEvent` (history-chord, keybinding-route) not run (no DOM runner for plain bun).

## Journey retarget (`journey-operations.ts`, no assertion weakened)
The ladder is deliberate (`journey-editing.ts` "the armed marquee tool ends first"): with a utility armed, the first Escape ends it and a second clears the selection. The journey pressed Escape once. New helper `clearSelection` presses Escape at most twice while kinds are selected and then still asserts `selectedKinds() == []`. It is used at the three places that cleared (step 2 precondition, after Select, step 3 precondition and end). With no selection it presses nothing, so Lasso stays armed for the first drag. Syntax checked only.

## Verification
- Live 6081 (15:56 build): reproduced; polygon selection and activeUtility confirmed. Fixed Escape behaviour could not be proven live because the host serves the old bundle; my attempt to simulate it by focusing the Grid tabpanel hung (focus on the tabpanel never resolved), so it is unverified.
- Native: tests above only. No Rust changed.

## Wasm / rebuild
No wasm rebuild needed (TypeScript only). The React frontend bundle served by 6081 must be rebuilt/redeployed for the journey to pass; then run `JOURNEY=operations <bun> $T/journey-operations.ts en` again.

## Open
- The step 3 empty-polygon drag and the keyboard-reachability step were not re-run after the retarget.
- `probe-lasso.ts` left in place; temp debug files removed.

## Update: "an empty polygon selected kinds" (rebuild 10/11, en + de)
Root cause: not the polygon. Probes on 6081 (corner, tiny and strip polygons, at the journey's exact Grid area) all select nothing, and arming Lasso with nothing selected selects nothing. The journey's Select step ended with `armUtility(select)` then `clearSelection()`. With the Escape ladder fixed, the first Escape now ends the armed Select utility. With no utility armed a left drag does not run the marquee (`world3dLeftPressOrbits`: no explicit utility means orbit), so the rectangle drag was no select drag. Probe: Select armed, Esc, Esc, drag gives Pool 3 active rows while the Grid record (`data-selection-json`) stays at 0 until the next re-render, and arming Lasso in step 3 refreshed it to the three kinds. Step 3 therefore read the stale record as "[] cleared" and then saw 3 kinds with no drag involved.

Journey fix (sequencing, no assertion weakened, one added): step 2 now clears first (`clearSelection`, Lasso ends, selection clears) and then arms Select before the rectangle drag; it also asserts the rectangle drag selects the three kinds. Live 6081 (build 11): `JOURNEY=operations` en and de, steps 1-4 PASS, step 6 PASS; step 5 (Cancel control) still FAILS in both languages (not in my scope; no Cancel control appears while Restock runs).

## Open product observations (not fixed)
- A left drag in the Grid with no armed utility reaches a state where the Pool shows the three kinds active while the Grid's own selection record stays empty: either the orbit drag selects (unexplained) or the Grid scene is not re-rendered. Unresolved.
- `interaction selection lost reason=store-readback-lost` is raised for a healthy selection: `interaction_readback_of_dispatched_domains_v1` returns the mirrored `vortex` domain besides `rows`, so `readback != dispatched` although all ids are there (`🕹️interaction/🧭️topology/🦀️.rs`, `interaction_selection_loss_v1`; reported by `revalidate_and_persist_interaction_state`). Likely a false positive; needs a domain filter on the readback. Needs a wasm rebuild if fixed.
- The wasm needs no rebuild for what I changed.
