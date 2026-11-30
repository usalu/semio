# Result H327: landing train A v11 (continues H321)
Tool: SP/H327/land1.sh <logdir> <id> <stage>...; logs W/🗑️generated/H327/.
Store accepts writes again at 23:33 (cas status: 89.75 GiB free, 15.6 above reserve; pinned 35 GiB).
Queue update (coordinator 23:5x): after store batch + H317 insert H309/stage-1 (rebase if H288 landed), H309/stage-2, H304/stage-1, then (H325 first if READY) H287 stage-1+2, stage-3 --rebase.
| stage | time | outcome |
|---|---|---|
| H253/stage | 23:33 start | gates: typecheck passed 157 s; suite-law/tests running, capacity waits (load 35) |
| H253/stage | 00:38 | LANDED run3 (run1 platforms-law RED fixed by swapping build-cas platformCauses; run2 capacity infra); rollback stage-H253-20261129T233842-661a45 |
| H267/stage | 00:49 | LANDED stage-H267-20261129T234926-f88d14 |
| H279/stage | 00:54 | LANDED stage-H279-20261129T235403-56fd8a |
| H279/stage-wire | 01:02 | LANDED stage-H279-wire-20261130T000246-a69d94 |
| H324/stage | 01:18 | LANDED stage-H324-20261130T001818-51e3b9 |
| H317/stage-chain | 02:26 | LANDED stage-chain-20261130T012649-fa0441; volume --reset freed host 89->164 GiB; H324/stage-sidecar red (handed to H328, r3 repair) |
| h328/r3 sidecar | 02:34 | LANDED stage-H324-sidecar-20261130T013402-b7e169 |
| H309/stage-1 | 02:41 | LANDED stage-1-20261130T014102-4ce69d |
| H309/stage-2 | 02:43 | LANDED stage-2-20261130T014337-e0ca04 |
| H304/stage-1 | 02:46 | LANDED stage-1-20261130T014642-95bf3d |
| H287/stage-1 | 02:59 | LANDED H287-schema-leaf-root-at-runtime-20261130T015915-528408 |
