# Missing point-quality explanation

When the quality asset is absent, the old editor/viewer legend said it appears after reconstruction. That is not always true: the reconstruction product owner can withhold the optional asset when its quality rows are invalid, incomplete, exceed the encoder envelope, or exceed the content budget, while retaining other reconstruction results. The same legend is shared by the editor and viewer.

The message now uses persisted sparse, dense, trajectory and quality-report fields to distinguish no reconstruction data from existing reconstruction output with unavailable quality data. Neither English nor German promises that rerunning necessarily creates the asset. The default/imported mesh is not used as evidence of a reconstruction.

The existing language-neutral inspection fixture now contains both messages, and its Rust unit test covers each of the four persisted result indicators. A bounded standalone rustc harness compiled the actual extracted production helpers and compared all 16 result-field combinations and both fixture messages against SQLite. The existing independent d3/AJV/PNG inspection suite passed 7/7. The actual native crate test and a browser/release candidate remain unrun; no generator or full build was started.
