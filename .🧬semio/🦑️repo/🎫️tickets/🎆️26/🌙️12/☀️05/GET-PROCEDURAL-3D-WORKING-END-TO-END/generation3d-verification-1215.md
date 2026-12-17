# Generation 3D Verification

The 3D journey, Rust package test, and plane-marker fixture test were launched via repo. All three waited at consistent source snapshot capture; no test result or product failure was observed. The 3D artifact contains no stale `native_owned = semio_framework_pack_json` attribute.

The prior status report records mount, examples and inspection passing in English and German; evaluation, edit, undo-redo and export timed out because evaluation was slow. Those results do not establish current end-to-end success.

The journey later reported `snapshot-base-lock-busy` and fell back to the live tree; it then entered the capacity queue with no spare memory.

Rerunning the plane-marker fixture test with `SEMIO_SOURCE_SNAPSHOT_MODE=off` passed: 1 test, 0 failures. The journey graph plan was subsequently admitted.

Direct filesystem check of all eight paths in the 3D journey manifest confirmed each exists, including the five evaluation, editing, history and export cases.

The tessellation request, mesh provenance and wireframe fixture tests also passed (3/3).

## Native journey harness inventory

Hub boot-deadline drives open, acknowledgement and idle with a per-turn ceiling. Idle-turns loads and renders the mushroom example, bounds settling to 512 turns and measures 512 subsequent idle turns and retained memory. Close-ladder replays multiple documents and bounds retirement and close cost. None drives the composed external flow, brep and math extension responses or asserts Mesh Workbench and Box Fillet evaluation complete. The last reported behavioral gap is 5–8 seconds per evaluated node, which exceeded the edit, evaluation and export journey budgets. A faithful native regression needs a host extension driver and measured fixture ceilings; a fabricated artifact-only turn ceiling would not reproduce that path.

Native serve could not activate: its changed flow and math components required rebuilding, and Cargo preparation failed because `wasm-bindgen-futures v0.4.76` was absent while `--offline` was specified. Port 6018 never opened, so browser cases did not run.

Staged publication on port 6020 (not all extensions activated): Mesh Workbench failed in English and German at the six-second evaluated-node count: expected 7, observed 2 and 4 respectively. This does not verify current source because the activated build is staged.

Staged Box Fillet likewise failed in both languages at step 6 after 6000 ms; no last observation was reported.

Staged edit failed in both languages before the edit at step 4, exceeding its 5000 ms expectation. An existing `g3d-example-switch.ts` records node states over a configurable duration; it now accepts `SEMIO_TEST_SERVICE_ORIGIN`, and a 60-second run was queued to distinguish delay from a stall.

Canonical journey exited 75 during project graph planning: the unrelated DIN4108 sqlite snapshot test imports missing `🧪️tests/🧫️fixtures/🌡️minimum-cases.json`. The native caller grant was never reached.

Staged mount passed both languages. Undo-redo failed in both languages before history interaction at the 4000 ms evaluation wait; German showed 6 of 7 evaluated. The 60-second diagnostic did not start because the memory warden held it past the 300-second capacity wait. The 3D Rust target was refused at 1029 owners against its 1000 default budget, before tests.

Staged export failed in both languages before download: 4 of 5 nodes evaluated at the 5400 ms deadline. Examples passed in German but the English picker click timed out; these cases overlapped another browser under high host load. Remaining concurrent cases were cancelled to prioritize the long probe sequentially.

Final staged case verdicts: mount 2/2 pass; examples 1/2 pass (English picker click timeout); mesh-workbench, box-fillet, edit, undo-redo and export each 0/2. Evaluation-driven failures occurred before later interactions. Inspection was cancelled without a result. Both attempts to start the longer probe were capacity-blocked and cancelled; the second was cancelled to release the server for a fresh build.

## Live route and bounded continuation audit

The editor and viewer register only preview window transient owners; all three declare transfer owner birth demands and explicit preparation and retirement factories. EditorApp and ViewerApp adapters delegate window config registration to their respective traits, whose defaults register none. No Generation 3D window config owner appears in the artifact subtree, so the specific Generation 2D missing config disposer birth is not evidenced in 3D.

A `Generation3dFlowEvalWindowWork` is born per command, owns `MountedPreviewTick` until its paid stepped close, and retains the cross-command session in the instance owner. Current FlowEvalResolve and FlowTessellateResolve fold their answers, wake the run, publish scope and complete; they do not call the old inline helper, despite a stale comment claiming otherwise. The viewer twin follows the same fold-and-complete route. Git HEAD already had this behavior; current local changes add funded receiving and a repeat-tick shortcut. The original inline helper is orphaned and calls the synchronous cold tick path, including cold host retirement and a loop around finish; reconnecting it would not respect original turn bounds or cancellation. The staged evidence shows missed deadlines but does not establish that the additional dispatch is their cause, especially with incomplete activated extensions and host pressure.

The bounded implementation should add a phase to editor and viewer response work: after the last successful fold, check the session latch and original remaining turn reserve; if admitted, arm exactly one next tick and advance the existing `MountedPreviewTick` over funded steps with cancellation/yield and stepped close. Publish the outcome into the same addressed window transient and return extension invocations; if not admitted, preserve the debt for the existing run job. Route demand selection and close must follow the active phase, including partially received output, pending publication and host custody. Denied admission, a non-final answer, foreign window and cancellation must never claim a second tick. A persistent host cache is a separate larger change: any replacement must key document/provisional/registry revisions and retire the displaced host through the existing close slot before replacement.

Smallest useful red witness: extend the existing original editor work fixture around `Generation3dFlowEvalWindowWork` with a two-level fixture graph and a paid final `FlowEvalResolve` for its first wave. Drive the actual work under `OriginalJobFixtureCaller`, using the existing `preview_eval_host_rebuilds()` and UI/publication census: on an admitted final response, assert the next-wave invocation and matching addressed window publication emerge from that response without a separate `FlowEvalTick` command; on current code it completes with scope only. Mirror the viewer route. Fixture variants should cover another outstanding response, expired turn, cancellation and foreign window, verifying no duplicated dispatch or unbounded turn and complete stepped retirement. The existing mounted tick budget law exercises the tick in isolation, and the session inline-admission laws exercise the latch in isolation; neither currently drives the live response work, so neither is a red witness for this missing integration. No build was started for this read-only audit.

The stronger measured candidate for the original latency is the response lane cadence in `📓️status-and-speed-1215.md`: MeshBox dropped from about 5 seconds to 1.2 seconds when responses progressed within quiet slices. Current source already repeats `advance_responses` through that slice and includes the capture gates; the staged publication does not prove whether those newer changes were activated. Fresh-source 3D measurement should precede an inline restoration.

## Fresh settlement probe

`g3d-settlement-probe.ts` combines the existing example switch and guest-turn observers. It takes the service origin through `SEMIO_TEST_SERVICE_ORIGIN`, enables existing diagnostics with `G3D_DIAG=1`, and accepts optional example label regex, duration seconds, expected evaluated-node count and language. It prints node changes, settlement time and observed guest and invocation counts. Invocation counts are only meaningful when `countsObserved` is true; the historical `performInvocation settled` signal was not found in current source. Bun transpiler syntax check passed; no browser or server was started in preparation.
