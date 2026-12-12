# CPH: graph slice grant shrink and warden idle orphans (12/11 midday)

## Done
1. Slice grant (`sliceShrinkKeepV1`, `🏡️resident/🏗️composition/🌐️host/👷️slice-pool/🧱️limit/🟨️.mjs`, call site `relieve` in `slice-pool/🟨️.mjs`):
   - The learned-peak floor now holds only during the prelude window of the load (`elapsedMilliseconds < preludeMilliseconds`). New schema field `preludeMilliseconds: 600000` (10 min) in `🧠️memory/🪫️retention/🧬️schema/🔣️.json` (+ `.d.mts` type); the 76 min load observed had its peak well after the prelude, regrow path unchanged.
   - The learned peak is capped at `capMegabytes` = `bookableMegabytes` of the load (elasticity ceiling and host minus plan reserve, the 8813 MB ask cap on this host).
   - After the prelude the cut goes to the idle watch's proposal (observed peak x 1.15, floor 1536), at most `maximumShrinks` (2) cuts; a growth regrows it.
2. Warden idle orphans (`idleOrphanWardenRootsV1` in `🛡️warden/🟦️.ts`, wiring in `🛡️warden/🔁️loop/🟦️.ts` `flagUnadmitted`):
   - An unadmitted root whose parent is pid 1 and whose whole tree used under `unadmittedIdleCpuSeconds` (1) over `unadmittedIdleSeconds` (120) is an idle orphan: it is no longer claimed or flagged refused, its existing grant is released (new port `release`, implemented by `releaseUnadmittedTreeV1`, which aborts the hold registered by `admitUnadmittedTreeV1`, so the grant file goes as when the process dies), and a bilingual line is written once.
   - Kill policy: only when the command matches the known test dummy (`bun -e|--eval setInterval(()=>{},1000)`, schema `unadmittedIdleKillPattern`) and mode is enforce: SIGKILL of the tree via `signalTree`. Any other idle orphan is released and reported, not killed. Unknown cpu time is never idle; cpu use restarts the window (claim resumes).
   - Schema fields added: `unadmittedIdleSeconds`, `unadmittedIdleCpuSeconds`, `unadmittedIdleKillPattern`.

## Verified-by (run)
- `repo test-file .../resident/🧪️tests/🔒️shrink-keep/🟦️.ts`: 6 pass (new: cap, prelude boundary, 76 min quiet tail hands back 7546 -> 3450 MB).
- `repo test-file .../🪫️retention/🧪️tests/🟦️.ts`: 6 pass (prelude field).
- `repo test-file .../🛡️warden/🧪️tests/💤️idle-orphan/🟦️.ts` (new): 4 pass. `.../🛡️warden/🧪️tests/🟦️.ts`: 84 pass incl. new MOUNTED idle-orphan loop test (dummy killed once, other idle orphan released not killed, observe mode no kill, busy tree keeps claiming). `grant-covers-life`: 7 pass. resident `🛟️reservation` 8, `📈️grant-growth` 26, `🛟️standing-claim` 2 pass.

## Not done
- No TS/Rust twin or Python oracle exists for `sliceShrinkKeepV1` (mjs only) or for the idle rule; the existing warden Python oracle (`🐍️.py`) covers `unadmittedWardenRootsV1` only and is untouched. The new tests are the language-agnostic checks. Typecheck of the two edited modules was not run separately.
- Prelude value 10 min is a judgement, not fitted to data beyond the 76 min / 31 min observed loads.

INSTALL REQUEST (CPH): graph service restart (slice-pool + retention policy are loaded into the resident service) and warden restart (loop + policy schema).
