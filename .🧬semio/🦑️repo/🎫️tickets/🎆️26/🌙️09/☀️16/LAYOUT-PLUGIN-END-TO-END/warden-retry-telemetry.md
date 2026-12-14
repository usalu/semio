# Warden Retry Telemetry Boundary

The retry helper in `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts` reports `wait` before the calm wait, and `admit` before invoking the next `run`. The messages in the adjacent schema claim the build is already queued and admitted, respectively. Neither statement establishes that a retry was invoked or admitted. An abort or termination while waiting prevents the next call entirely. The existing test in `🛡️warden/🧪️tests/🟦️.ts` asserts both misleading claims.

A focused correction should state that a retry is planned while the helper waits and that it is starting when the helper calls `run`; admission is decided inside that call. Test the bilingual messages and assert an aborted wait leaves the invocation count at one. This is diagnostic only: a retry of the terminated script still needs a surviving owner, authenticated cancellation and retired descendants and leases, immutable source identity, and publication custody.

No source change was made during the active Native build: the schema participates in the Warden source digest, and modifying it causes a live Warden handover. No builds or MCP calls were started for this investigation.
