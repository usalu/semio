# G1 M12 Fleet Readiness Assessment

- This machine identifies as g1-m12, group g1. The replica daemon is running, synchronization is on, and the store is reachable. A second join was not attempted.
- The replica status reported 1,062 incoming events pending, an unverified manifest, and 171 overwritten files retained under `.cache/f/lost`. These figures are a point-in-time observation, not proof of convergence.
- `repo replica conflicts --loser g1-m12` reported 207 historical conflicts. Most displayed lost content was retrievable, but the 2026-12-17 conflict for `🧰️framework/🔨️modules/🌱️value/🛬️decode/♻️retirement/📦️packages/🦀️rust/Cargo.toml` reported content `c3802eff1b1e` as not retrievable. No conflict was acknowledged or restored over the live tree.
- `repo fleet why-not-ready g1-m12` reported the memory guard and a failure to promote the live tree or adopt an incompatible darwin-arm64 green generation. The readiness status showed repo-mcp in progress after native.
- `repo leases status` showed background promotion process 68152 queued for a 421 MB capacity grant, alongside long-running builds holding memory. This is an observed waiter, not proof of the holder of every promotion lock or the cause of the incompatibility.
- `repo fleet hostname apply` identified the desired name as `semio-g1-m12` but refused without an interactive terminal for confirmation and sudo. Run it interactively on this machine.
- No shared source files were changed, no recovery records were removed, and no existing process was terminated. Readiness and convergence remain to be verified.
