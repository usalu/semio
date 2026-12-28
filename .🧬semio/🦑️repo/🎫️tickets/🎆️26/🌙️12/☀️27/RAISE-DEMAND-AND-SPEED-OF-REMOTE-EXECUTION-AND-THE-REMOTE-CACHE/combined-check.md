# 🧪️ Combined check of the stages of remote-cache-exec, 27 December 2026

`rce-check-stage` (check only, never land) against `check-b7-stage` (5a8 and b7 without these stages).

| Run | Content | Result |
|---|---|---|
| 1, 06:26 | typecheck, 265 files | exit 1: 7 errors, all in three own test files |
| 1, 06:48 | 69 test files | exit 1: 58 green, 11 red (14 tests) |
| comparison | the 11 red files on `check-b7-stage` | exit 1: 9 red (13 tests) |
| live, 08:11 | the 9 red files on live alone (`rce-live-control-stage`, one unchanged file, overlay `pool-1`) | exit 1: the same 13 tests red, same error texts |
| 2, queued again after it | typecheck and 17 files on the updated stage | open |

## Red only with our stages (both repaired, repeat open)

- `🧳️carried-source`: a file in the lane where the source now has a link stopped the run. Repaired in `📥️receive/🟦️.ts`.
- `🧱️workspace-peak`: the test did not report the load of its second worker. Repaired in the test.

## Red with and without our stages (12 tests in 9 files)

`placement-budget`, `remote-operation` (progress), `📊️status-contract`, `🧭️peers`, `offload/🧪️tests` (`wasmLinkedFloorMilliseconds`), `⏱️timeouts`, `test-file/🌐️remote`, `🔎️why` (3), `🧷️memo-root` (2).

All of them, and "the wire records satisfy their closed schemas", are red on live as well with the same error texts: 13 on live, 0 only with 5a8, 0 only with b7. The comparison used `check-b7-stage`, so it does not cover the six files merged in `b7-2-source-stage`, nor `round-record-5a8-stage`, nor test files outside the list of 69.

## Red only without our stages

`remote-operation`, "the wire records satisfy their closed schemas": repaired by `remote-lock-schema-stage`.

## Run 2, 10:06 to 10:28 (updated stage, 468 entries, live pool)

| Part | Result |
|---|---|
| typecheck, 264 files | exit 1: 25 errors, none in a file of these stages; all in 8 test files of others. Probably caused by the check stage itself: 92 foreign test files were taken out to stay under 512 entries. Not confirmed |
| 21 test files | exit 1: 18 green, 3 red (one test each) |

The three reds were faults of the tests, all corrected:
- `placement-budget`: old wording of the message; now code and numbers in both languages. Green in a scratch copy.
- `workspace-peak`: the test had switched the scheduler round off. That test is green in a scratch copy.
- `stage-run`, "a release the body asked for and that fails…": tested behaviour that `round-record` removes. Test taken out of `cargo-handover-where-stage`.

Of the 13 tests red on live, 12 are repaired and one was removed with its rule. In this run 11 of the 12 were green; `placement-budget` was corrected after it.

`membership-identity-stage`: churn 5 of 5 green, here and in a scratch copy with the live data.

## Next

- `rce-independent-check-stage` (53 files, 21 test files): the six stages that need neither 5a8 nor b7. Queued.
- After 5a8 and b7 are live: the other stages again, small enough then for a clean type check.
