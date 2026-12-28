# 🎈️ A failed stage's image need and attempt count belong to that stage only

Stage `~/.local/share/semio/image-need-stage`, `after: b7-source-stage`. Not landed; live tree unchanged apart from this report and the two check scripts in this ticket.

## Change
- `readyStageImageNeedV1(failure, stage, measured)` in `🚦️ready/🟦️.ts` (staged line 588): the need of the recorded failure, only if `failure.stage===stage`, the fault has a number, and `readyFailureAppliesV1` holds for the measured plan and stage digest. Inputs that cannot be measured (no native source scan yet) keep the need of the same stage.
- The disk port (staged line 2459) uses it instead of the unconditional `readyImageNeedMegabytesV1(state.read().failure?.fault)`.
- As before this change, a resource code (`host-room`, `disk-guard`, …) makes the same stage's failure apply even after its inputs changed.
- Vectors `🧪️tests/💽️disk-recovery/image-need-stage.json` (11 rows), oracle `image-need-stage.py`, test `image-need-stage.test.ts`.

## Attempt count
The single `attempts` field now belongs to the stage of the recorded failure.
- `readyStageAttemptsV1(failure, attempts, stage)` (line 597): the recorded count for that stage, 0 for any other stage; with no stage named, the recorded count.
- Line 1310: once a run has returned, the in-memory count becomes that of the run stage. The timing row, the failure record and the back-off then start at 1 for another stage and count on for the same stage (also after changed inputs). Source-in-flux and deferred still do not raise it (another stage records 0). A success that keeps a held stage's failure keeps that stage's stored count; other successes reset as before.
- Also scoped: the wrong-compiler record (`dependencies`), the stale-launcher record (`native`) and the status field `attempts` (stage shown).
- Degraded record and blocker report are unchanged: they read the recorded stage, and the held path already used 0 unless the record is the held stage's.
- On g1-m14/m16/m08/m20 the first `dependencies` failure after `native`'s record now counts 1: not degraded, 30 s back-off.

**Held stage's own count:** there is one failure slot. It is shown unchanged while the record is `native`'s (status `degraded.attempts` and `fault`). Once another stage fails, the record is replaced: the held `native` then shows 0 attempts and no last fault. Keeping both needs a per-stage failure map, which is not simple and is not done.

**Limit:** if two stages that can both run fail in turn (one degraded, another not blocked by it), each replaces the other's record and restarts at 1, so neither's back-off climbs past the first steps. The shortest wait stays 30 s. The same per-stage map would fix it.

Vectors `🧪️tests/🔂️stage-attempts/🔣️.json` (8 rows), oracle `🐍️.py`, test `🟦️.test.ts`. No loop-level test of the wiring was added.

`ready-true-cause-stage`: its `const attempts=…` line, timing line and new `host-starved` record are not edited here; they read the normalised count, so the merge needs no hand-written text. One edge: if its starvation cleanup writes state on a clean run that then ends on `attribution` while the record is another stage's, that stage's stored count becomes 0.

## `native` opened the image that `dependencies` also needs (checked by reading, not run)
1. `dependencies` passes the disk check on its declared need and runs once. If the image is really needed and does not fit, the opener refuses, and the recorded failure becomes `stage: dependencies` with that fault (this replaces the `native` record; there is one slot).
2. Next turns: `readyStageRetryV1` holds it for the back-off (30 s doubling to 20 min, ±jitter; `attempts` is inherited from the earlier record, so it starts longer). After that the disk check counts 27890 MiB and refuses without running. The refusal path writes no failure, so the need stays. It polls at the memory poll period and collects space once until a recheck is due.
3. If the inputs of `dependencies` change, the need stops applying and it may try once more, at `min(back-off, failure + 5 min)`. Each failure raises `attempts`, so this cannot become a fast loop (never under the 30 s first back-off).

Assumption not verified: the refusal text reaches `result.fault` of `dependencies` as it did for `native`. If it does not, no need is recorded and the stage repeats on the ordinary back-off (not fast, but not held by the disk check). On g1-m16 the partition is a plain folder, so no refusal is expected there.

## Other places where another (held) stage's failure reaches a stage (not fixed; line numbers of the staged file)
| Kind | Line | Effect |
| --- | --- | --- |
| retry wait | 583, used at 622 | `failure.digest===digest` ignores the stage: on an unchanged plan digest every other stage waits out the failed stage's back-off. |
| refresh / first ready | 787 (fed at 1090, 1097) | any recorded failure outside `refreshKeepingFailureCodes` suppresses the refresh, whichever stage it is from. |
| foreground deferral | 1130 | `staleLauncher` is read from any stage's failure. |
| status text only | 1141, 1142 | `tail`, `exit`, `fault` (and the refusal when the plan digest matches) may be another stage's. |

Disk: fixed. Attempts: fixed. Memory need: no leak; the memory port (line 2491) reads run history and signals, not the failure.

## Checks
| What | Result |
| --- | --- |
| `bun test image-need-stage.test.ts` on a scratch copy holding the functions cut from the staged file, with `🔂️stage-attempts/🟦️.test.ts` and both Python oracles | exit 0, 4 pass |
| image need test with the old "any failure counts" behaviour | exit 1 ("same stage with changed inputs") |
| `bun build --no-bundle` of the staged file and of the merge with `ready-true-cause-stage` | exit 0, 0 |
| `git merge-file` staged / b7 / `ready-true-cause-stage` | both orders exit 0, identical result |
| `python3 -I image-need-compose.py` (5a8-1 + b7 + this stage over live) | exit 0, 428 paths, 3 three-way merges |

Not run: any `repo stage test`, typecheck, `repo land check`, the existing ready tests (disk-recovery, held-stages, resume, main, refresh, backoff-inodes, dependency-capacity, degraded and its loop), anything on a worker.

## One command (on a machine that may run tests)
```
bash "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/EVERY-WORKER-READY-AND-SELF-HEALING/image-need-tests.sh"
```
It builds `image-need-check-stage` (so the b7 files the staged `🟦️.ts` imports are there before b7 lands) and runs twelve test files. Exit code: number of red files; 100 if the composition cannot be built.

Landing: this stage and `ready-true-cause-stage` both change `🚦️ready/🟦️.ts` on top of b7; the one landing second needs `--rebase` (merges cleanly today).

## Result on b7-2 (27 December, 08:41)

`repo stage test`, 12 files in one call: 165 passed, 0 failed, exit 0. Control without the stage: the same 5 failures in dependency-capacity and refresh, repaired by `ready-tests-repair-stage`. The cancel test in the main readiness file failed once with the stage under load 53, passed without it and passed in the repeat; its one failure is not explained. Typecheck: not run yet (`image-need-typecheck.sh`).
