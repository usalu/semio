# Result H321: landing train A v10 (continues H260)
Tool: SP/H321/land1.sh <logdir> <id> <stage>...; logs W/🗑️generated/H321/ (train.log, land-<id>.txt).

| stage | time | outcome |
|---|---|---|
| B9 (H253 + H310 warden-types) | ended 21:57 (SIGTERM by H260) | RED: nothing landed; H253 since repaired by H319 (stage READY AGAIN 22:10) |
| H317/stage-chain run 1 | 22:18-22:32 | RED infra: typecheck passed 117 s; suite-law+tests ran locally (store 507) and stopped on 120 s capacity grant waits |
| H317/stage-chain run 2 | 22:33-22:51 | RED infra, same; typecheck passed 128 s |

Queue after H317: store batch (H253 new stage, H267, H279 stage, stage-wire), warden chain (H310 warden-types, H285 pause, H307 stage-1 --rebase, H298 decline, H296 x15 + H310 limitsuite), inp, rcf, H305 chain, H293 H91/H94, H301+H303, H289, H294, cache batch, H98/H100/H220.
Blocker: content store 507 (H320/H324 root cause: 76 GiB pinned by cache server) makes every gate local and capacity-starved.

Status 23:03: stopped, nothing landed; host free 67 GiB < 74.11 reserve so every gate runs locally and times out on capacity grants.
