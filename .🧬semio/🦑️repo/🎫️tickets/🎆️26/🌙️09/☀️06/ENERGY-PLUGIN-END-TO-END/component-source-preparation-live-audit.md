# Component source preparation live audit

At the repo lease snapshot at epoch milliseconds 1798554342663, browser-describe root PID 44079 held a 768 MB command capacity grant. Its preparation child PID 50612 was in `repo:compiler-writer:headroom`; its registered standing was `progressing`, with one second of reported silence. Both held shared image and toolchain leases. The snapshot reported no lease deadlock cycles. These observations do not establish that compilation is progressing, nor prove a deadlock: the standing may reflect a recurring headroom check.

The same snapshot showed a separate graph request waiting for memory and other requests behind it, but PID 44079 already had its grant. The scheduler snapshot listed a different catalog preparation job, so it is not authoritative evidence of this browser-describe job's completion. Earlier scheduler failures for other native preparations mentioned insufficient compiler image headroom; they do not prove this child's current threshold or failure.

Use the owning job's progress and final result as the terminal outcome. Recheck `repo leases status --json --all` for the child phase and wait-for cycles, and `repo capacity status --json` for admission; neither a zero-CPU sample nor a heartbeat proves productive work. The non-deep `repo cache status` query did not finish within approximately 52 seconds during this audit, so it yielded no usable headroom measurement. No process was signalled, lease bypassed, or heavyweight command started.

## Offline run

The subsequent `CARGO_NET_OFFLINE=true` browser-describe run was registered at epoch milliseconds 1798555285823 as root PID 8466 in phase `cargo`, standing `progressing`, four seconds silent, holding `cargo-lock:/Users/ueli/Documents/semio/🌎️hub` and a 768 MB command grant. Its lease store reported no waiters or cycles. This is advancement to Cargo beyond the previous run's observed compiler-writer headroom phase; it does not establish a successful capture, identify missing offline sources, or provide an exact snapshot digest. The owning output session 79006 is inaccessible from this agent's tool session; its owner must poll the command's output and terminal result for those facts.

At epoch milliseconds 1798555310228 PID 8466 had left `cargo`, released the hub Cargo lock, and returned to a Bun phase with progressing standing and zero seconds reported silence. This phase transition alone does not distinguish success from failure.
