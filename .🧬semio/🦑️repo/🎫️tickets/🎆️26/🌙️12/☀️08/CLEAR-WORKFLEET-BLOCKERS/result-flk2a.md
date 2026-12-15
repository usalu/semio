# Result FLK2a (TS wall-clock assertions in replica tests)

No product file changed; test files only (all under replica/🧪️tests).

## Done (old assertion -> new measure)
- 🟦️.ts a local edit publishes at once: `Date.now()-started < 3000` -> removed; the property stays asserted by `published===1` and no `blocked` event (the publish never waited for the backlog).
- 🛡️resilience.ts: local `until` now bounds by polls (`ms/20` steps), not by the wall deadline. Store-unreachable `< 4000 ms` -> the 250-poll bound plus the event itself. Stuck restart `>= 2500` / `< 15000` ms -> removed; the event `store-stuck seconds:3` (limit 2500 rounded) and `finished===false` before the hang stay. Line ~110 already runs on an injected clock; line ~199 (calls in a window after back-off) left: it only fails on a host that is faster, never on load.
- 🏁️race.ts ~571: counts (files left, stats at cancel), no time; unchanged.
- 🧊️open-stall.ts: `elapsed < limitMilliseconds` -> hung-read counter (> 0: the open met the stall and returned); abort test races no sleep any more (`await run`).
- 🔗️signals.ts: `elapsed < 5000` removed; `TimeoutError` of the 200 ms probe deadline and zero listeners remain.
- 🌿️git.ts burst: `until` returns polls of the fleet report; `created`/`removed` `< 20_000 ms` -> `< 800` polls; own bound 2400 polls.
- 🛟️boot.ts: `local.seconds < 20`, `<25` (x2), `<6`, `<40` s removed (each test still asserts the non-zero exit and the evidence records of the limit that ended the child); local `until` bounded by polls. `>= 1400 ms` lower bound (restart waits the stable time) kept: a lower bound cannot fail under load.

## Verified by
`repo test-file`, 3 runs each, load ~50: 🧊️open-stall.ts 8/0 x3, 🔗️signals.ts 5/0 x3. NOT run to the end (the loop was still on 🟦️.ts, then 🛡️resilience.ts, 🌿️git.ts, 🛟️boot.ts when this lane ended): those four edits are written but not run.

## Not done
- Lower-bound wall checks (boot ~351, resilience stuck restart) are not moved to an injected clock: the daemon loop reads `Date.now()` for the stuck limit and the guard latch; a seam would touch the shared 🟦️.ts loop.
