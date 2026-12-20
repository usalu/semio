# Adaptive Cargo CPU ceiling

The production 10-core Mac reported a session growing from 1 to 10 job tokens while 4.4 cores were busy, displaying an apparent ceiling of 40 cores. Both kernel logical and active counts were 10. The native session multiplied logical cores by the authored load queue's four-per-core threshold and reused that threshold as executable CPU capacity for adaptive growth.

The adaptive session now uses the minimum of the host's logical CPU count, the process's available parallelism, and the admitted load policy ceiling. The TypeScript decision counterpart shares the arithmetic. An adaptive pool's preferred size is additionally limited to whole jobs within its effective CPU ceiling while honoring its booked minimum. The existing grant and queue policies retain their separate behavior. For an admitted one-job session at the observed 4.4 busy on this host the next step is five tokens. A three-CPU container is limited to three. Current host busy measurement applies conservatively when the container has fewer available CPUs.

The neutral fixture reproduced both unsafe growth decisions in the earlier implementation. After the change all 11 Bun cases and 17 assertions passed. The SQLite oracle independently computed the effective ceilings. Native source and an installed smoke are still separate verification steps. Machine-wide sharing across simultaneous sessions should eventually hand out physical CPU headroom from a single owner, since each independent adaptive session currently makes its own measured growth decision.

[Native adaptive session](</Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🦀️cargo/🛤️session/🦀️.rs>) · [Neutral cases](</Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🪙️job-tokens/🔣️.json>)

The native Rust fixture is mounted in its decision owner and passed in `20261220T140517839Z-53742-9qrkro`, exit 0. That run also qualified all five selected Dashboard terminal laws after fixing their missing fleet-view development edge. The adaptive runtime caller will be verified through the next signed frontend.
