# RS90 result (12/08)

Method: `precheck --tip <id>` for the simulated pre-stage content, `git merge-file -p` (stage, base blob, tip), conflicts resolved by hand, base blobs and stage.json hashes refreshed. Precheck (`conflicts.py queue.txt 400`) at 03:00.

| id | cause | action | state |
|---|---|---|---|
| AP5a | recheck/typecheck-baseline import and 3 call lines vs live landLive* wrapper; later live added tolerateLanded/observe | kept stage's shared sealed reader; removed the unused landLive import; `land/📖️live-read` now delegates to the sealed reader (AP5b still imports it); `observe` uses liveReadBufferV1; tolerateLanded dropped as live did | `repo stage typecheck` passed; sealed-read law test 8 pass; precheck OK until in-flight batch B021526 (FS1/stage land file) appeared: `chain-conflict:land@1203/FS1/stage`, base==tip, waits for that batch |
| FX9d | identity/suites imports | union of live's new imports with the stage's createRequire cycle-break; dropped the now-unused static import | precheck: only knock-ons `command@MM1d4`, `test-file@SK1c` (their parents MM1b7/SK1a fail, not mine) |
| N5f | offload/client/script.ts hunks | live lines taken (cause memo, busy 429/503), stage's `bound` doc sentence merged into the client doc comment | precheck: `offload@OPS2b`, `unit-cache@PS1d` knock-ons (PS1d's stale tree bakes in N5f script.ts; roots OPS1a/FO1e/H445A0q are other lanes) |
| LR1b | no-base lease files; live moved to explicit machine root + private repository workspace | dropped lease-directory, outside-checkout, transaction, nx graph (+ its tests json/ts) as superseded; kept reading, birth, inputs test edits (merged onto tip); title reworded | taken from queue by the train batch B021526 at 02:15:26; stage.json written 02:15:03 |
| F3b1b | paint/pathmap hunks, gestures Cargo.toml, 10 Cargo.lock | paint: live; pathmap: live fn + intrinsic path; Cargo.toml/lock: live's trace line plus the stage's value leaf crates, minus `semio-framework-value` | precheck OK |
| IM1b | graph publication test hunk | live's lease call kept, stage's removal of the `"workspace"` argument applied | precheck OK |
| MM2a3 | learned-peaks conflict fixed (sourceSizeMatchesV1 on LEARNED_PEAKS_POLICY_V1) | rest is chain on A2g/H445A0q (tip schema removed what the stage edits) | LEFT: blocked on A2g chain (`admission/broker/schema@A2g`) |
| RB1b2 | installation + its test hunks | `recording.finish()` inserted before live's active-generation log; test keeps both stubs | precheck OK |
| F1a2 | io-core executor hunk | live `pub const`, stage's leaf crate path | precheck OK |
| CM4i | no-base decision file | re-derived: tip decision file plus the reclaim, classes, observed-tree and growth test mounts | precheck OK |
| N4e | cargo exports, suites json | union of live's native exports and suite with the stage's verdict/receipt exports and suite | precheck OK |
| JH1e | help fixture, noteCount | live usage lines, noteCount 58 (counted from merged catalog) | LEFT: `help@TY1i` (TY1i is on the skip list) |

Not done: typecheck of FX9d, RB1b2 (started, host load 70, still queued at writing), F3b1b/F1a2/N4e/N5f/MM2a3 not type-checked; no queue lines removed.
