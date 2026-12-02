# Result H403: sole landing train (wave 1201)
ready to land: n/a (train result)

Tool: T/🧰️scripts/H403/land1.sh <logdir> <id> <stage> ; logs T/🗑️generated/H403/train.log + land-<id>.txt.

## Landed
- H397/stage (H404/H397): 9 files, rollback stage-20261201T010136-cd2ed6 (02:01)
- H412 typefix: 2 files, rollback H412-typefix-20261201T011814-84287c (02:18)
- H405/stage: 15 files, rollback stage-20261201T013925-db158e (02:39)
- H390 (H411/H399-H390): 10 files, rollback H390-replica-conflict-ledger-20261201T014315-09b384 (02:43)
- H408/stage: 6 files, rollback stage-20261201T015718-d36eb3 (02:57)
- H407 (H411/H407): 8 files, rollback stage-20261201T021641-5fe9ac (03:16)
- H415 (H415d): 11 files, rollback stage-20261201T023722-c671b0 (03:37)
- H417 stage-a: 5 files, rollback stage-a-20261201T023947-685e6d (03:39)

## Not landed
- r285 (OLD path) 01:37 typecheck live-red only (warden test finalLinks); retry from H404/r285
- H384 (H399/H384) 01:19 rebase conflicts (run, texts, gates, schema) -> H404 restage
- H400/stage 01:20 rebase conflict sidecar/🟦️.ts -> H404 restage

## In flight
- H400b (02:01), H412 typefix (02:08), r285b (02:08)

## Queue order
H398, r285 chain (r360 r355 r355s3 r355del r307 r298 rx15), H373 (H399/H373), H387, H381, H390 (H399/H390), H394, H361 (H377/h361), H293 (H377/h9194), H349, H347/H335/H365b, H334, H369, H385/H389/H393, H341 (H392/H341), H388, then `repo land baseline`.
- H398 02:08: stage-caused tests red (bench catalogue test 'every edited file exists') -> H411
- H400b 02:21: stage-caused (helper child.ts has no test-file runner rule) -> H411
- r285b 02:19: infra live-red typecheck; r285c queued first
- H407 02:43: rebase conflict host-capacity/tests -> H411
- H419 03:19: crash land-policy-invalid /rechecks (policy key vs live schema) -> H411 (split stage)
- H384-on-H397 03:20: conflict land/gates (H407 landed) -> H411
- H415c 03:14: infra capacity-grant timeout; H415d running

## Handover (03:2x, H403 near context limit; successor lander takes over)
Landed (rollback ids): H397 stage-20261201T010136-cd2ed6; H412 typefix H412-typefix-20261201T011814-84287c; H405 stage-20261201T013925-db158e; H390 H390-replica-conflict-ledger-20261201T014315-09b384; H408 stage-20261201T015718-d36eb3; H407 stage-20261201T021641-5fe9ac.
In flight at handover (see T/🗑️generated/H403/train.log, land-<id>.txt): H415d (top priority; H415 gates passed twice, refused once stale-at-apply after H390 and once on a capacity-grant timeout) and H417a (stage-a). 
Not landed / waiting repair partner H423: H419 (crash land-policy-invalid /rechecks: policy key vs live schema, needs split), H384-on-H397 (gates conflict after H407; r285e, H417b, H417c wait on id H384b landing), H400 (restaged by H411, in queue as H400c), H398 (H411 fixed stage, queue H398c), H397-family done.
INFRA refusals (retry): r285 (OLD H404/r285): r285d refused only by capacity-grant timeout in placement test; r285e queued after H384b.
Tools (T/🧰️scripts/H403): land1.sh (usage: land1.sh <logdir> <id> <stage>, env SEMIO_LAND_CACHE=$HOME/.l-H403 lane H403), runq.sh (queue runner; the ONE running instance, pid 732; it reads queue.txt lines "id stage [after-ids comma]", starts first line whose after-ids ended rc=0 and whose stage files do not overlap a running land (overlap.py), only when slots.sh allows: 3 lands while load<35 and images<28 else 2; stages with lane "agent" in stage.json are cloned to /Users/ueli/semio-wave-sp/1201/H403/<id> with lane=<id> because they otherwise share one overlay), slots.sh, overlap.py, queue.txt (edit freely; the runner re-reads it each loop; to restart the runner kill pid 732 only, then nohup runq.sh & disown).
Waiting idiom: n=$(grep -c " END " train.log); until (( count > n )); do sleep 10; done  as a run_in_background command (foreground sleeps are blocked).
Queue at handover: see queue.txt (r285e, H417b/c, H398c, H414, H400c, H409, H382s2, H410, H416, H418, H420, H406, H373b, H413, H394c, H341b, H388b, H387b, H381b). After the queue: `repo land baseline`.
Rules: log every result as "- HH:MM H403: **<id> LANDED** ..." or "RED" lines in coordination.md; stage-caused/rebase conflicts go to the repair partner (H423 now). Note: a land can pass all gates then refuse "stale base at apply" if a parallel land touched the same files (overlap.py avoids it; H419 would fix it).
- H421a 03:59: stage-caused wasm-outputs inventory test -> H423
- H421b 04:07: stage-caused typecheck TS2769 + isolation timeout test -> H423

## FINAL HANDOVER (04:12, H403 retired; H425 takes over)
Landed (rollback ids): H397 stage-20261201T010136-cd2ed6; H412 H412-typefix-20261201T011814-84287c; H405 stage-20261201T013925-db158e; H390 H390-replica-conflict-ledger-20261201T014315-09b384; H408 stage-20261201T015718-d36eb3; H407 stage-20261201T021641-5fe9ac; H415 stage-20261201T023722-c671b0; H417 stage-a stage-a-20261201T023947-685e6d.
Running lands at 04:12 (started by runq.sh/me; logs in T/🗑️generated/H403/land-<id>.txt, train.log has START/END): H384b (second try, started 03:44, H423 hand-merge /Users/ueli/semio-wave-sp/1201/H411/H384-on-H397; r285e, H417b, H417c wait on id H384b), H419s (H419-schema, started 04:07, /Users/ueli/semio-wave-sp/1201/H423/H419-schema). Their END lines in train.log decide: record LANDED/RED in coordination.md.
Runner: runq.sh pid 732 (parent 1) is LEFT RUNNING; it starts queue.txt entries as slots allow. My waiters are stopped; start your own (run_in_background until-loop on the count of " END " lines).
Queue file: T/🧰️scripts/H403/queue.txt (head: H414, H406, H409, H410, H416, H418, H420, H422, H398c, H400c, H419p, r285e, H417b, H417c, H382s2, H373b, H413, H394c, H341b, H388b, H387b, H381b). Format "id stage [after-ids,comma]"; ids are the START/END keys in train.log.
Scripts (T/🧰️scripts/H403): land1.sh (logdir id stage; SEMIO_LAND_CACHE=$HOME/.l-H403, lane H403), runq.sh, slots.sh (cap 3 lands if load<35 and images<28 else 2), overlap.py (skip a stage whose tree/bases overlap a running land), next.sh/pick.sh (obsolete). Stages whose stage.json lane is "agent" are cloned to /Users/ueli/semio-wave-sp/1201/H403/<id> with lane=<id> (else "overlay of lane agent is in use").
Open repairs (partner H423): H421 stage-a (wasm-outputs inventory test red, stage-caused) and stage-b (typecheck TS2769 withheld-environment test + isolation timeout test, stage-caused), H400 (restaged by H411, queued H400c), H398 (queued H398c, H411 fix for the bench catalogue paths), H419 (split into H419-schema then H419-policy), H382/stage-2 (waits for H390b id, now landed, so it is eligible; may conflict again), r285 (retry r285e after H384; earlier refusals were only live-red typecheck, now fixed, and capacity-grant timeouts).
Known infra: capacity-grant timeouts at load 45-60 (H384 not-run cure pending), stale-at-apply when a parallel land touches the same files (overlap.py avoids; H419 fixes), fleet store full 507 (H414 in queue). Not yet run: `repo land baseline` (after the queue).
