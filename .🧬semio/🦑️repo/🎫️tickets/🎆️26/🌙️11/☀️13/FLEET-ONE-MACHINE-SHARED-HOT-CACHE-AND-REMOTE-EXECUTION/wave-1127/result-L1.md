# L1 (1201) Rust gate: bounded local start under a capacity grant

Root cause: the Rust gate fell back to `rustLocalV1`, a bare `spawn("repo cargo ...")` whose nested `repo cargo` queued for its own host capacity grant with no bound and no progress. The land gate (parent) held/queued capacity too, so the child idled at ~1 % CPU (no cargo/rustc ever started) while the gate printed "runs here, no worker took it" per group. Host `alone` only fires after aloneMilliseconds=600000 and only with nothing running.

Fix (stage /Users/ueli/semio-wave-sp/1201/L1/stage, files in rust-change: gate/🟦️.ts, tests/🟦️.ts, 🔣️.json, texts/🔣️.json):
- `rustSpawnV1` = the bare spawn, now passing the grant environment to the child.
- `rustLocalGrantedV1` = takes the capacity grant in this process (createTestFileCapacityV1, the cargo-routed test-file pattern: nested repo cargo books inside the grant), wait bounded by `gate.grantWaitMilliseconds` (120 s), typed progress `group.capacity-wait` every `gate.grantPollMilliseconds` (15 s). grow/wait/alone stay the host gate's decisions.
- Expiry -> `group.capacity-expired` typed line naming the holder, a fault for the group (gate fails/unverified, never idles). `rustLocalV1` = default of the above.
- Tests: fleet answering no-idle-machine + fake capacity that admits late -> local spawn starts with the grant env and wait notices; fake capacity that never admits -> expires at the bound, nothing spawned, typed line, gate returns.
