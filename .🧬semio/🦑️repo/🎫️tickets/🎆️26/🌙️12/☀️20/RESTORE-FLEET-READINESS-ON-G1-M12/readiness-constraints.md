# Readiness Constraints After Restart

The fleet mesh log reports that at 16:13:02 UTC the repo-mcp stage failed as `source-transient`, with a 1,200-second retry interval. This is stronger evidence of the classification than the abbreviated worker status; the missing-export text in the worker view may describe that earlier attempt. The role restarted at 16:15:28 after source changes, but a successful new stage was not observed.

At 16:16:01 the readiness service reported 27.43 GiB free against its 41 GiB disk floor and started automatic cache collection request `f4509757c26b`. Its result was not yet observed. At 16:16:04 green-heal reported no generation matching the checkout's contract files and a 120-second quiet-period wait. The service log also recorded event-loop stalls and a worker refusal for memory. These observations do not establish which condition will end the next repo-mcp attempt.

No cache collection, conflict acknowledgement, restoration, rejoin, or interruption of another process was initiated by this investigation. The status reader for the automatic collection request was still waiting at the last observation.

At 02:59 UTC capacity status showed readiness waiting for 2048 MB while the running PDF job requested a 61 MB `cargo-growth` grant, reported behind queue order despite fitting current spare memory. Current `growth-starvation` tests explicitly reserve headroom for an old head and hold back growth that would violate that reservation. The growth request was absent on the next sample at 03:00; whether it was granted or abandoned is unknown, and the samples do not establish a deadlock. Other sessions were left untouched.
