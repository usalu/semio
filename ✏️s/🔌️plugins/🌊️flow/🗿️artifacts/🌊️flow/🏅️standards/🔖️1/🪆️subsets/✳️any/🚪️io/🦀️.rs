//! 🚪️ IO s.flow (1/✳️any) — the artifact declaration owns this composer table.
pub fn import_stdio_kinds() -> &'static [&'static str] {
    semio_s_artifact_flow_flow_schema::FLOW_IMPORT_STDIO_KINDS
}
pub fn export_stdio_kinds() -> &'static [&'static str] {
    semio_s_artifact_flow_flow_schema::FLOW_EXPORT_STDIO_KINDS
}
pub fn flow_to_wire(from: &crate::FlowSnapshot) -> Vec<u8> {
    pack::snapshot::ArtifactPack::encode_pack(from)
}
pub fn flow_from_wire(bytes: &[u8]) -> Result<crate::FlowSnapshot, store::PackError> {
    <crate::FlowSnapshot as pack::snapshot::ArtifactPack>::decode_pack(bytes)
}
/// 🩺️ What a graph format could not hold, as warnings.
fn notice_diagnostics(notices: &[semio_s_artifact_flow_flow_exchange::Notice]) -> Vec<semio_framework_diagnostic::Diagnostic> {
    notices
        .iter()
        .map(|notice| {
            let mut diagnostic = semio_framework_diagnostic::Diagnostic::error(notice.code, semio_framework_diagnostic::TextSpan::at(1, 1), notice.english.clone());
            diagnostic.severity = semio_framework_diagnostic::Severity::Warning;
            diagnostic
        })
        .collect()
}
//#region 🎹️DerivedComposition
pub mod derived_composition {
    use crate::standards::v1::subsets::any::io::FlowAnalyzer;
    use crate::FlowSnapshot;
    use {store::io::AnalyzeSource,semio_plugin::ArtifactComposition,store::io::ComposeError,store::io::ComposeSource,store::io::Composition,semio_framework_artifact_reference::Dialect,semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};

    const DIALECT: Dialect = Dialect { artifact_kind: "s.flow.flow", standard: StandardId("1"), subset: SubsetId("*") };
    const DEP_JSON: Dialect = Dialect { artifact_kind: "s.stdio.json", standard: StandardId("rfc8259"), subset: SubsetId("*") };
    const DEP_TXT: Dialect = Dialect { artifact_kind: "s.stdio.txt", standard: StandardId("utf-8"), subset: SubsetId("*") };

    const DEP_XML: Dialect = Dialect { artifact_kind: "s.stdio.xml", standard: StandardId("1.0"), subset: SubsetId("*") };

    pub struct FlowComposerComposition;

    impl ArtifactComposition for FlowComposerComposition {
        type Snapshot = FlowSnapshot;
        const WRITES: Dialect = DIALECT;

        fn reads() -> &'static [Dialect] {
            &[DIALECT, DEP_JSON, DEP_TXT, DEP_XML]
        }

        fn compose(sources: &[ComposeSource<'_>]) -> Result<Composition<Self::Snapshot>, ComposeError> {
            for source in sources {
                if source.dialect == DIALECT {
                    let native = match &source.payload {
                        AnalyzeSource::Text(t) => AnalyzeSource::Text(*t),
                        AnalyzeSource::Binary(b) => AnalyzeSource::Binary(*b),
                    };
                    let analysis = FlowAnalyzer::analyze(&[native]);
                    if let Some(snapshot) = analysis.parts.snapshot {
                        return Ok(Composition { snapshot, confidence: analysis.confidence, diagnostics: analysis.diagnostics });
                    }
                }
                if source.dialect == DEP_JSON {
                    let text: Option<String> = match &source.payload {
                        AnalyzeSource::Text(t) => Some(t.to_string()),
                        AnalyzeSource::Binary(b) => std::str::from_utf8(b).ok().map(|s| s.to_string()),
                    };
                    if let Some(text) = text {
                        if let Ok(snapshot) = crate::standards::v1::subsets::any::io::import::deserializers::artifacts::json::v_rfc8259::any::deserialize_text(&text) {
                            return Ok(Composition { snapshot, confidence: semio_plugin::io::Confidence::Medium, diagnostics: Vec::new() });
                        }
                    }
                }
                if source.dialect == DEP_TXT {
                    let bytes: Vec<u8> = match &source.payload {
                        AnalyzeSource::Text(t) => t.as_bytes().to_vec(),
                        AnalyzeSource::Binary(b) => b.to_vec(),
                    };
                    if let Ok(snapshot) = crate::standards::v1::subsets::any::io::import::deserializers::artifacts::txt::v_utf_8::any::deserialize_bytes(&bytes) {
                        return Ok(Composition { snapshot, confidence: semio_plugin::io::Confidence::Medium, diagnostics: Vec::new() });
                    }
                }
                if source.dialect == DEP_XML {
                    let bytes: &[u8] = match &source.payload {
                        AnalyzeSource::Text(t) => t.as_bytes(),
                        AnalyzeSource::Binary(b) => b,
                    };
                    if let Ok((snapshot, notices)) = semio_s_artifact_flow_flow_exchange::import_xml::deserialize_bytes(bytes) {
                        return Ok(Composition { snapshot, confidence: semio_plugin::io::Confidence::Medium, diagnostics: super::notice_diagnostics(&notices) });
                    }
                }
            }
            Err(ComposeError { message: "FlowComposerComposition: no source in a known read dialect".into(), diagnostics: Vec::new() })
        }
    }
}
pub use derived_composition::*;
//#endregion 🎹️DerivedComposition

//#region 🚪️DerivedIoRegistry
pub mod io_registry {
    use crate::standards::v1::subsets::any::io::FlowBuilder as FlowAnyBuilder;
    use crate::standards::v1::subsets::any::io::FlowComposer as FlowAnyComposer;
    use {semio_plugin::composer_entry_of,semio_plugin::ArtifactBuilder,store::io::ComposeError,semio_plugin::app::ComposedArtifact,semio_plugin::app::ComposerEntry,semio_framework_artifact_reference::Dialect,semio_plugin::app::ErasedComposeSource,semio_plugin::app::IoPayload,semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};
    use std::sync::OnceLock;

    static ENTRIES: OnceLock<Vec<ComposerEntry>> = OnceLock::new();

    //#region 🔖️ExportEntries
    /// 🗄️ Ticket 26/08/10/STDIO-ARTIFACTS-AND-IO W15: the typed registry (W11-W14) only ever grew
    /// IMPORT-direction entries (each composer's own `reads()`) -- nothing registers the REVERSE
    /// ("this domain artifact can be exported AS format Y"), because `ArtifactComposer` only models
    /// "produce my own snapshot." These entries wrap the artifact's EXISTING `🚪️io/📤️export/🧵️serializers`
    /// leaves (which already convert this artifact's snapshot straight to target-format bytes/text) as
    /// their own `ComposerEntry` rows: `writes` = the target format's dialect, `reads` = just this
    /// artifact's own dialect. `register_composer_entries` already inserts BOTH an Import key (target
    /// reads from us) and an Export key (we export to target) per entry, so no framework change was
    /// needed, only populating the missing direction. Generated by generators/w15_add_export_entries.py
    /// -- hand-validated pattern on note/json first (see that file's own tests), pilot kept as reference.
    const FLOW_DIALECT: Dialect = Dialect { artifact_kind: "s.flow.flow", standard: StandardId("1"), subset: SubsetId("*") };
    const FLOW_JSON_BRIDGE_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.json", standard: StandardId("rfc8259"), subset: SubsetId("*") };

    fn rebuild_native_snapshot(sources: &[ErasedComposeSource]) -> Result<crate::FlowSnapshot, ComposeError> {
        if let Some(source) = sources.iter().find(|s| s.dialect == FLOW_DIALECT) {
            let builder = match &source.payload {
                IoPayload::Text(t) => FlowAnyBuilder::from_text(t).map_err(|e| ComposeError { message: e.to_string(), diagnostics: Vec::new() })?,
                IoPayload::Binary(b) => FlowAnyBuilder::from_binary(b).map_err(|e| ComposeError { message: e.to_string(), diagnostics: Vec::new() })?,
            };
            return builder.build().map_err(|diagnostics| ComposeError { message: "FlowComposer export: build() failed".into(), diagnostics });
        }
        if let Some(source) = sources.iter().find(|s| s.dialect == FLOW_JSON_BRIDGE_DIALECT) {
            let text = match &source.payload {
                IoPayload::Text(t) => t.clone(),
                IoPayload::Binary(b) => String::from_utf8_lossy(b).into_owned(),
            };
            return crate::standards::v1::subsets::any::io::import::deserializers::artifacts::json::v_rfc8259::any::deserialize_text(&text).map_err(|e| ComposeError { message: e.to_string(), diagnostics: Vec::new() });
        }
        Err(ComposeError { message: "FlowComposer export: no native or json-bridge source provided".into(), diagnostics: Vec::new() })
    }
    const EXPORT_JSON_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.json", standard: StandardId("rfc8259"), subset: SubsetId("*") };
    fn compose_export_json(sources: &[ErasedComposeSource]) -> semio_plugin::ComposeFuture<'_> {
        Box::pin(async move {
            let snapshot = rebuild_native_snapshot(sources)?;
            let text = crate::standards::v1::subsets::any::io::export::serializers::artifacts::json::v_rfc8259::any::serialize_text(&snapshot).map_err(|e| ComposeError { message: e.to_string(), diagnostics: Vec::new() })?;
            Ok(ComposedArtifact { dialect: EXPORT_JSON_DIALECT, payload: IoPayload::Text(text), diagnostics: Vec::new(), confidence: semio_plugin::io::Confidence::Medium })
        })
    }
    macro_rules! graph_export_entry {
        ($compose:ident, $dialect:ident, $kind:literal, $standard:literal, $leaf:ident, $payload:expr) => {
            const $dialect: Dialect = Dialect { artifact_kind: $kind, standard: StandardId($standard), subset: SubsetId("*") };
            fn $compose(sources: &[ErasedComposeSource]) -> semio_plugin::ComposeFuture<'_> {
                Box::pin(async move {
                    let snapshot = rebuild_native_snapshot(sources)?;
                    let exported = semio_s_artifact_flow_flow_exchange::$leaf::serialize_bytes(&snapshot).map_err(|e| ComposeError { message: e.to_string(), diagnostics: Vec::new() })?;
                    let diagnostics = super::notice_diagnostics(&exported.notices);
                    let payload: fn(Vec<u8>) -> IoPayload = $payload;
                    Ok(ComposedArtifact { dialect: $dialect, payload: payload(exported.bytes), diagnostics, confidence: semio_plugin::io::Confidence::Medium })
                })
            }
        };
    }
    fn text_payload(bytes: Vec<u8>) -> IoPayload {
        IoPayload::Text(String::from_utf8_lossy(&bytes).into_owned())
    }
    graph_export_entry!(compose_export_xml, EXPORT_XML_DIALECT, "s.stdio.xml", "1.0", export_xml, text_payload);
    graph_export_entry!(compose_export_csv, EXPORT_CSV_DIALECT, "s.stdio.csv", "rfc4180", export_csv, text_payload);
    graph_export_entry!(compose_export_xlsx, EXPORT_XLSX_DIALECT, "s.stdio.xlsx", "ecma-376", export_xlsx, IoPayload::Binary);
    graph_export_entry!(compose_export_svg, EXPORT_SVG_DIALECT, "s.stdio.svg", "1.1", export_svg, text_payload);
    graph_export_entry!(compose_export_pdf, EXPORT_PDF_DIALECT, "s.stdio.pdf", "1.7", export_pdf, IoPayload::Binary);
    graph_export_entry!(compose_export_png, EXPORT_PNG_DIALECT, "s.stdio.png", "1.2", export_png, IoPayload::Binary);
    //#endregion 🔖️ExportEntries

    pub fn entries() -> &'static [ComposerEntry] {
        ENTRIES
            .get_or_init(|| {
                vec![
                    composer_entry_of::<FlowAnyComposer>(),
                    ComposerEntry { writes: EXPORT_JSON_DIALECT, reads: &[FLOW_DIALECT], compose: compose_export_json },
                    ComposerEntry { writes: EXPORT_XML_DIALECT, reads: &[FLOW_DIALECT], compose: compose_export_xml },
                    ComposerEntry { writes: EXPORT_CSV_DIALECT, reads: &[FLOW_DIALECT], compose: compose_export_csv },
                    ComposerEntry { writes: EXPORT_XLSX_DIALECT, reads: &[FLOW_DIALECT], compose: compose_export_xlsx },
                    ComposerEntry { writes: EXPORT_SVG_DIALECT, reads: &[FLOW_DIALECT], compose: compose_export_svg },
                    ComposerEntry { writes: EXPORT_PDF_DIALECT, reads: &[FLOW_DIALECT], compose: compose_export_pdf },
                    ComposerEntry { writes: EXPORT_PNG_DIALECT, reads: &[FLOW_DIALECT], compose: compose_export_png },
                ]
            })
            .as_slice()
    }
}
//#endregion 🚪️DerivedIoRegistry



pub mod text {
    pub use semio_s_artifact_flow_flow_tests::standards::v1::subsets::any::io::text::*;
    pub use semio_s_artifact_flow_flow_diff::standards::v1::subsets::any::io::text::diff;
    pub use semio_s_artifact_flow_flow_inferences::standards::v1::subsets::any::io::text::inferences;
    pub use crate::standards::v1::subsets::any::io::text::mutations;
}



pub mod derived_construction {
    use crate::{FlowDiff, FlowMutation, FlowSnapshot};
    use semio_plugin::ArtifactBuilder;

    #[derive(Clone, Debug, Default)]
    pub struct FlowBuilderConstruction {
        snapshot: FlowSnapshot,
        diagnostics: Vec<semio_framework_diagnostic::Diagnostic>,
    }

    impl ArtifactBuilder for FlowBuilderConstruction {
        type Snapshot = FlowSnapshot;
        type Mutation = FlowMutation;
        type Diff = FlowDiff;
        fn empty() -> Self {
            Self { snapshot: FlowSnapshot::default(), diagnostics: Vec::new() }
        }
        fn from_snapshot(snapshot: Self::Snapshot) -> Self {
            Self { snapshot, diagnostics: Vec::new() }
        }
        fn from_text(text: &str) -> Result<Self, semio_framework_diagnostic::TextError> {
            Ok(Self::from_snapshot(<FlowSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(text)?))
        }
        fn from_binary(bytes: &[u8]) -> Result<Self, store::PackError> {
            Ok(Self::from_snapshot(<FlowSnapshot as pack::snapshot::ArtifactPack>::decode_pack(bytes)?))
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
    use crate::FlowSnapshot;
    use {store::io::Analysis,store::io::AnalyzeSource,semio_plugin::ArtifactAnalysis,semio_framework_artifact_reference::Dialect,semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};

    #[derive(Clone, Debug, Default)]
    pub struct FlowParts {
        pub snapshot: Option<FlowSnapshot>,
    }

    pub struct FlowAnalyzerAnalysis;

    impl ArtifactAnalysis for FlowAnalyzerAnalysis {
        type Parts = FlowParts;
        const DIALECT: Dialect = Dialect { artifact_kind: "s.flow.flow", standard: StandardId("1"), subset: SubsetId("*") };

        fn sniff(_source: &AnalyzeSource<'_>) -> semio_plugin::io::Confidence {
            semio_plugin::io::Confidence::Medium
        }

        fn analyze(sources: &[AnalyzeSource<'_>]) -> Analysis<Self::Parts> {
            let mut parts = FlowParts::default();
            let mut diagnostics = Vec::new();
            let mut confidence = semio_plugin::io::Confidence::High;
            for source in sources {
                match source {
                    AnalyzeSource::Text(text) => match <FlowSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(text) {
                        Ok(snapshot) => parts.snapshot = Some(snapshot),
                        Err(err) => {
                            confidence = semio_plugin::io::Confidence::Low;
                            diagnostics.push(semio_framework_diagnostic::Diagnostic::error("analyze.text", semio_framework_diagnostic::TextSpan::at(1, 1), err.to_string()));
                        }
                    },
                    AnalyzeSource::Binary(bytes) => match <FlowSnapshot as pack::snapshot::ArtifactPack>::decode_pack(bytes) {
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
    pub spec FlowBuilderFacets {
        construction: FlowBuilderConstruction,
        analysis: FlowAnalyzerAnalysis,
        composition: FlowComposerComposition,
    }
    builder: FlowBuilder,
    analyzer: FlowAnalyzer,
    composer: FlowComposer,
);
