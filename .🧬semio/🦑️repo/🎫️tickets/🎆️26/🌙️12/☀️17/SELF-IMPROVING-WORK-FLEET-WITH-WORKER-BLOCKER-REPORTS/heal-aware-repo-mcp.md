# Heal-aware repo-mcp install and the remaining red tests of the promotion area

## 1. The repo-mcp stage waits for a claimed heal

Gap (from `green-republish.md`): the heal watcher elects one host per contract set, but each worker's own `repo-mcp` stage (`repo run repo-mcp:install` with source `green`) still compiled when no receipt fit, so N workers built the same generation in parallel.

Where it lives: the stage runs the frozen release build (`📦️release/🟦️.ts`, `buildFrozenRepoReleaseV1`). After its first adoption try answers `build` for a source other than `heal` (`green`, and `adopt`, whose only alternative is the `adoptRefused` failure), it now calls `awaitGreenHealInstallV1` (`🩹️green-heal/🔌️real`), which reads the claim records of the worker's contract set and polls. The wait is inside the stage, so a waiting stage is no failure: it is a long running stage that says its progress.

Decision (`greenHealAwaitDecideV1`, schema `Policy`, Python oracle `await_decide`, 16 vector rows `awaits` in `🧪️vectors.json`):

| Situation | Verdict |
|---|---|
| install is the heal itself (source `heal`) | build (`holder`) |
| 3 failed attempts for the set | build (`exhausted`) |
| no claim | build (`none`): the stage in flight makes this host's watcher ineligible, so no claim can come from it; waiting for a stagger that cannot happen is pointless |
| newest claim has an outcome (failed, cancelled, published without a fit) | build (`ended`) after one last adoption try |
| claim held by this host | build (`own`) |
| claim older than the heal bound (`buildTimeoutMilliseconds`, 90 min) | build (`overdue`) |
| no beat within the lease (180 s) | build (`abandoned`) |
| this install waited `waitMaximumMilliseconds` (50 min, below the stage timeout of 60 min so the stage is not killed) | build (`waited`) |
| live claim of another host | wait the smallest of lease rest, bound rest, wait-bound rest, poll (5 s) |

While waiting it re-tries the adoption every `waitProbeMilliseconds` (30 s) and always before it gives up; a published generation is adopted, the install finishes without compiling. Progress is said every 60 s in EN and DE (`awaiting`: holder, claim number, seconds so far, at most seconds more), the reason to build itself in `buildsItself` (reasons EN and DE under `awaitReasons`). Cancellation: `check()` of the install's lease control throws between polls. `SEMIO_GREEN_HEAL=off`, no fleet class, store or contracts answer `none` at once (old behaviour).

Tests (`🩹️green-heal/🧪️tests/🟦️.ts`, 18 pass): vectors equal TS and Python; wait then adopt with progress in both languages; no claim / own claim / heal install build at once without sleeping; abandoned claim ends with the lease; failed claim ends at once; published claim adopted at once; wait bound; cancellation throws; real wrapper with no fleet or watcher off.

## 2. Remaining red tests

| Test | Verdict | Fix |
|---|---|---|
| `🛟️last-proven` (6) | test drift | the test passed `{capturedHeld}` as 4th argument; `lastProvenFallbackV1` takes `limit:number` there, so every round was skipped. Argument removed from the test. |
| ready "retry exit 75 waits the first back-off" (120000 vs 30000) | test drift | the degraded rule (`attemptsBeforeDegraded: 3`) makes the third failed attempt of any stage (tools here) publish ready and idle-poll 120 s. The test now fails the stage twice with 75 (30 s each) and once with a real exit (doubled, above 60 s). |
| sealed trampoline: stale light command, explicit settle window, background cache gc (3, missing `background-promotion`) | test/fixture drift | optional capture is by design only started by a read-only status request (`backgroundRefreshCommandV1`) on an idle host (`backgroundRefreshIdleV1`, the real machine-wide ledger), and the detached refresh worker needs that ledger. The fixture door script now injects an idle host, a detached refresh that is the same script in promote mode, and promotions without the capacity ledger (the contract is about the door; `promotionCapacity` is the existing test port). The settle-window and cache tests use `leases status` instead of the arbitrary command `x`; the stale test waits for its detached promotion before asserting the next notice. |
| sealed trampoline: pin test (2 vs 10 kernels) and cold named fleet run ("No coherent authenticated partition group") | code gap + test drift | The selection module had `repositoryCommandPartitionPlanV1` (named `fleet run --on=<worker>` pins only its own kernel and has no local fallback) with its own tests, but the trampoline still used `repositoryCommandKindNestsV1`. The trampoline now uses the plan; a named fleet run launches with `SEMIO_FLEET_RUN_FALLBACK=off` (schema `namedFleetRun.fallbackEnvironment`/`fallbackOff`, routing data and schema both updated). An inherited pin that does not cover the plan (automatic placement) is refused with exit 1 before anything is promoted. The test now stamps the pin owner (`ownedPinEnvironmentV1`), as the pin-scope rule requires. |

Not touched: `🌡️background/🧪️tests/🟦️.test.ts` imports `automaticReinstallV1`, which no module exports (another agent's feature in flight).
