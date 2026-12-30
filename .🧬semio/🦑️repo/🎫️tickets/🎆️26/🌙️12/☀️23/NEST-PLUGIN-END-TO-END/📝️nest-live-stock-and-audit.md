# Live stock resizing, 3D waiting copies and planar verification

Rectangular 2D stock now has width, height and corner handles in the canvas. Dragging sends a provisional rectangle to the resident solver, preserving its active session. Release commits one conditional shape change. Cancellation restores the committed target. The same mutation protects inspector dimensions against stale rectangles and preserves unrelated fields. During a resize the job emits preview data and holds back placement operations based on the provisional target.

The 3D catalogue follows the current solver candidate. A chosen waiting copy outside the initially staged group can be materialized and placed with the streamed gizmo. The drag keeps its origin while the solver candidate changes, and current committed pin state wins unless the user has asked to pin on drop.

The independent planar verifier now groups by physical sheet and runs exact polygon comparisons only on pairs whose bounds can overlap or violate clearance. The conservative sweep uses the largest applicable spacing, and the original exact pair check still uses each pair's own rules.

## Verification and release

- A standalone Rust harness exercised the actual resize, conditional successor and live target overlay. SQLite independently checked conflicts, undo and metadata retention. Polygon clipping confirmed the three handle geometry vectors, and Ajv accepted the new leaf and aggregate.
- The complete planar engine compiled directly against its workspace foundation and geometry libraries. The sweep and exact spacing and overlap findings matched independent SQLite calculations in both axes. The compiled verifier checked 10,000 straight-sided placements on one sheet in about 2.7 ms on this host. This measures the verifier alone.
- The 3D placement fixture passed an independent Lodash check. Focused native editor tests had no completed result. Seventeen targeted additional Rust files passed parser-only validation, and all fifteen registered 2D mutation names matched the text grammar.
- The retired release-round helper now refuses to stage an old source cut. The current Pages checkout passed internal verification using its own receipt. A release for this worktree remains unverified and unstaged. The native compiler request was confirmed live in the memory queue. Free workspace storage was 10.36 GiB, below the previously observed release admission floor.

## Supporting files

- [2D canvas resize](📝️stock-resize-canvas.md)
- [Conditional resize validation](planar-resize-check.py)
- [Planar verifier and SQLite comparison](planar-audit-sweep-check.py)
- [3D waiting picks and pin reconciliation](spatial-pick.md)
- [Release output audit](release-output-audit-1228.md)
