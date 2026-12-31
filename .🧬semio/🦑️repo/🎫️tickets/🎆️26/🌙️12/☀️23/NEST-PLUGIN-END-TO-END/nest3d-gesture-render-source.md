# Nest 3D gesture render source

Frozen source `3a976f19b43e` calls the removed `ArtifactView::gesture_snapshot`. The framework's render-surface owner already constructs `ArtifactView.snapshot` from the time-travel view of `tool_machines.overlay_or(snapshot)`. The tool overlay folds open gestures, and the existing framework gesture law asserts that renders see committed plus open gestures while the committed document stays unchanged. Nest 3D now reads `doc.snapshot` directly for layout and other bodies.

A lightweight source check confirmed the stale frozen call, current projected-source wiring, and the existing gesture law. No native compile or mounted drag test was run for this edit. The framework law was inspected, not executed.
