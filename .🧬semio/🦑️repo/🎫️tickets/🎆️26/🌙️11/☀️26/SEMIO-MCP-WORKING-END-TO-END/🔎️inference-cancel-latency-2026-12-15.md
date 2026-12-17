# Inference cancel latency

Path: MCP inference_submit/run -> channel-port AppCommand::Infer -> artifact-app-frames exchange -> PluginArtifactChannel::infer_real (inference-route-and-actions) -> origin_registry::register_step -> ArtifactInferenceRouter::register_plugin/infer (gis fold) -> origin close_step -> result.

Missed cancel: `drive_origin` ran registration with a cached driver whose cancel probe is `|| false`, and its loop never checked the job's ActivationScope; a registration failure (`?`) also skipped retirement. Fix: `settle_turns` checks `scope.checkpoint()` before every turn (registration only; retirement stays uncancellable cleanup), and registration errors now flow through the mandatory close.

53 s: not provable from code or logs (run logs carry no infer timing). c27 shows a successful run at 23.65 s and a cancelled job stuck at "activation: opening-guest" for 61 s, i.e. inside infer_real after the OpeningGuest report; time is in guest open/compile/execute under memory pressure, not in registration (trivial).

Tests: settle_turns_tests (4) added; NOT run: installed repo binary is stale (stale-binary-contract, reinstall failed exit 1).
