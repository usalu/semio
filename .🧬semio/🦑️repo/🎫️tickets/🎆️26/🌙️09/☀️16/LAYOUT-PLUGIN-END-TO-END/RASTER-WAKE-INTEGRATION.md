# Retained Raster Wake Integration

The raster worker completion now coalesces through a registered Winit event-loop proxy. A completion invalidates resource readiness and cancels an outstanding retry deadline. Registration is generation-safe by callback identity and replays requests made before registration.

Busy admission uses `request_retained_image_raster_retry`, which coalesces a separate event and installs one keyed PAINT deadline approximately 1/60 second ahead. The deadline does not assert resource readiness. The tile owner must call this helper for Busy and reserve the immediate completion request for real progress.

The neutral wake fixture is exercised by an independent Node EventEmitter oracle; native state and scheduler tests were added. Both modified Rust modules parse under repo-managed rustfmt using nightly-2026-07-20. Native type checking and runtime tests remain pending the centrally managed build.
