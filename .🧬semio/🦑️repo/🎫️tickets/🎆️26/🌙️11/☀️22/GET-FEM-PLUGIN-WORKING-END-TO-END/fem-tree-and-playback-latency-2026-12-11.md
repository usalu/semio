# FEM tree-row selection and results playback latency (2026-12-11)

Probes kept in `matrix-v3/`: `tp-tree.mjs` (per entity row, page-clock first effect + turn stats), `tp-timeline.mjs`, `tp-lat-tree.mjs` / `tp-lat-step.mjs` (per-turn log, hops, CDP profile), `tp-refresh-who.mjs` / `tp-refresh-who2.mjs` (stack of every ui-refresh request), `tp-diag.mjs` (guest `[TRACE]` console), `tp-lic.mjs`, `tp-gt.mjs`, `tp-enq-tree.mjs`, `tp-wprof-step.mjs`. Outputs in `🗑️generated/tp/` (delete with the ticket). Machine was shared (peer matrix run + my cargo build), so absolute numbers are inflated 1.5-2x; structure is stable.

## Class A: tree-row selection (2D 245-870 ms, 3D 590-990 ms)

Same route as a canvas pick: ONE `interactionSelect` action (not a job route), enqueued ~55 ms after pointerdown. Breakdown of one 2D loadCase click (production React already served):

| segment | cost |
| --- | --- |
| main thread, click to command enqueue | 50-60 ms (one LOAF 60-100 ms: React discrete event + `shared-border commit`) |
| tree expand toggle: a parent row click calls `setOpen` -> tree-window scheduler -> partial refresh of the Artifact body, queued in the guest AHEAD of the select | 140-160 ms guest (loadCase, combination, other parent rows; leaf rows such as node do not pay it) |
| `interactionSelect` guest turns r463/r464 | 186 + 118 ms, 12.5k + 16.2k copied items, 2.85 MB: the page-ingress view cache miss (typed route), already fixed in source (`fem-2d-click-and-view-cache-2026-12-11.md`, READY FOR WASM), not yet in the served wasm |
| action-declared refresh: still names `results-panel` and `framework.body.history` in the served wasm (source narrowed by `fem_interaction_scope`, `fem-pick-pipeline`) | 70-150 ms guest for 4 panels + 2 windows |
| patch install/paint of model and results canvases | 57-73 ms each (software GL, headless) |
| trailing `settled` refresh of the Artifact body, inspection refresh, then a FULL refresh from `panel-reveal-and-tool-tabs` | 90-280 ms guest AFTER the effect; they delay the next interaction (matrix rows run back to back) |

Main thread is not the limit: total non-idle main thread over a whole click is about 400 ms of which `sel` probe 40, React 81, `shared-border commit` 73.
The 52 `LocalInteractionQuery` commands per click are the paged read (256 B pages, bytewise retirement) of a 363-495 byte capture; they come after the heavy turns and do not gate the inspection.
Guest call trace: ~1040 `poll`s and 126 turns per click, 46 clock imports per poll (47k `operationClockUs` calls).

## Class B: results playback (2D/3D step 330-490 ms warm, first step 735-990 ms)

`Step +` = `setResultAnimation` window-config edit, then the results body re-renders in the guest and the canvas surface is patched. Per step (2D): action invoke 41-73 ms; ONE guest turn of 180-250 ms (17-21 polls, 512 drive steps, only 58-387 items copied: compute/settle, not copying; `[TRACE] reactor more-work streak=93 sources=["typed_operation"]`, `typed-operation silent units=64..256 op 'setResultAnimation' Worker`); refresh 58 ms; patch install 17 ms + paint 17-22 ms. The frame is not a rebuild of a scene: it is the typed-operation settle of a window-config edit (about 93 more-work turns, 600+ silent units, 10-12 ms each) that dominates. First step after opening Results is 2x the warm one (lazy wasm compilation of a 166 MB module; no safe pure warm-up exists).
wasm has no name section (stripped), so the worker CPU profile only gives `wasm-function[n]`; the per-stage trace needs a native run.

## What was done

- No code change kept. The native attribution lane (`C:\t\tp`, a `playback_step_profile_2d` law in `command-cost`) failed to build because a peer's in-flight `semio-framework-job` edit (`OriginalJobReturnOrigin::admission_phase` missing) broke the crate for the whole window; retried 3 times over 20 minutes, then removed the law (nothing uncompiled left) and deleted the lane.
- Verification: `boot2d-probe.mjs` converges (`Converged 23 / 512`), 3D boots in all probes. `run.mjs --only tree,res` was NOT run (a peer `run.mjs 3d` was active the whole time, and no fix to verify).

## Next steps (ordered by expected gain)

1. Republish the wasm with the view-cache fix and the narrowed pick scope (already READY FOR WASM): removes about 300 ms of guest work per select, re-measure with `tp-tree.mjs`.
2. TS: when a tree row both selects and toggles open, enqueue the select action before the open-state refresh (`Tree/🌲️/↕️sortable-item` `setOpen` then `item.onClick`; scheduler `setOpen` flushes immediately), or fold the open toggle into the select's refresh scope: -140 ms for parent rows (loadCase, combination), the slowest tree rows. Needs a unit law on `createTreeWindowSchedulerV1` ordering.
3. TS: drop the unconditional FULL refresh in `panel-reveal-and-tool-tabs` after a selection (90-130 ms guest right after every select).
4. Rust: typed-operation settle for a window-config edit (93 more-work turns, silent units) - profile natively with `SEMIO_COMMAND_COST_TRACE` once `semio-framework-job` compiles; add `command_cost::` ceilings for `setResultAnimation` then.

## Round 2 (coordinator: implement)

TS fixes, live on reload, with unit laws:
1. Order. `Tree/🍃️item` and `Tree/↕️sortable-item` row clicks now call `onClick` (the select) before `setOpen`. The shell's tree-body refresh (`ShellHost/🧩️shell-core-state`, scheduler `refresh`) runs through `runAfterInputsSettledV1` (`ShellHelpers/🌳️tree-windows`): it waits for the user inputs in flight on the input ledger (cap 1.5 s), so an open-toggle or window-report refresh never queues in the serial guest ahead of the click's own command. Measured (2D loadCase): the pre-select 140-160 ms artifact refresh is gone, invoke starts about 70 ms after the click.
2. No FULL refresh after a select. `leftoverInspectionRefreshScope(ids, inspectionBodyKeys)` returns a partial refresh of only the Inspection body (full only when the app names none); `panel-reveal-and-tool-tabs` passes the Inspection body keys. Measured: the 90-130 ms full pass is now a 30-45 ms inspection pass.
3. Trailing refresh: needed (it re-sends window reports for newly opened/shown rows; the Inspection form rows appear only after it). It is now low priority (behind inputs) and coalescing: scheduler `stamp`/`markCovered`/`coveredSince`; a pass that already refreshed the body since the owed change makes the owed refresh redundant (`refresh.hop` skipped, `settled` called).
Laws: `ShellHelpers/🧪️tests/🪟️tree-windows` (4 new, 25 pass), `Tree/🧪️tests/click-order.test.tsx` (1, passes; fails on the old order), `Tree` suite 8 pass, leftover scope assertions added in `leftover-overlay-scopes` (not runnable standalone, helper file).
Browser (2D, loaded machine, peer `run.mjs 3d` active so `--only tree,res` NOT run): first effect warm A 574-687 ms, B 549-608 ms vs 745/633 before; remaining chain is invoke (guest, view-cache wasm pending) then the 4-panel + 2-window action refresh (250 ms; shrinks with the narrowed scope in the pending wasm), then the inspection window-report refresh.

Rust (typed-operation settle of a playback step, 93 more-work turns): NOT done. The native lane `C:\t\tp` could not complete a build in about 1.5 h: peer crates broke in turn (`semio-framework-job` admission_phase, then `semio-os-store-replay` E0061, then `semio-plugin-window-config`), six retries. The law is kept as `tp-playback-profile-law.rs.txt` (append to `command-cost`, run with `SEMIO_COMMAND_COST_TRACE=1`; it was removed from the tree because it never compiled). Lane deleted. Next: compile it, read the per-phase trace, then cut the settle with chained steps inside the turn grant (as admission), with `command_cost::` ceilings.

## Round 3 (native trace, root cause, decision, status)

Lane `C:\t\tp` (deleted), `-j 2`, peer breaks fixed on the way (see end). Laws live in `✏️editor/🧪️tests/⏱️command-cost`: `a_playback_step_costs_a_bounded_window_config_write_and_requests_no_full_refresh` (ceiling at measured +15%: 89 turns / 371 host / 9 550 items / 2.22 MB, regression guard only), `playback_step_profile_2d`, `playback_tick_profile_2d` (profiles, `--nocapture`, `SEMIO_COMMAND_COST_TRACE=1`). 2D `editor_app`: 157 passed, 0 failed.

Native numbers (one command, items / settle turns): camera write 1 225 / 19; playback step 8 277 / 77 (every step, not only the first); result-display change 2 234 / 35; clock tick on the transient lane 1 016 / 17 (camera class).
Root cause: the playback step is a persisted window-config write whose mutation owns heap content (`Box<Patch>` with the nullable source id `Option<String>`). The generic field-set edit (`ConfigApplyEdit`) clones and exchanges it node by node (clone 216 and edit 361 items) while the model window's `Copy` + `#[retained_clone(bitwise)]` camera mutation costs 2 and 8. Phase and playing are ephemeral view state; they belong to the transient lane, whose tick is already camera class.

Decision (coordinator): move `phase`, `playing`, `reverse` out of the persisted config into the transient state (`FemPlaybackClock` gains `playing`; absent clock = rest at phase 0); config keeps durable `speed`, `loop_mode`, `waveform` as a Copy `FemPlaybackSettings`; a step writes the transient only, never the config. NOT implemented, on purpose: the change is cross-cutting (87 use sites in 2D and 3D: `FemResultsAnimation`, config schema/patch/diff/inverse, `effective`, `captured`/`remember` shadows, `set-result-animation`, `result-animation-tick`, results window body and panel readers, play-app dispatch, plus about 15 unit tests per dimension) and cannot be landed half-way in the shared live tree without breaking every peer's build; each native verification cycle is 15-20 minutes. It needs a dedicated pass with the full design below, not the tail of this ticket.

Design to implement (2D then 3D at once):
1. `semio_s_fem_app_surface`: add `FemPlaybackSettings { speed, loop_mode, waveform }` (Copy, same derives as `FemResultsAnimation`); `FemPlaybackClock` becomes `{ phase, playing, reverse }`; `FemResultsAnimation` stays the composite the readers draw from (`compose(settings, clock)`), with `start()` and `amplitude()` unchanged.
2. Window config (2D, 3D): `animation: FemResultsAnimation` becomes `playback: FemPlaybackSettings`; patch, `against`, `absorb`, `apply`, `inverse`, `replacing`, `is_empty` follow; `effective()` returns the drawn composite, `addressed_animation` becomes `addressed_playback` (settings only).
3. Commands: `set_result_animation_step` merges the payload into the composite (config settings + transient clock or rest), emits a config mutation ONLY when a setting changed and always the transient clock; `result_animation_tick` no longer parks into config; remove `captured`/`remembered` animation shadows (the panel reads the transient snapshot).
4. Laws: step costs at most the tick ceiling +15% (about 20 turns / 1 170 items); `a_playback_step_publishes_no_window_config_write` (scopes and `window_config_generation` unchanged across a step); history ledger unchanged by a step; settings edit still one config write.
5. TS: none found reading `animation` from config (verify with grep after the schema change).

TS side from rounds 1-2 is live (see above). The browser run `--only tree,res` is pending the next wasm publish (and no other `run.mjs`).

Peer breaks fixed (consistent with `hub-compile-unblock-2026-12-11.md`): `artifact-app-laws` re-export of the missing `load_paged_document` removed (no definition or caller exists) and the store cost helpers re-exported again (`take_batch_branch_costs`, `take_seal_*`, `take_preparation_phase_costs`, `take_last_seal_bytes` + types; dependency `semio-os-store-snapshot-clone` added to the testing crate); `SceneDoc::merge_carrier` takes `impl AsRef<str>`; `pack-scan-and-fold` extra `turn_quote_verdict` argument dropped; xml sqlite native reader `source: None`.

NOT READY: tree-row ordering and refresh fixes are live (TS) and the 2D editor_app suite is green with the new step law, but the playback settle cut (phase/playing to the transient lane, 2D+3D) is designed and measured, not implemented, and the 3D suite and `--only tree,res` were not run.
