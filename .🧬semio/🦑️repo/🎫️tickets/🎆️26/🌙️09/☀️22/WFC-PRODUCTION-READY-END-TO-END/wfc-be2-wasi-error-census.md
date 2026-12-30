# be2 WASI compiler error census

The active managed generation `wFFbYlK` Cargo JSONL was read without building or editing source. At 18:36:07 and again at 18:36:54 UTC (`20261228T183607379Z-48324-5jar0s`, `20261228T183654471Z-51879-8txxpd`), it contained exactly two distinct error-level compiler diagnostics: `semio-s-artifact-wfc-grid2d-raster` E0308 in `🖼️raster/🧵️mounted/🦀️.rs` lines 388 and 414. The first returns the imported `surface` function item where `BuiltNode` is expected; the second supplies the same function item beside built nodes to `try_children`. No independent crate error was present at the second observation; the log was still growing, so this is not a full-build or future-error verdict.

At 18:36:18 UTC the affected held be2 file and live file matched SHA-256 `fc6946f35cbbd4b49baa7fb31284aed2edaa41cb7d20b63e06aed56e6f7a72a5` (`20261228T183618691Z-49193-ay82f9`). The source owner received this evidence. No build, source edit or cancellation was performed by this audit.


## Continued to Cargo terminal

The 18:48:15 UTC snapshot had three diagnostics: the prior Grid2D raster pair and WFC3D facade E0432 at `🪞️mirror/🦀️.rs:153`, unresolved `semio_s_artifact_wfc_3d_artifact_panel` (`20261228T184815815Z-4444-ojetnb`). The source owner handled that independent owner.

At 18:50:49 UTC a further 22 diagnostics appeared in `semio-s-artifact-wfc-2d-v1`. Grouped spans (`20261228T185108084Z-17803-1iv1r0`): 15 mirror references to missing `semio_s_artifact_wfc_2d_authoring_mutations` at lines 132–158; missing `semio_s_artifact_wfc_2d_io` at 177 and `semio_s_artifact_wfc_2d_fill` at 218; five downstream missing `io::exchange`, `io::io` and `io::binary` references in media:6, dispatch:439, assembly:44, subset root:25 and preview:165. At 18:51:16 UTC the held and live v1 Cargo manifest and mirror matched SHA-256 `ef540fde9293ca8c949483935a5a965a074351a9b165d56ed4e43446a3e352f6` and `bc2821720c5a8e5d2f0dc5a3b530e3f39ed9732884051456a704c23983d2ab15` respectively (`20261228T185116352Z-18581-aqrhl0`); the owner was notified.

At 18:52:13 UTC the Cargo JSONL recorded `build-finished: false`, 1,293 compiler-artifact records and 25 distinct error diagnostics across exactly the three named crates (`20261228T185213168Z-22649-30tg5u`). This is the Cargo terminal event; the outer driver's cleanup and exit remain the coordinator's observation. Failures can prevent dependent crates from compiling, so this is not proof of no further errors after repairs. No build, edits or cancellation were made by the auditor.
