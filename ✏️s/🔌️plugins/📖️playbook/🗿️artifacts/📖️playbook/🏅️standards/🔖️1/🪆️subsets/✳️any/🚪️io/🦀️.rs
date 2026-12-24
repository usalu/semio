//! 🚪️ IO s.playbook (1/✳️any) — the declaration tree owns this table: every foreign leaf is a `Serializer<PlaybookSnapshot>` or
//! `Deserializer<PlaybookSnapshot>` registered via `serializer_entry`/`deserializer_entry`.

use crate::{PlaybookSnapshot, PLAYBOOK_DIALECT};
use semio_os_kernel::io::io_mechanism::{deserializer_entry, serializer_entry, IoEntry};

//#region 🔖️Io
/// 🚪️ Every foreign hop of a playbook.
pub fn entries() -> &'static [IoEntry] {
    use crate::standards::v1::subsets::any::io::export::serializers::artifacts as export;
    use crate::standards::v1::subsets::any::io::import::deserializers::artifacts as import;
    static ENTRIES: std::sync::OnceLock<Vec<IoEntry>> = std::sync::OnceLock::new();
    ENTRIES
        .get_or_init(|| {
            vec![
                deserializer_entry::<PlaybookSnapshot, import::txt::v_utf_8::any::TxtIntoPlaybook>(PLAYBOOK_DIALECT),
                serializer_entry::<PlaybookSnapshot, export::txt::v_utf_8::any::PlaybookIntoTxt>(PLAYBOOK_DIALECT),
                deserializer_entry::<PlaybookSnapshot, import::json::v_rfc8259::any::JsonIntoPlaybook>(PLAYBOOK_DIALECT),
                serializer_entry::<PlaybookSnapshot, export::json::v_rfc8259::any::PlaybookIntoJson>(PLAYBOOK_DIALECT),
                deserializer_entry::<PlaybookSnapshot, import::md::v_commonmark::any::MdIntoPlaybook>(PLAYBOOK_DIALECT),
                serializer_entry::<PlaybookSnapshot, export::md::v_commonmark::any::PlaybookIntoMd>(PLAYBOOK_DIALECT),
                deserializer_entry::<PlaybookSnapshot, import::docx::v_ecma_376::any::DocxIntoPlaybook>(PLAYBOOK_DIALECT),
                serializer_entry::<PlaybookSnapshot, export::docx::v_ecma_376::any::PlaybookIntoDocx>(PLAYBOOK_DIALECT),
                deserializer_entry::<PlaybookSnapshot, import::html::v_5::any::HtmlIntoPlaybook>(PLAYBOOK_DIALECT),
                serializer_entry::<PlaybookSnapshot, export::html::v_5::any::PlaybookIntoHtml>(PLAYBOOK_DIALECT),
                serializer_entry::<PlaybookSnapshot, export::pdf::v1_7::any::PlaybookIntoPdf>(PLAYBOOK_DIALECT),
            ]
        })
        .as_slice()
}

/// 📥️ The stdio kinds a playbook is read from.
pub fn import_stdio_kinds() -> &'static [&'static str] {
    crate::PLAYBOOK_IMPORT_STDIO_KINDS
}

/// 📤️ The stdio kinds a playbook is written to.
pub fn export_stdio_kinds() -> &'static [&'static str] {
    crate::PLAYBOOK_EXPORT_STDIO_KINDS
}
//#endregion 🔖️Io

//#region 🎹️DerivedComposition
pub mod derived_composition {
    use crate::standards::v1::subsets::any::io::PlaybookAnalyzer;
    use crate::PlaybookSnapshot;
    use {store::io::AnalyzeSource,semio_plugin::ArtifactComposition,store::io::ComposeError,store::io::ComposeSource,store::io::Composition,semio_framework_artifact_reference::Dialect,semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};

    const DIALECT: Dialect = Dialect { artifact_kind: "s.playbook.playbook", standard: StandardId("1"), subset: SubsetId("*") };

    pub struct PlaybookComposerComposition;

    impl ArtifactComposition for PlaybookComposerComposition {
        type Snapshot = PlaybookSnapshot;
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
                    let analysis = PlaybookAnalyzer::analyze(&[native]);
                    if let Some(snapshot) = analysis.parts.snapshot {
                        return Ok(Composition { snapshot, confidence: analysis.confidence, diagnostics: analysis.diagnostics });
                    }
                }
            }
            Err(ComposeError { message: "PlaybookComposerComposition: no source in a known read dialect".into(), diagnostics: Vec::new() })
        }
    }
}
pub use derived_composition::*;
//#endregion 🎹️DerivedComposition

pub mod binary {
    pub use semio_s_artifact_playbook_playbook_schema::standards::v1::subsets::any::io::binary::*;
    pub use semio_s_artifact_playbook_playbook_viewer::standards::v1::subsets::any::io::binary::diff;
    pub use semio_s_artifact_playbook_playbook_snapshot::standards::v1::subsets::any::io::binary::inferences;
}

#[path = "📝️text/🦀️.rs"]
pub mod text;



pub mod derived_construction {
    use crate::{PlaybookDiff, PlaybookMutation, PlaybookSnapshot};
    use semio_plugin::ArtifactBuilder;

    #[derive(Clone, Debug, Default)]
    pub struct PlaybookBuilderConstruction {
        snapshot: PlaybookSnapshot,
        diagnostics: Vec<semio_framework_diagnostic::Diagnostic>,
    }

    impl ArtifactBuilder for PlaybookBuilderConstruction {
        type Snapshot = PlaybookSnapshot;
        type Mutation = PlaybookMutation;
        type Diff = PlaybookDiff;
        fn empty() -> Self {
            Self { snapshot: PlaybookSnapshot::default(), diagnostics: Vec::new() }
        }
        fn from_snapshot(snapshot: Self::Snapshot) -> Self {
            Self { snapshot, diagnostics: Vec::new() }
        }
        fn from_text(text: &str) -> Result<Self, semio_framework_diagnostic::TextError> {
            Ok(Self::from_snapshot(<PlaybookSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(text)?))
        }
        fn from_binary(bytes: &[u8]) -> Result<Self, store::PackError> {
            Ok(Self::from_snapshot(<PlaybookSnapshot as pack::snapshot::ArtifactPack>::decode_pack(bytes)?))
        }
        fn mutate(mut self, mutation: Self::Mutation) -> (Self, protocol::MutationOutcome<Self::Diff>) {
            let outcome = <Self::Mutation as protocol::ColdMutation<Self::Snapshot>>::diff(&mutation, &self.snapshot);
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
    use crate::PlaybookSnapshot;
    use {store::io::Analysis,store::io::AnalyzeSource,semio_plugin::ArtifactAnalysis,semio_framework_artifact_reference::Dialect,semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};

    #[derive(Clone, Debug, Default)]
    pub struct PlaybookParts {
        pub snapshot: Option<PlaybookSnapshot>,
    }

    pub struct PlaybookAnalyzerAnalysis;

    impl ArtifactAnalysis for PlaybookAnalyzerAnalysis {
        type Parts = PlaybookParts;
        const DIALECT: Dialect = Dialect { artifact_kind: "s.playbook.playbook", standard: StandardId("1"), subset: SubsetId("*") };

        fn sniff(_source: &AnalyzeSource<'_>) -> semio_plugin::io::Confidence {
            semio_plugin::io::Confidence::Medium
        }

        fn analyze(sources: &[AnalyzeSource<'_>]) -> Analysis<Self::Parts> {
            let mut parts = PlaybookParts::default();
            let mut diagnostics = Vec::new();
            let mut confidence = semio_plugin::io::Confidence::High;
            for source in sources {
                match source {
                    AnalyzeSource::Text(text) => match <PlaybookSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(text) {
                        Ok(snapshot) => parts.snapshot = Some(snapshot),
                        Err(err) => {
                            confidence = semio_plugin::io::Confidence::Low;
                            diagnostics.push(semio_framework_diagnostic::Diagnostic::error("analyze.text", semio_framework_diagnostic::TextSpan::at(1, 1), err.to_string()));
                        }
                    },
                    AnalyzeSource::Binary(bytes) => match <PlaybookSnapshot as pack::snapshot::ArtifactPack>::decode_pack(bytes) {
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
    pub spec PlaybookBuilderFacets {
        construction: PlaybookBuilderConstruction,
        analysis: PlaybookAnalyzerAnalysis,
        composition: PlaybookComposerComposition,
    }
    builder: PlaybookBuilder,
    analyzer: PlaybookAnalyzer,
    composer: PlaybookComposer,
);
