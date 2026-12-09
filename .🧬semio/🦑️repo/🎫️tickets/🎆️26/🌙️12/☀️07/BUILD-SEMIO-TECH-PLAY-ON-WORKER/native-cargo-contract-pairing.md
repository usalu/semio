# Native Cargo Contract Pairing

Play retry `20261208T163834381Z-38185-rwx6t6` reached tasks but actor and UI contract Cargo ingress rejected the pinned `6e05e3da1997...` executable as older than the Cargo request contract. The retained snapshot receipt identifies `source-bf30dda1` as `sha256:f128cd12137f766fcd72ef11c31a9645025c583c1ec49aeed98d49ab71af44c4`.

Byte searches in the installed executables produced the following exact embedded-document matches. A match establishes embedded bytes, not complete end-to-end execution compatibility.

| Generation prefix | Snapshot Cargo request | Snapshot host capacity schema | Snapshot build policy |
| --- | --- | --- | --- |
| `dda2a66fbf5b` | yes | yes | yes |
| `6e05e3da1997` | no | yes | yes |
| `c20919df5258`, `b9f7f43681be`, `08c91b3fc484` | yes | no | no |

The exact compatible candidate is `dda2a66fbf5ba6f86657273146b238f9b00400e55a8246f58c6fc87bd50fcdee`. The snapshot and live Cargo request files have SHA-256 `983d4acd9893c48b27f3b1ab5bf2b3ee45a1ba803a9d2847fb8a6af62a32f997`. Current live host-capacity schema adds `wait.custodyLostMilliseconds` to both properties and required fields; the snapshot lacks it. Its host-capacity policy likewise lacks that key, so a newer binary compiled with the live contract can reject the older snapshot despite passing the Cargo request check. The best low-cost check is a graph-free native `repo cargo --store=shared --configuration=release -- metadata --offline --locked --no-deps --format-version=1` with the candidate executable, snapshot workspace root and the snapshot Cargo contract pin. Cargo metadata still needs normal tool and capacity admission; its failure after ingress may have another cause. No build, installer or canary was started by this inspection.
