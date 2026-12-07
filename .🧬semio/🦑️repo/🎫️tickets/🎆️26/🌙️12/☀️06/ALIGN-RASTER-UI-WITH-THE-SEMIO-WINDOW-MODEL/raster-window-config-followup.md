# Raster Window Config Follow-up

- The sparse mutation exchanges only present fields, and its cold inverse captures only those same fields. Diff absorption uses the later value per field. Both camera and selection routes declare the WindowConfig publication lane. The native operation path uses the same ToValue/FromValue encoding as its binary field-set macro; a fixture exercises JSON and binary round trips. These are source observations, not compiled test results.
- Potential focus race: Navigator rendering chooses its linked Composite from `focused_window_id`, otherwise the base or stable first split. Its scene carries that chosen ID. `retained_window_config_target` independently recomputes the link at command admission, and the reducer rejects when the captured ID differs from the payload. If Navigator focus changes between rendering and admission, a click aimed at a previously focused non-base Composite can be rejected as stale. Verify host focus timing and bind capture to the explicit target or preserve a stable link.
- Navigator `setCameraZoom` sets `camera_initialized` without preserving its implicit fit camera; if invoked before a full `setCamera`, the newly initialized camera has default x/y. Verify whether an exposed zoom route can send zoom-only before a first full camera gesture.

No Cargo commands or source edits were made in this follow-up.
