ready to land: /Users/ueli/semio-wave-sp/1201/H461/stage (lane H461, id stage-H461-grow-or-wait-gates; `after`: H445A0 (/Users/ueli/semio-wave-sp/1201/H439/H445A0), H445A1 (/Users/ueli/semio-wave-sp/1201/H445/stage-A1), H447 (/Users/ueli/semio-wave-sp/1201/H447/stage)). LAND ORDER: H447, H445A0, H445A1, then H461. Gate ts, ready ts and plan-funding schema are based on the A0 output hash, the gates module imports `boundedWaitV1` (A1) and `growOrWaitV1` (H447). Not landed, no train check run (rule 02:15: touched tests + stage-restricted typecheck only).

# H461: every resource gate waits, grows or runs alone (H447 table wired)

## Decision (one table, H447 `growOrWaitV1`, 120 s bound, 15 s poll)
admit / grow when the room carries the need; wait (bounded, typed line with waited, bound, need, room, others) before the bound; past it `exclusive` (start nothing new, drain) while others of ours run, `alone` with the least need once nothing of ours runs; `refuse` only when need > idle capacity (`(total - floor) x budget`), with the numbers.

## New: `host-capacity/🧗️grow-or-wait/🚏️gates` (schema-first, Python oracle)
`gateAskV1(site, facts)` turns each site's own numbers into the ask, `gateDecisionV1`, `describeGateV1` (en / de on one line), `driveGateV1` (async driver on H445 `boundedWaitV1`: wait segment = rest of the 120 s bound, later `exclusive` segments of 120 s re-armed until the others finish, typed `capacity` wait line every poll, cancel returns undefined, never throws for resources; injected clock/sleep/say).
Sites and their asks: grant (need = least, room = headroom), unreachable (room = what is reachable once ours drain), ancestors (room = possible once the parent drains), attaches (need 1 slot, room = cap - attached, refuse never), image (bytes to MiB, room = free + what growing adds only when no pass runs, idle capacity = image + host free - host reserve - initial extent, unknown host free is never a refusal), plan (a plan above the pool ceiling is funded alone up to the idle capacity).

## Wired
| Gate | Before | Now |
|---|---|---|
| host-capacity gate `memoryUnreachable` (`🎫️gate/🟦️.ts`) | threw after `unreachableMilliseconds` | table: wait line, `exclusive` line, `alone` admits the least need with a typed line; throws only on `refuse` |
| `ancestorHolds` (parent/nested grant) | threw at once | same table (parent waits for the child, nothing else of ours runs: the child runs alone after the bound); throws only on `refuse` |
| attaches (32 image cap) | waited without bound | typed bounded line; past the bound sweep every poll (`exclusive`), `alone` admits when none of ours runs |
| memory / queue-order waits | progress line only | the progress line carries the typed grow-or-wait decision of the grant site (numbers, bound) |
| storage image (`💾️storage-gate`) | wait line, then refused on `host-unknown` | wait line + typed decision; `host-unknown` grows blind instead of refusing; new ports `release`, `reacquire`, `reserve`: release the lane, grow, reacquire (also on failure), then `reserve(neededBytes)` before the pass links; `component-pass` forwards `options.laneStorage` into them; refusal only when the host cannot hold the image even idle (`host-reserve`, with numbers) |
| slice / plan grant (`🧮️plan-funding`) | needed above the pool ceiling went to fleet-wait / fleet-unfundable | optional `totalMegabytes` (the sidecar passes `totalmem()`): ceiling = max(pool ceiling, `aloneBasisPoints` 8000 of the host); a plan the idle machine carries is `grant-wait` (funded alone), only above it the fleet decides |

## Tests (all on an APFS-clone overlay, one process at a time, nice 10, python 3.9 as the pinned test binary)
- gates: 7/7 (named cases at every site, 19 named cases equal the Python oracle, 1500 seeded asks equal the oracle and prove `refuse iff need > idle capacity`, bilingual line, driver on a fake clock: waits bounded with typed lines then admits, drains in bounded segments and runs alone, refuses only above an idle machine, cancel).
- ancestors (existing file, 2 tests rewritten for the new behaviour, injected clock): 9/9.
- storage-gate: 18/18 (2 new: image full while passes run -> typed numbers, then release, grow, reacquire, reserve 42 GiB in that order; unreadable host free grows, a host that cannot hold it idle is the only refusal).
- plan-funding: 11/11 (1 new: alone ceiling, funded alone, fleet decides only above).
- Typecheck (tsc, repo options, `files` = the 10 staged .ts): 0 errors in staged files' own lines. Four errors elsewhere in the same run come from the clone being older than live (component-pass 1318/1323 `plan|slot` literal union, ready 1365 resident promise, land texts, land overlay `retain`): not in lines of this stage.
- Not run: `repo land check`, the gate suites `🧪️tests/🚪️gate` (timed out 120 s under load before the change was complete; the 3 failing ancestors tests it showed were the old refuse-at-once expectations, now rewritten), the host-capacity ajv test (no node_modules in the clone), the train, Windows, Linux, a real worker.

## Not done
- The unbounded `upgradeHostGrantV1` wait (no deadline, named by H445's lint) and the cargo `host-capacity` readers still wait their own way; the next lane moves them to `driveGateV1`.
- `driveGateV1` is used by tests only; the storage and plan sites use the decision (`gateDecisionV1`), the host gate uses it inline (the gate loop already owns lock, poll and typed grant-queue wait).
- The sidecar does not yet lift the broker's grant above the pool ceiling for an alone plan: the funding decision says `grant-wait` with the larger ceiling; the broker side that grants it follows the same table through the host gate.

Scratch: /Users/ueli/semio-wave-sp/1201/H461/ov (clone) deleted at the end of the lane.
