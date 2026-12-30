# Runs hit by the three leaked test wardens (02:03 to 09:07, 2026-12-23)

Cause: `killed-holder-growth.sh` left wardens 70196, 98584 and 99368 running against the real process table with an empty ledger. 40 cancel events (TERM/KILL) in their journals. Evidence: `$TMPDIR/semio-killed-holder.{jZDXU8,uV0Cai}/ledger`. Fix: `warden-private.patch` (group a).

## Killed, not failed: do not report these as failures

| Time | What | Run |
| --- | --- | --- |
| 04:29:42, 04:29:59 | type check `scratchpad/cc/tc.sh` (143) | `…171x1l` |
| 04:30:18, 04:30:31 | type check `tc.sh` (143) | `…7339-c86y9z` |
| 04:46:20, 04:46:32 | type check `tcc.sh` (143) | `…7083-u5nb3i` |
| 06:32:14, 06:32:33, 06:32:47 | `rustB-audit.mjs` (84062, 86297, 88596), no run record | |
| 06:59:48 | EN 1995 test-small (143) | `…9985-9jenac` |
| 09:01:05 | DIN V 18599 test-large (143) | `…62697-jopz0m` |

`rustB-audit.mjs` 68155 at 08:55:09 was also ended by the real warden (unadmitted), so it is not only theirs.

## Probably hit: repeat before believing the result

- `repo test-file` runs that say "Waiting for host capacity was cancelled by SIGTERM": `…7432-htwv0g` (04:30), `…4867-z5ii8h` (05:13).
- `repo tools exec … compile-health` exit 130 at 07:16:52 (`…1969-ybwgc3`), 14 s after a kill.
- `repo capacity run --memory=1500 -- zsh /private/tmp/…` exit 1 at 07:47 (`…7675-5c46hj`).
- `tsc` of 02:03:44 (pid 5603) and 03:04:49 (pid 43547), no run record: a type check from those moments that "failed" was this.
- `repo cache gc` 143 at 03:04 and 05:57 (other gc 143s of the night have no foreign kill near them).
- Single graph-inference pool children (many times between 04:05 and 09:01): the run that owned one may have failed or retried.

## Not explained by them

`repo test-file` exit 1 with "Tooling publication exceeded its memory reservation": 218 runs since 00:00, only 12 near a kill, many before 02:03. It is a separate, real defect.

## Limits

Matched by time against run records; the journals name no run. Commands not run through `repo` leave no record.
