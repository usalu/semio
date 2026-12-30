# Linear drag extraction

Moved linear drag projection, captured-base checking, and guarded mutation construction from the main editor dispatch into the existing editor-model operations package. Dispatch re-exports the same functions, so the artifact-editor preview and gesture orchestration keep their existing call paths. This move changes no drag behavior; off-curve staged copies need a future explicit origin or direct target projection.

Both standalone Rust extracted-source checks passed through the repository Python tool, with SQLite references: `linear-target-drag-check.py` for target hit, partial frame picking and drag, and `nest2d-held-native.py` for group drag, validation and concurrent guards. The latter now uses the real scene identity parser and current `linear:copy:` keys. The `repo limits` 2D report found zero over-budget units; the main crate is 257,811 / 262,144 source bytes. No managed workspace build was started during the concurrent release.
