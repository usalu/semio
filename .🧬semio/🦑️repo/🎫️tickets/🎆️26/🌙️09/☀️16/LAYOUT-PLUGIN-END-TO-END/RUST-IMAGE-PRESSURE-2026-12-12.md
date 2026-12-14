# Rust Image Pressure

At 19:45 UTC the mounted Rust image .cache/b/r/m had 31 MiB free of 30 GiB; its host volume had approximately 44.9 GiB free. The signed process 22802 held shared Rust and tools image leases and the Hub preparation lease. Do not rotate or detach that image or manually delete current lanes.

A read-only allocated-block scan found approximately 29.43 GiB under u/l: p05eb6 8,601 MiB, p05c98 6,316 MiB, p6e088 5,792 MiB, q380849 5,790 MiB, p5bbdc 2,732 MiB, pdd53c 469 MiB and d 436 MiB. All lane directory mtimes were 19:16–19:44 UTC. These observations alone do not prove any lane disposable. The last owner GC log recorded one lane and 66 retired entries, 357,617,664 bytes freed.

Scoped repository GC dry run 20261212T194513104Z-33213-7dybzm selected zero bytes and failed on two stray paths; it explicitly would not tighten source snapshots because access times do not update. Those snapshots are on the host volume and would not free the mounted Rust filesystem. A managed unit-cache collector dry run on g1-m17 is the appropriate next evidence source, subject to worker readiness and live lease checks. No deletion was performed.
