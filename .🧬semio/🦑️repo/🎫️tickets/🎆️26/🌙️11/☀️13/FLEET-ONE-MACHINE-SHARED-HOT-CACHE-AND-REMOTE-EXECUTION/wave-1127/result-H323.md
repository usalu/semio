ready to land: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H323/stage-warden-deterministic (gate check pending (train)); land order: before or with H310/stage-warden-types (that stage then needs `--rebase` or a restage: its base for the warden tests file is stale, live moved at 22:07; its only change in that file is one line `enforcement:"report" as const`, far from mine, 3-way clean)

# Result H323 (repair partner 10)
| time | stage | red | cause | repair | proof |
|---|---|---|---|---|---|
| 22:3x | SP/H323/stage-warden-deterministic | MOUNTED real-children tests (ladder, observe): 5 s timeout, rss 17<100 under load | live-red under load: real child processes, 1300 ms real sleeps, real RSS | simulated process world (table, signal, clock as ports); 2 tests converted | ladder+observe 2/2 pass 3 runs, 1.5 s each, coordinator one bun process on proof overlay (fleet store 507 for workers, repo test-file gate waited 10 min on memory pressure and was cancelled); typecheck NOT run |
| queued | H185 restage on live after warden stages land | | | | |

## Task 1 detail (stage-warden-deterministic)
- Whole warden test file on the proof overlay (coordinator, one bun process, load 33): 65 pass, 10 fail. The two converted tests pass. The 10 failures are other real-machine tests that time out because a real `ps`/process table read takes 20-100 s under the current load (journal-resume, idle/sources, real process table, default ports, pinned rustc, real unit ceiling, row charge oracle, ensure-resume) plus two overlay artefacts (schema 'source exists' path check, python jsonschema 111 s). They are live-red under load too, not stage-caused; the same real-process pattern (injected table port) would fix each, left for a follow-up stage (not asked).
- Not run: typecheck of the stage (train gate does it in an overlay), fleet worker run (store 507; `repo test-file` gate waited >10 min on host memory pressure and was cancelled).

## Loop log (task 3)
- 23:02 H317 run3 (H321) RED: suite-law+tests FAILED = infra (store 507, host free 67 GiB < reserve 74.11 GiB); no stage repair; H321 stopped, train A idle.
- 23:13 no new RED besides infra: both trains idle (H321 stopped, store 507, host thrash per H326). Warden stages (H285/H307/warden-types) not landed, so the H185 restage (task 2) is NOT started; I did not wait the full 4 h because nothing could land.

## Handover (H323 retired 23:15)
- stage-warden-deterministic READY (see line 1). Remaining: (a) land it first, then `repo land --rebase` for H310/stage-warden-types (tests file base stale), (b) H185 restage after the warden chain lands (3-way merge on live from SP-VO2sOR h185/stage, see result-H295.md), (c) the 8 other real-ps tests of the warden test file time out under load (follow-up: inject the table port as done here).
- Scripts: T/🧰️scripts/H323/prove.sh, slot.sh (proof overlay of one stage, bun cannot run 🟦️.ts tests directly: copy to h323.test.ts in the overlay folder and `bun test ./h323.test.ts -t ...` from that folder). Proof folder deleted.
