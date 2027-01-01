# Release build capacity and fleet source view

At 18:23 UTC the native shell session still waited for its 768 MB reservation, after at least 8,094 seconds. The host reported 1,704 MB of negative headroom and 17 waiting requests. The short candidate directory was absent.

The fleet listed spare capacity on g1-m01, g1-m12, and g1-m22. Readiness is disabled by the operator on g1-m01. The readiness loop is absent on g1-m12. On g1-m22 the frozen native preflight withholds the worker after reporting `process.source.unresolved-module` for `cargo-grant` module `peaks`. The current local manifest declaration and source both exist at the matching path, as shown by `20261231T182318375Z-54871-i3o46p` and `20261231T182326715Z-56653-juiyzw`. This is evidence of a source-view or readiness difference. It does not establish whether source replication, the frozen manifest, or resolution is at fault.

The repository blocker MCP rejected the report with `blocker.store: corrupt event log: g1-server staged append size`. This ticket retains the report while the local build waits and production work continues.

At 19:11 UTC, a detailed capacity snapshot and non-mutating PID checks found all six grants and twelve queued requests still alive in `20261231T191107323Z-32892-r38tev`. There were no idle grants or deadlocks in that capacity view. It reported negative 1,392 MB current headroom and negative 636 MB reachable headroom. There was no dead reservation identified for cleanup.

At 19:23 UTC all three hosts still had spare telemetry capacity. The signed doctor call pinned to g1-m22 was explicitly refused by the hub drain protecting unsent workspace files in `20261231T192329223Z-94129-nl8wxy`. The hub reports that protection through January 5. The g1-m12 mesh gate reported a live replica with synchronization deliberately paused in `20261231T192338073Z-95466-p6vu02`. g1-m01 still reports its readiness roles disabled by operator configuration. The local release job remains queued.

A scheduler-selected signed doctor run obtained the local replica cut and reached the hub in `20261231T192353954Z-98349-uu9cfy`. It timed out after rejecting fourteen drained workers. Other candidates reported replica divergence, offline status or incomplete readiness. The local replica heartbeat is healthy, and the managed native build remains the release fallback.

At 19:35 UTC the local warden still held the guard for memory pressure, with 8,298 MB swap used and negative 1,268 MB headroom. Even reachable headroom was negative 793 MB. The audit found four active grants, fifteen waiting requests, zero idle grants, zero deadlocks and zero zombies in `20261231T193548414Z-39015-honf6k` and `20261231T193556673Z-40485-z4vrfg`.
