# FEM Publication Workspace Audit

On 2026-12-02, a read-only check of every literal member in `🌎️hub/Cargo.toml` found eight missing manifests: the app and registration packages for each of `🗄️stdio/🗃️apps/📊️xlsx`, `📝️docx`, `📰️idml`, and `📽️pptx` (workspace lines 199–200, 209–210, and 215–218). The docx app directory itself is absent. A repository-wide Cargo manifest name search found no `semio-hub-stdio-{docx,xlsx,pptx,idml}-{apps,registration}` package at an alternate path. This is evidence of unavailable app sources, not evidence of a completed taxonomy move; the cause and concurrent ownership are unverified.

These are not merely removable workspace entries: `🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/💼️office/📦️packages/🦀️rust/Cargo.toml` lines 47–54 directly depend on all eight paths, and its `🦀️.rs` lines 13–46 uses their types and registrations. Distinct artifact implementation sources exist under `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📜️docx`, but are not the missing Hub app crates. Removing members or redirecting to artifact crates would not preserve the office composition.

The smallest safe source fix was to restore all eight genuine app and registration crates at their intended paths. The original component publication requires that workspace and its normal source provenance. [Publication investigation](fem-component-publication.md)

## Shared workspace recovery

A later live check on December 2 found all eight Cargo manifests and their Rust sources at the original declared paths. Managed offline Cargo metadata passed with dependency resolution disabled. It reported 286 workspace members and included `semio-hub-fem-component`. A separate full locked metadata check and the owned FEM-only model publication are running.
