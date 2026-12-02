ready to land: /Users/ueli/semio-wave-sp/1201/H424/stage (gate check pending (train); land order: independent of the queue, `--rebase` three-way merges it; touches warden/🟦️.ts, warden/🔁️loop/🟦️.ts, warden/🧬️schema/🔣️.json beside r285 (H404/r285, pause port) and r307 (H368, warden beat): land r285 -> r307 -> H424 or H424 first, hunks are disjoint (r285 edits the ceiling/yield lines, H424 the pattern/tree/sleep lines); the digest of the warden sources changes, so every warden restarts itself once via the handover)

# H424: warden CPU overhead and interventions (blocker #4 of A27)

## Measured (before)
Evidence: `S/origins/*/memory.json` overhead + `repo fleet status`: g1-m02 tick p50 411 ms / p95 644 ms, interval 855 ms (level guard => tight 500 ms + the tick itself), m04 p50 292 ms, m08 p50 604 ms / p95 1005 ms, m06 218 ms; calm machines m01 31 ms. The coordinator's own warden (pid 96361, observe): p50 408 ms, p95 807 ms, 8:41 CPU in 1:20 h.

Where a tick spends it (profile on the coordinator, pinned bun 1.4.2, 486-1500 rows):
- `wardenTreeV1` (state file, 12 heaviest rows): shortened the command of EVERY repository row (`split`/`join` per workspace root plus the regex `\S*/runtimes/bun/[0-9a-f]+/bun ` with the `u` flag over up to 28 KB command lines) before sorting and cutting to 12: 210-250 ms per tick on the real table, 30 s with one 26 KB token (quadratic backtracking).
- `classifyWardenSubjectsV1`: ~20 pattern evaluations per row per tick over command lines that never change for a pid (25-38 ms on 486 rows, 70-80 ms on 1500).
- `ps -A ... lstart=` + `vm_stat` + 2x `sysctl` per tick (spawns): 50-100 ms CPU of children, not counted by `cpuBasisPoints` (own process only).
- Tick interval was fixed (500 ms tight / 2 s calm) whatever a tick costs, so a 400 ms tick at 500 ms is 44 % of a core.
Side finding: unpinned `bun` 1.3.14 (not the fleet runtime) takes ~1 s per `u`-flag regex on a 28 KB emoji command line (JSC regression, absent in the pinned 1.4.2); the patterns now compile without `u` unless they use `\p{`/`\u{`, which is equivalent for the authored tables (proved by the oracle) and immune to it.

## Fix (stage)
1. `warden/🟦️.ts`: `wardenTreeV1` sorts and cuts first, shortens only the kept rows, reads at most 4096 characters per command and cuts the bun runtime path in one linear pass (`shortenWardenBunRuntimeV1`); pattern flag `u` only where the source needs it; classification remembers its verdicts per command line (root/identity/never/kind) per tables + workspace set, dropped with the command line (`hostWardenMatchEvaluationsV1` observes it); owner label cuts before spreading; new pure `paceHostWardenV1`.
2. `warden/🔁️loop/🟦️.ts`: the wait after a tick is `paceHostWardenV1(base, cost)`: base = observe-only beat | tight | quiet (new, 5 s: calm, no subject, no suspension, no grant, no foreign heavy) | calm; stretched so the median of the last 8 ticks (injected clock) uses at most 5 % (calm) / 25 % (guarded) of a core, capped at 5 s, never silent; the claims directory is read once per tick instead of twice.
3. `warden/🧬️schema/🔣️.json`: policy `quietMilliseconds 5000`, `dutyCalmBasisPoints 500`, `dutyTightBasisPoints 2500`, `paceMaximumMilliseconds 5000`, `paceWindow 8`, rule (6) in `description`/`descriptionDe` (en/de).
The ladder (decide, suspend/resume/cancel order, SIGSTOP/SIGCONT/SIGKILL/SIGTERM, journal-first writes, coordinator observe, play/protect, claims, cancel records) is untouched; pacing only changes how often the same law runs.

## After (CPU per tick)
| measure | before | after |
|---|---|---|
| fake-driven loop, 1500 rows, 30 subject trees, 10 with 26 KB emoji commands, 121 ticks (T/🧰️scripts/H424/bench.ts, pinned bun) | 24.3 ms CPU, 38-68 ms wall | 5.05 ms CPU, 9.5-11 ms wall (4.8x) |
| same, 60 ticks incl. warm-up | 52.3 ms CPU | 13.3 ms CPU |
| real ports on the coordinator (real ps/vm_stat/sysctl, 12 subjects, 490 processes, `⏱️overhead` driver, whole process tree via `/usr/bin/time`, 40 extra ticks) | 272 ms CPU per tick, p50 453 ms / p95 706 ms | 68 ms CPU per tick, p50 127 ms / p95 274 ms (4.0x) |
| share of a core at the tight interval 500 ms | 54 % | 13.6 % (and the 25 % duty cap holds even at 400 ms ticks: wait 1.2 s) |
| share at the calm interval 2 s / quiet 5 s | 13.6 % | 3.4 % / 1.4 % |
Not measured: the workers (no worker answered a proof within the time; load 36-56 on the coordinator), so the 39-43 % on g1-m02 is extrapolated (its tick 411 ms => ~4x less, plus the governor). Not done: replacing `ps -A lstart=` by a native libproc listing (largest remaining cost, ~50 ms of the 68 ms); candidate for the next lane.

## Interventions (justified?)
Source: `memory.json` of every origin (lastAlarms, counters, host numbers), alarms.jsonl is local to each worker and not in the store.
- Counters: m04 45 suspends/41 resumes/3 cancels, m02 18/18/2, m07 16/16/1, m11 16/16/14, m13 6/7/2, m12 5/7/0, m08 5/3/0 over 1756-3849 ticks.
- Every suspend in the 8 retained alarms per origin (guard, avail 3.7-4.0 GB of 16 GB) fires on the declared lines, not on `available < guard 1638`: kernel pressure `warn`, the compressed/swap depth lines, the headroom guard line (3440 MB), or a growing swap (m01: 16.3 GB swap used, +555 MB/min; m04: swap volume nearly full, `swap-free` danger with 221 MB free). Resumes happen at `calm` or `overdue` (suspendMaximumSeconds). Cancels seen: m13 two `foreign-git-read` at danger with pressure `critical` and 601 MB/s swap-out (justified), `ceiling` reports (observe only, `report` action) on rustc units of 1.55-2.5 GB (m06, m10, m11, m13, m14, m15) which do not signal. The fleet finding `worker-warden-intervened` counts only the `warden.cancelled` rate, so routine suspend/resume cycles do not raise it.
- Conclusion: no intervention seen contradicts the declared table; the pressure on the 16 GB workers (swap 3-16 GB used, compressed 3-6 GB) is real, so the warden suspends/cancels as designed. The fix therefore reduces the cost of watching, not the decisions. Open: cancel reasons are not mirrored to the store (only counters), so a future audit cannot classify the 14 cancels of m11 without reading its local alarms.jsonl.

## Proof
- Typecheck (stage overlay = clone of live 🧰️framework with the stage applied, `landTypecheckV1` of the land gates called directly on it, bun 1.4.2, on the coordinator, one process, load 36): PASSED, 43 files (39 importers), 252 s. The first run caught two real type errors in my new test (`unknown[]` vs `string[]`); fixed and rerun.
- Tests (same overlay, pinned bun, coordinator): new `🧪️tests/🏎️match/🟦️.test.ts` 7 pass, `🧪️tests/⏲️pace/🟦️.test.ts` 6 pass, existing `🧪️tests/🟦️.ts` 78 pass + the python-jsonschema agreement test passes with `--timeout 90000` (it times out at the default 5 s under load, 43 s here; unchanged by the stage), `🌲️tree` 2, `🧱️containment` 9, `🛟️grant-shelter` 5, `🚨️swap-churn` 4, `📈️growth` 2, `🧘️healthy-paging` 2, `🧯️out-of-memory-replay` 4, `🧬️sources` 1, `⏱️overhead` 1. No `repo land check` was run (brief).
- Oracles (Python `re`, code points): classification kind of 26 command lines (emoji, 26 KB, never/identity/root/browser cases) equal; bun runtime cut of 13 cases incl. 3000-char tokens equal; owner label (96 code points) of 6 cases equal; pace of 10 rows equal (`🧪️tests/⏲️pace/🐍️.py`). Loop test with fake host and injected clock: quiet 5000 ms, calm 2000 ms, tight 500 ms cheap vs duty-stretched 1200 ms, calm 150 ms tick 2850 ms, cap 5000 ms.
- Never ran: the stage on a worker; the train's gates; a restart of the live warden through the handover.
