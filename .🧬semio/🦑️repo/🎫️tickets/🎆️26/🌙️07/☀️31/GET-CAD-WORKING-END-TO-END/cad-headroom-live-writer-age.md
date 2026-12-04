# Live Headroom Writer Age

`readRows` previously hid every row past the 20-second heartbeat threshold and removed every row past 600 seconds, even when the process identity was still live and the row said `running`. This could make `decideHeadroomV1` see no running writer and permit its underfunded solo fallback. The prior live Stdio and paid-root observation is consistent with the risk but does not establish that it caused that historical decision.

The reader now preserves structurally valid running records while the existing `processAliveV1` authority considers their recorded holder alive, without expiring them for heartbeat age. The same authority conservatively treats a present PID with unreadable birth time as not proven dead. Waiting rows and structurally invalid rows retain their prior age rules: a stale live waiting row is invisible and removed at the abandoned threshold; a fresh invalid row with a valid live holder is inert but remains on disk, and is removed after the abandoned threshold. A stale dead holder is removed. Pre-existing malformed JSON catch-and-ignore behavior is unchanged.

A schema-backed fixture supplies nine live, dead, waiting, running and invalid cases at fresh, stale and abandoned ages. The real filesystem reader is checked against an independent SQLite decision oracle after setting file times, and the actual admission decision must wait instead of using solo when an old live writer has no outstanding ramp reservation. The law failed at stale live running before the fix and passed afterward: one focused test, 41 assertions. The prior silent-waiter test passed separately. Test scratch directories were confined to this ticket generated directory. Existing active processes retain their frozen code; no live ledger or process was changed.

Focused commands from the repository root (the environment confines scratch data):

```sh
SEMIO_TEST_ARTIFACT_DIR="$PWD/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️31/GET-CAD-WORKING-END-TO-END/🗑️generated" repo tools exec --light bun -- test "./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/🏦️headroom/🧪️tests/🟦️.ts" -t "live running headroom survives heartbeat aging"
```
