# Capacity Zombie Audit

Capacity gate status (`🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📖️status/🟦️.ts:49`) delegates liveness to `processRecordAliveV1`. Its shared identity implementation (`🔖️identity/🟦️.ts:158–180`, with .mjs twin) checks process existence and birth identity but does not inspect process state; an unreaped zombie with the same birth can remain live. Unknown status intentionally remains live.

A cross-platform zombie predicate already exists in `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🔒️lock/🟦️.ts:39–51`: Linux reads proc state, Darwin checks ps state including ?E, Windows returns false. Real zombie and stale queue tests are at its `🧪️tests/🧟️zombie/🟦️.ts`. Capacity cannot simply import the higher-level Cargo module without reversing dependencies; extract a neutral predicate into the shared identity layer, preserve conservative unreadable handling and birth/PID-reuse checks, update the TS/MJS twins, and add real zombie grant/waiter coverage with heartbeat aging.

Graph owner pool (`🏗️build/🕸️graph/📥️inference/📦️project-nodes/🌐️owner-pool/🏃️runner/🟨️.mjs:79–95`) spawns detached children and observes `proc.exited`; it tracks child/parent birth and has a separate orphan reaper. This identifies one graph ownership route, but no evidence ties it specifically to PID 92569 or explains why its event loop failed to reap; inspect that exact launcher before changing termination.

## Replica Exit 75

At 08:10 UTC status reported daemon not running, sync flag true but incoming 31717 and g1-m04 behind 46767 events; the converged record is stale. The native daemon (`replica/🏃️daemon/🦀️.rs:223–229`) emits `daemon.apply-stalled` and exits 75 when its phase watchdog expires; 75 is also the service shim immediate-restart code (`replica/⌨️command/🟦️.ts:748`). The exact foreground exit notice was not available to this audit, so the watchdog cause is plausible, not confirmed. `repo replica run --worktree /Users/ueli/Documents/semio` is the documented foreground restart; an unsealed binary remains receive-only and has no service shim to restart it again. No restart was performed.
