# Flow Capacity Stale Restart

The prepared Flow runner starts `repo capacity run` before its admitted Python child. The captured terminal log shows `SEMIO_STALE_IMPLEMENTATION` from the Source revision reader inside store reservation after scheduler waiting; no `Flow test workspace` line was emitted, so the child had not started. The command took the light front-door route, which previously invoked capacity without the full build route’s stale restart owner.

The `capacity run` light route now enters the existing bounded `runBuildWithRestartV1` owner before loading or executing its command. Its typed stale refusal can therefore re-execute at the outermost boundary, while a nested owner yields according to the existing protocol. Ordinary failures are not reclassified. An arbitrary admitted subprocess exit is still its own result; it is not guessed to be a stale refusal.

A neutral fixture and independent SQLite oracle exercise stale versus ordinary failure at the actual front-door dispatch. A separate real replacement-process test injects the typed refusal before a child starts and observes exactly one first attempt and one child start after re-execution. The focused Bun front-door suite passed 13 tests and 522 expectations. No Flow Rust build was started by this change; the separately queued Flow retry must provide the product verdict and may have captured an earlier revision.


## Post-Start Replay Fence

The scheduler still settles heartbeat/cancellation work and publishes completion after the child returns; a typed stale error can escape there. The capacity route now supplies a restart fence that closes immediately before `spawn`, and the restart owner rethrows the original error unchanged whenever the fence is closed. The fence also closes synchronously when the scheduler decides to attach the request to another shared job, before attempting to publish that attachment. Grant cleanup remains the existing owner’s responsibility.

A neutral post-start refusal vector agrees with the independent SQLite oracle. A real replacement-process test checks that pre-start stale retries once, while post-start stale preserves its code and message and records exactly one child start. A file-backed scheduler test injects an attachment transaction failure and observes the fence before the failure. The focused door, scheduler and stale-reexec suites passed 20 tests and 568 expectations with a 30-second test timeout; the first combined run hit the unrelated help subprocess test’s default five-second timeout under load. No Flow test was rerun by this audit.
