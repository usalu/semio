# r09 capacity readback, 09:21 UTC

The approved r09 handoff advanced to Cargo workspace 8/254. Workspace 7 run `20270101T082620008Z-29730-wwtg9j` finished successfully with zero packages locked. Workspace 8 run `20270101T091638998Z-11886-2phhs6` is running and waiting for machine capacity; JCO run `20270101T082219210Z-97944-yslj7k` is also still waiting. Neither result or final candidate receipt is established.

A fresh repository capacity sample reported 2,903 MB available, a 2,457 MB floor and −1,157 MB admission headroom, with four active grants, 14 waiters, swap pressure and a hard disk-pressure classification. The exact workspace 8 and JCO waiters requested 512 MB and 2,048 MB respectively and were swap-blocked. The lease query reported no deadlock cycle; the candidate snapshot holder remains marked progressing. Process IDs can be reused, so an unrelated historical run record is not proof of present ownership.

No new exact owned native recovery route or safely releasable grant was identified. No process, cache, admission setting, pin or shared checkout was changed. This is a point-in-time readback, not an estimate of completion.
