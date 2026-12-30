# Worker status memory and release admission

The fresh WFC release request `20261226T201307057Z-40723-d8mmni` had waited over ten minutes for its graph allocation. The smallest slice required 768 MiB. The gate reported about 575 MiB available.

The documented local status service identified PID 1343 as its own process and PID 1416 as its client. Darwin libproc attributed 7,032 MiB of physical footprint to the SemioWorkerStatus AppKit menu-bar client. Its Bun parent used 57 MiB. The repo graph and replica launchers remained running.

I used the worker status service drain, then started the same service again and verified it answered with its menu-bar client running. The original release request received its 1,700 MiB graph grant immediately after drain. The restarted Bun service PID 79816 and client PID 79825 used 33 MiB and 21 MiB of physical footprint respectively in sample `20261226T202451737Z-80428-wxns2t`. Host swap decreased from about 5,607 MiB to 1,247 MiB after the drain.

The fleet m16 cache preview `4ee4172db65a` found zero reclaimable bytes in the selected idle classes. The local leaked-process preview received no verified result. No filesystem cleanup or unrelated process termination was performed as part of this recovery.

The current AppKit watch handler dispatches every full snapshot to the main queue without coalescing. A slow main queue can retain all pending snapshots, each with up to 2,000 rows. This defect is reproducible in principle, but the cause of the observed long-run footprint has not been verified.
