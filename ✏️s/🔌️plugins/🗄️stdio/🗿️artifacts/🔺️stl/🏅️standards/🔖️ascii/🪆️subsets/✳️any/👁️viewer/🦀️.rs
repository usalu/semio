//! 👁️ STL viewer — the read-only counterpart of `✏️editor` for this subset (ticket
//! 26/08/16/ARTIFACT-VIEWERS-AND-EDITORS-PER-SUBSET contract §2.2). `StlAnyViewer`
//! implements `ArtifactViewer`, never `ArtifactEditor`/`ArtifactApp` — `ViewerApp<StlAnyViewer>`
//! (framework SDK) is the sole runtime adapter, so this file can never structurally emit an artifact
//! or draft mutation. MUST NOT reference the sibling editor module.

use crate::standards::v_ascii::subsets::any::schema::mutations::StlMutation;
use crate::standards::v_ascii::subsets::any::schema::snapshot::StlSnapshot;
use crate::viewer::stl::modes::view;
use crate::viewer::stl::modes::view::windows::main;
use semio_plugin::app::InteractionView;
use semio_plugin::ArtifactView;
use semio_plugin::ArtifactViewer;
use semio_plugin::ConfigView;
use {semio_framework_artifact_reference::Dialect};
use semio_plugin::Fault;
use semio_ui_locale::Label;
use semio_plugin::NoConfig;
use semio_plugin::NoConfigMutation;
use semio_plugin::NoPresence;
use semio_plugin::NoPresenceMutation;
use semio_plugin::NoTransient;
use semio_plugin::NoTransientMutation;
use {semio_framework_artifact_reference::StandardId};
use {semio_framework_artifact_reference::SubsetId};
use semio_plugin::ViewEmit;
use semio_plugin::Viewer;
use semio_framework_2d_compute::EngineHandles;

//#region 🔖️Dialect
/// 🪪️ Verified against this artifact's own `📸️snapshot/🦀️.rs`
/// `impl ArtifactAnalysis for …AnalyzerAnalysis { const DIALECT }` row (read, not guessed) — see
/// the packet report for the exact grep evidence per subset.
pub const STL_ANY_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.stl", standard: StandardId("ascii"), subset: SubsetId::ANY };
pub const STL_ANY_DOCUMENT_SCHEMA: &str = "stdio.stl";
//#endregion 🔖️Dialect

//#region 🔖️Command
/// 👁️ The viewer declares no actions, so its typed command channel has exactly one inert variant.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, semio_framework_value::RetireOwned)]
pub enum StlAnyViewCommand {
    #[default]
    Noop,
}

impl protocol::OpBinary for StlAnyViewCommand {
    fn encode_op(&self) -> Result<Vec<u8>, protocol::ProtocolError> {
        Ok(Vec::new())
    }
    fn decode_op(_bytes: &[u8]) -> Result<Self, protocol::ProtocolError> {
        Ok(StlAnyViewCommand::Noop)
    }
}
//#endregion 🔖️Command

//#region 🔖️Viewer
#[derive(Default, Clone, Copy)]
pub struct StlAnyViewer;

impl ArtifactViewer for StlAnyViewer {
    type Snapshot = StlSnapshot;
    type Mutation = StlMutation;
    type Config = NoConfig;
    type ConfigMutation = NoConfigMutation;
    type Presence = NoPresence;
    type PresenceMutation = NoPresenceMutation;
    type Transient = NoTransient;
    type TransientMutation = NoTransientMutation;
    type Command = StlAnyViewCommand;

    const DIALECT: Dialect = STL_ANY_DIALECT;
    const DOCUMENT_SCHEMA: &'static str = STL_ANY_DOCUMENT_SCHEMA;

    fn reference_birth()->Option<fn()->Result<StlSnapshot,semio_plugin::Fault>>{Some(||{
        Ok(StlSnapshot::default())
    })}

    /// 👁️ Structurally read-only: the sole `Noop` variant never carries a config change.
    fn handle(
        _command: &Self::Command,
        _doc: &ArtifactView<'_, Self::Snapshot>,
        _cfg: &ConfigView<'_, Self::Config>,
        _interaction: &InteractionView<'_>,
        _view_state: Option<&semio_plugin::ViewModel>,
        _engines: &EngineHandles,
    ) -> Result<ViewEmit<Self::ConfigMutation>, Fault> {
        Ok(ViewEmit::default())
    }

    fn render(body_key: &str, doc: &ArtifactView<'_, Self::Snapshot>, _cfg: &ConfigView<'_, Self::Config>, view_state: &semio_plugin::ViewModel) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
        match body_key {
            main::BODY_KEY => main::render(doc.snapshot, view_state.locale).map(semio_plugin::built_to_component_tree),
            _ => semio_plugin::built_text_to_component_tree(Label::data(format!("Unknown body: {body_key}"))),
        }
    }
}
//#endregion 🔖️Viewer

//#region 🔖️Manifest
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn create_stl_any_viewer() -> semio_plugin::AppDefinition {
    Viewer::builder(STL_ANY_DIALECT).document(["stdio", "stl"]).icon_id("box").mode_def(view::definition()).default_mode_id(view::STL_ANY_VIEW_MODE_ID).window_kind_def(main::definition()).default_layout(view::layout()).build_definition()
}
//#endregion 🔖️Manifest

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests

//#region 🧩️ArtifactItems3
pub mod artifact_items_3 {
/// 📜 Schema-owned package definition.
pub const ARTIFACT_DEFINITION_SCHEMA: &str = include_str!("../../../../../📜️artifact-definition.json");
}
//#endregion 🧩️ArtifactItems3

//#region 🧩️ArtifactItems4
pub mod artifact_items_4 {
use crate::{STDIO_STL_DOCUMENT_SCHEMA};
use semio_plugin::{ArtifactKindSpec, MediaClass, MediaForm, MediaType, OsMediaCapability};

//#region 🔖️ArtifactKind
/// 🗂️ This artifact's `ArtifactKindSpec`.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn artifact_kind() -> ArtifactKindSpec {
    ArtifactKindSpec {
        id: "s.stdio.stl".into(),
        label: semio_ui_locale::LocalizedLabel::native("Stl", "Stl"),
        source_format: STDIO_STL_DOCUMENT_SCHEMA.into(),
        component_kind: "stdio".into(),
        dimension: "data".into(),
        media_capability: OsMediaCapability::MeshOnly,
        media_type: MediaType { class: MediaClass::Text, form: MediaForm::Document },
        schema: STDIO_STL_DOCUMENT_SCHEMA.into(),
        export_formats: vec![],
        import_formats: vec![],
        export_stdio_kinds: vec![],
        import_stdio_kinds: vec![],
    }
}
//#endregion 🔖️ArtifactKind
}
//#endregion 🧩️ArtifactItems4

//#region 🧩️ArtifactItems5
pub mod artifact_items_5 {
use crate::{STDIO_STL_DOCUMENT_SCHEMA};
pub use crate::schema::mutations::StlMutation;
pub use crate::schema::snapshot::StlSnapshot;

pub fn native_codec() -> store::os_store::serialization::ArtifactCodec {
    let mut codec = store::artifact_codec::<StlSnapshot, StlMutation>(STDIO_STL_DOCUMENT_SCHEMA);
    codec.extension = "stl";
    codec
}
}
//#endregion 🧩️ArtifactItems5

//#region 🧩️ArtifactItems6
pub mod artifact_items_6 {
use crate::{artifact_kind};
use crate::{native_codec};

pub fn native_codecs() -> Vec<semio_s_artifact_stdio_contract::NativeCodecFactory> {
    vec![semio_s_artifact_stdio_contract::NativeCodecFactory { id: "stdio.native.stl.v1", artifact: "stl", kind: artifact_kind, codec: native_codec }]
}
}
//#endregion 🧩️ArtifactItems6

//#region 🧩️ArtifactItems7
pub mod artifact_items_7 {
use crate::{native_codecs};
use crate::{ARTIFACT_DEFINITION_SCHEMA};

pub fn definition() -> Result<semio_plugin::ArtifactDefinition, semio_plugin::PluginAssemblyError> {
    let factories = native_codecs();
    let executables = semio_s_artifact_stdio_contract::native_codec_executables(ARTIFACT_DEFINITION_SCHEMA, &factories)?;
    semio_s_artifact_stdio_contract::definition_from_schema_with_executables(ARTIFACT_DEFINITION_SCHEMA, executables)
}
}
//#endregion 🧩️ArtifactItems7

//#region 🧩️ArtifactItems8
pub mod artifact_items_8 {
use crate::{ARTIFACT_DEFINITION_SCHEMA};

pub fn formats() -> Result<Vec<semio_plugin::io::FormatDescriptor>, semio_plugin::ArtifactDefinitionError> {
    semio_s_artifact_stdio_contract::format_descriptors(ARTIFACT_DEFINITION_SCHEMA)
}
}
//#endregion 🧩️ArtifactItems8

//#region 🧩️ArtifactItems9
pub mod artifact_items_9 {
use crate::{definition};
use crate::{formats};
use crate::{STDIO_STL_DOCUMENT_SCHEMA};
use crate::{artifact_kind};
pub use crate::schema::mutations::StlMutation;
pub use crate::schema::snapshot::StlSnapshot;

//#region 🔖️Declaration
/// 🔖️ This artifact's declaration (ticket 26/08/12/ARTIFACTS-ONLY-PLUGIN-ARCHITECTURE W6, g4) —
/// replaces the old side-effecting `crate::engine::register()`, which the plugin
/// root used to call unconditionally before `PluginBuilder::new(...)` was even constructed. Mirrors
/// `🗜️deflate`'s own `s.stdio.deflate` exemplar exactly: a headless library artifact with zero
/// `ArtifactApp`s, so `.document_codec_bare::<Snapshot, Mutation>(schema)` stands in for
/// `store::os_store::codec_registry::register_document_codec(store::artifact_codec::<StlSnapshot, StlMutation>(...))`.
/// `.composers(...)` reaches the ENGINE's own `io_registry` (returns `&'static [ComposerEntry]`,
/// owned rows) by its full path through the `engine` shim (`🦀️.rs`'s `pub mod engine { pub use
/// super::standards::v_ascii::engine::*; }`) — deliberately NOT this file's own `io_registry`
/// module below, whose `entries()` returns `&'static [&'static ComposerEntry]` (references) and
/// would silently rebind under a bare call (this ticket's "SILENT REBIND" hazard). stl's own
/// `register()` had no `register_schema_specs()` call, so every registration `engine::register()`
/// performed is covered by a declaration field — no `.setup()` survivor needed.
/// 🧩️ Binds this executable root to its sole schema-owned definition.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn assembly() -> Result<semio_s_artifact_stdio_contract::ArtifactAssembly, semio_plugin::PluginAssemblyError> {
    let assembly = semio_s_artifact_stdio_contract::runtime_assembly("stl", definition()?, declaration)?;
    semio_s_artifact_stdio_contract::register_io_entries("stl", carrier_entries())?;
    Ok(assembly)
}

//#region 🚚️Carrier
use semio_s_artifact_stdio_contract::carrier::{loss, Carried, CarrierCodec};
use semio_s_artifact_stdio_stl_mutations::standards::v_ascii::subsets::any::io as stl;
use semio_os_kernel::io::io_schema::{IoFidelity, CARRIER_BINARY, CARRIER_TEXT};

/// 📝️ An ASCII `.stl` file.
pub struct StlTextCarrier;

impl CarrierCodec for StlTextCarrier {
    type Snapshot = crate::StlSnapshot;
    const DIALECT: semio_framework_artifact_reference::Dialect = semio_s_artifact_stdio_contract::carrier::identify::STL;
    const CARRIER: semio_framework_artifact_reference::Dialect = CARRIER_TEXT;
    const IMPORT_FIDELITY: IoFidelity = IoFidelity::Canonical;
    const EXPORT_FIDELITY: IoFidelity = IoFidelity::Exact;
    fn decode(bytes: &[u8]) -> Result<Carried<crate::StlSnapshot>, String> {
        stl::decode_stl_ascii(std::str::from_utf8(bytes).map_err(|error| error.to_string())?).map(Carried::clean)
    }
    fn encode(snapshot: &crate::StlSnapshot) -> Result<Carried<Vec<u8>>, String> {
        Ok(Carried::clean(stl::encode_stl_ascii(snapshot).into_bytes()))
    }
}

/// 📦️ A binary `.stl` file: single precision facets after an 80 byte name.
pub struct StlBinaryCarrier;

impl CarrierCodec for StlBinaryCarrier {
    type Snapshot = crate::StlSnapshot;
    const DIALECT: semio_framework_artifact_reference::Dialect = semio_s_artifact_stdio_contract::carrier::identify::STL;
    const CARRIER: semio_framework_artifact_reference::Dialect = CARRIER_BINARY;
    const IMPORT_FIDELITY: IoFidelity = IoFidelity::Semantic;
    const EXPORT_FIDELITY: IoFidelity = IoFidelity::Lossy;
    fn decode(bytes: &[u8]) -> Result<Carried<crate::StlSnapshot>, String> {
        let snapshot = stl::decode_stl_binary(bytes)?;
        let mut diagnostics = Vec::new();
        if bytes[84..].chunks_exact(50).take(snapshot.triangles.len()).any(|facet| facet[48..] != [0, 0]) {
            diagnostics.push(loss("stdio.stl.attribute-bytes", "facet attribute bytes are dropped"));
        }
        if bytes.len() > 84 + snapshot.triangles.len() * 50 {
            diagnostics.push(loss("stdio.stl.trailing-bytes", "bytes after the last facet are dropped"));
        }
        Ok(Carried { value: snapshot, diagnostics })
    }
    fn encode(snapshot: &crate::StlSnapshot) -> Result<Carried<Vec<u8>>, String> {
        u32::try_from(snapshot.triangles.len()).map_err(|_| "stl binary: too many facets".to_string())?;
        let mut diagnostics = Vec::new();
        if snapshot.triangles.iter().any(|facet| facet.normal.iter().chain(facet.vertices.iter().flatten()).any(|&value| f64::from(value as f32) != value)) {
            diagnostics.push(loss("stdio.stl.single-precision", "coordinates are rounded to single precision"));
        }
        if snapshot.solid_name.len() > 80 {
            diagnostics.push(loss("stdio.stl.name-length", "the solid name is cut to 80 bytes"));
        }
        Ok(Carried { value: stl::encode_stl_binary(snapshot), diagnostics })
    }
}

/// 🛤️ The edges between `.stl` files and the artifact.
pub fn carrier_entries() -> &'static [semio_os_kernel::io::io_mechanism::IoEntry] {
    semio_s_artifact_stdio_contract::carrier_io_entries!(StlTextCarrier, StlBinaryCarrier)
}
//#endregion 🚚️Carrier

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn declaration(definition: semio_plugin::ArtifactDefinition) -> Result<semio_plugin::ArtifactDeclaration, semio_plugin::ArtifactDefinitionError> {
    let formats = formats()?;
    semio_plugin::ArtifactDeclaration::builder(definition)
        .schema(crate::schema::stl_artifact_schema_descriptor())
        .formats(formats)
        .snapshot_inference::<crate::schema::inferences::StlInference, _>(crate::schema::inferences::stl_artifact_inference_descriptor())
        .composers(crate::engine::io_registry::entries())
        .languages(pilot_languages())
        .document_codec_bare::<StlSnapshot, StlMutation>(STDIO_STL_DOCUMENT_SCHEMA, semio_framework_artifact_reference::Dialect { artifact_kind: "s.stdio.stl", standard: semio_framework_artifact_reference::StandardId("ascii"), subset: semio_framework_artifact_reference::SubsetId("*") })
        .try_build()
}

/// 📌️ Handcrafted facet grammars (text) and protocols (binary) for in-process execution — built
/// once and leaked to a `&'static` slice since `dsl::passthrough_hooks` isn't `const fn`, copied
/// verbatim (five `LanguageSpec` rows, one per role) from `crate::standards::
/// v_ascii::engine::register_pilot_languages`'s own `dsl::register_language(...)` call bodies.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn pilot_languages() -> &'static [semio_framework_dsl::LanguageSpec] {
    static LANGUAGES: std::sync::OnceLock<Vec<semio_framework_dsl::LanguageSpec>> = std::sync::OnceLock::new();
    LANGUAGES
        .get_or_init(|| {
            vec![
                semio_framework_dsl::LanguageSpec {
                    id: "stdio.stl",
                    extension: Some("stl"),
                    role: semio_framework_dsl::LanguageRole::Document,
                    grammar: Some(crate::standards::v_ascii::subsets::any::io::text::snapshot::COMPONENT_GRAMMAR_SEMIO),
                    grammar_path: Some(crate::standards::v_ascii::subsets::any::io::text::snapshot::COMPONENT_GRAMMAR_PATH),
                    protocol: Some(crate::standards::v_ascii::subsets::any::io::binary::snapshot::COMPONENT_PROTOCOL_SEMIO),
                    protocol_path: Some(crate::standards::v_ascii::subsets::any::io::binary::snapshot::COMPONENT_PROTOCOL_PATH),
                    hooks: semio_framework_dsl::passthrough_hooks("stdio.stl"),
                },
                semio_framework_dsl::LanguageSpec {
                    id: "stdio.stl.op",
                    extension: None,
                    role: semio_framework_dsl::LanguageRole::Ops,
                    grammar: Some(crate::standards::v_ascii::subsets::any::io::text::mutations::COMPONENT_GRAMMAR_SEMIO),
                    grammar_path: Some(crate::standards::v_ascii::subsets::any::io::text::mutations::COMPONENT_GRAMMAR_PATH),
                    protocol: Some(crate::standards::v_ascii::subsets::any::io::binary::mutations::COMPONENT_PROTOCOL_SEMIO),
                    protocol_path: Some(crate::standards::v_ascii::subsets::any::io::binary::mutations::COMPONENT_PROTOCOL_PATH),
                    hooks: semio_framework_dsl::passthrough_hooks("stdio.stl.op"),
                },
                semio_framework_dsl::LanguageSpec {
                    id: "stdio.stl.diff",
                    extension: None,
                    role: semio_framework_dsl::LanguageRole::Diff,
                    grammar: Some(crate::standards::v_ascii::subsets::any::io::text::diff::COMPONENT_GRAMMAR_SEMIO),
                    grammar_path: Some(crate::standards::v_ascii::subsets::any::io::text::diff::COMPONENT_GRAMMAR_PATH),
                    protocol: None,
                    protocol_path: None,
                    hooks: semio_framework_dsl::passthrough_hooks("stdio.stl.diff"),
                },
                semio_framework_dsl::LanguageSpec {
                    id: "stdio.stl.pack",
                    extension: None,
                    role: semio_framework_dsl::LanguageRole::Pack,
                    grammar: None,
                    grammar_path: None,
                    protocol: Some(crate::standards::v_ascii::subsets::any::io::binary::snapshot::COMPONENT_PROTOCOL_SEMIO),
                    protocol_path: Some(crate::standards::v_ascii::subsets::any::io::binary::snapshot::COMPONENT_PROTOCOL_PATH),
                    hooks: semio_framework_dsl::passthrough_hooks("stdio.stl.pack"),
                },
                semio_framework_dsl::LanguageSpec {
                    id: "stdio.stl.spr",
                    extension: None,
                    role: semio_framework_dsl::LanguageRole::Spr,
                    grammar: None,
                    grammar_path: None,
                    protocol: Some(crate::standards::v_ascii::subsets::any::io::binary::mutations::COMPONENT_PROTOCOL_SEMIO),
                    protocol_path: Some(crate::standards::v_ascii::subsets::any::io::binary::mutations::COMPONENT_PROTOCOL_PATH),
                    hooks: semio_framework_dsl::passthrough_hooks("stdio.stl.spr"),
                },
            ]
        })
        .as_slice()
}
//#endregion 🔖️Declaration
}
//#endregion 🧩️ArtifactItems9
