//! 🪆️ Subset root for `s.playbook.playbook@1/*` (ticket `26/08/17/MICROKERNEL-POOLED-ACTOR-PLUGIN-
//! RUNTIME`, `terra-descriptors` packet, following the `terra-fleet-trinity-recipe` recipe —
//! `📓️terra-fleet-trinity-recipe-report.md`). Exports `subset() -> SubsetDeclaration`, assembling
//! the `🧬️schema`/`🚪️io`/`👁️viewer`/`✏️editor`/`📚️examples` children — `crate::editor::playbook`/
//! `crate::viewer::playbook` stay mounted at the plugin's top-level `editor`/`viewer` modules
//! (`🗒️note`/`🖍️draw` recipe §5 gotcha 1), not here. `examples` is read via the plugin-root SHIM
//! path `crate::examples::demo` — the deep
//! `standards::v1::subsets::any::examples` path does not resolve for this plugin (this crate's own
//! `🦀️.rs` only mounts `examples` directly under `artifacts::playbook`, same shape trinity's
//! jack/rewrite hit, not note's).

use crate::editor::playbook as editor;
use crate::standards::v1::subsets::any::{io, schema};
use crate::viewer::playbook as viewer;
use crate::{PlaybookMutation, PlaybookSnapshot, PLAYBOOK_DIALECT, PLAYBOOK_DOCUMENT_SCHEMA};
use semio_plugin::app::declarations::{editor_surface, viewer_surface, IoDeclaration, LanguagePair, NativeCodecs, SchemaDeclaration, SubsetDeclaration};
use semio_plugin::ExampleSource;
use std::sync::OnceLock;

fn examples() -> &'static [ExampleSource] {
    static EXAMPLES: OnceLock<Vec<ExampleSource>> = OnceLock::new();
    EXAMPLES.get_or_init(|| vec![crate::examples::demo::source()]).as_slice()
}

fn inference_descriptors() -> &'static [::semio_framework_schema_registry::ArtifactInferenceDescriptor] {
    static DESCRIPTORS: OnceLock<Vec<::semio_framework_schema_registry::ArtifactInferenceDescriptor>> = OnceLock::new();
    DESCRIPTORS.get_or_init(|| vec![schema::inferences::playbook_artifact_inference_descriptor()]).as_slice()
}

/// 🚪️ The native codecs and the foreign hops of a playbook. `pilot_languages()` is ordered document, op, diff, pack, spr.
pub fn io_declaration() -> IoDeclaration {
    let languages = crate::pilot_languages();
    IoDeclaration {
        native: NativeCodecs {
            snapshot: LanguagePair { text: Some(&languages[0]), binary: Some(&languages[3]) },
            diff: LanguagePair { text: Some(&languages[2]), binary: None },
            mutations: LanguagePair { text: Some(&languages[1]), binary: Some(&languages[4]) },
            inferences: None,
            codec: store::bare_artifact_codec::<PlaybookSnapshot, PlaybookMutation>(PLAYBOOK_DOCUMENT_SCHEMA.to_string()),
        },
        entries: io::entries(),
    }
}

/// 🌳️ `standard "1" / subset "any"`'s complete declaration — the only subset this artifact has.
pub fn subset<A: crate::PlaybookApplication>() -> SubsetDeclaration<A> {
    SubsetDeclaration {
        dialect: PLAYBOOK_DIALECT,
        schema: SchemaDeclaration::snapshot_inference::<schema::inferences::PlaybookInference, _>(PLAYBOOK_DIALECT.artifact_kind, schema::playbook_artifact_schema_descriptor(), inference_descriptors()),
        io: io_declaration(),
        viewer: viewer_surface::<viewer::PlaybookViewer, A>(viewer::create_playbook_viewer()),
        editor: editor_surface::<editor::PlaybookPlayApp, A>(editor::create_playbook_play_app()),
        examples: examples(),
    }
}
