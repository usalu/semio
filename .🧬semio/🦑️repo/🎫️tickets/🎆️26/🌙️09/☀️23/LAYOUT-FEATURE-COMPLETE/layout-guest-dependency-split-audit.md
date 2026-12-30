# Layout guest dependency split audit

## What is currently linked

The production artifact manifest `✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/📦️packages/🦀️rust/Cargo.toml` links `semio-s-artifact-layout-layout-io` as a normal dependency. Its manifest has normal (non-optional) dependencies on PDF, PNG, ZIP, XML, IDML, STEP snapshot, Semio document/image/presentation/drawing, and drawing import/export crates. The same IO crate links the Layout engine and card-host. SVG appears only under `dev-dependencies` in this manifest, while PDF/PNG and the other listed translators are production dependencies. Therefore the current guest cannot be assumed to exclude export translators merely because a user has not opened Export; Cargo feature selection does not provide a production split here.

The hub component is a thin entry crate, but it links `semio-hub-layout`, which in turn exposes the artifact composition. No optional translator feature is declared at the Layout artifact boundary. This is the concrete source seam behind the oversized core; no browser request trace is needed to establish it.

## Smallest safe long-term split

Keep the current Layout editor/compose component unchanged for the release contract. Introduce a separate export component whose only admitted dependencies are `layout-engine-export`, `layout-io`, and the specific PDF/PNG/SVG translator closure; the editor component retains model, mutation, drawing and Preview dependencies. The host catalog would activate the export component only for an export command, using the existing component-module receipt and exact descriptor route. This is a genuine split rather than a Cargo feature that merely changes compile-time reachability inside the same guest.

Required invariants:

1. The editor component's descriptor and bridge exports remain byte/protocol identical for compose, Preview and mutation operations.
2. PDF, SVG and PNG export commands resolve a declared export component or explicitly refuse with a capability diagnostic; no silent fallback changes output.
3. Each component has an independent source/guest/descriptor receipt and browser module URL; the catalog closure test proves the editor boot closure excludes export-only modules.
4. An independent fixture runs blank creation, Preview paint, then each export through the loaded export component and compares existing output hashes.

This is a post-POC architecture change, not a safe live-build intervention. The active native run must finish under its current custody before any dependency split or source-cut retry.
