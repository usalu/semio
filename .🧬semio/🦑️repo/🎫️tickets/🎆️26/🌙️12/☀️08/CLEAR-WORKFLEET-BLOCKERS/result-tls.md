# Result TLS (Wave 12/13 Morning): semio-renderer-wgpu-engine-attach-tests-2

Crate: 85 passed, 0 failed (was 81/4). No product code changed; all four reds were test drift, and the TLS AccessError was a swallowed side effect, not the cause.

## Done
All paths under `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/` (`R`).
1. TLS noise at its source: `SurfaceCaller::drop` (`R/🎯️targets/🧊️wgpu/🧿️ui-engine-tests/🧰️surface-fixtures/🦀️.rs`) ran `finish()` inside the thread-local destructor, so it touched the already destroyed focus TLS (`close_retiring_focus_clipboard_one`) and `catch_unwind` swallowed the panic. Now: a caller that still owns surfaces is reported on stderr and forgotten (the law did not close it), a caller without surfaces is finished without any catch.
2. `node_graph_window_attaches_the_flow_engine_and_paints_a_non_empty_draw_list`: the test used an unprepared `EngineCanvasBuildContext` (`publish_staged` refuses without `prepare_step` page birth). It now prepares and releases the pages through `with_engine_close_caller` (`R/🧱️elements/⚙️EngineCanvas/🧪️tests/🕸️wgpu-node-graph/🦀️.rs`).
3. `graph_viewport_exit_preserves_newer_local_hover`: the surface is registered under the host id the first paint returns, not the scene surface id; the law now follows that host id.
4. `pointer_down_on_a_node_emits_...`: at channel-row LOD every point of the two-row node `extrude` is a port row (input row top half, output row bottom half), so a hover pick yields a handle target, never a node target. Test now picks inside the input row (hover `extrude@wire`, select stays node) and moves onto the output handle `extrude@vector` for the second hover.
5. `populated_flow_surface_closes_history_and_cache_before_slot_reuse`: the close ladder did converge-fail with a fault loop: `ValueError InvariantViolated "same insufficient grant repeated"` from the controlled retirement frontier (denial repeated 256 times). Cause: the test funded each close turn with 1 Work unit, but a controlled retirement cursor birth is quoted at 4 (`retirement_cursor_birth_work`), so the step is never affordable and the frontier correctly faults the livelock. The test now funds flow close turns with `FLOW_CLOSE_STEP_FUEL = 8` (`drive_engine_surface_close` takes the fuel; the Dag/map/editor ladder test keeps 1). No cap (262144 turns, grants) was raised.

## Verified by
- `SEMIO_LANGUAGE=en repo cargo --store=shared --configuration=prototype -- test -p semio-renderer-wgpu-engine-attach-tests-2`: 85 passed, 0 failed, no AccessError output.

## Not done
- `semio-os-flow-host` 148/148 and `check --tests` of the other renderer engine-attach crates were not re-run: no product or shared crate code changed (the temporary debug print in the surface retirement ladder was removed again), only the test fixture crate `ui-engine-tests` (surface-fixtures) and the two test files above.
- The flow ladder does not quote Work before stepping (a fuel-1 caller faults after 256 denials instead of yielding); left as is, the fault is the intended livelock guard.
