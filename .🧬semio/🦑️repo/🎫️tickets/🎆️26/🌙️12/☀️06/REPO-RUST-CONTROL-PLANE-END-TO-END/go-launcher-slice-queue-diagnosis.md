# Go Launcher Graph Slice Queue

Run `20261216T110323971Z-12720-zscegc` waited through legitimate contention after a planned heap handover. The worker occupying the slot during the 11:13:54 census belonged to a different source snapshot. It did not hold the Go request's slot on behalf of that request. The Go request resumed on a new worker without operator action.

The persisted client output and slice-worker logs identify the relevant work independently of transient process listings.

| Worker PID | Source snapshot | Observed work |
| --- | --- | --- |
| 16500 | `f38028fe556b`, lane `repo-2` | Initial Go slice. It reported the Go owner and 59 input owners. The script providers owner was discovered after a farm-child fallback. |
| 20233 | `c51e91c6c724`, lane `repo` | Separate broad slice. Its 648-owner admission included the DIN roots and Repo MCP. The owner work phase considered 646 owners. |
| 25295 | `c51e91c6c724`, lane `repo` | Same competing snapshot and 646-owner work phase. It reported outstanding fleet requests that were not accepted and eventually left the slot. |
| 27333 | `f38028fe556b`, lane `repo-2` | Replacement Go slice. It resumed after the slot freed and reached memo seeding under the fresh reservation. |

The initial Go worker crossed its 1,406 MB heap threshold at a measured 1,487 MB and yielded at a pass boundary. The owner output named handover 1 of 3, preserving checkpoint work. One intervening 2,448 MB capacity-granted line appeared, then the pool reported 1/1 occupied again. Pool source checks fit after obtaining the reservation, releases a reservation if fit changed, and retries before spawning. A capacity-granted line alone consequently does not prove a worker launched. The evidence does not establish which exact condition on that intermediate attempt changed. The actual replacement worker received 1,765 MB. It began about 3.4 seconds after worker 25295's last persisted output, when the final 1/1 queue interval had reached about 94 seconds.

The pool's release path awaits the departing worker's completion, releases capacity and slot custody, then queues the next attempt. The `slice-recycle` branch carries the checkpoint and retries within the recycle limit. The durable worker identities resolve the apparent ambiguity in the progress message, which exposes slot counts rather than neighboring request identities.

At the last read the replacement worker was still ingesting memoized owner facts. The Go command had no reported execution result yet. Evidence came from Repo reads `20261216T111429935Z-27322-1b2s0f`, `20261216T111443875Z-27572-hezu9v`, `20261216T111554265Z-29168-x4rlg7`, `20261216T111608660Z-29456-1687oz` and `20261216T111614962Z-29596-j1aerm`. No worker or build was stopped, restarted or started for this audit.
