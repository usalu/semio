# Nest2D run extraction

The retained nest jobs, sessions, revision-bound previews and their existing fixture tests now compile under `semio-s-artifact-nest-2d-run`. The editor still owns its ToolDefinition, window registration and EditorApp job builders; its nest wrapper reexports the run crate's types. The run crate consumes `PlanarFillWork`, `FILL_QUANTA` and `copy_state_batch` from the editor-model crate and schema, inference, scene and examples from v1. The window registration assertion remains in the editor wrapper.

`repo limits` reported no overages after the split; the main artifact remains near its size limit at 259,310 of 262,144 source bytes. A Python structural check confirmed the run source path and named wrapper/editor-model boundaries. The focused run test was cancelled after waiting for native memory admission and did not execute.

The spatial fill standalone harness was updated to extract the actual retained worker from `3d/🔨️modules/🎯️fill/🦀️.rs`, retain the existing checks and compare stepped setup with the synchronous result. Its `--check-source` mode passed source extraction and fixture substitutions. The full harness compiler invocation was routed through `repo tools exec --light rustc`, and was cancelled after waiting over two minutes for repo capacity; no compiler ran.
