# Morning bundle of remote-cache-exec, 28 December (to the main session by 06:30)

**LANDED 28 December by the main session:** `rce-membership-check-stage` 05:20:34, `image-room-and-unknown-stays-stage` 05:20:46, `offload-honest-peak-stage` 05:20:55, `mcp-poll-admits-on-change-stage` 05:21:04 (`scheduler-drain-mark-stage` 03:33:33).

## Landing order
**For the landing, 2 and 5 are ONE stage: `image-room-and-unknown-stays-stage`** (made against live 28 December after 04:57, same text as tested; the main session's script needs each dry run to fit live). Do not land 2, 5 or their single parts beside it.
1. `rce-membership-check-stage` (12 files): READY, sheet `membership-ready.md`.
2. `rce-m18-check-stage` (25 files; image stage, guard for tests, busy stage, call; `stage.json` b136c842f5d3b9a6): **READY**, hub check ended 28 December 03:07: 6 of 6 files, 61 tests, 0 red; types 0 new (4 old ones in the test of `🪣️stage-sweep`, there before); bases live at 03:08.
3. `scheduler-drain-mark-stage` (16 files): **LIVE since 28 December 03:33:33**, landed alone by the main session before its fast types; scheduler runs with it since 03:36:35; marks set 03:36: g1-m14 until 29 December 03:36, g1-m11 until 28 December 15:36. Tests 8 of 8 files, 90 green. Fast types against the text before the landing (fast-landings, 03:53): 0 new, 0 old, 52 importers. Open: the real run (in the second hub check). Take it out of `rce-morning-check-stage` before anything of that is landed.
4. `offload-honest-peak-stage` (11 files): own test 28 of 28, profile 6 of 6 in scratch; type check ended 28 December 03:42: exit 0, 0 new, 0 moved; in the second hub check.
5. `cache-gc-unknown-stays-3-stage` (after 2; with `~/.l/raster`; 25 of 25 in scratch; type check together with 2 ended 03:11: 0 new, 5 old in the tests of `🧹️cache-gc` and `🪣️stage-sweep`). `our-stage-folders-still-go-stage` is inside it and must NOT land by itself.
6. `mcp-poll-admits-on-change-stage` (8 files, no `after`): own cases 15 of 15 (13 red on live's text), 17 of 22 affected files green in scratch, the other 5 explained by the scratch copy (4 red with live's text too, 1 green once set up); type check ended before 04:43: 0 new, 0 old in its 5 scripts (the importer search does not cover the AI server's folder); hub check green, all 22 files, the five as well.

Second hub check (`rce-morning-check-stage`, 17 files) ended 28 December 04:06:46: 16 files green, 1 red: `🧾️ledger/🧪️tests/📐️model`, OURS (stage 5 raises the root `native` by 16 MiB, the machine total did not follow). Repaired 04:07 in stage 5 (`🎚️machine/🔣️policy.json`, total 262515195904, weights unchanged), 3 of 3 in scratch. Third hub check `rce-last-check-stage` (2, 4, 5, 6), `last-tests.txt`: ended 28 December 04:43:11, **25 of 25 files green, 331 tests, 0 red**.

**FINAL 28 December 04:43: 1, 2, 4, 5, 6 are READY; 3 is live. All bases live, trees identical to what was tested.**

## taken-back.py (run again 04:43, same questions, `mcp-poll-admits-on-change-stage` 0; the ledger texts of 5 are "BASE NOT FOUND" there because 5 lies on 2; first run 02:10; base texts added in a shadow by `with-bases.py`)
| Stage | Questions | Answer |
|---|---|---|
| `rce-membership-check-stage` | 0 | - |
| `rce-m18-check-stage` | 3, all in `🪦️source-cut-products` | intended: the busy line now says "passed over … not known" instead of "kept" (schema and test corpus); in the program the catch with its text search is replaced by the answer `acquired:false` and a contained attempt. The skip of a partition without receipt (landed with `cache-guards-ten-stage`) stays, test 9 of 9 |
| `scheduler-drain-mark-stage` | 2, both `worker` in `🗓️scheduler/🟦️.ts` | intended: `worker.draining` is read through `workerView(worker)` now, so that a mark of the hub counts too; the lines of `refusal-reason-stage` and `5a8-direct-stage` keep all their fields |
| `cache-gc-unknown-stays-3-stage` | 4: runner (2), `🥀️strays` test, ledger texts | intended: the constant `CACHE_NAMED_ONLY_ROOTS_V1` goes because the rule holds for all roots now; the line of `cache-gc-unknown-stays-2-stage` carries hours instead of days and the text agreed with lean-builds; the test looks for the new text |

## Checksums (04:10): files, `stage.json`, all files (path and digest, sorted)
- `rce-membership-check-stage`: 12, 60deca7c2509e31a, a50a55830c9c9a0f
- `rce-m18-check-stage`: 25, b136c842f5d3b9a6, 1752277773e82764
- `offload-honest-peak-stage`: 11, c13933a57358c3d0, 5d69c7c96a65c48c
- `cache-gc-unknown-stays-3-stage`: 20, f2629193ae1cf666, 30465bdd1d7f7956
- `mcp-poll-admits-on-change-stage`: 8, 9ae9f8f8cd1b6c0b, 9a8d8613c95538a8
- `image-room-and-unknown-stays-stage` (2 and 5 together): 44, f63958d73bb4a1da
