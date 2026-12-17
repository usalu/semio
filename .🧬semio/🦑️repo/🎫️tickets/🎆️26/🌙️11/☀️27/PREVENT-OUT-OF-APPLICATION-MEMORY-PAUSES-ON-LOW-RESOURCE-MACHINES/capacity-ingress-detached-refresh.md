# Capacity Ingress Detached Refresh

At 13:06 UTC a `repo capacity run --memory=256` invocation started an optional background implementation promotion before the command requested its reservation. The detached worker reached 1,727,712 KiB RSS after six seconds. I cancelled that worker by its identified PID and observed it exit. Neither the child command's 256 MiB admission nor its output established a reservation for the independently started promotion. Verified promotion stages have a separate host admission path. The observation predates validation of the corrected ingress, and does not establish whether the detached worker loaded the latest stage guards.

The sealed door declares `capacity run` in its existing optional-refresh quiet policy. The policy's `option` field is now optional, with argument-boundary matching still applied when an option is specified. The admission door can run its authenticated snapshot without creating speculative refresh work before its requested grant exists. Explicit promotion and the existing handling for required snapshots continue through their existing paths.

The language-neutral fixture reproduced the detached-refresh classification before the change. The corrected selector passed 19 cases with 38 assertions against its independent SQLite oracle. The subprocess fixture passed 32 assertions and checked that a drifted capacity ingress served the retained door without a background promotion, while the control invocation still refreshed under its existing rule. I used the registered Bun runtime directly because a separate managed test launch stalled before test output and was terminated. No native reinstall was required for these checks.

## Protected refresh recurrence

The live trampoline had regressed to starting the door script directly in `promote` mode for optional refresh, bypassing the separate admission owner. Its optional refresh now launches the existing literal `📟️refresh.ts` entry, which checks guard/idle and disk state and acquires its own native capacity reservation before invoking promotion. The existing closed status-command selector moved into the lightweight background owner, and is applied before claiming a background worker and again at the actual refresh entry; `fleet run` is refused before even checking idle. Explicit and mandatory promotion paths remain unchanged. No host-capacity switch is disabled.

The real authorizer scanner classifies the refresh URL as literal and accepts the trampoline's unchanged computed-entry declaration. Direct pinned Bun refresh and idle suites passed 5 tests and 104 assertions, including SQLite cases, rejected non-status work, disk and capacity guards, cancellation, and independently scoped grant environment. No live promotion, managed command, build or signal was run.

## Later read-only memory check

The live optional-refresh source still matched the verified protected version: trampoline `f0b12d0238e222ec8531b90d47861ccece97a500bdc71fbad37ac5037fc35599`, admission entry `b05969ba40ceb3b259223c072623a4c13da64314757e1d35a803c6418801fab3`, and lightweight selector `5ef302f1893d0c4ee37aa7317c7f43cfedd26970850b238b57bc883f775968ff`. The status-only eligibility check precedes the claim and is repeated inside the admitted entry; its detached child still names `📟️refresh.ts` rather than the raw promote door.

A read through the real Warden state validator observed a 2.7-second-old calm, non-held sample with 8,071 MiB available and zero swap-out rate. This bounded source and state check found no new proven regression; it does not identify what source generation a running process loaded or establish a sustained memory bound. No process or build was started, signalled or modified.

## Live Export Drift Recurrence

The next ordinary retired-cache dry run fell back to the stored implementation because replication left both live consumers importing a missing `backgroundRefreshCommandV1`. I restored the closed three-command selector in its lightweight owner while preserving the separately funded promotion functions that appeared there in the live worktree. The affected suites failed to load before the repair, then passed all five tests with 118 assertions. The neutral fixture now includes an independent SQLite evaluation of the command list, with negative fleet submission and cache maintenance cases. The subsequent Repo command entered the native admission queue. This shows the live import is usable and leaves the independent sealed Playwright-binding repair to the ordinary capture path.
