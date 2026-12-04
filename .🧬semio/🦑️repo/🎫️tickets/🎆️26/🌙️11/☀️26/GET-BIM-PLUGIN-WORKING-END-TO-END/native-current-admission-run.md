# Native Current Admission Run

Generation 196, digest `sha256:8818c502dc4ac2a70eca4e60aa95cb139e4e03858e081220d94812d0e7f7a70f`, launched through normal `dev playground bim native prototype` with a 5632 MiB parent grant, one Cargo job and `SEMIO_OFFLOAD=never`. PTY 1270 exited 1 during descriptor-emitter prerequisite compilation, before component or renderer launch.

The terminal error is E0599: held `OriginalActorContextSlot` has no `dispatch_step_with_failure`, required by the held guest call. The live actor owner has since acquired that method; the fix postdates this source seal. No production or held file was changed for this failure. A new consistent source capture and standard retry are required.
