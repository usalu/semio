# 3D import budget, 14 Dec (agent a3i14)

State: NOT green. Worst turn 9.04 ms before; with machine load 11 to 21 ms. Slow stage not yet proven.

Done
- LAST_MAINTENANCE_STAGE is a pub static of reactor-app, reachable from the fixture as `semio_plugin::app::LAST_MAINTENANCE_STAGE`; fixed the E0433 in `raw-app-fixture/🦀️.rs` that way (the probe itself, plus the ladder's own `LAST_MAINTENANCE_STAGE` stores, still exist in product code from September; remove them with the final fix).
- Wrapper `a3i14-test.sh <log> <package dir> [cargo test args]` (2500 MB, one cargo run). Logs `🗑️generated/a3i14-3d-*.log`.
- a3i14-3d-2.log (live sources, before the coordinator's play-app and store-preparation edits of 06:29): slow turns #5321 to #5326: `stage 1 unit 0` (trace 0 = typed-operation worker step `drive_worker_step`), maintenance 7.9 to 8.3 ms (limit 8 ms for whole turn), each turn copied 64 items, 3216 B, retained +1280/-1280 B; publication 2.7 to 3.0 ms. Turns before: 0.1 to 1.2 ms.
- a3i14-3d-3.log (timers inside `drive_worker_step`: quote, session quote, session close, terminal_is_empty): every pass through the closure costs under 50 us in the last turns. So the 6 ms is NOT in the worker closure, quotes or close_batch; remaining candidates are the code before the closure in `drive_worker_step` (`validate_original_producer_source`, `drive_original_producer`) or the ladder pass around it (`maintenance_unit_demand` quotes of the other 29 positions per unit, `🪜️maintenance-ladder/🦀️.rs` loop around line 70-95 repeating a unit while copied_items != 0, up to 64 items).
- Probes in the two framework files were removed again; both files are byte-identical to before.

Blocker
- Since 06:29 (coordinator edits of `✏️editor/🧩️play-app` and `📬️store-preparation`) the test fails after 1 s, before the import: `publication failed on host turn 294 at op 64 'setActiveExample' ... finishing an allocation requires an actual extent whenever the child receipt retains capacity` (a3i14-3d-4..7.log). Not caused by my probes (pure timers). Needs the coordinator's landing to settle before the import tail can be timed.

Next step once green again
1. Re-add timers around `validate_original_producer_source`, `drive_original_producer` and around `maintenance_ladder_unit_step` (ladder file, call site `let step = self.maintenance_ladder_unit_step(cx, remaining)?`), print units over 1 ms.
2. Fix the named root cause, remove probes and the September LAST_MAINTENANCE_STAGE statics.
3. Run `a3i14-test.sh` for editor-budgets, then the 5D import (10.37 s before).
