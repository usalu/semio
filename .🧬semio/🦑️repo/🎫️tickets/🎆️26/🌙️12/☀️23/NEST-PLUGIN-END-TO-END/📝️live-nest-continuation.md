# Live Nest continuation

## Source changes

- The linear solver now honors persisted pins and single-element drag constraints. Validation rejects overlaps and placements across bends before writing the rules mutation. The editor supplies pin and unpin actions, plus a provisional reposition preview.
- The 3D editor now sends an opt-in identity stream on World3d grab, captures the actual provisional placement at that point, and streams cumulative move or rotate updates to the solver. Release commits one transaction and Escape aborts.
- The 3D inspector offers a target type control for box and cylindrical targets. Switching preserves height, uses the shorter box side as the new cylinder diameter, or uses the old cylinder diameter for both box sides. The target retains its identity and inventory metadata. The part inspector also exposes box width, depth and height.
- The 3D live Report shows verified best packed volume against the configured Subset Sum target. The solver supplies the volume of the exact geometry in its best layout. The standard snapshot still supplies the rest of the report.
- Planar held rows reflect a collaborator's committed pin or unpin while preserving the drawn drag pose. Changing tools clears held presence and aborts the open planar gesture.
- The previous native 3D check ended with Rust E0425 in shared SPR history measurement. The SPR repair provides an exact measurement sink sharing the encoder, including size-limit behavior and sealed or headless parity coverage.

## Evidence

- The linear engine passed direct Rust smoke checks for pins, overlapping pins, and a pin spanning a bend, and a tiny element pinned at a bend after a very long segment. Pin positions use indexed segment lookup and retain the authored distance. An independent SQLite fixture and persistence schema check passed. The post-change optimized engine replay also processed 20,000 oversized elements across 9,999 target runs in 1.14 ms on this host. This measures the engine only. The linear source files passed Rust parser-only validation.
- Three.js reproduced both target geometry conversions from the shared neutral fixture.
- The final spatial engine compiled and passed the independent SQLite subset selection comparison and Rust checks for packed volume, retargeting a pin, checkpoint restore, and a pinned volume conflict.
- Ajv accepted both configured document snapshots and rejected all seven invalid configurations in the ticket acceptance script. It also checked the new live volume payload.
- The independent spatial gesture oracle passed nine cases. After repairing shared archive custody settlement and exact integer counts across the host boundary, the focused World3d gesture test and six focused archive test files passed. The archive typecheck did not complete.
- A parser-only check accepted seven changed 3D editor, report and command sources. Native and browser UI verification remain pending.

## Release and compiler state

The Pages checkout is clean and still serves the previously delivered build. Local release provisioning was previously refused by the APFS commitment floor. The current disk audit found about 13.6 GB free and no proven idle, safely reclaimable local repo cache large enough to close the gap. The newer registered 3D browser release left the memory queue, verified the existing dependency generation, and exited before application compilation when dependency provisioning failed again. The Vite cache deduplication dry run found zero bytes to free. The repaired native 3D check remains in the host memory queue. The local host reported no zombie or orphan process. A worker with sufficient disk reported an implementation digest disagreement and lacked a scheduler registration when the Cargo check was submitted.

## Related checks

- [Linear constraints](📝️linear-placement-constraints.md)
- [Spatial gesture lifecycle](spatial-drag.md)
- [SPR history sizing](history-measurement.md)
- [Archive custody settlement](archive-custody.md)
- [Prior interaction and solver verification](📝️live-nesting-and-solver-modes.md)
