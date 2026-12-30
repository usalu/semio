# Hub Norm workspace dependencies

The Norm composition inherits its base DIN16798, DIN4108, ISO16757, and VDI3805 editor and viewer crates from the Hub workspace. All eight exact-named package manifests and workspace members exist, but the Hub workspace dependency roster omitted their entries. Added the eight paths to the existing Hub workspace dependencies; no placeholder or package source was created.

The ticket’s hub-manifest-gate.py ran Cargo metadata with --no-deps --offline --locked against the live Hub workspace and verified 410 workspace members. This checks manifest loading and inherited dependencies, not full dependency resolution, locked fetch, or compilation. No Cargo.lock was edited.
