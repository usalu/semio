//! 🚪️ IO s.imperative (1/✳️any) — registration now flows through 🎹️composer::register
//! (called once from the artifact root's `declaration()`), not per-leaf register().
pub fn import_stdio_kinds() -> &'static [&'static str] {
    semio_s_artifact_imperative_procedure_snapshot::PROCEDURE_IMPORT_STDIO_KINDS
}
pub fn export_stdio_kinds() -> &'static [&'static str] {
    semio_s_artifact_imperative_procedure_snapshot::PROCEDURE_EXPORT_STDIO_KINDS
}

//#region 🔖️Bootstrap
/// 🧩️ Relocated from the deleted `⚙️engine` (ticket 26/08/12/ENGINELESS-ARTIFACTS-AND-APP-STATE-MACHINES).
/// Placed beside `io_registry` rather than in the artifact root or the app: it has THREE callers across
/// two layers — the artifact root's `declaration()` (must warm the native-module registry before
/// building composers/inferences), the app's `🎚️config` (`crate::standards::v1::subsets::any::io::default_imperative_contributions_json`),
/// and the app engine's `ImperativeHost::from_scene`. An artifact must not depend on its app, so this
/// stays artifact-side where both the root and the app can reach it by qualified path.
pub fn default_imperative_contributions_json() -> String {
    static ENTRIES: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    ENTRIES
        .get_or_init(|| {
            let entries = vec![
                crate::extensions::effect::imperative_module_contribution(),
                crate::extensions::math::imperative_module_contribution(),
                crate::extensions::text::imperative_module_contribution(),
                crate::extensions::logic::imperative_module_contribution(),
                crate::extensions::control::imperative_module_contribution(),
            ];
            imperative_engine::contributions_json_from_entries(&entries)
        })
        .clone()
}

/// 🧵️ `Once`-guarded native-module registration — see `default_imperative_contributions_json`'s own
/// doc for why this lives here rather than the artifact root or the app. Widened to `pub` (was
/// `pub(crate)` while confined to the artifact crate) because the app engine's `ImperativeHost` is now
/// its second caller.
pub fn bootstrap_imperative_runtime() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        imperative_engine::register_native_imperative_module("imperative-extension-effect", crate::extensions::effect::register);
        imperative_engine::register_native_imperative_module("imperative-extension-math", crate::extensions::math::register);
        imperative_engine::register_native_imperative_module("imperative-extension-text", crate::extensions::text::register);
        imperative_engine::register_native_imperative_module("imperative-extension-logic", crate::extensions::logic::register);
        imperative_engine::register_default_imperative_contributions(default_imperative_contributions_json);
        imperative_engine::sync_imperative_module_contributions(&default_imperative_contributions_json());
    });
}
//#endregion 🔖️Bootstrap

//#region 🎹️DerivedComposition
pub mod derived_composition {
    use crate::ProcedureSnapshot;
    use {semio_plugin::io::AnalyzeSource,semio_plugin::ArtifactComposition,semio_plugin::io::ComposeError,semio_plugin::io::ComposeSource,semio_plugin::io::Composition,semio_framework_artifact_reference::Dialect};

    use super::io_registry::{DIALECT_DOCX, DIALECT_HTML, DIALECT_JSON, DIALECT_MD, DIALECT_TXT, PROCEDURE_DIALECT as DIALECT};

    type Leaf = fn(&[u8]) -> Result<ProcedureSnapshot, semio_framework_diagnostic::TextError>;

    fn leaves() -> [(Dialect, Leaf); 5] {
        use crate::standards::v1::subsets::any::io::import::deserializers::artifacts as import;
        [
            (DIALECT_JSON, import::json::v_rfc8259::any::deserialize_bytes),
            (DIALECT_MD, import::md::v_commonmark::any::deserialize_bytes),
            (DIALECT_DOCX, import::docx::v_ecma_376::any::deserialize_bytes),
            (DIALECT_HTML, import::html::v_5::any::deserialize_bytes),
            (DIALECT_TXT, import::txt::v_utf_8::any::deserialize_bytes),
        ]
    }

    pub struct ProcedureComposerComposition;

    impl ArtifactComposition for ProcedureComposerComposition {
        type Snapshot = ProcedureSnapshot;
        const WRITES: Dialect = DIALECT;

        fn reads() -> &'static [Dialect] {
            &[DIALECT, DIALECT_JSON, DIALECT_MD, DIALECT_DOCX, DIALECT_HTML, DIALECT_TXT]
        }

        fn compose(sources: &[ComposeSource<'_>]) -> Result<Composition<Self::Snapshot>, ComposeError> {
            for source in sources {
                if source.dialect == DIALECT {
                    let snapshot = match &source.payload {
                        AnalyzeSource::Text(text) => <ProcedureSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(text).map_err(|error| ComposeError { message: error.to_string(), diagnostics: Vec::new() })?,
                        AnalyzeSource::Binary(bytes) => <ProcedureSnapshot as pack::snapshot::ArtifactPack>::decode_pack(bytes).map_err(|error| ComposeError { message: error.to_string(), diagnostics: Vec::new() })?,
                    };
                    return Ok(Composition { snapshot, confidence: semio_plugin::io::Confidence::High, diagnostics: Vec::new() });
                }
                if let Some((_, leaf)) = leaves().into_iter().find(|(dialect, _)| *dialect == source.dialect) {
                    let bytes: Vec<u8> = match &source.payload {
                        AnalyzeSource::Text(t) => t.as_bytes().to_vec(),
                        AnalyzeSource::Binary(b) => b.to_vec(),
                    };
                    if let Ok(snapshot) = leaf(&bytes) {
                        return Ok(Composition { snapshot, confidence: semio_plugin::io::Confidence::Medium, diagnostics: Vec::new() });
                    }
                }
            }
            Err(ComposeError { message: "ProcedureComposerComposition: no source in a known read dialect".into(), diagnostics: Vec::new() })
        }
    }
}
pub use derived_composition::*;
//#endregion 🎹️DerivedComposition

//#region 🚪️DerivedIoRegistry
/// 🚪️ Relocated from the deleted `⚙️engine` (ticket 26/08/12/ENGINELESS-ARTIFACTS-AND-APP-STATE-MACHINES).
/// The artifact root's own `io_registry` (a `&'static [&'static ComposerEntry]` view) wraps THIS
/// module's `entries()` (`&'static [ComposerEntry]`, owning storage) — deliberately different return
/// types; do not conflate them when qualifying paths.
pub mod io_registry {
    use crate::standards::v1::subsets::any::io::exchange::{diagnostics, export_snapshot, ProcedureFileFormat};
    use crate::standards::v1::subsets::any::io::ProcedureComposer as ProcedureAnyComposer;
    use {semio_plugin::composer_entry_of,semio_plugin::io::ComposeError,semio_plugin::io::ComposedArtifact,semio_plugin::io::ComposerEntry,semio_framework_artifact_reference::Dialect,semio_plugin::io::ErasedComposeSource,semio_plugin::io::IoPayload,semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};
    use std::sync::OnceLock;

    static ENTRIES: OnceLock<Vec<ComposerEntry>> = OnceLock::new();

    //#region 🔖️ExportEntries
    /// 🗄️ One export entry per foreign format: the artifact's `🚪️io/📤️export` leaves as `ComposerEntry` rows that read
    /// this artifact's dialect and write the target's.
    pub const PROCEDURE_DIALECT: Dialect = Dialect { artifact_kind: "s.imperative.procedure", standard: StandardId("1"), subset: SubsetId("*") };
    pub const DIALECT_JSON: Dialect = Dialect { artifact_kind: "s.stdio.json", standard: StandardId("rfc8259"), subset: SubsetId("*") };
    pub const DIALECT_MD: Dialect = Dialect { artifact_kind: "s.stdio.md", standard: StandardId("commonmark"), subset: SubsetId("*") };
    pub const DIALECT_DOCX: Dialect = Dialect { artifact_kind: "s.stdio.docx", standard: StandardId("ecma-376"), subset: SubsetId("*") };
    pub const DIALECT_HTML: Dialect = Dialect { artifact_kind: "s.stdio.html", standard: StandardId("5"), subset: SubsetId("*") };
    pub const DIALECT_PDF: Dialect = Dialect { artifact_kind: "s.stdio.pdf", standard: StandardId("1.4"), subset: SubsetId("*") };
    pub const DIALECT_TXT: Dialect = Dialect { artifact_kind: "s.stdio.txt", standard: StandardId("utf-8"), subset: SubsetId("*") };

    fn rebuild_native_snapshot(sources: &[ErasedComposeSource]) -> Result<crate::ProcedureSnapshot, ComposeError> {
        if let Some(source) = sources.iter().find(|s| s.dialect == PROCEDURE_DIALECT) {
            return match &source.payload {
                IoPayload::Text(text) => <crate::ProcedureSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(text).map_err(|error| ComposeError { message: error.to_string(), diagnostics: Vec::new() }),
                IoPayload::Binary(bytes) => <crate::ProcedureSnapshot as pack::snapshot::ArtifactPack>::decode_pack(bytes).map_err(|error| ComposeError { message: error.to_string(), diagnostics: Vec::new() }),
            };
        }
        if let Some(source) = sources.iter().find(|s| s.dialect == DIALECT_JSON) {
            let bytes: Vec<u8> = match &source.payload {
                IoPayload::Text(t) => t.as_bytes().to_vec(),
                IoPayload::Binary(b) => b.clone(),
            };
            return crate::standards::v1::subsets::any::io::import::deserializers::artifacts::json::v_rfc8259::any::deserialize_bytes(&bytes).map_err(|e| ComposeError { message: e.to_string(), diagnostics: Vec::new() });
        }
        Err(ComposeError { message: "ProcedureComposer export: no native or json-bridge source provided".into(), diagnostics: Vec::new() })
    }

    fn exported(sources: &[ErasedComposeSource], dialect: Dialect, format: ProcedureFileFormat) -> Result<ComposedArtifact, ComposeError> {
        let snapshot = rebuild_native_snapshot(sources)?;
        let file = export_snapshot(&snapshot, format).map_err(|error| ComposeError { message: error.to_string(), diagnostics: Vec::new() })?;
        Ok(ComposedArtifact { dialect, payload: IoPayload::Binary(file.bytes), diagnostics: diagnostics(&file.notices), confidence: semio_plugin::io::Confidence::Medium })
    }

    fn compose_export_json(sources: &[ErasedComposeSource]) -> semio_plugin::ComposeFuture<'_> {
        Box::pin(async move {
            let snapshot = rebuild_native_snapshot(sources)?;
            let bytes = crate::standards::v1::subsets::any::io::export::serializers::artifacts::json::v_rfc8259::any::serialize_bytes(&snapshot).map_err(|e| ComposeError { message: e.to_string(), diagnostics: Vec::new() })?;
            Ok(ComposedArtifact { dialect: DIALECT_JSON, payload: IoPayload::Binary(bytes), diagnostics: Vec::new(), confidence: semio_plugin::io::Confidence::Medium })
        })
    }

    fn compose_export_md(sources: &[ErasedComposeSource]) -> semio_plugin::ComposeFuture<'_> {
        Box::pin(async move { exported(sources, DIALECT_MD, ProcedureFileFormat::Md) })
    }

    fn compose_export_docx(sources: &[ErasedComposeSource]) -> semio_plugin::ComposeFuture<'_> {
        Box::pin(async move { exported(sources, DIALECT_DOCX, ProcedureFileFormat::Docx) })
    }

    fn compose_export_html(sources: &[ErasedComposeSource]) -> semio_plugin::ComposeFuture<'_> {
        Box::pin(async move { exported(sources, DIALECT_HTML, ProcedureFileFormat::Html) })
    }

    fn compose_export_pdf(sources: &[ErasedComposeSource]) -> semio_plugin::ComposeFuture<'_> {
        Box::pin(async move { exported(sources, DIALECT_PDF, ProcedureFileFormat::Pdf) })
    }

    fn compose_export_txt(sources: &[ErasedComposeSource]) -> semio_plugin::ComposeFuture<'_> {
        Box::pin(async move { exported(sources, DIALECT_TXT, ProcedureFileFormat::Txt) })
    }
    //#endregion 🔖️ExportEntries

    pub fn entries() -> &'static [ComposerEntry] {
        ENTRIES
            .get_or_init(|| {
                vec![
                    composer_entry_of::<ProcedureAnyComposer>(),
                    ComposerEntry { writes: DIALECT_JSON, reads: &[PROCEDURE_DIALECT], compose: compose_export_json },
                    ComposerEntry { writes: DIALECT_MD, reads: &[PROCEDURE_DIALECT], compose: compose_export_md },
                    ComposerEntry { writes: DIALECT_DOCX, reads: &[PROCEDURE_DIALECT], compose: compose_export_docx },
                    ComposerEntry { writes: DIALECT_HTML, reads: &[PROCEDURE_DIALECT], compose: compose_export_html },
                    ComposerEntry { writes: DIALECT_PDF, reads: &[PROCEDURE_DIALECT], compose: compose_export_pdf },
                    ComposerEntry { writes: DIALECT_TXT, reads: &[PROCEDURE_DIALECT], compose: compose_export_txt },
                ]
            })
            .as_slice()
    }
}
//#endregion 🚪️DerivedIoRegistry

pub mod binary {
    pub use semio_s_artifact_imperative_procedure_schema::standards::v1::subsets::any::io::binary::*;
    pub use semio_s_artifact_imperative_procedure_viewer::standards::v1::subsets::any::io::binary::diff;
    pub use semio_s_artifact_imperative_procedure_snapshot::standards::v1::subsets::any::io::binary::inferences;
    pub use semio_s_artifact_imperative_procedure_snapshot::standards::v1::subsets::any::io::binary::mutations;
}

#[path = "📝️text/🦀️.rs"]
pub mod text;

#[path = "🧿️hubs/🦀️.rs"]
pub mod hubs;



pub mod derived_construction {
    use crate::schema::diff::ProcedureDiff;
    use crate::schema::mutations::ProcedureMutation;
    use crate::schema::snapshot::ProcedureSnapshot;
    use semio_plugin::ArtifactBuilder;

    #[derive(Clone, Debug, Default)]
    pub struct ProcedureBuilderConstruction {
        snapshot: ProcedureSnapshot,
        diagnostics: Vec<semio_framework_diagnostic::Diagnostic>,
    }

    impl ArtifactBuilder for ProcedureBuilderConstruction {
        type Snapshot = ProcedureSnapshot;
        type Mutation = ProcedureMutation;
        type Diff = ProcedureDiff;
        fn empty() -> Self {
            Self { snapshot: ProcedureSnapshot::default(), diagnostics: Vec::new() }
        }
        fn from_snapshot(snapshot: Self::Snapshot) -> Self {
            Self { snapshot, diagnostics: Vec::new() }
        }
        fn from_text(text: &str) -> Result<Self, semio_framework_diagnostic::TextError> {
            Ok(Self { snapshot: <ProcedureSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(text)?, diagnostics: Vec::new() })
        }
        fn from_binary(bytes: &[u8]) -> Result<Self, store::PackError> {
            Ok(Self { snapshot: <ProcedureSnapshot as pack::snapshot::ArtifactPack>::decode_pack(bytes)?, diagnostics: Vec::new() })
        }
        fn mutate(mut self, mutation: Self::Mutation) -> (Self, protocol::MutationOutcome<Self::Diff>) {
            let outcome = <ProcedureMutation as protocol::ColdMutation<ProcedureSnapshot>>::diff(&mutation, &self.snapshot);
            match protocol::apply_diff_cold(outcome.diff(), &self.snapshot) {
                Ok(snapshot) => self.snapshot = snapshot,
                Err(error) => self.diagnostics.push(semio_framework_diagnostic::Diagnostic::error("build.apply", semio_framework_diagnostic::TextSpan::at(1, 1), error.to_string())),
            }
            (self, outcome)
        }
        fn absorb(mut self, diff: Self::Diff) -> protocol::MutationApplyResult<Self> {
            let snapshot = protocol::apply_diff_cold(&diff, &self.snapshot)?;
            self.snapshot = snapshot;
            Ok(self)
        }
        fn build(self) -> Result<Self::Snapshot, Vec<semio_framework_diagnostic::Diagnostic>> {
            if self.diagnostics.is_empty() {
                Ok(self.snapshot)
            } else {
                Err(self.diagnostics)
            }
        }
    }
}
pub use derived_construction::*;

pub mod derived_analysis {
    use crate::ProcedureSnapshot;
    use {semio_plugin::io::Analysis,semio_plugin::io::AnalyzeSource,semio_plugin::ArtifactAnalysis,semio_framework_artifact_reference::Dialect,semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};

    #[derive(Clone, Debug, Default)]
    pub struct ProcedureParts {
        pub snapshot: Option<ProcedureSnapshot>,
    }

    pub struct ProcedureAnalyzerAnalysis;

    impl ArtifactAnalysis for ProcedureAnalyzerAnalysis {
        type Parts = ProcedureParts;
        const DIALECT: Dialect = Dialect { artifact_kind: "s.imperative.procedure", standard: StandardId("1"), subset: SubsetId("*") };

        fn sniff(_source: &AnalyzeSource<'_>) -> semio_plugin::io::Confidence {
            semio_plugin::io::Confidence::Medium
        }

        fn analyze(sources: &[AnalyzeSource<'_>]) -> Analysis<Self::Parts> {
            let mut parts = ProcedureParts::default();
            let mut diagnostics = Vec::new();
            let mut confidence = semio_plugin::io::Confidence::High;
            for source in sources {
                match source {
                    AnalyzeSource::Text(text) => match <ProcedureSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(text) {
                        Ok(snapshot) => parts.snapshot = Some(snapshot),
                        Err(err) => {
                            confidence = semio_plugin::io::Confidence::Low;
                            diagnostics.push(semio_framework_diagnostic::Diagnostic::error("analyze.text", semio_framework_diagnostic::TextSpan::at(1, 1), err.to_string()));
                        }
                    },
                    AnalyzeSource::Binary(bytes) => match <ProcedureSnapshot as pack::snapshot::ArtifactPack>::decode_pack(bytes) {
                        Ok(snapshot) => parts.snapshot = Some(snapshot),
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
    pub spec ProcedureBuilderFacets {
        construction: ProcedureBuilderConstruction,
        analysis: ProcedureAnalyzerAnalysis,
        composition: ProcedureComposerComposition,
    }
    builder: ProcedureBuilder,
    analyzer: ProcedureAnalyzer,
    composer: ProcedureComposer,
);
