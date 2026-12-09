# App-wide ToolChanged host event

Status: implemented and verified. All affected test targets compile. ToolChanged law test and UtilityChanged test in semio-plugin-tests-14-2 pass (ported to the action route, `dispatch_fixture_action`, since host events are delivered only there). Passing: semio-framework-tool-machine 13/13, instance-dispatch 5, instance-render 6, testing-laws 7. Unrelated failures (stale fixtures/stock, not ToolChanged): tests-14-2 3 of 38 (`completed_media_cancel...` moved 3070 of 4113 bytes; `a_child_survives_a_full_persist_and_reload_cycle...` closure validation fault; `accepted_remote_prefix_notifies_before_later_refusal` left/right "accepted-prefix-refusal"); plugin-tool-machine gesture_issuer 2 ("original gesture step released unreported backing"); decl-emission 3 of 4 (original fixture grant exceeds its finite Source stock, effect bank 18616 B vs 28520 B); tests-12-2 27 of 52 (fixture app has no bound instance identity, UI arena has no accepting lifetime registration, reactor turn future 237472 B over the 65536 ceiling, others).

## Changes
- `HostEvent::ToolChanged { from, to }` in decl-emission; `window_id()` is now `Option<&str>`.
- `host_event_tool: Option<Option<String>>` in history components; `queue_utility_host_events` queues one event per view whose `active_tool_id` moved (after UtilityChanged; first view and unchanged: none).
- `end_window_gesture` delegates to `end_every_gesture` without a window; delivery targets the delivering dispatch's window.
- `GestureHostEvent::ToolChanged` (Rust, TS, schema, deferred schema, gesture-drive-law fixture), reason Retired; mapped in plugin tool-machine.
- host-event-observation: kind 6 and fixture case `toolChanged`.
- Plugins: layout, raster, generation3d match it (Retired); generation3d sends `window_id: None`; remodel unchanged (only Retiring); wfc-bitmap brush test lists it; host-event fixtures/tests extended (12 bytes; remodel null).
- Law test `an_app_tool_switch_in_a_dispatch_view_delivers_exactly_one_host_event` (part-4) with fixture `🧪️tests/🧫️fixtures/🔧️tool-changed-host-event.json`; independent check `verify-tool-changed-fixture.py` passes.
- Anchor test string updated to `abort_deferred(window)`.

## Crates to verify
semio-framework-tool-machine, -tool-machine-tests, semio-plugin-decl-emission, -tool-machine, -testing-laws, -instance-dispatch/-history/-render, semio-plugin-tests-14-2, -12-2, semio-s-artifact-{layout-layout,raster-raster,procedural-3d,remodel-remodeling,wfc-bitmap}-editor.
