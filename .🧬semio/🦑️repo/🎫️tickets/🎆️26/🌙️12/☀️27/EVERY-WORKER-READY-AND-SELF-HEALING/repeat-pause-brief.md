# ⏸️ Brief: a stage that fails again on the same text waits for that text

## Measured (28 December, ready-timings.json of all workers, last 48 h)
105 runs that did not pass, 49.1 h. 77 of them (22.7 h) ran again on a stage digest that had already failed. Examples: m21 `workspace` "The sealed host implementation digest disagrees" 13 times on digest 9aef52cc; m11 `workspace` "No such file or directory (os error 2)" 10 times; m15 the same missing file 12 times.

## Why
`readyBackoffV1` ends at 20 minutes (`backoffMaximumMilliseconds`). Nothing compares the cause of a failure with the one before. The stage digest does not cover the file a cause names, so waiting for the digest alone would keep a worker down after the repair.

## Wanted (stage `repeat-pause-stage`, on top of `readiness-yield-limit-stage`)
Module `🚦️ready/⏸️repeat-pause/` (schema first, `🟦️.ts`, `🐍️.py` oracle, `🧪️vectors.json`, `🧪️tests/🟦️.test.ts`), pure functions:
1. Only code `stage-failed` counts. Timeouts, stalls, interruptions, memory, disk, promotion-deferred, source-in-flux and capacity keep today's rule.
2. Consecutive failures with the same stage, the same stage digest and the same cause summary (`readyStageCauseV1().summary`) are counted. A different cause, digest or stage starts at 1.
3. From the 3rd on, the wait doubles from the present maximum (20 min): 40 min, 80 min, at most 4 h. It never waits for ever: 4 h is the self-healing bound.
4. The pause ends at once when: the stage digest changes (today's rule, floor kept); a file named by the evidence (`readyFluxFaultsV1`, at most 16) changes its presence, size or modification time; or the installed sealed implementation that ran the stage is another one than at the failure (the digest fault is repaired by a promotion, not by a file).
5. State: optional fields of the recorded failure (`repeat`: count, summary, watched files with their stamps, implementation). A state without them reads as count 1.
6. The status says it in English and German: which cause, how often, what it waits for, latest time.
7. The worker keeps serving meanwhile exactly as today (degraded rules unchanged).

## Tests
Vectors shared by TypeScript and the Python oracle; a loop test in which the same fault runs at most 6 times in 12 h instead of 36, and one in which the named file appears and the next run starts at the next poll. Show the loop test red on live.

## Rules
Never edit the live tree. Only `repo stage test` / `repo stage typecheck` through `hub-slot.py worker-readiness`, one step per slot. Read `banned-tests.md`. No git, no Rust, no native build.
