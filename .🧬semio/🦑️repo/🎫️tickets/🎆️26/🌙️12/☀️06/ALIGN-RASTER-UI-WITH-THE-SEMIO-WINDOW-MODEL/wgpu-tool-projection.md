# WGPU Tool Projection

Raster projects each window utility ahead of its app tool, falling back to `selectLayers`. The WGPU renderer receives pointer presses against the retained composite scene even after the shell activation has changed and before the replacement projection arrives. This can start a gesture under the previous tool.

The renderer now checks the exact published composite scene against the current window utility and owning session tool before admitting a primary press. It rejects a mismatch without changing pointer capture; existing move, release and cancellation routes remain intact. The check is confined to raster artifacts and composite views. A focused Rust test covers Brush to Eraser, Pan precedence, independent scopes and the default.

Verification: `repo cargo test -p semio-renderer-wgpu-frame-actions paint2d_projection_tests` remained pending for more than two minutes and was cancelled. No test result was obtained. The test does not yet exercise a full retained scene or pointer capture end to end.
