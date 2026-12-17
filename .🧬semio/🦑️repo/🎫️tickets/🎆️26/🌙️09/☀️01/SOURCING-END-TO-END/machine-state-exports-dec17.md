# Machine State Export Candidates

The host endpoint module statically imports `machineResolvedPathV1` and `machineStateIdentityKeyV1` from machine-state. Live machine-state has the first as a private two-argument function and does not define the second. `hostEndpointsV1` uses both to derive the per-worktree host endpoint identity and log-state path. The endpoint is reexported by resident and imported by host composition, host service, graph planner client and host status. It is the more likely next failure when those modules are linked, but static graph reachability does not establish that ordinary Hub dispatch reaches them before another failure.

`machineStatePathDeclarationV1` is absent from live machine-state and is imported by the Rust-change gate to construct the state environment of its spawned Rust-check child. That use appears conditional on the Rust-change gate and is a lower-confidence immediate Hub blocker.

Both held ddb and c121 machine-state modules export all three functions. Their resolver accepts an explicit environment and handles state scope and dependency placement, unlike the current private two-argument implementation. Merely exporting the live private function would not establish equivalent behavior. No code edit or build was performed.
