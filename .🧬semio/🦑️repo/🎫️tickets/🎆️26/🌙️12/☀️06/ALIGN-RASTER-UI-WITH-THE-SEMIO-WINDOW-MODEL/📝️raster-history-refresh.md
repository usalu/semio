# Raster History Refresh

Controlled browser checks observed brush Undo and Redo repainting both windows, so no renderer invalidation change was made.

`HostEvent::BaseMoved` maps to the internal paint-stroke `refresh`. The retained stroke worker previously checked for a captured Composite window before checking for an open stroke, so a global base move with no captured window reported `raster.stroke.window-required`. The worker now settles that empty refresh without a mutation while still requiring a Composite window for stream and commit. A captured active stroke continues to refresh.

A regression fixture dispatches the windowless refresh and checks the document and history stay unchanged. `repo test-file` cannot route the nested test file directly; the owning companion target was found but skipped because managed Rust was unavailable, after remote upload timed out. The fixture and guest change therefore remain unverified by execution and require a guest rebuild for browser verification.
