# Canvas Original Paint Invalidation Audit

Source review only, 2026-12-12. No test run or code change.

`🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🖐️pointer/🎬️shell-actions/🦀️.rs:44–49` makes a full guest refresh when the original cache pump reports progress. `🔃️sync/🔖️identity-and-types/🦀️.rs:344–370` compares aggregate tile upload revisions and visible counts and returns only a boolean; it also returns true when all pending work terminates. The result cannot name a changed window.

The retained renderer already has a paint-only primitive: `🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/⚙️engine/📣️dispatch-and-overlay-api/🦀️.rs:52–56`, `Ui::request_paint(window_id)`, dirties one retained window without a guest job. Native media calls it for each owned window and invalidates the scheduler in `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🪟️winit-app/🎞️frame-generation-and-os-host/🦀️.rs:265–276`. The mounted Shell paint takes a retained window document and passes its `window_id` and authenticated `CanvasOriginalHost` to `render_ui_document_step` in `🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🪀️view-panels/🖼️chrome-frame-and-main-window/🦀️.rs:758–779`; the consumer borrows `UI_ENGINE` at `🗣️Interpreter/🎯️targets/🧊️wgpu/📄️retained-document-consumer/🦀️.rs:211–256`. Dirtying that exact window makes its retained paint revisit the original host and rebuild its draw data.

The original selector scope is `scene.host_id`, not proven equal to `window_id`: `🎞️Scenes/🎯️targets/🧊️wgpu/🖌️canvas2d/🔷️shape-fills-and-render/🦀️.rs:304–311,328–338`. `MountedCanvasOriginals` has cache, channel and owner but not window (`🪀️view-panels/🖼️chrome-frame-and-main-window/🦀️.rs:7–24`); entries retain surface/link/hash (`🔃️sync/🔖️identity-and-types/🦀️.rs:253,387–414`). Capture the containing window alongside the scene/selector during the already authorized mounted paint; return a bounded changed-window obligation on publication or terminal transition, and revoke it on owner change or surface retirement. Do not equate scene and window identifiers.

The `UI_ENGINE` is a per-worker `WorkerCell` (`🎯️targets/🧊️wgpu/🤝️contracts/📥️lifted/🧩️retained-ui-engine/🦀️.rs:1,31,42`), so invoking it directly in a native pump is not established safe: PumpSync runs in `spawn_app_task` (`🎯️targets/🧊️wgpu/🧊️renderer/📮️mailbox-impl/⏳️pending-work-deadlines-and-spawns/🦀️.rs:219–243`). Carry a typed dirty-window obligation with the returned interaction to the frame/paint owner, then invoke `request_paint` there and schedule paint. Browser has a separate deferred pump (`🛎️frame-actions/🔁️runtime-apply/🦀️.rs:427–432`); routing through the owning frame avoids an assumed worker identity. Native original completion already calls `request_retained_image_raster_frame` (`🔃️sync/🔖️identity-and-types/🦀️.rs:245–251`; `🎯️targets/🧊️wgpu/🏛️host-base/📥️lifted/🎨️presentation-raster/🦀️.rs:63–67`). That wake alone does not dirty cached retained paint.

A focused regression should prove tile publication repaints only its authorized window with no guest render, handles an unchanged selector and stale or replaced owner, preserves other windows, and coalesces repeated progress without losing a later publication. Existing engine-surface test `⚙️EngineCanvas/🧪️tests/🧩️wgpu-engine-surfaces/🚪️engine-close-and-world3d-fixtures/🦀️.rs:162–196` exercises the scene original host, but does not establish this deferred invalidation path.

## Exact-window repaint and close custody

The mounted cache now records bounded `(window, surface, link, hash)` references. The complete dock plan retires closed windows; page retention removes only the calling window reference and retains a shared entry while any mounted window still needs it. The off-thread pump records exact coalesced window paint obligations and reports real change without requesting a guest refresh. The frame worker consumes its own obligation before retained document rendering through `UI_ENGINE.request_paint`.

A detached fetching read is cancelled but remains owned until its terminal acknowledgement or disconnect. A new selector blocked by that closing route registers a window waiter; only actual terminal completion dirties the waiter, enabling retry without polling. A focused Rust test covers two windows sharing an old selector, final-reference cancellation, no early retry or paint, exact one-window notification after acknowledgement, and reopening the new selector. The native run remains pending the shared build lane.

Primary document and Hub open revoke the original cache and channel before installing the replacement session. `ActiveSession` itself has no document or generation witness; spawned sessions are selected independently, while other app-install paths create a new instance and rely on the current plugin/instance comparison. A separately represented exact window document binding would be needed if host instance identifiers can be reused while an old channel remains live.

A dirty window also counts as frame demand after local capacity release, even if no async operation remains. The frame consumes that obligation before document lookup and only requests renderer paint for the authorized session; therefore a missing document cannot keep the browser or native event loop spinning. The focused close-race law checks that this frame demand is present exactly until the window consumes it.

## Changed source paths for replica recovery

- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🔃️sync/🔖️identity-and-types/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🔃️sync/🔖️identity-and-types/📥️original-read.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🖐️pointer/🎬️shell-actions/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🪀️view-panels/🖼️chrome-frame-and-main-window/🦀️.rs`

The UI render-plan validator now checks the combined raw base and overlay lengths without allocating a folded string; an empty overlay witness adds zero bytes. This intentionally counts both array envelopes conservatively. Its focused boundary test covers the empty marker, exact cap, and over-cap. Native verification is pending the shared build.

- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🎯️targets/🧊️wgpu/🧮️render-plan-validator/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🧪️tests/🔬️wgpu-render-plan-validator/🦀️.rs`
