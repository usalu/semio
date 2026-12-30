# XLSX release execution through the native backend

The default backend planned the immutable XLSX release snapshot in run `20261228T043127502Z-55632-7ipxf8`. The admitted graph contained 885 project owners against the existing limit of 1,000. The graph service resolved 865 records, expanded 4,629 inputs and published the sealed selected graph to the fleet. The verified plan contained 30 stale tasks.

The Nx worker stayed in runtime preparation for more than 12 minutes after its source-verification stage. A live macOS process sample showed its main thread repeatedly polling the event loop. The process held the fixed-image lease for the new Nx namespace, and its mount directory was still empty at the inspection point. These observations locate the delay before task execution. They do not establish its cause. Run cancellation sent the owning process tree SIGTERM and released its leases. No release artifact receipt was produced in that run.

Run `20261228T053841651Z-18183-wgig6p` uses the repository's built-in native backend for the same target, release profile, and one-task concurrency. The command requests the last immutable snapshot. The backend still plans and authorizes dependency tasks, performs capacity admission, and publishes only the declared output when successful. Its first capacity sample showed the release waiting for its 2,048 MB reservation.

The Pages folder and browser readiness matrix remain pending. The release artifact must pass the managed candidate publisher and the full managed Chromium matrix before promotion.

The initial native attempt acquired 2,048 MB after 302 seconds, then refused `--snapshot=last` because it had no same-task snapshot record for these roots. It exited with status 2 before planning. Run `20261228T054411949Z-29168-7qjat8` requests a new immutable capture with the same native backend and release target.


At 05:49 UTC the direct attempt with an explicit capture flag was cancelled at its admission wait. A synthetic `unadmitted-run` grant for wrapper PID 29233 reserved 1,024 MB while its child PID 29235 waited on the authentic 2,048 MB request. The final observed deficit was 183 MB with the synthetic wrapper still held. Blocker `g1-m11-969` records the double reservation.

An outer, native `repo capacity run` with the same 2,048 MB avoided that wrapper claim but used the generic command reserve policy. Its higher free-memory floor and compressed-memory charge made the latest deficit 1,475 MB. That probe was stopped at the queue without launching a second build.

Direct native run `20261228T055241201Z-52191-zji9hz` uses the target's declared source policy with no explicit source selector. It began the immutable graph source capture at 05:52 UTC before requesting the initial build reservation. The live browser source closure passed again with 2,061 files and no faults in `20261228T055107156Z-44581-w2omkc`.


The direct default-source run captured 211,490 files with digest prefix `sha256:3787f3f860ed`. The graph reads that immutable capture. Execution uses the shared live checkout under the target's declared policy. The 640 MB initial reservation was granted after 16 seconds. The command import gate resolved 5,252 files, the Cargo manifest gate passed, and the graph service accepted the target plan request.
