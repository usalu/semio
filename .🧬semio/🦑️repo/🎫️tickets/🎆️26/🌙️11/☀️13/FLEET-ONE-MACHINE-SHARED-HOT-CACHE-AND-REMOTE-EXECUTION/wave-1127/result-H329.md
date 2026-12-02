ready to land: n/a (train B result, lane H329)

Tools: MY/H329/land1.sh <logdir> <id> <stage>... (repo land [batch] --rebase), run.sh, wait.sh, bases.py (base check), remerge.py (3-way merge of stale bases from rollback dirs and older stage trees); logs W/🗑️generated/H329/ (train.log, land-<id>.txt). Queue notes: MY/H329/queue.md.

| stage | outcome |
|---|---|
| H278/stage-verb + H310/stage-claimsuite (batch) | LANDED 02:31, rollbacks h278-verb-20261130T013125-e30bfe, stage-claimsuite-20261130T013125-c799cf. First try refused: requires/🔣️.json rebase conflict, resolved in the stage (live + "claim"). |
| H278/stage-writers | LANDED 02:34, h278-writers-20261130T013423-4354ee |
| H278/stage-warn | LANDED 02:38, h278-warn-20261130T013827-0ecb8d |
| H313/h288-stage-1b | LANDED 02:59, h288-1b-20261130T015949-f64da7 (stage repaired: title 205->139 chars; 8 stale bases merged onto live; test-file test line 464 environment:"dom" TS2769; help fixture de text kept from live) |
| H350/stage (coordinator priority) | LANDED 04:37, stage-20261130T033708-70267e (title shortened; index-lock test cast TS2769) |
| H300/stage-H | LANDED 04:53, stage-H-20261130T035353-7e1d41 (3 bases 3-way merged) |
| H300/stage-K | LANDED 05:03, stage-K-20261130T040347-e01a38 (3 bases merged, base from H300/cum) |
| H337/wireK | LANDED 05:10, stage-H337-root-neutral-facts-20261130T041022-f05c49 |
| H288/stage-observed | DEFERRED, not a stage fault: typecheck/limits/dangling passed, Rust gate group 5 (24 crates) stuck 70 min on idle cargo processes (0% CPU, pids 2999/12480/67390); cancelled by SIGINT of my own pid. Stage repaired (cas test nx hunk merged onto live). Retry once cargo is unwedged. |
| H308/stage-I | RED twice (05:20, 05:31): tests gate: remote-exchange/🧪️tests/🟦️.ts "a store that is behind takes the newer state of a peer..." fails on live+stage-I, passes on live alone (13/13 on g1-m14). typecheck, suite-law passed. Failure detail needed: `repo land check` with SEMIO_TEST_FILE_OFFLOAD=never was running (log MY logdir check-I.txt). Suspect: stage-I portable/🟦️.ts change vs H337/wireK root-neutral facts. |
| H266/stage-1 | LANDED 06:03, stage-1-20261130T050322-778dd6 (6 files; independent of I) |
| H328/s1 | LANDED 06:07, stage-H328-contract-selection-20261130T050736-f82219 (title 360->187) |
| H328/s2 | LANDED 06:12, stage-H328-resident-ask-20261130T051220-736d4f (2 farm bases merged over H266) |
| H328/s4 (the task's "s3") | LANDED 06:15, stage-H328-heavy-cap-20261130T051502-2bd30c |
| H337/stage | LANDED 06:20, stage-H337-fleet-records-20261130T052015-dc3e96 |
| H337/slice | LANDED 06:24, stage-H337-fleet-slice-20261130T052411-c7ab0d |
| H315/stage-J, H337/wire | NOT RUN: wait for stage-I (red above); J's and wire's bases need remerge after I |
| NOT REACHED (context): H344, H341, H342 (rev 4) / H347, H332 (rev 3), H336 (rev 3), H333, H335 (rev 4, log Windows code unexecuted), H340, H345, H346, H349 (--rebase, after H332), H331, H343, H338 (+stage-component), H330 superseded by H331 | all still staged; order in MY/H329/queue.md |

Handover for the successor (repair recipes that worked):
- Land: `MY/H329/run.sh <id> <stage>` (background, nohup) then `MY/H329/wait.sh <id>`; logs W/🗑️generated/H329/. Titles over 200 chars refuse the stage (shorten in stage.json).
- Stale base without a base copy in the stage (tool says "Rebase conflict ... both sides changed the same lines"): `python3 MY/H329/remerge.py <stage>` (dry) shows 3-way merges using the base bytes found in landing rollback dirs (~/Library/Caches/semio/land/3f08bbea4d32/rollback/*/before) and older stage trees under SP/H292,H300,H308,H315,H266; `... apply` writes the merged tree and rebases stage.json (base copies saved). Conflicts or NOBASE need a manual 3-way (done by hand for H313 1b catalog/help).
- A local `repo land check` with SEMIO_TEST_FILE_OFFLOAD=never prints the failing test's output (remote worker runs show only test names).
- Host: cargo processes idle at 0% for >1 h (pids 2999, 12480, 67390) wedge the Rust gate group (H288/stage-observed); capacity grants held by pid 24443 (sinc play, 4 days).
