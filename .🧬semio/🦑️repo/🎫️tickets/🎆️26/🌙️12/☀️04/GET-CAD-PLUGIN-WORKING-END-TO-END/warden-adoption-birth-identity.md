# Warden Adoption Birth Identity

The observed ledger had two unmarked adopted rows for PID 40381 alongside a run grant. The coordinator observed those old physical rows disappear normally while the run remained live; no active ledger or service was modified during this work. The native status reader reports format 8 and the live TypeScript protocol uses format 9, so those unmarked rows are foreign to the latter. Their physical presence does not establish that the current-format writer produced them.

The current adoption review previously reused an `unadmitted-run` row by PID and start alone, including a foreign stand-in. An isolated real unmarked row demonstrates that the former predicate returns true even though the row is foreign. Reusing an unverified row reports a false grant. Concurrent requests within one warden also replaced the first hold controller in the in-memory map.

The locked gate review now recognizes active current explicit or adopted grants only by PID, process start and boot; it refuses an ambiguous foreign row for the same PID without decoding or accepting it, and does not create another reservation. A process-local pending or active hold is not overwritten; an active hold can be reused only at its funded size. The boot identity uses the same cross-platform gate anchor as the writer. Existing current-format explicit-coverage accounting is unchanged.

The JSON adoption vectors and independent SQLite query check owner identity, foreign, lent, insufficient and duplicate cases. The temporary-ledger integration test reproduces the old predicate on a real foreign stand-in and verifies refusal and no second row; the spawned-process test races two local adoption calls and verifies one grant file and its release. Direct pinned Bun execution passed 9 tests and 89 assertions. This is a live-source result; no installed runtime was restarted and it does not claim that existing foreign reservations were reinterpreted.

Changed files: `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts`, `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🧪️tests/🛡️grant-covers-life/🟦️.ts`, and sibling `📐️adoption.json`.
