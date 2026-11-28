# Requester fuel volume and viewer mount (2026-11-28)

Code reading only. Nothing compiled or run. The journey logs (`🗑️generated/journey-*.log`) no longer exist; the crossing log `guest-turns-tools/🗑️generated/guest-turns/c1-crossings.txt` and `c1-console.txt` are the only evidence, and they predate the clock fix.

## Task A: what keeps a silent crossing alive for 4.7 s

### Confirmed structural defect: the typed-operation continuation has no wall slice

- `TypedOperationGrant::turn` set `deadline_us = cx.deadline_us()`, the whole turn's deadline (`⚛️reactor/🏃️runtime/🧰️ops/🧾️typed-operations/🦀️.rs` around :241).
- `plugin_continue_typed_operations` (same file, :335 onward) stops only on:
  - `units >= 256` (`TYPED_OPERATION_UNITS_PER_TURN`, `🏃️runtime/📮️publication/🦀️.rs:18`);
  - the grant being `spent`, which needs a frame, effect, page or receipt;
  - `units > 0 && grant.expired()`, i.e. the whole-turn deadline.
- A unit that produces nothing (the `ef=0 fx=` crossings) is never "spent". So a stream of silent units runs until 256 units or the turn deadline. Silent units of about 18 ms each give 256 x 18 ms = 4.6 s, which matches the 4.2 to 4.9 s crossings.
- `TYPED_OPERATION_SLICE_MS = 8` (:214) is documented as "Wall milliseconds one turn may spend driving typed-operation units" and is referenced nowhere. The intended bound was never wired in. Every other quiet loop of the turn (`quiet_slice_open`, `🔄️turn/⏱️quiet-slice-turn/🦀️.rs`, 8 ms) is bounded; this one is not.
- The per-unit 4 ms wall (`INTERACTIVE_TURN_WORKER_WALL_US`, checked in `advance_typed_operation_publication_turn` and `drive_typed_operation_worker`) is only tested after a whole step, so one heavy step overshoots it. The 256 outer units then multiply that overshoot.
- Consistent with `📓️resume-continuation-2026-11-26.md` (22 s of 28 s inclusive in `advance_typed_operation_output_inner`) and with `📓️worker-cost-2026-11-26.md` (256 units per call).

Fix written (uncompiled): `TypedOperationGrant::slice_deadline_us(now, turn_deadline)` = `min(now + 8 ms, turn deadline)`, used by `turn`. Law `a_silent_typed_operation_run_is_bounded_by_the_executor_slice_and_never_by_the_whole_turn` (pure, in the same file, module `slice_deadline_laws`).

Effect and limit of the fix:
- A silent crossing becomes about 8 ms plus one unit, so the actor stays interactive, the host gets `more-work` turns, role switches and input run between them.
- It does not reduce total CPU. If the silent units are productive phases, total time is unchanged. If they are wasted, they are still wasted, only visibly.
- Risk: native laws that use `logical_now_us` and expect many units per turn may now stop earlier (the logical clock may not advance per read). Those laws need a run.

### Fuel volume: not identified by reading

Fuel is spent in units of 1 per phase or byte; there are about 2 M per crossing, so about 7 800 fuel per unit if 256 units run. Candidates, ranked, with what I could rule in or out:

1. Per-unit cost inside a retained command unit (most likely, unproven). The unit moves the whole `MountedTypedCommandFullOperation` out of and into `tool_operations` and runs the revalidation pass (`🧵️instance/🧾️typed-operations/📥️staging/📬️publication/🔁️stall-witness-and-unit-advance/🦀️.rs`, `advance_typed_operation_publication_unit`). The flowEvalResolve job (`✏️s/🔌️plugins/🌊️flow/.../✏️editor/🧵️retained/📬️resolve/🧵️job.rs`) calls `once()` up to 512 times per `step`, each charging fuel through `paid`. Ruled out as a cause on its own: its phases are bounded per answer (about 30 phases for a `done:false` reply of 86 to 87 bytes), so it finishes in one or two steps.
2. Steppable byte encoders. `FlowInvocationRequestWork` (`🌊️flow/🖥️host/📤️publication/📡️invocation/🧾️request-work/🦀️.rs`) pays one fuel per escaped byte and runs the length pass and the copy pass, and `next_demands` runs a third `chunk` lookahead per unit. A first (non-resume) invocation with a large `dependencyJson` costs about 2 x N fuel. The resume request is small (`inputJson` and `dependencyJson` are `""`), so this is NOT the per-answer cost, but it is the likely cost of the first BRep dispatch (about 85 s class turns). Worth a law with a 1 MB dependency.
3. Ruled out: the preview-eval run job is stepped once per turn by the tool-run driver (`⏯️tool-run/🧵️instance/👀️generation-watch-and-turn-driver/🦀️.rs:118-134`, one selected run per turn) and `port.wait()` makes a waiting job non-work (`has_pending_work`, `🔁️refold-finalize-and-entry/🦀️.rs:237`). Its per-step `observe_preview_eval` parse (status and eval JSON, `🧵️preview-eval/⏯️tool-run/🦀️.rs:680`) is real but it is one step per turn and consumes no fuel, so it cannot be the 2 M.
4. Ruled out: `HistoryFoldIndex` ledger scans (`slot_count` is `nodes.len()`, small), the `done:true` ledger scan in the receiver (phase 9).
5. Not confirmed, cheap to check: `host_with_session` plus `retire_cold` per tick (`⏱️tick-and-resolve/🦀️.rs` `step`, `evaluate_tick_with_seeds`). It clones the host snapshot once per hop; I found no per-fuel loop in it.

The browser already prints the discriminating evidence: `[TRACE] typed-operation silent units=N instance=I <diagnostic>` (`trace_silent_typed_operation_unit`, powers of two from 64) and `[TRACE] typed-operation <verb> advanced N units with no change: stage=... flags=... fuel=... grant=...` (`advance_typed_operation_publication_unit`). Neither appears in `c1-console.txt` or any kept log. Next run: keep the console and grep both. `units=` reaching 128/256 confirms the silent-unit hypothesis; the `<verb>` and `flags` name the operation. Add `[DEBUG]` per-unit fuel deltas keyed by `TypedOperationUnitKind` if the trace is silent.

Confidence: silent-unit unbounded wall slice as the reason the crossings last 4.7 s: about 70 %. The slice fix shortening the crossings: about 85 %. The fix shrinking the 14 s per delivery or the 85 s to the next invoke: low (about 25 %), because total work is not reduced. Root cause of the 2 M fuel: not identified.

## Task B: the viewer does not mount in row 1

- Mount path: `mod+alt+v` is the keybinding `playground.navbar.roles.viewer` (`🧰️framework/🔨️modules/🖱️ui/🔨️modules/🕹️control-keybinding-context/🟦️.tsx:200`). It runs `runSessionAppSwitchV1` (`🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🔀️surface-switch/🟦️.ts`).
- Step 1 of that switch is `quiesce(current)`: it polls the session-work ledger (typed operations and extension invocations of the predecessor) for up to `SESSION_SWITCH_QUIESCE_BUDGET_MS = 12 000` ms. If anything is still pending it returns `status: "draining"`, creates nothing and leaves the editor mounted. The doc says the user's next press succeeds.
- In row 1 the editor session is mid-evaluation (`inFlight 2`, units 4/7, extension answers delivered 14 s apart, 85 s to the next invoke). The invocations stay pending for far longer than 12 s, so the switch is refused with `draining`. The probe presses the chord once and waits 20 s for `window:procedural-view-preview` (`react-journey-probe.mjs:555-556`), so it fails with "viewer not mounted". Generate mode mounts because a mode switch does not quiesce.
- The viewer itself has no gate on a first mesh or surface event: `👁️viewer/🎭️modes/👁️view/🪟️windows/👁️preview/🦀️.rs` `render` always builds a `World3d` surface with `status_json` through `preview_window_status_json` (`🧵️preview-eval/📈️status-json/🦀️.rs:239`), so `[data-status-json]` and `data-surface-id="window:procedural-view-preview"` appear as soon as the role switch happens.
- Verdict: not a viewer defect. It is a consequence of the slow requester (Task A). Whether `draining` was the actual outcome is unconfirmed (the trace step `quiesce` prints `pending:N`; the logs are gone).
- Probe change (applied, syntax checked with `node --check`): the probe now repeats the chord up to 3 times, like the user would, and records `modes.viewerPresses`. It does not hide a persistent failure: 3 refused presses still fail the row.
- A product-level alternative if refused switches keep happening with long evaluations: make quiesce cancel the predecessor's ephemeral preview evaluation (`previewEval` run and its extension invocations) instead of waiting. That is a design decision and was not done.

Confidence: refusal by `draining` as the cause: about 75 %. The viewer needing any first mesh: ruled out by reading (about 90 %).

## Files changed

- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🏃️runtime/🧰️ops/🧾️typed-operations/🦀️.rs` (slice deadline plus law, uncompiled)
- `react-journey-probe.mjs` in the ticket folder (chord retry)
- this note
