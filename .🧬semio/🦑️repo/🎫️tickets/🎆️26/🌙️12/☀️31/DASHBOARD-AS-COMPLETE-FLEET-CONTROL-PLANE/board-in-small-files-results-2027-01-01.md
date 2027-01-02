# The blocker board in small files: results of 1 and 2 January 2027

Stage `board-in-small-files-stage`, 23 files, sum `045f07126b53378fd73a9e62381879c7e2074edd63f68e1fd4616eea4c120307`. It differs in one line of `🗄️store/🟦️.ts` from the sum `4673fe47…`, which the tests up to 22:05 had. Nothing landed, no new `repo` made.

## Tests in TypeScript, 19:02 to 19:15, light line

| File | Passed | Skipped | Failed |
|---|---|---|---|
| segments (half arrival, growth, two Macs at once) | 8 | 0 | 0 |
| unit | 21 | 5 | 0 |
| text | 5 | 0 | 0 |
| blocker-report of the readiness service | 16 | 0 | 0 |

- No file was taken from live by mistake.
- The 5 skipped tests compare TypeScript with the native program. They run only with a `repo` built from this stage.
- The line says "OFFICIAL no" because the stage holds Rust; that decides itself with the compile.

## Rehearsal on a copy of the real board, 19:15:55

- 47 MB, 4,118 reports. Code of live and code of the stage list them identically; no warnings.
- One more entry rewrote one file of 526 bytes. Until now it rewrites the Mac's whole file.
- The code of live refuses the divided board, as intended.

## The 12 further touched tests, 21:39 to 21:52, run by `fast-landings`

Each on a copy with stage sum 4673fe47…, one file per run.

- Green: 10 files. stage-cause 9 and 9, ticket-generated 17, divergence-report 5, unpublished-report 4, activity-watchdog 10, ready-watchdog 8, settle 63, missing-half 45, not-live 8.
- Red: 2 files, one case each. The same case is red with the texts of live alone (21:53 and 21:56), so the stage adds no new red:
  - import-gate, "a refused gate is a typed refusal": expects exit 1, gets 75. Older than today.
  - stale-report, "the boot stage loads the reporter beside the activity watchdog …", line 92. Since when is not known. Cause, read and not run: the test looks for the constant `STALE_WRITES_FILE` in `⚙️engine/🦀️.rs`; that file no longer has it, the path now stands in `🔄️engine-refresh/📮️publish/🦀️.rs`.

## Types, `fast-landings`

- 22:05, sum 4673fe47…: 407 files, 3 new errors TS1294, all in the constructor of `Segments`, line 213. Mended at 22:06.
- 22:17, sum 045f0712…: no new error against live. Repeated on this sum: unit 21 pass, 5 skip; segments 8; text 5; 0 fail.

## Rust, `remote-exec`, g1-m10, 2 January

- Both changed libraries compile without an error (01:09).
- Library tests: `semio-framework-repo-blockers` 22 of 22 (01:19), `semio-framework-repo-events` 15 of 15 (01:34). In the first run 8 events tests were red only because the source folder lacked the fixtures; `remote-exec` added those of live, which the stage does not change.
- The tested Rust files are byte for byte those of the stage.

## Not done yet

- The whole `repo` program has not been built with this code, so the 5 tests that compare with it have not run.
- The saving (1,412 MB a day down to about 8 MB for each Mac) is calculated, not measured.
- Unsent entries of ten Macs must be settled before the day of change (table in `one-repo-release-2027-01-02.md`).
- Would-promote runs twice after 9:00: landing 1 alone, then landings 1 and 2 together. The stage and both landing steps stay unchanged until then.

## Way back

`board-in-small-files-landing-2-ROLLBACK-stage`: restores 17 texts and deletes 2 new test files. Checked by calculation: step 2 followed by this stage gives exactly the texts live has now. It must be cut anew if step 2 is. It is only one of three parts: the entries have to go back into single files, and the former `repo` has to come back, in the same move.
