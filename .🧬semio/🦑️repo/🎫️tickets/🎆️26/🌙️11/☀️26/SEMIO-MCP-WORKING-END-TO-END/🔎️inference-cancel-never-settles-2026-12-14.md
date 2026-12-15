# Inference cancel never settles (2026-12-14)

## Lifecycle
submit -> `submit_guest_job` (registry job Pending, cancel hook bound to the activation token) -> job thread `run_guest_job` -> `run_guest_inference` (progress, `activation: opening-guest`) -> `ActionAdapter::run_inference` -> `RoutingArtifactChannel::exchange` -> `PluginArtifactChannel::infer_real` (origin registration, router infer, origin retirement) -> guest crossing. A job settles `cancelled` only when the worker returns and `mark_cancelled` runs (cooperative by design; the earlier registry grace-settle workaround was removed).

## Causes
1. The gis guest fold (`infer_gis_map`) passed a no-op checkpoint, so a cancel was never observed between work units.
2. `ActionAdapter::run_inference` held the single shared artifact-channel mutex (and the routing channel cache mutex) for the whole guest run, so any other job or action blocked behind a running inference (the `routing ...` stall of the second job).

## Fix
- `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/🧠️inference-service/🦀️.rs`: the bounds fold now checks `request.cancelled || cx.is_cancelled()` per work unit and refuses with `gis.gismap.inference.cancelled`.
- `ActionAdapter` gets `bind_inference_lane(opener)`; `run_inference` opens one fresh channel per run from it, never touching the shared channel mutex. `build_server_with_workspace` binds `workspace.open_routing_channel()` as the opener.
- `MockArtifactChannel::block_inference_until_cancelled` fakes a long guest run that only its token stops.
- Test `a_running_inference_stops_only_through_its_token_within_a_bound_and_never_occupies_the_shared_channel` (dispatch quick tests): two concurrent runs, shared channel stays free, the second settles on its token while the first runs, the first settles within 1 s of its token. A second cancel on a terminal job is already covered by `cancelling_an_unknown_or_already_terminal_job_is_a_typed_error_not_a_silent_no_op`.

## Not verified / open
- Nothing ran against a live gateway. Where the 53 s of one gis `inference_run` goes (the fold itself is trivial for 152 positions) is unknown; origin registration and retirement in `infer_real` (`drive_origin`) have no cancel checkpoints and are likely the unbounded part. They were left alone because aborting mid-registration or mid-retirement risks leaking the origin.
- A fresh channel per inference reopens the plugin channel (component compile is cached by the component source); `inference_child_dependencies` on a fresh channel sees no session state (no children for gis).

## Runner
`🐍️probe-flow.py`: a call with `until` whose condition never matched after its attempts is now a failure.
