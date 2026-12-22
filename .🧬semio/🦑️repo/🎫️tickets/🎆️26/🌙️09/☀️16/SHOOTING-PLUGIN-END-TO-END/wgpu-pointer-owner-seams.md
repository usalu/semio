# Pointer owner seams

The removed `pointer_plane` field has no current World3D owner. Escape now queries the existing `world3d_cancel_owed` authority for streamed gumball, handle and paint cancellation, retaining the existing modal/focused-window gate and separate armed-handle and terrain-stroke behavior. The neutral `🔣️cancel-gate.json` covers seven combinations; SQLite independently validated them. The world owner already has focused tests for its cancellation obligation.

`UiCommand` has no `TreeWindowFocusRequested` variant, no producer emits it, and `TreeWindowScheduler` has no corresponding focus handoff state. The stale consumer was removed rather than inventing a command or weakening an existing one. Published `FocusChanged` commands still flow through `note_content_focus_commands`. A future cross-window tree-focus protocol needs its own producer, scheduler custody and post-refresh focus contract. Rust compilation remains pending the coordinating WGPU run.
