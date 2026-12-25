//! 🔷️ Lowpoly artifact aggregator: the `s.lowpoly.lowpoly` declaration tree (schema descriptor assembled from the facet-owned leaves,
//! inferences, io rows, languages, editor and viewer). Every domain facet lives in its own family crate (`semio-s-artifact-lowpoly-lowpoly-*`).

use semio_framework_artifact_reference::ArtifactKindId;
use semio_plugin::app::declarations::{editor_surface, viewer_surface, ArtifactDeclaration, IoDeclaration, LanguagePair, MediaDeclaration, NativeCodecs, SchemaDeclaration, StandardDeclaration, SubsetDeclaration};
use semio_plugin::app::{EditorApp, VcsArtifactApp, ViewerApp};
use semio_s_artifact_lowpoly_lowpoly_editor::LowpolyPlayApp;
use semio_s_artifact_lowpoly_lowpoly_model::snapshot::{LowpolySnapshot, LOWPOLY_DIALECT, LOWPOLY_DOCUMENT_SCHEMA};
use semio_s_artifact_lowpoly_lowpoly_mutations::LowpolyMutation;
use semio_s_artifact_lowpoly_lowpoly_viewer::LowpolyViewer;

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;

//#region 🔖️Declaration
/// 🗃️ The plugin app fleet this artifact's surfaces can join.
pub trait ArtifactApps: semio_plugin::PluginApp + From<VcsArtifactApp<EditorApp<LowpolyPlayApp>>> + From<VcsArtifactApp<ViewerApp<LowpolyViewer>>> {}

impl<PA> ArtifactApps for PA where PA: semio_plugin::PluginApp + From<VcsArtifactApp<EditorApp<LowpolyPlayApp>>> + From<VcsArtifactApp<ViewerApp<LowpolyViewer>>> {}

/// 🌳️ This artifact's declaration tree: the one subset with its schema, io rows ([`semio_s_artifact_lowpoly_lowpoly_io::routes`]), editor and viewer.
pub fn artifact<PA: ArtifactApps>() -> ArtifactDeclaration<PA> {
    static INFERENCES: std::sync::OnceLock<Vec<semio_framework_schema_registry::ArtifactInferenceDescriptor>> = std::sync::OnceLock::new();
    let inferences = INFERENCES.get_or_init(|| vec![semio_s_artifact_lowpoly_lowpoly_inferences::lowpoly_artifact_inference_descriptor()]);
    let languages = pilot_languages();
    let subset = SubsetDeclaration {
        dialect: LOWPOLY_DIALECT,
        schema: SchemaDeclaration::snapshot_inference::<semio_s_artifact_lowpoly_lowpoly_inferences::LowpolyInference, _>(LOWPOLY_DIALECT.artifact_kind, lowpoly_artifact_schema_descriptor(), inferences),
        io: IoDeclaration {
            native: NativeCodecs {
                snapshot: LanguagePair { text: Some(&languages[0]), binary: Some(&languages[3]) },
                diff: LanguagePair { text: Some(&languages[2]), binary: None },
                mutations: LanguagePair { text: Some(&languages[1]), binary: Some(&languages[4]) },
                inferences: None,
                codec: semio_os_kernel::bare_artifact_codec::<LowpolySnapshot, LowpolyMutation>(LOWPOLY_DOCUMENT_SCHEMA.to_string()),
            },
            entries: semio_s_artifact_lowpoly_lowpoly_io::routes::entries(),
        },
        viewer: viewer_surface::<LowpolyViewer, PA>(semio_s_artifact_lowpoly_lowpoly_viewer::create_lowpoly_viewer()),
        editor: editor_surface::<LowpolyPlayApp, PA>(semio_s_artifact_lowpoly_lowpoly_editor::create_lowpoly_app()),
        examples: examples(),
    };
    ArtifactDeclaration {
        kind: ArtifactKindId::parse(LOWPOLY_DIALECT.artifact_kind).expect("canonical lowpoly kind"),
        localization: &[],
        standards: vec![StandardDeclaration { id: LOWPOLY_DIALECT.standard, media: MediaDeclaration { mimes: &["application/vnd.semio.lowpoly"], extensions: &["lowpoly"] }, subsets: vec![subset] }],
    }
}

/// 📚️ The gallery and the concrete forest, in the order the editor offers them.
fn examples() -> &'static [semio_plugin::ExampleSource] {
    static EXAMPLES: std::sync::OnceLock<Vec<semio_plugin::ExampleSource>> = std::sync::OnceLock::new();
    EXAMPLES.get_or_init(|| semio_s_artifact_lowpoly_lowpoly_examples::gallery::sources().into_iter().chain([semio_s_artifact_lowpoly_lowpoly_examples::source()]).collect()).as_slice()
}

/// 📌️ Handcrafted facet grammars (text) and protocols (binary) for in-process execution — built once
/// and leaked to a `&'static` slice since `dsl::passthrough_hooks` isn't `const fn`, behind a `OnceLock`.
fn pilot_languages() -> &'static [semio_framework_dsl::LanguageSpec] {
    static LANGUAGES: std::sync::OnceLock<Vec<semio_framework_dsl::LanguageSpec>> = std::sync::OnceLock::new();
    LANGUAGES
        .get_or_init(|| {
            vec![
                semio_framework_dsl::LanguageSpec {
                    id: "lowpoly.document",
                    extension: Some("lowpoly"),
                    role: semio_framework_dsl::LanguageRole::Document,
                    grammar: Some(semio_s_artifact_lowpoly_lowpoly_model::standards::v1::subsets::any::io::text::snapshot::COMPONENT_GRAMMAR_SEMIO),
                    grammar_path: Some(semio_s_artifact_lowpoly_lowpoly_model::standards::v1::subsets::any::io::text::snapshot::COMPONENT_GRAMMAR_PATH),
                    protocol: Some(semio_s_artifact_lowpoly_lowpoly_model::standards::v1::subsets::any::io::binary::snapshot::COMPONENT_PROTOCOL_SEMIO),
                    protocol_path: Some(semio_s_artifact_lowpoly_lowpoly_model::standards::v1::subsets::any::io::binary::snapshot::COMPONENT_PROTOCOL_PATH),
                    hooks: semio_framework_dsl::passthrough_hooks("lowpoly.document"),
                },
                semio_framework_dsl::LanguageSpec {
                    id: "lowpoly.op",
                    extension: None,
                    role: semio_framework_dsl::LanguageRole::Ops,
                    grammar: Some(semio_s_artifact_lowpoly_lowpoly_mutations::standards::v1::subsets::any::io::text::mutations::COMPONENT_GRAMMAR_SEMIO),
                    grammar_path: Some(semio_s_artifact_lowpoly_lowpoly_mutations::standards::v1::subsets::any::io::text::mutations::COMPONENT_GRAMMAR_PATH),
                    protocol: Some(semio_s_artifact_lowpoly_lowpoly_mutations::standards::v1::subsets::any::io::binary::mutations::COMPONENT_PROTOCOL_SEMIO),
                    protocol_path: Some(semio_s_artifact_lowpoly_lowpoly_mutations::standards::v1::subsets::any::io::binary::mutations::COMPONENT_PROTOCOL_PATH),
                    hooks: semio_framework_dsl::passthrough_hooks("lowpoly.op"),
                },
                semio_framework_dsl::LanguageSpec {
                    id: "lowpoly.diff",
                    extension: None,
                    role: semio_framework_dsl::LanguageRole::Diff,
                    grammar: Some(semio_s_artifact_lowpoly_lowpoly_model_diff::standards::v1::subsets::any::io::text::diff::COMPONENT_GRAMMAR_SEMIO),
                    grammar_path: Some(semio_s_artifact_lowpoly_lowpoly_model_diff::standards::v1::subsets::any::io::text::diff::COMPONENT_GRAMMAR_PATH),
                    protocol: None,
                    protocol_path: None,
                    hooks: semio_framework_dsl::passthrough_hooks("lowpoly.diff"),
                },
                semio_framework_dsl::LanguageSpec {
                    id: "lowpoly.pack",
                    extension: None,
                    role: semio_framework_dsl::LanguageRole::Pack,
                    grammar: None,
                    grammar_path: None,
                    protocol: Some(semio_s_artifact_lowpoly_lowpoly_model::standards::v1::subsets::any::io::binary::snapshot::COMPONENT_PROTOCOL_SEMIO),
                    protocol_path: Some(semio_s_artifact_lowpoly_lowpoly_model::standards::v1::subsets::any::io::binary::snapshot::COMPONENT_PROTOCOL_PATH),
                    hooks: semio_framework_dsl::passthrough_hooks("lowpoly.pack"),
                },
                semio_framework_dsl::LanguageSpec {
                    id: "lowpoly.spr",
                    extension: None,
                    role: semio_framework_dsl::LanguageRole::Spr,
                    grammar: None,
                    grammar_path: None,
                    protocol: Some(semio_s_artifact_lowpoly_lowpoly_mutations::standards::v1::subsets::any::io::binary::mutations::COMPONENT_PROTOCOL_SEMIO),
                    protocol_path: Some(semio_s_artifact_lowpoly_lowpoly_mutations::standards::v1::subsets::any::io::binary::mutations::COMPONENT_PROTOCOL_PATH),
                    hooks: semio_framework_dsl::passthrough_hooks("lowpoly.spr"),
                },
            ]
        })
        .as_slice()
}
//#endregion 🔖️Declaration

/// 🧬️ Descriptor for `s.lowpoly.lowpoly`, assembled from the facet-owned schema leaves.
pub fn lowpoly_artifact_schema_descriptor() -> semio_framework_schema_registry::ArtifactSchemaDescriptor {
    semio_framework_schema_registry::ArtifactSchemaDescriptor {
        id: "s.lowpoly.lowpoly",
        artifact: semio_s_artifact_lowpoly_lowpoly_model::artifact_leaves(),
        snapshot: semio_s_artifact_lowpoly_lowpoly_model::snapshot::snapshot_leaves(),
        diff: semio_s_artifact_lowpoly_lowpoly_model_diff::DIFF_LEAVES,
        mutations: semio_s_artifact_lowpoly_lowpoly_mutations::MUTATION_LEAVES,
    }
}
