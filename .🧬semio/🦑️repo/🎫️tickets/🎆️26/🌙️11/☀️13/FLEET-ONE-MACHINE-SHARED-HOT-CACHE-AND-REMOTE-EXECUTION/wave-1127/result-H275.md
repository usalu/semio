not ready: chain staged (SP/H275/stage-s1, then stage-s3), tests partly red, typecheck not run; see HANDOVER at the end

Stages (land in this order, `repo land batch` or each with --rebase; stage-s3 has after=[H275-host-budget]):
1. /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H275/stage-s1 (id H275-host-budget): H122 rebased on live of 16:00 (65 files).
2. /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H275/stage-s3 (id H275-image-unit): H197/H180 rebased on live + s1 (59 files).
H175 is not needed: it landed as H203 (landings.md 11/29 03:20); H197's H175 deltas were merged against that live version.

Rebase (done, read and merged only): script T/scripts/H275 + /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H275/{rebase,tokmerge,resolve,finalize}.py. 9 conflict files in s1, 13 in s3, all resolved by hand; live-wins where live landed the newer form (README table, tools need 6 GiB, retention young-first sort, sidecar-code facts).
Semantic adaptation to landings the old stages never saw (not just text merges):
- H229/H222 directory-image growth (doctor storage probe) used the declared capacity table and hostShareCapacityV1, both removed by H122: the decision now takes plannedBytes (what the host cache budget plans for a new image, from pinnedBornCapacityV1), target = max(planned, need), only reason left is host-short; fixtures small-image/json + Python oracle converted (14 rows, expected unchanged, 'declared' case dropped because need is the floor).
- cache-gc command: live's oversize-retire loop with pressure drain replaced by H122/H180 executor (drain bound kept via drainOf in H180's block); retireOversizeImagesV1 is no longer called by production code (still exported in the idle module with tests).
- ready sidecar: census gets casRoot beside live's writer/collect pickup.

Cancel/leak (coordinator note 16:12): T/scripts/H275/scratch-image.ts (purge by image path, forced detach, signal and exit hooks, sweep of aged leftovers) used by hdiutil-test.ts; scratch-image-test.ts attaches a 16 MiB image in a child, SIGTERMs it and asserts detached and folder gone: PASSED on g1-m14 (production remote port). The 32/33/40 GiB scratch test did NOT run (workers have no disk for it).

Proven on workers: syntax test of the 160-file overlay (g1-m15) passed; cancel test passed (g1-m14).

## Update 16:55 and HANDOVER (H275 retired at context limit)
Retention (young-first) reconciliation: live H234 evicts entries below the minimum age LAST (not never); the shared rule now returns `lastResort` (schema, Python oracle, module, retention test, collector uses it): in stage-s3.

Chunks (overlay folder T/scripts/H275/proof/p2 = current stages; lists in W/generated/H275/p2.full, 54 test files):
- c1: syntax (160 files parse, g1-m15) PASS; cancel/leak test (g1-m14) PASS.
- c2 (p1 files 1-14): 12 pass; FAILED t19 (retention test: young-first, since fixed in p2, NOT re-run) and t34 (budget/tests: 2 fails): (a) 'a pressed elastic image grows...' got born 3 GiB, expected born+6 GiB (growth ignored; the live version of this test file PASSES on g1-m15, so the stage causes it: look at elasticBornCapacityV1 host free / cap path and isolateTestFromMachineStateV1 in the stage test); (b) 'the tools image is never born smaller than the Nx installer' still reads policy.tools.capacityBytes/hostSharePercent which H122 deleted: rewrite on pinnedBornCapacityV1 + need (tools need is 6 GiB on live after H202).
- c3 (p2.full files 15-34): running when I retired, results in W/generated/H275/c3-*.json (summarize: python3 -I T/scripts/H275/summ.py W/generated/H275 c3). Pending: p2.full files 35-54, re-run of 1-14 on p2, hdiutil census file.
Not run anywhere: typecheck (by the train's gate or an overlay typecheck as H220), Go test, 32/33/40 GiB scratch test, bench runner, small-image .ts tests with the plannedBytes change (in 1-14? check summ), anything real on live images.
Stages (restaged by T/scripts: SP/H275/finalize.py after editing SP/H275/s1/tree and s3/tree, then rebuild merged: cp stage-s1/tree + stage-s3/tree into SP/H275/merged, zsh T/scripts/H275/overlay.sh <run>, run-files.sh <run> <list> 2 with SLOTTRIES/WAIT/ATTEMPTS env, slot rules apply).
Next: fix t34 (a),(b); re-run all p2 files; typecheck; then READY. Land order: SP/H275/stage-s1 then stage-s3 (after=H275-host-budget). Supersedes H122, H175 (landed as H203), H180, H197.
Delete W/generated/H275 and T/scripts/H275/proof when done.
