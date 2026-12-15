# Warden gc relaunch loop and the 16.49 GiB "below hard" line

## Root cause
1. The disk controller (`🧹️disk-watermark/🎛️controller/🟦️.ts`) only backed off after a `futile` host run. A run that was terminated from outside (the memory warden killing or timing out the 2.6 GB `repo cache gc` bootstrap) ends as `failed` and got only the plain level cooldown (15 s at hard), so it was relaunched forever. The compaction backoff (`compactFutile`) is dropped whenever the host is below its hard mark ("emergency"), which is exactly the starved state, so `gc --idle` looped too.
2. The memory guard's state was only used to defer soft work (`memoryHold`); nothing stopped a start while the memory ladder was at `danger`.
3. Wording: the verdict judges `free - floor lookahead` (host blocks the sparse cache images may still claim), but the start line printed only the measured free space, so "16.49 GiB free ... below hard 13.5 GiB" was actually 16.49 GiB minus the lookahead. The comparison was right, the line hid the subtraction.

## Fix
- `🎛️controller/🟦️.ts`: new pure `diskFailureUntilV1` (exponential from the level cooldown, capped by new policy `failureMaximumMilliseconds`, 30 min); per-scope failure backoff checked in `start()` for host, image, grow and compact alike (also while below the hard mark); reset by any non-failed run; published in state as `backoff` and restored from the previous state via new port `previous()` so a warden restart keeps it. `tick` takes `memoryDanger`: no reclaim starts while true (logged once, `memoryBlocked`). New text `startedFloor` shows measured free, the lookahead and the judged free.
- `🔌️real/🟦️.ts`: `previous()` reads the published state. Warden loop (`🛡️warden/🔁️loop/🟦️.ts`) passes `memoryDanger: level==="danger"` (level of the previous memory pass).
- Policy/schema/texts: `🔣️.json`, `🧬️schema/🔣️.json` (policy field, State.backoff, three texts, en/de), `🟦️.ts` types.

## Tests
New `🧪️tests/💽️failure-backoff.test.ts` (5 tests: arithmetic vs an independent python oracle, growing wait and publication, reset and restore after restart, danger block, judged-free wording). `repo test-file`: all 13 disk-watermark test files and all 26 warden test files pass.

## Item 2: why `repo cache gc --idle` pulls the dependencies-native bootstrap (investigated, not changed)
`🏗️build/🚀️bootstrap/⌨️cli/🟦️.ts` (`readNativeRepoRecoveryPlanV1`) maps `repo run <native-deps project>:<target> --exclude-dependencies` to `NativeDependenciesScript` (`⚡️caching/🚀️bootstrap/📦️dependencies/🏗️native`). That is a recovery step that a `repo` command triggers when the native image/dependencies are missing or stale; `cache gc` itself has no need for it. I could not confirm within this task which entry triggers it for gc (likely the generic launcher ensure step). Not made lazy because the trigger was not proven; recommended next step: trace the launcher for `cache gc` and skip the native-dependencies ensure for maintenance commands. With the new backoff and danger gate the relaunch churn is bounded regardless.
