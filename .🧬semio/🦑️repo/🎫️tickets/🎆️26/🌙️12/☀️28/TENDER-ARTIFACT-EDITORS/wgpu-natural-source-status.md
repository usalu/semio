# WGPU browser natural-source status

The WGPU paged Open route is not implemented or verified. The current browser Open remains the bounded MediaIn route; do not treat the desktop native-source checks as browser evidence.

The shared `createNaturalSourceRuntimeV1` requires an actor ingress observer throughout the transfer. WGPU must report `commandIngress` from ordinary `submitTurn` calls, lifecycle timer polls, and turns returned by `WgpuOwnedUiInstanceRoute.accept`; observing only the transfer's own crossings loses acknowledgements consumed by an interleaved timer or UI turn. React's `watchPluginTurnIngressV1` demonstrates the required semantics.

WGPU's `serializeWgpuActorCall` covers whole command batches and maintenance calls. A transfer must hold a separate per-actor command-ingress reservation while each transfer turn separately enters the actor-call serializer. It must not hold that serializer while awaiting a picked-file range. Ordinary command batches must take the same ingress reservation; timer, UI and background turns must remain able to run. Ordering and retirement of queued commands require tests.

The remaining path includes parameterizing lifecycle open with the exact natural-source purpose, adapting token ranges from `semioWgpuHostIo` with exact-length validation, carrying the selected paired declaration and capability maximum through Rust and JS, cancellation/progress and token release, and retaining the opened instance only after a successful transfer. The legacy MediaIn route must remain for owners without the capability. No code change or test run was made in this investigation.
