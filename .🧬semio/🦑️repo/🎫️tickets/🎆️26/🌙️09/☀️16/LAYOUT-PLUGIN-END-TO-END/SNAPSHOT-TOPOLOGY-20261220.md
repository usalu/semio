# Snapshot Interaction Topology

ArtifactApp and ArtifactEditor now expose the existing Puzzle3d snapshot-topology function signature. Both default to None, and EditorApp forwards its editor's function. The existing renderer can therefore use a direct snapshot topology when supplied and its existing cached view path otherwise.

The existing Puzzle3d dispatch-and-operation law compares the ordinary topology with both the editor and EditorApp snapshot paths. That Rust test and compilation remain unverified.
