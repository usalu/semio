//! 🦘️ foreign hop, aggregated from the typed `Serializer<Fem2dSnapshot>`/`Deserializer<Fem2dSnapshot>`
//! 🚪️ IO `s.fem.fem2d` (1/🌐️any) — `io() -> IoDeclaration`: this subset's native codecs plus every
//! leaves under `📥️import/🧩️deserializers`/`📤️export/🧵️serializers`. Foreign io goes EXCLUSIVELY
//! through the framework's `io_mechanism` registry, reached from the sibling `🪆️subsets/🌐️any/🦀️.rs`'s
//! `io: io::io()` — the same wiring `🗒️note`/`🧱️block` use.
//!
//! The OLD `ComposerEntry`/`io_registry` export channel this file used to carry is DELETED, not
//! shimmed (ticket 26/09/06/FEM-PLUGIN-END-TO-END, W4). Both artifact kinds below advertise the schema's one
//! `FEM2D_IMPORT_STDIO_KINDS`/`FEM2D_EXPORT_STDIO_KINDS` pair.
//!
//! `derived_composition` below STAYS and is now native-only: it is the `ArtifactComposition` facet
//! `semio_plugin::derive_artifact_facets!` binds in the sibling `🧬️schema/🦀️.rs`, and every
//! foreign-format branch it used to carry now lives in a typed leaf instead.
//!
//! Format coverage (`🔀️exchange` holds the conversions, one leaf per format and direction mounts them):
//!
//! | foreign dialect | direction | fidelity | behaviour |
//! |---|---|---|---|
//! | `s.stdio.txt@utf-8/*` | both | `Exact` | this subset's own `.semio` DSL snapshot text |
//! | `s.stdio.json@rfc8259/*` | both | `Exact` | the `ToValue` record tree as compact rfc8259 |
//! | `s.stdio.csv@rfc4180/*` | both | `Lossy` | the node table as one file; the editor writes and reads every input and result table as zipped CSVs |
//! | `s.stdio.xlsx@ecma-376/*` | both | `Lossy` | one sheet per input table |
//! | `s.stdio.dxf@r12/*` | both | `Lossy` | export: the structure drawing in metres; import: straight lines as members |
//! | `s.stdio.svg@1.1/*`, `s.stdio.dwg@ac1024/*`, `s.stdio.pdf@1.7/*`, `s.stdio.png@1.2/*` | export | `Lossy` | the structure drawing |
//! | `s.stdio.stl@ascii/*`, `s.stdio.obj@3.0/*` | export | `Lossy` | regions and member prisms as a mesh |

//#region 🎹️DerivedComposition
pub mod derived_composition {
    use crate::standards::v1::subsets::any::io::Fem2dAnalyzer;
    use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::snapshot::Fem2dSnapshot;
    use {semio_plugin::io::AnalyzeSource,semio_plugin::ArtifactComposition,semio_plugin::io::ComposeError,semio_plugin::io::ComposeSource,semio_plugin::io::Composition,semio_framework_artifact_reference::Dialect,semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};

    const DIALECT: Dialect = Dialect { artifact_kind: "s.fem.fem2d", standard: StandardId("1"), subset: SubsetId("*") };

    /// 🎹️ The `ArtifactComposition` facet `derive_artifact_facets!` binds in `🧬️schema/🦀️.rs`.
    /// Native-only by design: foreign dialects are the `io_mechanism` entries in `io()` below, not
    /// composer sources.
    pub struct Fem2dComposerComposition;

    impl ArtifactComposition for Fem2dComposerComposition {
        type Snapshot = Fem2dSnapshot;
        const WRITES: Dialect = DIALECT;

        fn reads() -> &'static [Dialect] {
            &[DIALECT]
        }

        fn compose(sources: &[ComposeSource<'_>]) -> Result<Composition<Self::Snapshot>, ComposeError> {
            for source in sources {
                if source.dialect == DIALECT {
                    let native = match &source.payload {
                        AnalyzeSource::Text(t) => AnalyzeSource::Text(t),
                        AnalyzeSource::Binary(b) => AnalyzeSource::Binary(b),
                    };
                    let analysis = Fem2dAnalyzer::analyze(&[native]);
                    if let Some(value) = analysis.parts.snapshot {
                        let snapshot = Fem2dSnapshot::from_reference(value).map_err(|error| ComposeError { message: error.to_string(), diagnostics: Vec::new() })?;
                        return Ok(Composition { snapshot, confidence: analysis.confidence, diagnostics: analysis.diagnostics });
                    }
                }
            }
            Err(ComposeError { message: "Fem2dComposerComposition: no source in this artifact's own dialect".into(), diagnostics: Vec::new() })
        }
    }
}
pub use derived_composition::*;
//#endregion 🎹️DerivedComposition

//#region 🚫️GeometryImport

use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::FEM_2D_SCHEMA;

/// 🪪️ W2 packet P7 (26/08/16/ARTIFACT-VIEWERS-AND-EDITORS-PER-SUBSET): the canonical `ArtifactEditor`/
/// `ArtifactViewer::DIALECT` and composer dialect of this artifact — `artifact_kind` is the 3-part schema id
/// (`#[artifact_schema(id = "s.fem.fem2d")]` on `Fem2dSnapshot`), NOT the 2-part `ArtifactIdentity::parse("s.fem2d")`
/// string the artifact `definition()` uses. Lives in io, the lowest layer every editor, viewer and composer names.
pub const FEM2D_DIALECT: semio_plugin::app::Dialect = semio_plugin::app::Dialect { artifact_kind: "s.fem.fem2d", standard: semio_plugin::app::StandardId("1"), subset: semio_plugin::app::SubsetId::ANY };

/// 📥️ [`FEM2D_IMPORT_STDIO_KINDS`] as owned kind ids.
pub fn import_stdio_kinds() -> Vec<String> {
    semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::FEM2D_IMPORT_STDIO_KINDS.iter().map(|kind| (*kind).to_owned()).collect()
}

/// 📤️ [`FEM2D_EXPORT_STDIO_KINDS`] as owned kind ids.
pub fn export_stdio_kinds() -> Vec<String> {
    semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::FEM2D_EXPORT_STDIO_KINDS.iter().map(|kind| (*kind).to_owned()).collect()
}

/// 🪪️ The fem 2D model document kind — the id `fem2d_io`'s `ArtifactPresentation` already names (`2d.fem`),
/// with the ONE schema the hub's codec rows, document-open targets and genesis key on (`FEM_2D_SCHEMA`). Declared
/// beside [`computation_artifact_kind`], which stays the results kind `results:out` pins itself to.
pub fn document_artifact_kind() -> semio_plugin::ArtifactKindSpec {
    semio_plugin::ArtifactKindSpec {
        id: "2d.fem".into(),
        label: semio_ui_locale::LocalizedLabel::native("FEM 2D Model", "FEM-2D-Modell"),
        source_format: FEM_2D_SCHEMA.into(),
        component_kind: "fem2d".into(),
        dimension: "2d".into(),
        media_capability: semio_plugin::OsMediaCapability::MeshOnly,
        media_type: semio_plugin::MediaType { class: semio_plugin::MediaClass::TwoD, form: semio_plugin::MediaForm::Vector },
        schema: FEM_2D_SCHEMA.into(),
        export_formats: vec![],
        import_formats: vec![],
        export_stdio_kinds: export_stdio_kinds(),
        import_stdio_kinds: import_stdio_kinds(),
    }
}

/// 🔌️ The computed-results output artifact kind (`results:out`'s `kind_id`, see
/// `semio_s_artifact_fem_2d_editor_model_window::editor::fem2d::fem2d_io`) — the OS-catalog-level resource descriptor for
/// `computation.fem2d`; deliberately a different `media_type` (`Computation`×`Value`) than the PORT's
/// wire-level `Data`×`Value` (see WORKFLOWS-END-TO-END-TYPED-PORTS-REAL-SCHEMA-FLOW-CONFIG-ON-NODE's
/// port recipe). Lifted verbatim out of the pre-migration `fem2d_ui::create_fem2d_app`'s
/// `.artifact_kind(...)` call so the app's manifest can call this instead of inlining the literal.
pub fn computation_artifact_kind() -> semio_plugin::ArtifactKindSpec {
    semio_plugin::ArtifactKindSpec {
        id: "computation.fem2d".into(),
        label: semio_ui_locale::LocalizedLabel::native("FEM 2D Results", "FEM-2D-Ergebnisse"),
        source_format: "computation.fem2d".into(),
        component_kind: "fem2d-results".into(),
        dimension: "computation".into(),
        media_capability: semio_plugin::OsMediaCapability::MeshOnly,
        media_type: semio_plugin::MediaType { class: semio_plugin::MediaClass::Computation, form: semio_plugin::MediaForm::Value },
        schema: "computation.fem2d".into(),
        export_formats: vec![],
        import_formats: vec![],
        export_stdio_kinds: export_stdio_kinds(),
        import_stdio_kinds: import_stdio_kinds(),
    }
}

/// 📌️ Handcrafted facet grammars (text) and protocols (binary) for in-process execution — built once
/// and leaked to a `&'static` slice since `dsl::passthrough_hooks` isn't `const fn`, mirroring
/// `🗒️note`'s own `pilot_languages()` convention.
pub fn pilot_languages() -> &'static [semio_framework_dsl::LanguageSpec] {
    static LANGUAGES: std::sync::OnceLock<Vec<semio_framework_dsl::LanguageSpec>> = std::sync::OnceLock::new();
    LANGUAGES
        .get_or_init(|| {
            vec![
                semio_framework_dsl::LanguageSpec {
                    id: "fem.fem2d",
                    extension: Some("fem2d"),
                    role: semio_framework_dsl::LanguageRole::Document,
                    grammar: Some(semio_s_artifact_fem_2d_model::standards::v1::subsets::any::io::text::snapshot::COMPONENT_GRAMMAR_SEMIO),
                    grammar_path: Some(semio_s_artifact_fem_2d_model::standards::v1::subsets::any::io::text::snapshot::COMPONENT_GRAMMAR_PATH),
                    protocol: Some(semio_s_artifact_fem_2d_model::standards::v1::subsets::any::io::binary::snapshot::COMPONENT_PROTOCOL_SEMIO),
                    protocol_path: Some(semio_s_artifact_fem_2d_model::standards::v1::subsets::any::io::binary::snapshot::COMPONENT_PROTOCOL_PATH),
                    hooks: semio_framework_dsl::passthrough_hooks("fem.fem2d"),
                },
                semio_framework_dsl::LanguageSpec {
                    id: "fem.fem2d.op",
                    extension: None,
                    role: semio_framework_dsl::LanguageRole::Ops,
                    grammar: Some(semio_s_artifact_fem_2d_mutations::standards::v1::subsets::any::io::text::mutations::COMPONENT_GRAMMAR_SEMIO),
                    grammar_path: Some(semio_s_artifact_fem_2d_mutations::standards::v1::subsets::any::io::text::mutations::COMPONENT_GRAMMAR_PATH),
                    protocol: Some(semio_s_artifact_fem_2d_mutations::standards::v1::subsets::any::io::binary::mutations::COMPONENT_PROTOCOL_SEMIO),
                    protocol_path: Some(semio_s_artifact_fem_2d_mutations::standards::v1::subsets::any::io::binary::mutations::COMPONENT_PROTOCOL_PATH),
                    hooks: semio_framework_dsl::passthrough_hooks("fem.fem2d.op"),
                },
                semio_framework_dsl::LanguageSpec {
                    id: "fem.fem2d.diff",
                    extension: None,
                    role: semio_framework_dsl::LanguageRole::Diff,
                    grammar: Some(semio_s_artifact_fem_2d_diff::standards::v1::subsets::any::io::text::diff::COMPONENT_GRAMMAR_SEMIO),
                    grammar_path: Some(semio_s_artifact_fem_2d_diff::standards::v1::subsets::any::io::text::diff::COMPONENT_GRAMMAR_PATH),
                    protocol: None,
                    protocol_path: None,
                    hooks: semio_framework_dsl::passthrough_hooks("fem.fem2d.diff"),
                },
                semio_framework_dsl::LanguageSpec {
                    id: "fem2d.pack",
                    extension: None,
                    role: semio_framework_dsl::LanguageRole::Pack,
                    grammar: None,
                    grammar_path: None,
                    protocol: Some(semio_s_artifact_fem_2d_model::standards::v1::subsets::any::io::binary::snapshot::COMPONENT_PROTOCOL_SEMIO),
                    protocol_path: Some(semio_s_artifact_fem_2d_model::standards::v1::subsets::any::io::binary::snapshot::COMPONENT_PROTOCOL_PATH),
                    hooks: semio_framework_dsl::passthrough_hooks("fem2d.pack"),
                },
                semio_framework_dsl::LanguageSpec {
                    id: "fem2d.spr",
                    extension: None,
                    role: semio_framework_dsl::LanguageRole::Spr,
                    grammar: None,
                    grammar_path: None,
                    protocol: Some(semio_s_artifact_fem_2d_mutations::standards::v1::subsets::any::io::binary::mutations::COMPONENT_PROTOCOL_SEMIO),
                    protocol_path: Some(semio_s_artifact_fem_2d_mutations::standards::v1::subsets::any::io::binary::mutations::COMPONENT_PROTOCOL_PATH),
                    hooks: semio_framework_dsl::passthrough_hooks("fem2d.spr"),
                },
            ]
        })
        .as_slice()
}

//#region 🔖️ResetDocument
/// 🌱️ Builds a `Effect::LoadDocument` that swaps the live document to `scene` OUTSIDE undo
/// history — the sanctioned non-mutation path for a whole-document replace (file import,
/// load-example). Per `📓️taxonomy.md`, `SetSnapshot` is banned outright with NO replacement
/// mutation: whole-document replace is not expressible as an in-history `Mutation` at all. Every
/// former "replace the whole document" gesture in this package (`import_media`'s `"artifact:in"`,
/// `commands::set_active_example`) builds this effect instead of an `Emit::mutations([...])`.
/// The spr is a fresh, edit-free op-log for `scene` — a genesis envelope with no history to encode.
pub fn reset_document_effect(scene: &semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::snapshot::Fem2dSnapshot) -> semio_framework::kernel::Effect {
    let pack = <semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::snapshot::Fem2dSnapshot as pack::snapshot::ArtifactPack>::encode_pack(scene);
    let spr = ::semio_framework_async::poll::resolve_ready(store::os_store::text_format::empty_document_spr("fem2d", semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::FEM_2D_SCHEMA));
    semio_framework::kernel::Effect::LoadDocument { pack, spr }
}
//#endregion 🔖️ResetDocument

//#region 🔖️IoDeclaration
/// 🚪️ This subset's complete io declaration — the native `LanguagePair`s and `ArtifactCodec` plus
/// its typed foreign entries. `pilot_languages()` indices are fixed by that function's own
/// literal `vec![document, op, diff, pack, spr]` order, the same role→slot mapping `🗒️note`'s
/// `io()` uses.
pub fn io() -> semio_plugin::app::declarations::IoDeclaration {
    use crate::standards::v1::subsets::any::io::export::serializers::artifacts as export;
    use crate::standards::v1::subsets::any::io::import::deserializers::artifacts as import;
    use semio_s_artifact_fem_2d_mutations::standards::v1::subsets::any::schema::mutations::Fem2dMutation;
    use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::snapshot::Fem2dSnapshot;
    use crate::standards::v1::subsets::any::io::FEM2D_DIALECT;
    use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::FEM_2D_SCHEMA;
    use semio_os_kernel::io::io_mechanism::deserializer_entry;
    use semio_os_kernel::io::io_mechanism::serializer_entry;
    use semio_os_kernel::io::io_mechanism::IoEntry;
    use semio_plugin::app::declarations::IoDeclaration;
    use semio_plugin::app::declarations::LanguagePair;
    use semio_plugin::app::declarations::NativeCodecs;
    use std::sync::OnceLock;

    /// 🎹️ One vtable row per typed leaf — the single place this subset advertises what it can and
    /// cannot convert.
    fn entries() -> &'static [IoEntry] {
        static ENTRIES: OnceLock<Vec<IoEntry>> = OnceLock::new();
        ENTRIES
            .get_or_init(|| {
                vec![
                    serializer_entry::<Fem2dSnapshot, export::txt::v_utf_8::any::Fem2dIntoTxt>(FEM2D_DIALECT),
                    deserializer_entry::<Fem2dSnapshot, import::txt::v_utf_8::any::TxtIntoFem2d>(FEM2D_DIALECT),
                    serializer_entry::<Fem2dSnapshot, export::json::v_rfc8259::any::Fem2dIntoJson>(FEM2D_DIALECT),
                    deserializer_entry::<Fem2dSnapshot, import::json::v_rfc8259::any::JsonIntoFem2d>(FEM2D_DIALECT),
                    serializer_entry::<Fem2dSnapshot, export::csv::v_rfc4180::any::Fem2dIntoCsv>(FEM2D_DIALECT),
                    serializer_entry::<Fem2dSnapshot, export::stl::v_ascii::any::Fem2dIntoStl>(FEM2D_DIALECT),
                    serializer_entry::<Fem2dSnapshot, export::obj::v3_0::any::Fem2dIntoObj>(FEM2D_DIALECT),
                    serializer_entry::<Fem2dSnapshot, export::xlsx::v_ecma_376::any::Fem2dIntoXlsx>(FEM2D_DIALECT),
                    serializer_entry::<Fem2dSnapshot, export::svg::v1_1::any::Fem2dIntoSvg>(FEM2D_DIALECT),
                    serializer_entry::<Fem2dSnapshot, export::dxf::v_r12::any::Fem2dIntoDxf>(FEM2D_DIALECT),
                    serializer_entry::<Fem2dSnapshot, export::dwg::v_ac1024::any::Fem2dIntoDwg>(FEM2D_DIALECT),
                    serializer_entry::<Fem2dSnapshot, export::pdf::v1_7::any::Fem2dIntoPdf>(FEM2D_DIALECT),
                    serializer_entry::<Fem2dSnapshot, export::png::v1_2::any::Fem2dIntoPng>(FEM2D_DIALECT),
                    deserializer_entry::<Fem2dSnapshot, import::csv::v_rfc4180::any::CsvIntoFem2d>(FEM2D_DIALECT),
                    deserializer_entry::<Fem2dSnapshot, import::xlsx::v_ecma_376::any::XlsxIntoFem2d>(FEM2D_DIALECT),
                    deserializer_entry::<Fem2dSnapshot, import::dxf::v_r12::any::DxfIntoFem2d>(FEM2D_DIALECT),
                ]
            })
            .as_slice()
    }

    let langs = crate::standards::v1::subsets::any::io::pilot_languages();
    IoDeclaration {
        native: NativeCodecs {
            snapshot: LanguagePair { text: Some(&langs[0]), binary: Some(&langs[3]) },
            diff: LanguagePair { text: Some(&langs[2]), binary: None },
            mutations: LanguagePair { text: Some(&langs[1]), binary: Some(&langs[4]) },
            inferences: None,
            codec: store::native_artifact_codec::<Fem2dSnapshot>(FEM_2D_SCHEMA.to_string()),
        },
        entries: entries(),
    }
}
//#endregion 🔖️IoDeclaration

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests

pub mod derived_construction {
    use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::snapshot::Fem2dSnapshot;
    use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::snapshot::Fem2dSnapshotValue;
    use semio_s_artifact_fem_2d_diff::standards::v1::subsets::any::schema::diff::Fem2dDiff;
    use semio_s_artifact_fem_2d_mutations::standards::v1::subsets::any::schema::mutations::Fem2dMutation;
    use semio_plugin::ArtifactBuilder;

    /// 🏗️ The builder accumulates the explicit authoring rows and receives them into persistent ownership once, when the snapshot is built.
    #[derive(Clone, Debug, Default)]
    pub struct Fem2dBuilderConstruction {
        rows: Fem2dSnapshotValue,
        diagnostics: Vec<semio_framework_diagnostic::Diagnostic>,
    }

    impl ArtifactBuilder for Fem2dBuilderConstruction {
        type Snapshot = Fem2dSnapshot;
        type Mutation = Fem2dMutation;
        type Diff = Fem2dDiff;
        fn empty() -> Self {
            Self::default()
        }
        fn from_snapshot(snapshot: Self::Snapshot) -> Self {
            Self { rows: snapshot.to_reference(), diagnostics: Vec::new() }
        }
        fn from_text(text: &str) -> Result<Self, semio_framework_diagnostic::TextError> {
            Ok(Self::from_snapshot(<Fem2dSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(text)?))
        }
        fn from_binary(bytes: &[u8]) -> Result<Self, store::PackError> {
            Ok(Self::from_snapshot(<Fem2dSnapshot as pack::snapshot::ArtifactPack>::decode_pack(bytes)?))
        }
        fn mutate(mut self, mutation: Self::Mutation) -> (Self, protocol::MutationOutcome<Self::Diff>) {
            let outcome = <Self::Mutation as protocol::ColdMutation<Fem2dSnapshotValue>>::diff(&mutation, &self.rows);
            match protocol::apply_diff_cold(outcome.diff(), &self.rows) {
                Ok(rows) => self.rows = rows,
                Err(error) => self.diagnostics.push(semio_framework_diagnostic::Diagnostic::error("build.apply", semio_framework_diagnostic::TextSpan::at(1, 1), error.to_string())),
            }
            (self, outcome)
        }
        fn absorb(mut self, diff: Self::Diff) -> protocol::MutationApplyResult<Self> {
            self.rows = protocol::apply_diff_cold(&diff, &self.rows)?;
            Ok(self)
        }
        fn build(self) -> Result<Self::Snapshot, Vec<semio_framework_diagnostic::Diagnostic>> {
            if !self.diagnostics.is_empty() {
                return Err(self.diagnostics);
            }
            Fem2dSnapshot::from_reference(self.rows).map_err(|error| vec![semio_framework_diagnostic::Diagnostic::error("build.receive", semio_framework_diagnostic::TextSpan::at(1, 1), error.to_string())])
        }
    }
}
pub use derived_construction::*;

pub mod derived_analysis {
    use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::snapshot::Fem2dSnapshot;
    use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::snapshot::Fem2dSnapshotValue;
    use {semio_plugin::io::Analysis,semio_plugin::io::AnalyzeSource,semio_plugin::ArtifactAnalysis,semio_framework_artifact_reference::Dialect,semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};

    #[derive(Clone, Debug, Default)]
    pub struct Fem2dParts {
        pub snapshot: Option<Fem2dSnapshotValue>,
    }

    pub struct Fem2dAnalyzerAnalysis;

    impl ArtifactAnalysis for Fem2dAnalyzerAnalysis {
        type Parts = Fem2dParts;
        const DIALECT: Dialect = Dialect { artifact_kind: "s.fem.fem2d", standard: StandardId("1"), subset: SubsetId("*") };

        fn sniff(_source: &AnalyzeSource<'_>) -> semio_plugin::io::Confidence {
            semio_plugin::io::Confidence::Medium
        }

        fn analyze(sources: &[AnalyzeSource<'_>]) -> Analysis<Self::Parts> {
            let mut parts = Fem2dParts::default();
            let mut diagnostics = Vec::new();
            let mut confidence = semio_plugin::io::Confidence::High;
            for source in sources {
                match source {
                    AnalyzeSource::Text(text) => match <Fem2dSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(text) {
                        Ok(snapshot) => parts.snapshot = Some(snapshot.to_reference()),
                        Err(err) => {
                            confidence = semio_plugin::io::Confidence::Low;
                            diagnostics.push(semio_framework_diagnostic::Diagnostic::error("analyze.text", semio_framework_diagnostic::TextSpan::at(1, 1), err.to_string()));
                        }
                    },
                    AnalyzeSource::Binary(bytes) => match <Fem2dSnapshot as pack::snapshot::ArtifactPack>::decode_pack(bytes) {
                        Ok(snapshot) => parts.snapshot = Some(snapshot.to_reference()),
                        Err(err) => {
                            confidence = semio_plugin::io::Confidence::Low;
                            diagnostics.push(semio_framework_diagnostic::Diagnostic::error("analyze.binary", semio_framework_diagnostic::TextSpan::at(1, 1), err.to_string()));
                        }
                    },
                }
            }
            Analysis { parts, dialect: Self::DIALECT, confidence, diagnostics }
        }
    }
}
pub use derived_analysis::*;

semio_plugin::derive_artifact_facets!(
    pub spec Fem2dBuilderFacets {
        construction: Fem2dBuilderConstruction,
        analysis: Fem2dAnalyzerAnalysis,
        composition: Fem2dComposerComposition,
    }
    builder: Fem2dBuilder,
    analyzer: Fem2dAnalyzer,
    composer: Fem2dComposer,
);
