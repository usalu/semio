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

## Status 03:45 (H327)
Landed: H253, H267, H279, H279-wire, H324, h328/r3 sidecar, (volume --reset: host free 89->164 GiB), H317, H309 s1+s2, H304 s1, H287 s1.
In flight: H287/stage-2 (H287d; 'Gate rust' running since 03:32, load 80; SP/H327/land1.sh, log W/🗑️generated/H327/land-H287d.txt).
Withheld: H287/stage-3 (needs Rust gate demonstrably run, plus H281/A + H284/2 first).
Gate defect: H287/stage-1 (46 .rs) was 'rust: skipped (no Rust source or manifest touched)'.
Remaining queue (coordinator order): warden (H323 deterministic + H310 types, H285 pause, H307 s1, H298 decline, H296 x15 + H310 limitsuite), H339 after warden (rev 2 READY, --rebase, sheltering substitutions per result-H339.md), inp, rcf, H305 capacity/ownership/reclaim, H293 H91/H94, H301+H303, H289, H294, H281/A, H284/1, H284/2, H287/3.
Tips: stage.json title max 200 chars; stages without base/ dir: base is in git HEAD (git show a3fa1c8d2c7:<path>) for 3-way git merge-file; run land via nohup land1.sh, poll with <=28 s sleeps x4; cargo --`-p` needs a package name (empty -p checks the whole workspace).

## Handover 04:50 (H327 retiring on context)
Landed (11/29-30): H253, H267, H279, H279-wire, H324, h328/r3 sidecar, H317, H309 s1+s2, H304 s1, H287 s1; volume --reset (host free 89->164 GiB).
RED / parked: H310/stage-warden-types (typecheck warden/🟦️.ts(285,51) TS2367; blocks H323, H285, H307, H298, H296 chain), inp (land inputs test .github + overlay-policy test; stage.json re-based by me), H287 s2/s3 parked for H351 (Rust gate skip defect), H324-old sidecar path superseded.
Not attempted: rcf, H339 (after warden), H305 chain, H293 H91/H94, H301+H303, H289, H294, H281/A, H284/1+2, H218/H290.
Tools: SP/H327/land1.sh <logdir=$(cat SP/H327/logdir)> <id> <stage...> (nohup; logs in W/🗑️generated/H327/; poll `for i in 1..4; sleep 28; grep " END <id>" train.log`). Base files for old stages are NOT in git HEAD (06-04): reconstruct by hand against live; stage.json title <=200 chars. Capacity-grant timeouts are infra: retry.
