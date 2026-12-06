# Broker admission livelock (2026-12-05)

Module: `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🟦️.ts` (`startAdmissionBrokerV1`).

## Root cause (units wait "although nothing runs")
The budget is `min(physical - reserve, grant) - nonCompiler()`; `nonCompiler()` is the driver's own memory (cargo, build scripts), the maximum over a 10 s window, so under a steady driver it never shrinks (grant 1594 MB - 1033 MB = 561 MB budget, unit needs 668 MB). `admitWaitersV1` then skips the head (`predicted > parentBudget`). Two exits exist, and both were defeated:

1. `rescueStalled` asks the host for a growth sized `head + nonCompiler`. It re-arms on every tick (every 5 s) while the need stays above the grant. A growth that is granted but still short (the driver overhead grew meanwhile, or the grant is partial) never marks the head serial, so the next tick asks again.
2. The stall watchdog (`stallMilliseconds`, 90 s, forces the head to run alone because it fits the grant) returned early when `rescuing.has(first)`. Since the rescue was always in flight at watchdog time, the force never happened: the livelock. Only "refused/timeout" growth ended in a serial run.

## Fix
- Watchdog no longer yields to a pending growth: nothing running + head waited `stallMilliseconds` => forced (the grant covers it; a late growth is released if the unit already runs, existing code).
- Rescue: a growth that was granted but leaves the head still short while nothing runs marks the head `serial` (admitted alone, predicted capped at the grant) instead of asking again.

Tests: `.../admission/🧪️tests/🔁️overhead-livelock/` (grown-but-short, silent, refused host). 

## Idle reservation (`run-many: 3510 MB reserved, 437 MB observed for 2211s`)
Already handled in the ledger: `idleHostMegabytesV1` (host-capacity/📏️decision) charges an idle grant only max(keep, 150 % of observed) (here 436 MB charged); the status line says so ("so 436 MB are charged"). So it does not starve others in the ledger; those waiting are held by the fair-queue order and the 937 MB spare (floor 2048 MB, 6 running). No change; covered by `🧪️tests/💤️idle-grant`.

## graph-plan 6104 MB
Not a static over-estimate: `slice-pool` books `measuredPeak * 1.15` (learned peak) capped at the host share, and admits with a `lean` minimum (`minimumMegabytes`) when less is free; "wants" shows the preferred figure. No change.

## Test results
- New: `admission/🧪️tests/🔁️overhead-livelock/` (3 cases: host grants growth that stays short, host never answers, host refuses). Reproduces the exact live log line ("waits ... although nothing runs ... budget is 561 MB and the grant 1594 MB"). Before the fix: 0 pass / 3 fail (3 s bound). After: 3 pass.
- Regression runs after the fix (bun directly): waits 9/9, growth 13/13, watchdog 11/11, available 6/6, beyond-host 2/2, parent 8/8 (one run showed a timing flake of the Draw-size test under load, green on 3 reruns, and green on the pre-fix copy too: unrelated race).
- `repo test-file` for the first test could not finish (see capacity-gate section); I ran it with the pinned bun runtime (`~/Library/Caches/semio/runtimes/bun/<hash>/bun test ./...`).

## Capacity gate: head-of-line blocking (second task)
Module: `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts` (`evaluateHostCapacityV1`).

Reproduced with the shipped policy and the live queue (5 running grants observing 8.3 GB, 3200 MB available, floor 2048 MB => 1152 MB headroom, 9423 MB reachable): plan 6104 MB (lean minimum 3200, floor 2048), command 3072 MB, test-file 768 MB. The 768 MB request got `queue-order` at 60 s, 1232 s and 3600 s alike.

Root causes:
1. The plan's barrier (`hold`) reserved its FULL 6104 MB although the same plan is admitted at its lean minimum; the backfill room `extra = drained - need - grants admitted since arrival` was negative (9423 - 6104 - 3880), so even the soft phase after `starvedMilliseconds` never let a smaller request pass: the 768 MB request waited for good.
2. The `line` clause (head of the line) refused every later request until `reserveEnd` (1800 s) whatever the head's distance from starting.

Fix (decision module, round 2, plain heads included):
- `hostCapacity.wait.starvedMilliseconds` 1800000 -> 300000 in `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json`. Justification: the strict reservation exists so a head is not starved by a stream; the measured queue shows heads that cannot start for hours because long grants (9000-10900 s) hold the memory, so a 30 min strict window only idled the host; 300 s equals `agingMilliseconds` and the batch deadline (`deadlineBatchMilliseconds` 300000), i.e. the point where the queue already treats the head as aged.
- Strict reservation: unchanged from `bypassMilliseconds` until `starvedMilliseconds` (and for a head that is NEAR its least need, i.e. the room now is at least 75 % of it, for as long as it waits: it keeps the next free room).
- From `starvedMilliseconds` a FAR head (room now < 75 % of its least need; least need = lean minimum for a plan, else the full need) yields: a later request runs when it fits the room now and beside the head's least need in the drained room, counting every grant admitted since the head arrived (EASY; the head still starts once the grants that ran when it arrived have ended; backfills are bounded by that extra and cannot accumulate). Applies to plain commands and plans alike (`FAR_HEAD_BACKFILL_ROOM_BASIS_POINTS_V1`, 7500).
- The barrier takes the nearness of the FIRST refused waiter only (later refused small requests are trivially "near" their own tiny need and must not harden the barrier of the head).
- Head beyond the machine: already refused at once with the bilingual `never` reason and holds no barrier (covered).
- Oracles/contracts updated: `🪑️head-yield` (Python oracle: far/near rule, starved 300 s, new cases for near head, far 1952 MB beside a 5000 MB head, 52 MB extra; contract test asserts 300000 and a near head keeps the room), `🚧️head-of-line` (fixture of the live queue, SQLite oracle, 6 cases). `🚦️starvation`, `🧾️blockers`, `🚏️idle-reservation`, `🪂️backfill`, `🧮️overcommit`, `⛓️hold-and-wait` pass unchanged under the new semantics (their worlds use their own policies or never reach a far, aged head).

### Verdicts (round 2)
- Green (bun, pinned runtime, framework host-capacity): head-of-line 8/8, head-yield 4/4, starvation 7/7, blockers 6/6, backfill 5/5, idle-reservation 7/7, overcommit, hold-and-wait, priority, lent-backfill, broker-spare, plan-booking, graph-read-precedence, plan-decline, own-plan, growing-holder, retained-bound, main suite 30/30; product shrink 6/6, unsatisfiable 13/13.
- Red, not caused by this change: `🌤️followup` (sample-file reuse timing, also product copy), `📐️estimates` (store-busy message), `🪤️foreign-row` (grant-format fingerprint changed by another agent's edit), `🦀️cargo-grant`/`🔓️sealed-read`/`🚦️native-cargo-grant` (need the managed python binding, only present under `repo test-file`), product `🏊️farm` (2) and `📈️memory-fit` (red with `starvedMilliseconds` restored to 1800000 too, ramp-slot law).
- `repo test-file`: the gate now admits it in 17-27 s (before: over an hour queued); head-yield 3/4 were run live mid-edit, later reruns were blocked by `[edit-health]` waiting on other machines' broken edits, so the final confirmation through `repo test-file` of the whole suite is still open.

### Open points closed (round 3)
- `📈️memory-fit` was red WITHOUT my change (run against `git show HEAD:` of the decision module): the law counted every grant inside its ramp window as "growing", but the shipped idle-at-gate rule (`rampIdleAfterMilliseconds` 30 s, `rampIdleObservedBasisPoints` 2500) frees the slot of a ramping grant that holds under 25 % of its reservation, so a third run legitimately starts while two idle ones sit in their window and later rise again. The test now measures the invariant the gate guarantees: at the moment of each admission, at most `maximumRamping` non-idle ramping grants (the new one included). 4/4 green.
- `🌤️followup` (framework): the test exercised the sharing of `sample.json` through `readHostCapacityStatusV1`, which since commit 766 is read-only (`persist=false`). The test now goes through `currentSample`, the call every gate request makes. 11/11.
- `📐️estimates`: the busy-store message now carries a detail line ("Operation read; detail: EBUSY") per language; the test asserted one line per language. It now asserts a statement and a detail line per language and the busy code once per language. 16/16.
- `🪤️foreign-row`: the fingerprint of Grant/Handover/Phase/GrantFormat recorded for format 3 was stale at HEAD (fields were added compatibly without recording). Re-recorded under 3 (no format bump: the live ledger rows of every machine are format 3 and a bump would turn them all into foreign held reservations). 5/5.
- `🏊️farm` (product): NOT fixed. Root cause: `["show","projects"]` is a sealed current graph read, which the gate defers (`sealedCurrentReadV1`, `🔓️sealed-read`), so `outer.handle` is undefined; forcing admission (`admitDeferred`) books two grants and the test's accounting no longer holds. The test needs a rewrite around a command the gate really admits; left red on purpose rather than papered over.
- Other product reds seen in the bun sweep (`sealed-read`, `native-cargo-grant`, `arguments`, `light-cargo`, `lazy-graph`, `partial`, `cargo-scaling`, `planned-grant`, `phases`, `upgrade`, product `followup`): not analysed; the Python-based ones fail only outside `repo test-file` (managed python binding missing).
- Final confirmation through `repo test-file`: a run of followup, estimates, foreign-row, head-yield, head-of-line, farm and memory-fit was submitted after edit health cleared (the plugin `driver-stages/📸️plan/🧪️tests/🟦️.ts` that blocked earlier bundles fine now; no fix was needed). Its snapshot took long and its first file then waited for memory on a host with 159 MB spare (7 running); result file: scratchpad `final1.txt`.

### Round 4: product capacity reds and the host-wide `repo` hang
Fixed under the pinned bun (and confirmed through `repo test-file` where it ran): `farm` (command `["run","@x/y:build","--parallel=1"]` instead of a deferred sealed read, grant listing counts `.json` rows only; passed 6/6 via `repo test-file`), `lazy-graph` (the pure `graph/🚦️current` classification is the one graph-group module the gate may load; test predicate states it), `partial` (status now prints the disk-watermark line; test counts it), `upgrade` (the machine the test holds is now really resident: sample reports its memory, 14000 MB held; the ramp-lookahead no longer lets a fresh unobserved 13500 MB grant look free), `cargo-scaling` fixture 3800 -> 2748 MB (floor is 2048, cargo orchestration shrinks to the 1024 MB fleet control).
Still red, with root cause: `cargo-scaling` 3 queued-fleet cases (the orchestration grant now shrinks to 1024 MB = the fleet control grant, so the case "local door refuses, fleet control fits" cannot occur; needs an owner decision on the intended handoff), `planned-grant`/`followup` `.feature` files (repo testing contract: scenarios need @id/@level/@mode tags, a capability, comparison and oracle/no-oracle tag and a `defineTestAdapter` export; repo-wide migration), `arguments` (420 s on a remote worker, not analysed).

Host-wide hang (reported 09:05-09:25): NOT caused by the capacity code. `repo capacity status` run through the door script with the pinned bun from `~/Library/Caches/semio/runtimes/bun/<hash>/bun` returns in 0.2 s (graph-plans are admitted at their lean 1536 MB, queued runs admitted). The hang is `exec` of any non-platform binary stored on the image-backed `.cache/b/*/m` volumes (and the NFS `/Volumes/semio-store`): `.cache/b/t/m/bun/<hash>/bun --version`, a fresh copy of it on the same volume, a copy of the `repo` shim and an ad-hoc re-signed copy all hang with no output (state S, nothing mapped), while a byte-identical copy on the boot volume or on `~/.l/hpilot/.cache/b/g/m` runs in 0.8 s. A copy of `/bin/echo` on the volume runs, so reads and platform binaries are fine. It began when `amfid` restarted (uptime 30 min at 09:21; syspolicyd 13 days). Every `repo` start spawns bun from `.cache/b/t/m`, so every repo command hangs before printing; running jobs are unaffected. No D-state processes, NFS reachable, disks have 27 GB free.
Needs root (not available to agents): `sudo launchctl kickstart -k system/com.apple.MobileFileIntegrity` (amfid) and `sudo killall syspolicyd`, else a reboot; unmount/remount of the `.cache/b/*/m` images would also help but kills every running bun, so not done.
