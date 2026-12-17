# Typecheck Dec 14

Command: `SEMIO_LANGUAGE=en repo typecheck --local -- <67 changed TS files>` (list: scratchpad `mine.txt`), log: `🗑️generated/tc-dec14.log`.

## Capacity fix verified end to end

- Old run: `need 4096 MB`, host could give 3762 MB, waited 28 min (`🗑️generated/tc-local.log`).
- New run: `need 2744 MB` (cold 2048 + 8 MB/file, scaled by the project's learned peak), minimum 1536 MB declared; admitted after seconds: `admitted exec with 2667 of 2744 MB: only 2667 MB are free above the 3276 MB floor right now, and 1536 MB are enough to start`.

## Result

| Step | State |
|---|---|
| Compiler capacity (typecheck) | admitted in seconds |
| Generated inputs (`@semio-tech/assets:build`) | produced by the run |
| Type errors in changed files or importers | none reported (0 `TS` diagnostics in the log) |
| Verdict | not reached: the run ended with exit 130 after about 38 min (SIGTERM, cancelled by an outside signal) while it re-planned a nested `repo run` for the next generated input; its snapshot was churning (110689 files changed while read) |

No verdict on type errors. Re-run: `SEMIO_LANGUAGE=en repo typecheck --local -- $(cat mine.txt | tr '\n' ' ')`.
