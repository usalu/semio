# The 12 red cases of the memory guard, one by one (1 January 2027, 20:55)

69 test files below `🌡️host-capacity/🛡️warden`, run over `the-memory-guard-gets-its-lost-handover-back-stage`. All 12 are red on live too.
"Tried" means: the case turned green with exactly this change, in a copy, with a control that the changed file is the one that ran.

**One day's loss does not explain them.** Only the first three are open work of 22 December: their tests arrived, their program never did.

| Test | Cases | Lost on 22 December? | Cause | Cure |
|---|---|---|---|---|
| `🧪️tests/🤝️cleanup` | 3 | yes: tests without their program | `settleOrphan` is nowhere (live, that night's store, g1-m03) | written anew, own stage |
| `🧪️tests/🚨️swap-churn` | 1 | no, test of 31 December | **A real fault.** The law plans to end an overdue paused worker, then strikes that out where ending is not allowed. The worker no longer counts for waking and stays paused on a recovered Mac | one word in `🛡️warden/🟦️.ts`; tried: mended, nothing newly red in 32 files |
| `🧪️tests/collector-memory` | 2 | no | The tests stand for a floor of 20 % free memory; `floorBasisPoints` is 15 % since 25 December (`admission-floor`) | tried: green with 20 %. The user has been asked about that value; until the answer nothing changes |
| `🧪️tests/🪓️memory-safety` | 1 | no | The same 15 %: the Python check reads the build's value, the test the framework's 20 % | as above; tried |
| `🧪️tests/collector-memory` | 1 | no, overtaken | Since 22 December the Linux probe refuses when `MemAvailable` is missing; the test expects a guess marked "not observed" | adapt the test. Macs are not concerned |
| `📸️pressure-checkpoint/🧪️tests/v2-current` | 3 | no | Two versions side by side: the tests are for `🆕️v2/🟦️.ts` (20 December, 14:51), which no program uses. The program was written anew a day later and is less strict about doubtful ancestry | tried: green over `🆕️v2`. Take its three strict rules into the program, then remove `🆕️v2` and `v2.ts`. Only records for diagnosis, no decision depends on them |
| `🧪️tests/🧬️sources` | 1 | no | The list of files whose change brings a handover lacks `🧩️fleet-roles`' schema, and the two new files of `⏳️lasting-hold` | written, with the next native `repo`; tried |

## Neighbours
21 cases in neighbouring tests are red, the same number as on live; not looked into one by one. Seven are in `📚️library/🏗️build/🌡️host-capacity/🧪️tests/🟦️.ts` (not mended by the 20 %), five in `🕸️mesh/🚨️emergency`, four in `🏡️resident/🧪️tests/📈️grant-growth`.
`🧹️disk-watermark/🧪️tests/🟦️.ts` hangs now and then, with live's text too (2 of 8 runs).
