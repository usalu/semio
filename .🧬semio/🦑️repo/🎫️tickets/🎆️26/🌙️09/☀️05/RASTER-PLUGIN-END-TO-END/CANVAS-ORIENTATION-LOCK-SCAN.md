# Canvas orientation lock scan

The canvas-size inspector already exposes clockwise and counterclockwise quarter turns, a half turn, and horizontal and vertical reflections through `transformCanvas`. The transform changes top-level placements, root unlinked mask placements, guides, and the canvas rectangle together. Nested masks inherit their containing group frame; pixel-selection coverage is stored in the target image's coordinates and follows its placement.

The prior lock check flattened the tree and searched it afresh for every node, repeatedly scanning descendants as well. A single check of each flattened node's own lock preserves refusal when any ancestor or descendant is locked while changing this check from quadratic to linear. The shared JSON fixture now includes the four combinations of group and child locks, exercised through the native canvas mutation producer.

Validation: inspection established parity with the existing protection rule: editing is refused exactly when a node or ancestor is locked; scanning all nodes for their own locks therefore gives the same answer. The focused `repo test-file --dry-run` did not complete while repository capacity was occupied and was cancelled; the Rust test has not been run. The independent browser and pixel oracle are being handled by the coordinating worker.

## Retained route and pending verification

`GeometryWork::step` dispatches `RasterCommand::TransformCanvas` directly to `transform_canvas::mutations`, the same producer as the eager handler. The updated single scan therefore serves the normal retained operation; there is no separate retained lock walk. The operation remains a single work step, bounded by the document's layer budget.

A focused `repo test-rust` request for `semio-s-artifact-raster-raster-editor-geometry::transform_canvas::tests::canvas_operations_refuse_any_locked_nested_layer` is queued once and remains active. A separate Python witness compares ancestor-aware lookup with the single walk across the shared JSON cases and all 32 lock combinations of a nested tree and reports flat-tree visit counts; it is queued through `repo tools exec python` behind capacity. Neither queue is a passing result.

The native test MCP call subsequently reached the tool server's 300-second timeout without a test verdict. Its server-side continuation is not established, so it was not retried. The Python witness remains queued as capacity process 12396. The host-capacity blocker was reported as `g1-m18-1354`.
