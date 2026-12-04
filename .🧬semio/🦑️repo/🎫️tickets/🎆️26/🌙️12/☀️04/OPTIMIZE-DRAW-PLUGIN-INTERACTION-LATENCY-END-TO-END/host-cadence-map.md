# Host Guest-Step Cadence Map (2026-12-04)

Read-only exploration, not measured.

1. Outer scheduler: native pool workers park/wake on work with no fixed tick (`🖥️native-pool/🦀️.rs:191-222`). The wasm pool runs at most one job per `pump(now_ms)` call (`🕸️wasm-pool/🦀️.rs:311-343`). The reactor's `pump_process_worker_pool` loops up to `PROCESS_POOL_PUMPS_PER_TURN` within a 2 ms wall budget (`⚛️reactor/🔄️turn/🧊️cold-pair-loads-and-process-pool/🦀️.rs:10-30`). The rAF hook in `🌐️browser-host/🟦️.ts:352` is the renderer frame transport.
2. Cold relay state machine (`🔀️post-turn-relay/🥶️cold-relay-job/🦀️.rs`): `step_callback` returns after exactly one action. Submit yields (L150); a taken completion yields (L139); a not-ready slot yields (L101); cancel/publication yield (L64, L87, L93). A Preview publication (guest progress bytes) walks init → append → source retire → seal → admit → retire writer, one phase per scheduler turn (`📡️relay-attempts-and-publication/🦀️.rs:172-243`).
3. Per-step funds: `relay_job_funds` builds a fresh `JobFunds` with a 2 ms deadline per crossing (`🎟️instance-slots-leases-and-cancel-helpers/🦀️.rs:178-190`). A guest returning Running is never stepped again in the same turn.
4. Budgets: `USER_VISIBLE_LANE_WALL_US = 2_000`, `USER_VISIBLE_LANE_FUEL = 6_000_000` (`🧵️job/🕰️clock-identity-and-budget/🦀️.rs`); INTERACTIVE 1 ms, BACKGROUND/MAINTENANCE 4 ms. Relay pool uses `Lane::UserVisible`. No frame budget in the job scheduler.
5. Tests: `the_host_watchdog_is_not_the_guests_cooperative_grant` (`🧪️tests/🔬️wasmtime-runtime/🦀️.rs:21-29`) mixes ms and µs units. Nothing pins cadence.

Design: let the relay loop submit → completion → next submit (and publication phases) inside one scheduler turn while the turn's step budget remains; the guest keeps its 2 ms per crossing.
