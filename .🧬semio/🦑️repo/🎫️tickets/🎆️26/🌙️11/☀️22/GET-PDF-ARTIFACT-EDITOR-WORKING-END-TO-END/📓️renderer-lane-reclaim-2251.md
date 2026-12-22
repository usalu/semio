# Guarded Renderer Compiler Lane Reclamation

The Stdio native component owner ended after more than 834 units with a 2 GiB image-reserve refusal. Before recovery, the exact selected compiler image `/Users/ueli/.l/3f08/x/p-16c1dec9/m` reported 2,266,443,776 available bytes. Stdio working lane `pabcc11` had an explicit restart hold until 2026-12-21 23:16:31.632 UTC. Its partial compilation was to remain intact.

The repository native `cargo-unit-hashes` collector was first run as a dry-run against exactly `m/u`, with its owner-derived unit-cache capacity 8,054,112,256 bytes and a 3 GiB demand. It held `pabcc11` and proposed zero lane removals and zero bytes, so it was not run mutating.

At the coordinator's instruction, the existing `removeIdleLaneV1` owner was then invoked separately for each exact published renderer working lane. Each invocation checked the physical same-device image root and exact full lane product key and rechecked the unexpired Stdio hold. The owner took the lane's own exclusive claim; checked live markers, restart hold, Cargo locks and fresh process open-file/cwd census; and retained or refused unresolved binding and receipt custody before deleting. No raw filesystem removal or safety threshold change was used. No operation selected the Library products store, renderer publications, descriptor product, active Wasm tools or Stdio lane.

| Working lane | Repo run | Image free before | Image free after | Measured gain |
| --- | --- | ---: | ---: | ---: |
| Graph `qf35d01` | `20261221T224946720Z-6076-yzi1zi` | 2,266,443,776 | 3,895,611,392 | 1,629,167,616 |
| Surface `q345a40` | `20261221T225029744Z-6714-npnzrn` | 3,896,209,408 | 4,453,605,376 | 557,395,968 |
| Editor `qa63f1a` | `20261221T225049075Z-7061-nmx1u2` | 4,454,993,920 | 4,936,257,536 | 481,263,616 |

Each owner returned `removed:true` with no retention conflicts or errors. The combined individually measured gain was 2,667,827,200 bytes; intervening activity means the end-to-end difference need not match that sum. Logical lane sizes were larger, so the measured image changes are used rather than nominal cache sizes.

An independent read-only check at 22:51:00 UTC found all three requested renderer working lanes absent and `pabcc11` still present, with its previously recorded 3,383,875,693-byte working set and unexpired restart hold. The image reported 4,936,257,536 bytes free, and the host volume 26,190,905,344 bytes free. These observations do not guarantee the remaining Stdio and PDF compilations will fit; they preserve the exact warm Stdio lane for a normal retry.
