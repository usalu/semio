//! 🪆️ Subset root for `s.stdio.binary@raw/*` (ticket 26/08/17/CLEAN-ARTIFACT-STANDARD-SUBSET-
//! MECHANISM, W2-P pilot — first real subset migration onto the new declaration tree, design.md
//! §1/§2). Exports `subset() -> SubsetDeclaration`. Reuses the existing `🧬️schema`/`🚪️io`/
//! `👁️viewer`/`✏️editor`/`📚️examples` children unchanged (mounted elsewhere, via `🦀️.rs`) —
//! this file only ASSEMBLES their declaration-shaped surface; it does not remount them (the
//! `#[path]` mounts stay `🦀️.rs`'s job per design.md §1's "owner mounts children" rule, and
//! `🦀️.rs` is outside this file's own directory anyway).

use crate::editor::binary as editor;
use crate::standards::v_raw::subsets::any::{io, schema};
use crate::viewer::binary as viewer;
use semio_plugin::app::declarations::{editor_surface, viewer_surface, SchemaDeclaration, SubsetDeclaration};
use semio_plugin::ExampleSource;
use {semio_framework_artifact_reference::Dialect,semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};
use std::sync::OnceLock;

/// 🎯️ `s.stdio.binary@raw/*` — this artifact's own dialect; its native `Binary` payload equals the framework carrier `CARRIER_BINARY`.
pub const DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.binary", standard: StandardId("raw"), subset: SubsetId("*") };

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn examples() -> &'static [ExampleSource] {
    static EXAMPLES: OnceLock<Vec<ExampleSource>> = OnceLock::new();
    EXAMPLES.get_or_init(|| vec![crate::examples::demo::source()]).as_slice()
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn inference_descriptors() -> &'static [::semio_framework_schema_registry::ArtifactInferenceDescriptor] {
    static DESCRIPTORS: OnceLock<Vec<::semio_framework_schema_registry::ArtifactInferenceDescriptor>> = OnceLock::new();
    DESCRIPTORS.get_or_init(|| vec![schema::inferences::binary_artifact_inference_descriptor()]).as_slice()
}

/// 🌳️ `standard raw / subset any`'s complete declaration — the carrier pilot: `io.entries` is
/// empty by the carrier law (see `🚪️io/🦀️.rs`'s `io()` doc comment), `examples` carries
/// the one `demo` example, `inferences` carries the `extent` inference descriptor.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn subset() -> SubsetDeclaration<crate::BinaryApps> {
    SubsetDeclaration {
        dialect: DIALECT,
        schema: SchemaDeclaration::snapshot_inference::<schema::inferences::BinaryInference, _>(DIALECT.artifact_kind, schema::binary_artifact_schema_descriptor(), inference_descriptors()),
        io: io::io(),
        viewer: viewer_surface::<viewer::BinaryViewer, crate::BinaryApps>(viewer::create_binary_viewer()),
        editor: editor_surface::<editor::BinaryEditor, crate::BinaryApps>(editor::create_binary_editor()),
        examples: examples(),
    }
}
