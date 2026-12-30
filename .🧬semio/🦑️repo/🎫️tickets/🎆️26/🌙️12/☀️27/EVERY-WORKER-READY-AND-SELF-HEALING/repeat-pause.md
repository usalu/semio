# ⏸️ Repeat pause: a stage that fails again on the same text waits for that text

I changed nothing in the live tree. `repeat-pause-stage` was accepted for the 00:30 window of 29 December and is live (the live files equal the stage). Scripts are beside this file.

## Stages

| Stage (`~/.local/share/semio/…`) | On top of | Content |
|---|---|---|
| `repeat-pause-stage` | `readiness-yield-limit-stage` | the pause (first step), landed at 00:30 |
| `missing-file-cause-stage` | `repeat-pause-stage` | the named missing file (second step) |
| `stage-completion-adopted-stage` | live | repair of a stale test, test file only |
| `repeat-pause-red-stage`, `repeat-pause-red2-stage` | loop text before the landing / live | red runs only, never to land |

`repeat-pause-stage` carries the files of the base stage so that it is tested as the result of both. To land the two one after the other: the base stage first; then only these belong to this change:

- `🚦️ready/⏸️repeat-pause/` (all files, new)
- `🚦️ready/🩹️degraded/🧪️tests/loop.test.ts`
- `🚦️ready/🟦️.ts` (also changed by the base stage: its text holds both, so its `bases` entry must be taken again after the base landed)

`🚦️ready/🧬️schema/🔣️.json`, `🚦️ready/🩹️degraded/🟦️.ts` and `🧪️tests/⌛️yield-limit/*` belong to the base stage alone.

## First step, per file

- `⏸️repeat-pause/🧬️schema/🔣️.json`: `Repeat` (optional field of the recorded failure), `Policy` (from the 3rd equal failure, 20 min doubled, at most 4 h, at most 16 files), texts English and German.
- `⏸️repeat-pause/🟦️.ts`: pure count, wait, wake, release, text and where the text goes in the record.
- `⏸️repeat-pause/🐍️.py`, `🧪️vectors.json`: oracle and shared vectors.
- `⏸️repeat-pause/🧪️tests/`: `🟦️.test.ts` (vectors, oracle, record fields), `🔄️loop.test.ts` (the loop). The main session corrected one type in `🟦️.test.ts` line 41 in place.
- `🚦️ready/🟦️.ts`: field `repeat`, ports `fileStamp` and `implementation` (installed generation plus sealed pointer), count at the failure, wake at the start of a turn, poll at most 2 min while waiting.

## Decisions that differ from the brief

- A changed file or implementation ends the pause, not the ordinary back-off: the stage is then due at the old time, never earlier than now. So it is never more frequent than before.
- A restart of the readiness role, a person running the setup and a heal claim of the heal stage end the pause. A code reload of the supervisor is such a restart and costs one extra run.
- No new refusal code and no new key in `ready.json`. Not ready: code `stage-failed` with the text. Ready: no refusal (`🩺️attest/🚦️readiness` counts a ready record with a refusal as not ready), the text goes into `degraded.en`/`de`. Native observation and dashboard read the code as free text and ignore extra fields; this was read in the live source, not tried against the installed binary.
- Exit status `retryExit` (75) is not paused; a rerun behind `native` or `dependencies` is counted and not paused.
- A watched file written during the run does not pause. A repair that changes no watched file, digest or implementation waits up to 4 h: that is the bound.

## The old degraded loop test

It protected recovery: degraded readiness while `native` fails, plain readiness and `dependencies` after it heals. Its bound (80 sleeps) and assertions are unchanged; its fake `native` now fails with a different cause each time. New case: equal failures wait at least 40 min between the 3rd and 4th run, different ones at most 22 min, and another implementation starts the next run within 2 min.

## Tests

| Run | Files | Result | Exit |
|---|---|---|---|
| 21:34, first green step | 13 | 78 pass, 3 fail (two of the new tests wrong, one the old degraded test) | 1 |
| 21:42, the three corrected files | 3 | 4/4, 6/6, 12/12 | 0 |
| 21:53, `repeat-pause-rest-1.sh` | 9 | 151 pass, 1 fail (`🧾️stage-completion`) | 1 |
| 21:53, `repeat-pause-rest-2.sh` | 21 | 157/157 | 0 |

Unchanged since 21:34 and green there: yield-limit 4/4, degraded `🟦️.ts` 5/5, `🟦️.test.ts` 2/2, probe 5/5, refresh 19/19, source-transient 4/4, stage-attempts 2/2, kept-failure 1/1, stage-cause 9/9 and 9/9.

## The one red: `🧪️tests/🧾️stage-completion/🟦️.ts`

By reading, stale and not new: the test's plan is its own (`repo-mcp`, `tools`, `workspace`), no hold touches it. The adopted `workspace` run ends with exit 14; since 27 December (kept failure, "adopted other stage that fails", `ready-true-cause.md`) that failure is recorded with the plan digest, so the loop backs off and calls `sleep`, which the fixture answers with "fixture never waits". No second run happens. The live run by the main session decides.

## Second step: `missing-file-cause-stage` (on the landed first step)

- `🔬️stage-cause`: a new first error pattern with `then` (the lines that must follow) and `path`: "failed to read `…`", "Caused by:", a missing-file text (also the two Windows texts) gives `Missing file: <path relative to the checkout>`; any other reason keeps its old cause. Vectors: shortened m11 log with emoji paths, another checkout root, Windows, permission denied, parse error. The readers take an optional `root`.
- `⏸️repeat-pause`: the watch list takes these missing files first; an absent watched file is waited for from the first failure, with the ordinary back-off as upper bound; its arrival makes the stage due at once; the text names it.
- `🚦️ready/🟦️.ts`: passes the checkout root to the cause readers and the woken kind to the release.
- Deviation: the source-in-flux rules are unchanged. A replica fault there would have turned the measured missing manifest into `source-in-flux` on a busy tree, which is retried after every change and never paused.
- Python oracles of stage-cause (35 causes) and repeat-pause agree with the vectors; the TypeScript runs are listed below.

## Later runs (29 December)

| Run | Result | Exit |
|---|---|---|
| Red, step 1: `repeat-pause-red-stage` (loop text before the landing, test, vectors), 02:36 | 0 pass, 6 fail: 36 runs in 12 h instead of at most 6; the named file is picked up 13 min late | 1 |
| Red, step 2: `repeat-pause-red2-stage`, 03:44 | 8 pass, 1 fail (the arriving file, 15 min late); the two "not waited for" cases pass on both, as they should | 1 |
| Step 2, 13 files, 03:09 | 185 pass, 1 fail (a stall timing case in `🧪️tests/🟦️.ts`) | 1 |
| Step 2, that file again, 08:39, `overlay-holds-stage.py` | 76/76, but NOT PROVEN: live moved (four sealed test files), stage files byte for byte at start and end | 98 |
| `stage-completion-adopted-stage`, 08:33, overlay PROVEN | 10 pass, 1 fail | 1 |

## The `stage-completion` red: the program was wrong too

A run adopted from an earlier supervisor whose process ended without an exit receipt was not `inflight` when the loop read its start values, so it wrote `growthMegabytes: 0`, `growthInodes: 0` and `units` of zeros for a window that is not the run. The schema says null or absent: not measured. The stage now also carries `🚦️ready/🟦️.ts`: no growth and no units once `onStage` reports the run as adopted. NOT RUN in this form. It renews the tools, and it changes the same file as `missing-file-cause-stage`, so the second of the two needs new `bases` after the first lands.

The step-2 run of 03:09 offered its 13 files to the workers (before `SEMIO_LAND_REMOTE=never`): `semio-g1-m16` took `🧷️failure-log` and did not verify it.

## Not run

Type check of `missing-file-cause-stage` and of the changed `stage-completion-adopted-stage`; a proven green of the main test file on step 2; nothing native, no Rust, no `repo land`.

## Final: `readiness-two-fixes-2-stage` (supersedes the two "not run" entries above for the tests)

`missing-file-cause-stage` plus `stage-completion-adopted-stage`, 12 files; `🚦️ready/🟦️.ts` is the exact union of both (12 + 5 changed lines). Adoption is decided at the start of a run: the new port `recorded()` (any in-flight record) makes the three start readings null; this replaces the earlier `onStage` condition, which the path of a vanished process never reaches.

`readiness-two-fixes-2.sh`, 29 December 11:06 to 11:14, overlay PROVEN, exit 0: stage-completion 11/11, `🧪️tests/🟦️.ts` 76/76, repeat-pause 4/4 and 9/9, stage-cause 9/9 and 9/9.
