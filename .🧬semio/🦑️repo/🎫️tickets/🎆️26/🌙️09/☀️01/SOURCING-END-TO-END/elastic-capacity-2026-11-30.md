# Elastic capacity reservations (2026-11-30)

## Root cause

Live gate at 02:45 (16 GB Mac, 5249 MB available, floor 2048 MB): two explicit-memory commands reserved 4500 MB (holding 778 MB) and 5632 MB (99 s old, holding 229 MB); five requests of 1.5 to 4 GB waited 20 to 37 minutes under `-966 MB spare`.

Elastic reservations already existed (`memory.elastic`, written 2026-11-27/29) but kept the over-reservation alive in four ways:

| Defect | Effect at 02:45 |
| --- | --- |
| The target was the grant's own past peak plus a margin of 3 sigma of its whole history ("never under the peak"). | The 4500 MB grant had peaked at 5318 MB an hour earlier: charged 4500 MB until the settle rule at 900 s; a spike stayed priced in for 15 minutes. |
| The margin read the deviation of the whole history (a ramp is not noise) and 15 % of the class slack, which for an explicit `--memory` is the reservation itself. | The 99 s old grant (peak 230 MB) was charged peak + 811 MB = target 1041 MB. |
| Convergence took 120 s after the 60 s ramp window. | At 99 s the 5632 MB grant was still charged 4140 MB: `unrealized` 3911 MB, headroom -966 MB. |
| Nothing connected the decay to growth: a grant that grew back was only noticed at the next heartbeat; hold-and-wait released the whole reservation of a victim, not what it was charged; the warden read the whole reservation from the row. | Gate, hold-and-wait and warden disagreed about what a grant holds. |

Also found: a decayed grant is only visible to a reader that can read the sidecar `<id>.stats`; sidecars written by holders of the older version carry no rise, so the new field is optional (absent means the floor margin) instead of invalidating every live sidecar (the first revision made it required and the live gate charged every grant in full again: 5275 MB "reserved but not yet resident" instead of 768 MB).

## Design

One pure figure, `chargedHostMegabytesV1(policy, grant, now)` (`📏️decision`), used by every reader of the ledger:

- Initial ramp window: whole reservation for `warmupMilliseconds` (60 s) and `minimumObservations` (3) heartbeats, restarted by `resumedAtMs`.
- Then, converging linearly within `convergeMilliseconds` (now 60 s, was 120 s) to `observed + growth margin`, never under what the grant holds, never over the reservation. The grant's own past peak is no floor.
- Growth margin (`hostElasticMarginMegabytesV1`), read off the measured curve of its operation: `max(marginMinimumMegabytes 256, riseFactor 2 x riseMegabytes, curveKeepBasisPoints 25 % of (curveMegabytes - held))`.
  - `riseMegabytes`: the steepest rise of the grant's own tree between two heartbeats within `riseWindowMilliseconds` (300 s); written by the holder into the sidecar (new field, optional).
  - `curveMegabytes`: the peak the measured curve of the grant's class expects at the granted size (the learned quantile of its peaks; for builds the rustc units of the crates it builds, through the `cargo:build:<crate>` classes); set by `rampHostRequestV1` when the class is `measured`, carried by the request into the grant row (new field, optional).
- Graph plans keep their own rule (peak share + class slack, no rise term).
- Settled retained rule (900 s) unchanged: the charge is `min(settled, elastic)`.

Regrow (`hostRegrowMegabytesV1`, `🎫️gate`):

- At every heartbeat the holder compares the new resident set with the one of the previous heartbeat. When it rose by at least `regrowBasisPoints` (100 %) of the growth margin while the charge sits under the reservation, the holder asks its reservation back through the existing in-place growth path (`placeInPlace`, the machinery `growInPlace` already used, now shared): an upgrade request of its own id that keeps the queue position of the run, is decided in the world where the grant itself is released (only the difference has to fit) and on admission rewrites the row with a restarted ramp (`resumedAtMs`), so the charge is the whole reservation again. While it waits, it is a stalled growth for `hostStalledGrantV1`: when every grant waits for its growth and nothing is admitted for `wait.deadlockMilliseconds`, `resolveHostHoldAndWaitV1` preempts the lowest-priority, then youngest grant. The ask is withdrawn when the resident set falls back under the level it was asked at.
- Hold-and-wait now counts what a retained victim is charged (`chargedHostMegabytesV1`), not its whole reservation.
- The warden books the same figure: `readHostWardenGrantsV1(dir, {policy, nowMs})` returns the charge of a retained grant (row merged with its sidecar); the loop gets `hostPolicy` (the entry passes it). A grant that outgrows its charge by more than the warden's tolerance (`grantOverMinimumMegabytes` 512 MB / 25 %) while the host is not spare is the warden's to end; the charge never falls under what the grant holds, so the tolerance always covers the resident set of the last heartbeat. A reader without the policy, a grant without a valid sidecar and every non-retained grant keep the whole reservation (safe).
- Progress and cancellation: the regrow ask uses the same `upgradeHostGrantV1` loop (progress lines, `control` signal, deadline credit, withdrawal); its own `AbortController` plus the holder's `stopped` end it; nothing in the admission or release path changed.

## Replay of tonight (oracle numbers, 16384 MB host, 5249 MB available)

| Snapshot | Whole reservations | Before (live status line) | After |
| --- | --- | --- | --- |
| 02:45 as observed (4500/778 MB at 1567 s, 5632/229 MB at 99 s) | -2458 MB | -966 MB | +887 MB headroom (grants charged 1034 and 2287 MB) |
| 5632 MB grant converged (age 120 s) | -2458 MB | 2133 MB at 180 s (old rule: ramp 60 s + 120 s convergence), the first moment the 1536 MB waiters fit | 2689 MB at 120 s: the 2048 and both 1536 MB waiters fit, 60 s earlier |
| 4500 MB grant ten minutes after a 5318 MB spike (600 s, holds 778 MB) | n/a | charged 4500 MB (peak floor) | 1078 MB (778 + 2 x 150 MB measured rise), 3422 MB given back |

Timeline of the 99 s old grant (oracle): charge 5632 MB until 60 s, 4346 at 75 s, 3059 at 90 s, 1772 at 105 s, 485 at 120 s; the 1536 MB waiter fits from 120 s (headroom 2689 MB), the 3072 and 4096 MB waiters still wait for real room.

## Regrow and preemption scenarios (oracle)

- Resident set 778 -> 1100 MB (rise 322 >= margin 300 MB): the decayed grant asks 4500 MB; 1000 MB, a falling set, a ramping grant, a grant already charged in full and a graph plan ask nothing.
- Room (9800 MB available): the in-place growth is admitted (headroom without the grant itself 6472 MB). No room (5249 MB): it waits (1921 MB).
- Hold-and-wait (both grants wait for their growth, spare 1200 MB): the newer batch grant is preempted for the older interactive one (releases 3600 MB); equal priority: the youngest; a batch grant is preempted for a newer interactive one when priority differs (releases 1375 MB, its charge, not its 4500 MB reservation); a grant that makes progress is never resolved against.

## Files

- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts`: policy/grant/request/stats types, `hostElasticMarginMegabytesV1`, `elasticHostMegabytesV1`, `chargedHostMegabytesV1`, `hostRegrowMegabytesV1`; the decision books `chargedHostMegabytesV1`.
- `.../🧬️schema/🔣️.json`: `memory.elastic` (`riseFactor`, `riseWindowMilliseconds`, `curveKeepBasisPoints`, `regrowBasisPoints`; `deviationFactor` removed), `Request.curveMegabytes`, `Grant.curveMegabytes`, `GrantStats.riseMegabytes` (optional).
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json`: shipped elastic constants (`convergeMilliseconds` 60000).
- `.../🎫️gate/🟦️.ts`: row carries `curveMegabytes`; heartbeat measures the rise, writes `riseMegabytes`, asks `regrow`; `placeInPlace` shared by `growInPlace` and `regrow`. `.../🎫️gate/📖️status/🟦️.ts`: sidecar merge typed `HostGrantStatsV1`.
- `.../📐️estimates/🟦️.ts`: `rampHostRequestV1` sets `curveMegabytes` for measured classes.
- `.../⛓️hold-and-wait/🟦️.ts`: victims release their charge.
- `.../🛡️warden/🔁️loop/🟦️.ts`, `.../🛡️warden/⌨️main/🟦️.ts`: the warden books the charged figure.
- Tests: new `🧪️tests/📉️elastic-curve/` (`🧫️fixtures/🔣️.json` language-agnostic scenarios, `🟦️.ts` law, `🐍️oracle/🐍️.py` oracle, `🚪️gate/🟦️.ts` holder integration); updated `🧪️tests/🎚️elastic-reservation/` (oracle, law, case name) and `🧪️tests/🧾️grant-record/🟦️.ts`.

## Verification

All under `repo capacity run --memory=768 -- repo test-file ...` (the queue itself held the runs 15 to 40 minutes: the host was genuinely short of memory, pressure warn, swap 4.8 GB, and a 3 to 5 GB request sat as strict barrier head).

| Files | Result |
| --- | --- |
| `📉️elastic-curve/🟦️.ts` (new law vs Python oracle), `📉️elastic-curve/🚪️gate/🟦️.ts` (holder: decay, rise, in-place regrow, restarted ramp) | 10 pass + 1 pass |
| `🎚️elastic-reservation`, `⛓️hold-and-wait`, `🪢️in-place-growth`, `📉️plan-decline`, `📌️plan-booking`, `🧾️grant-record`, `🧷️shipped-policy` | 7 + 17 + 8 + 2 + 4 + 4 + 1 pass |
| `🛡️warden/🧪️tests`, `🔼️upgrade`, `🪜️phases/🚪️gate`, `🪢️own-pid-growth`, `🦀️cargo-grant`, `🧪️tests/🟦️.ts`, `🚑️priority` | 78 + 10 + 13 + 7 + 16 + 30 + 10 pass |

0 failures in the final runs. The first run of the new law failed one assertion (a full five-waiter queue admits nothing at the 3072/4096 MB barrier heads: the existing EASY queue rule, unchanged); the law now asserts the waiters that fit start, that the full queue never admits beyond the headroom and that under whole reservations nothing starts.

Live observation with new code in a fresh process: the same ledger read "5275 MB reserved but not yet resident" while the sidecar field was required (every older sidecar rejected), "768 MB" once it became optional.

Not covered by a test: the live behaviour of the warden daemon with `hostPolicy` (covered at the reader and subject level; the daemon picks it up on its next start, `repo service host`/warden restart not done), and a regrow ask preempting through the real gate (the preemption verdict is covered by the pure law, the ask and admission by the holder test).

## Notes

- Rollout is per process: every waiter decides in its own process with the code it started with, and a holder of the older version writes sidecars without a rise (floor margin) and never regrows by ask. Waiters admit themselves as they restart; the status line of an older process still shows the old figure.
- Wasm: not needed.
