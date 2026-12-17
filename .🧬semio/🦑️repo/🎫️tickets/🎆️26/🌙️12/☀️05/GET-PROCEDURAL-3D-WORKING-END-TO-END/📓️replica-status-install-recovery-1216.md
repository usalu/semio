# Native repo reinstall and replica status

The managed Cargo release attempt from source cut `b4c95c318b6e` exited with Rust E0061 in `semio-framework-replica-daemon`. The status writer declares six inputs and the daemon supplied five. The previous installation attempt completed 439 compiler units before this failure.

The daemon now retains the existing `report::ChangeMeter` between status pulses and samples `replica.stats.folded_events` on each publication. The journal reader schedules every origin against its cursor, including the daemon’s own. The engine increments the counter as it folds read spans, so locally published events enter the counter through the same read path. The existing status writer publishes the resulting meter sample in its changes field.

The existing native meter law compares 40 cumulative samples against a Python model. The fresh native installer and focused law are pending. The separate playground build remains active.

The automatic retry captured source cut `1abe0029268d`. Its sealed daemon has the rolling meter call and passes the sixth argument. A separate TypeScript status test had a stale expectation for the already-published directory audit. Its shared vector now supplies a deterministic audit and includes a change sample for AJV validation. All three status tests passed with 21 assertions in run `20261215T231916008Z-24606-8l5zh7`.

The installer retry paused in fleet setup while another machine held the artifact lease. The run log `20261215T231724747Z-22867-x4yw6g` shows the wait explicitly.

The scheduler helper became available through a local build and was published as key `54ca919ed6c2`. The native release resumed on Cargo lane `q03f12a`, with 69 compile starts and zero compiler errors at 23:37:52 UTC December 15. The public Cargo command still requires the installed native repo executable while this build is in flight.

At 23:45 UTC the fresh release run emitted a Cargo compiler artifact for `semio_framework_replica_daemon` with `fresh: false`. The repaired daemon compiled on `1abe0029268d`. The rest of the repo release was still compiling.

Cargo finished the optimized repo release on `1abe0029268d` at 23:56 UTC. The installer published native key `b18c40f14636` and verified the host graph service. The real 2D round-trip command passed native Cargo ingress in run `20261215T235834436Z-65901-85ue12` and entered the host memory queue.
