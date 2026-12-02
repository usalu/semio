# Mounted Editor Refresh

`EditorApp<E>` forwards mounted UI refresh pending, acknowledgment, and preparation retry demand to `ArtifactEditor`. The editor trait now declares these hooks with the same idle defaults as `ArtifactApp`, allowing editors to override them while preserving the adapter forwarding.

A focused source contract check confirmed all three hooks exist on both traits and are forwarded, and every `E::` method call in the adapter has a declaration on the editor trait. A Rust build was not run in this subtask; the parent is coordinating the shared build.
