# Native Guest Fixture Audit

- `Guest::poll_measured` hands a local event option to `poll_kernel` then drops it. The reactor only selects the event when prior port retirement permits and reports an unconsumed event as pending. The fixture must retain and retry pending input; otherwise lifecycle messages can be lost.
- `measure_idle` counts `last_turn_more_work_sources().any()` rather than the returned status. Reactor MoreWork includes pending events and task executor work which its diagnostic sources do not record, so this counter can miss a MoreWork turn. Count `TurnStatus::MoreWork` and retain the sources for diagnostics.
- The current `poll_kernel` signature matches the native guest fixture. `ActorInstanceLifecycleReceipt` is Copy, so reuse after destructuring is valid. `resolve_ready` panics on a Pending future; whether the particular native reactor turn can yield remains unverified.
- Both preview arming paths accept `plugin_render` returning `Ok(None)`, which means the original render or tree receive has not finished. Four pending results can be mistaken for an armed preview; boundedly retry until `Ok(Some(()))`.

## Shared Preview Fixture Review

The latest shared `arm_preview` retries `Ok(None)`, retires reported failures, preserves its fixture identity across each load, and imports `ArtifactEditor` for the 2D examples. The hub manifest declares the used 2D and 3D dependencies, and `OriginalFixtureCaller::maximum_turns` exists. The latest source inspection found no definite compile/type mismatch or proven ownership violation in the shared fixture. The Rust check remains capacity-blocked; this is not a compile or runtime verdict.
