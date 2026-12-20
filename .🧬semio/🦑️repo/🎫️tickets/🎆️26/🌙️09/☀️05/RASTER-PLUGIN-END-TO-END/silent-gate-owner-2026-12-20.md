# Silent Gate Owner Repair

Native run `20261220T113038315Z-29229-s3u36j` failed on `StepContext::clear_silent_gate`. The actual thread-local gate, clear function and read functions belong to `StepLedger`, which the Job context facade reexports. Updated the retained-command caller to `StepLedger::clear_silent_gate`, matching g1-m07's authored caller. The only other stale static calls were in the Process3d production-envelope test and were updated to the same owner. No API compatibility alias was added.

The existing budget law checks first gate retention, diagnostic detail and clearing. A focused static check confirmed its owner and facade wiring (run `20261220T121502664Z-25777-ih0tat`); it did not compile or run the Rust law. The coordinated native retry remains necessary.
