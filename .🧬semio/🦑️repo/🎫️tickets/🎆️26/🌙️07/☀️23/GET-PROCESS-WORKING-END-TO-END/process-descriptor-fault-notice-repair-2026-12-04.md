# Process Viewer descriptor fault notice

Recorded 2026-12-04 05:40 CET.

The capacity-owned WASI diagnostic exited zero after instantiating the retained V4 component with the production browser probe. It verified the independently preserved component and vendor inventories and reproduced the exact earlier publisher mismatch. The only decoded difference was one missing array entry at `/manifest/apps/1/faultNotices/0` for `s.process.process3d@1/*#viewer`, with code `clipboard.copy.too-large`. The English and German notices and both localization views match the existing Viewer implementation. The held V4 workspace lease had already retired, so the diagnostic used the current production decoder with the retained and digest-checked V4 inputs.

The checked-in JSON now adds exactly that notice, with its existing field order and indentation. The checked-in SEMIO asset is the exact descriptor freshly emitted by the retained component. An independent Python comparison verified that adding the authored notice to the old JSON produces exactly the decoded guest object. The production descriptor helper decoded and re-encoded the new pack byte for byte and verified the paired JSON. The new JSON SHA-256 is `70171d0ed92568659617ffcbcfac64e6d3b51e24725cd5f51ff4b092161dfbf3`. The new pack SHA-256 is `fc5ed43ed129441379a411ce7ca334bbfb489fa0309310bec841549e2c25320e`. The prior pair is retained in the ticket artifacts for reproduction.

The new coherent candidate is `full-d1204-wasi-fault-v5`. It must capture source after the asset change, lock-check and build both WASI components, publish and verify both receipts, then run grouped Firefox including both History journeys. Companion controllers cover native-archive mounted Viewer, Chromium and the cold component. Each verdict is pending. The dev launcher independently owns the current native descriptor compilation.


The Process/Robotic controller is PID 46446, session 30337. The mounted Viewer controller is PID 47038, session 12228. Chromium is PID 47041, session 12427. The cold Process controller is PID 47037, session 48989. The source capture has a 1,024 MB request `412f7876-79ca-40cc-90d8-ecec6cbcc03c`; it was moved to the head through the scheduler’s supported priority command, retaining normal capacity checks. The completed diagnostic and the newly admitted Viewer archive request had their temporary priority overrides cleared.

The independent native progress run completed on snapshot `4c7cf01b6ad8`. Its executed test `process_workpiece_progress_exposes_exact_localized_cancellation` passed. This result is independent of the V5 browser candidate.


The first mounted Viewer controller was pointed at a previous failed archive run. It and its dependent Chromium controller were cancelled while both waited without children. The replacements use the live recovered native archive owner `full-d1203-viewer-disk-recovered`. The current companions are `full-d1204-viewer-fault-v5b` (session 89042) and `full-d1204-chromium-fault-v5b` (session 27632). Source capture, native archive compilation, Firefox and the cold-component controller retained their original ownership.


The Viewer prerequisite now admits the mounted check once the paired publication and native archive receipts are available. The grouped Firefox controller can continue independently on the same pair. A publisher that exits without a pair is still refused, and archive and identity validation remain in force. The regression reproduced the old blocking behavior before the change, then all three focused controller tests passed. The two waiting controllers were refreshed to load this change. The active tags are `full-d1204-viewer-fault-v5c` (session 71883) and `full-d1204-chromium-fault-v5c` (session 42005).


## Browser preflight and current candidate · 2026-12-04 05:58 CET

The grouped Firefox preflight passed against the repaired descriptor. It verified the action and shortcut inventory, matched 34 authored machine placements, and validated 1,182 steps across 30 scenarios with 50 staged fixtures, including both History journeys. This preflight did not launch a browser.

Opening the coordinator log under the grouped browser run’s result prefix made the fresh-run guard refuse it. A preflight reproduced the refusal, and the same check passed with the supervisor log outside that namespace. The coordinator now writes its browser log outside the grouped run prefix. V5 was cancelled before source capture, Cargo preflight or browser launch. Its source request and priority override were retired.

The active candidate is `full-d1204-wasi-fault-v6` (PID 93342, session 22112), with Viewer (PID 93340, session 37863), Chromium (PID 93336, session 28581), and cold Process (PID 93337, session 13412). It uses the same verified descriptor pair and the live recovered native Viewer archive owner. Source capture request `9de097cb-db65-4d07-a2b8-b329baa8da38` is queued under the existing memory policy.


The coordinator now signals an unsealed source holder immediately when cancelling, while sealed holders still receive their normal stop marker. The cancellation test used real subprocesses and checked that a queued holder acknowledged the signal and exited within five seconds. The active V6 owner retained its existing ticket.


## Robotic lock refresh · 2026-12-04 06:15 CET

V6 passed the Process locked graph with 1,043 reachable units, then the Robotic workspace refused its lock under `--locked`. The admitted offline resolver used a private copy and produced an 829-unit Robotic graph while leaving the live lock untouched. Independent TOML and manifest checks identified exactly two dependency-edge changes. The Mesh model no longer requires a direct owned Value dependency, and the stdio text artifact now declares Value. No package identity or version changed. The verified lock was installed after rechecking the live input bytes. Its SHA-256 is `b5b99723ff0d2d3bad0986541d8c4c86109b8ada08ad255d6f511175b401e79e`.

V6 and its dependents exited before component compilation. The new candidate `full-d1204-wasi-lock-v7` owns the current source capture (PID 42079, session 48854) and has already begun its first capture round using a normal 1,024 MB host reservation. The mounted Viewer, Chromium and cold controllers are live in sessions 48316, 10846 and 69697 respectively. The locked Robotic proof will come from the V7 snapshot.


## Reconciled Mesh source · 2026-12-04 06:34 CET

The V8 Process WASI compiler reached the Mesh model and stopped with E0428 and E0119. Its sealed model source contained two equivalent module declarations and two identical polygon retirement implementations. Comparing the complete model file against the live tree showed only the removal of the duplicate block. The live model is already reconciled, with one channel module and one retirement implementation in the type owner and neither implementation in the engine. Its SHA-256 at inspection was `675aeb6579f78959fa9a11acb1ec6aaa5a678236d289cf864e09cf708bc417e6`. No additional source edit was required for this failure.

The V8 source lease and all dependent acceptance controllers reached terminal status. V9 (`full-d1204-wasi-mesh-v9`, session 61914) has entered its first source capture round. Its Viewer, Chromium and cold run sessions are 25219, 35638 and 34316. The replacement must verify the model root in the held tree as well as both locks and the descriptor pack.

V9 sealed `sha256:d0bfa4313d4622d42e923e24167cdc79b2b633abcceb982faf16bed2ba31866f` with 178,213 files. Independent byte comparisons verified the reconciled Mesh model root, updated Robotic lock, and repaired Process binary descriptor in that held tree.

At 2026-12-04 06:38 CET, V9 passed both locked graphs on its own source digest with 1,043 Process and 829 Robotic reachable units. Process WASI compiled the reconciled Mesh model far enough to start the dependent Mesh engine, and recorded 36 unique compile starts at inspection. The earlier duplicate-module error is cleared in this build. The full Process compiler and subsequent publication tests still have no terminal result.
