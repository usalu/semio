# Stall watchdog kills units that wait for admission; "0 MB budget" queue

Evidence: `stall-evidence.txt` (cycle 55, one unit `semio_s_artifact_bim_model_mut_any_157` failed after 305 s in the broker queue).

## Cause
1. The wrapper (`unit-cache/📜️script.ts`, `runOnce`) starts the stall watchdog (`🧯️stall`) the moment it spawns the compiler chain. The child is the Rust scheduler (`admission/🦀️.rs`), which asks the broker for admission and then sits on the socket, at zero CPU, state `S`, until the broker says `admitted:true`. The watchdog only sees CPU and process states, so a unit held in the broker queue looks like a hung compiler. After the `headroom` poll gave up (60 s) the wrapper spawned the scheduler anyway ("taking the compile slot, the broker's own bounds end the wait"), and 300 s later the watchdog killed the waiting scheduler. The wrapper and the broker exchanged no state about "waiting for admission", so the watchdog could not tell.
2. The "0 MB budget" is a real state worded badly, plus a drain that went by timeouts.
   - `budget() = max(0, min(physical - reserve, parentAllowance) - nonCompiler())`. `nonCompiler()` is the largest cargo-tree memory outside running schedulers over the last 10 s (the driver, build scripts, exclusive "compiles alone" units). When the exclusive units hold the whole grant the budget is genuinely 0; the 90 MB seen between was the same state decaying. The message "the 1 running unit(s) hold 995 MB of the 0 MB budget" read like a computation error.
   - With the budget at 0, `parentBudget()` is 0, so `admitWaitersV1` admits nobody even when nothing runs (`predicted > parentAllowance`). Each unit was then released only by the broker's stall rule (`stallMilliseconds`, 90 s, "runs alone"), one at a time, 90 s per unit: a queue of 9 drains by timeouts, which feeds defect 1.
   - Not a wrong computation. The existing contract (a unit waits for the driver's own memory to drop, then is forced after the stall bound) is kept.

## Fix
1. Typed admission wait, broker to wrapper:
   - New broker op `queue` (`QueueRequestV1 {v,op:"queue",pass,pids}`) answered with `QueueV1 {v,op:"queued",waiting}` (schema-first in the admission schema). `waiting` is true while a unit whose scheduler pid is in `pids` is in the queue or still being estimated/grown (`asking` map, dropped when the socket closes).
   - `unit-cache/🛰️broker`: `awaitsAdmissionV1(environment, pids)`.
   - `🧯️stall`: new verdict `queued` and `StallWatchV1.queued(tree, now)`, which restarts the clock; `superviseStallV1` takes a `queued` port and asks the broker for the tree's pids on every non-progress sample. A broker that is silent or fails leaves the judgement to CPU. The clock thus only runs from the last moment the unit was queued, i.e. from the admission. The wait's own bound is the broker's `bounds.queueMilliseconds` (45 min, then it refuses the unit); no new bound was needed. The wrapper passes `queued:` in `runOnce`.
2. Budget 0:
   - New wait reason `exclusive` (`UnitWaitV1.reason`, new field `foreignMegabytes`, helper `waitNameV1`) and new text `Messages.waits.exclusive` en/de ("behind work the queue does not order: N MB ... held by exclusive units and the other processes of the build ... it starts by its place when that work ends, nothing is wrong"). Used by the broker log and by `repo capacity status` (`⏳️unit-waits` now uses `waitNameV1`).
   - Order instead of timeouts: when the budget is held by outside work (`exclusiveHold()`), only the first unit waits out `stallMilliseconds`. That forced run sets `drainByOrder`; while the hold lasts, `schedule()` admits the head of the order as soon as nothing runs, one unit at a time, with the physical availability gate still applied (`granted` stays false). `drainByOrder` ends when the hold ends. Policy text of `bounds` updated.
   - Drive-by: `heavyUnit` compared `unitKeyPartsV1(key)` (returns `null`) with `undefined`, a typecheck error and a latent throw on an unparseable key; now `!== null`.

## Files
Updated:
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🟦️.ts`
- `.../🎟️admission/🧬️schema/🔣️.json` (messages `exclusive`, `QueueRequestV1`, `QueueV1`, bounds text)
- `.../🎟️admission/🧪️tests/⏳️waits/🟦️.ts`, `🔣️.json` (new row, `foreignMegabytes`), `🐍️.py` (oracle knows `exclusive`, `foreign`)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🛰️broker/🟦️.ts`, `🧯️stall/🟦️.ts`, `📜️script.ts`, `🧬️schema/🔣️.json` (stall text), `🧪️tests/🧯️stall/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/⏳️unit-waits/🟦️.ts`, `.../🧪️tests/⏳️unit-waits/🟦️.ts`
Created: `unit-cache/🧪️tests/🧯️stall/🔣️.json` (verdict vectors) and `🐍️.py` (independent oracle). Removed: none.

## Tests (`SEMIO_LANGUAGE=en repo test-file`) and results
- Stall: corpus of three sequences verified against the Python oracle and the expected column; supervisor test with a `queued` port (true: not killed; false, undefined, throwing: killed); wrapper integration with a fake broker unix socket (compiler silent at 0 CPU, broker says waiting for 2.5 s: alive, killed ~0.6 s after the wait ends, the broker was asked with the compiler's pid). Pass.
- Admission waits: oracle lines for all rows (also recomputed in TS with `waitNameV1`/`waitValuesV1`), en/de placeholder parity, `exclusive` row published and logged in both languages, drain by order (3 units: only the first waits the stall bound, then second and third immediately, one "runs alone" line), drain stops when the hold ends, `queue` op validated against `QueueRequestV1`/`QueueV1` (true while queued, false for running/unknown/empty pids). Pass.
- Regression: admission watchdog, deadlines, parent, growth, cold-class, cold-external, sibling, replay; unit-cache headroom-first, wedge, warden-cancel; host-capacity unit-waits. Pass.
- `repo typecheck` of all touched files: passes ("2 errors elsewhere not counted" are outside the named files and importers).

## Unverified
- `admission/🧪️tests/🟦️.ts` could not run (needs `cargo-orchestration-headroom`, a build is running: "NOT VERIFIED"). I did not change `admitWaitersV1`, its vectors are untouched.
- No Rust code changed; no live build, broker or warden was touched, so the real cycle-55 scenario was not replayed. The `asking` set assumes the scheduler's `pid` in the admit request is a process of the tree the wrapper samples (it sends its own pid, and the wrapper spawns it directly).
- The exclusive units are not distinguishable from the driver's own memory in the broker; both are `nonCompiler()`. `drainByOrder` therefore also applies to the driver-overhead case; the first unit still pays the stall bound.
- The wrapper's 60 s headroom poll still gives up and spawns the scheduler, which is now harmless but still prints the "taking the compile slot" line; the line was left.
