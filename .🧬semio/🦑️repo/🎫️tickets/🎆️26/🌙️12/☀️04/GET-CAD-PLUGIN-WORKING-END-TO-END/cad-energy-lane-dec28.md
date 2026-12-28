# CAD Energy compiler lane admission

Managed release retry `20261228T045914576Z-6715-7q1u3x` still needed a lane at 05:23 UTC. The latest comparison in `20261228T052335884Z-5520-42o5rq` showed 18,528 MiB free, 3,855 MiB potentially reclaimable idle lane data, 15,786 MiB expected writes from active release lanes, and the 13,824 MiB hard host floor. A new lane requires 4,096 MiB. That is 33,706 MiB demanded and at least 11,323 MiB additional physically free, even if all potentially reclaimable idle lane data freed its measured amount. Without credit for idle lanes the gap is 15,178 MiB. The recorded 833 MiB already held by active lanes is unavailable for new lane placement. The host had 18,528 MiB of physical free space and was below the soft watermark. The previous soft reclaim was canceled and the disk warden was in backoff through about 05:31:11 UTC.

Native fallback lane inventory and live owner identities were read in `20261228T052304603Z-4177-poft6u`. The four release lanes all name workspace `3f08bbea4d32` and all have live owners.

| Lane | Current package | Owner PID |
| --- | --- | ---: |
| `p1a407` | `semio-hub-cad-component` | 93061 |
| `p86847` | `semio-s-plugin-cad-aec-building-component` | 79824 |
| `pe383a` | `semio-s-plugin-cad-aec-structure-component` | 3299 |
| `p189b9` | `semio-s-plugin-cad-spatial-shape-component` | 45943 |

The two idle lanes are prototype. Energy has no exact warm release lane. With incremental compilation disabled, the existing retry can take an unclaimed release lane of the same workspace as soon as its current owner releases it normally. Native `plan_acquire` considers exact warm and compatible lanes before testing disk admission for a new lane. This is the supported warm reuse path. Any compiler admission that follows still applies.

The bounded local preview `repo cache gc --area=remote-execution-worker --dry-run --within=8 --reclaim=12GiB` was blocked at its bootstrap's fixed-image custody before its scanner. The active dependency publication held `.cache/b/o` under PID 86424. The 8-second bound governs the scanner, so I stopped only this audit preview after about 90 seconds to release its queued lease. The CLI confirmed release in `20261228T052151363Z-705-j8jhkc`; there is no reclaim estimate from this attempt. A separate cache status query also timed out. No release build or dependency publisher was stopped. No files were removed.

The supported generic `repo cargo --store=isolated --configuration=release --parallelism=1 --capture=<ticket-path> --hold -- build --release --locked --target wasm32-wasip2 ...` skips pooled lane placement and uses empty managed scratch on the same volume. It retains the normal warden and compiler admission. At the observed sample only 4,704 MiB remained above the disk floor, while release lanes collectively projected 15,786 MiB of future writes. There is no verified safe room for an additional cold scratch build. `--fresh-lane` requests a new shared lane; a larger pool quota or another path on the same physical volume cannot create free blocks. The least disruptive action is to preserve the existing Energy retry until a release lane is returned, or until a new physical snapshot establishes sufficient headroom.
