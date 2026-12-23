//! 🚪️ IO s.gis.gismap (1/✳️any) — registration now flows through 🎹️composer::register
//! (called once from ⚙️engine::register), not per-leaf register().
pub fn import_stdio_kinds() -> &'static [&'static str] {
    &["stdio.csv", "stdio.dwg", "stdio.dxf", "stdio.json", "stdio.txt", "stdio.xml"]
}
/// 📤️ The media kinds the gismap kind exports to; the pdf route itself is composed by
/// `semio-s-artifact-gis-gismap-pdf-export` at the composition root.
pub fn export_stdio_kinds() -> &'static [&'static str] {
    &["stdio.csv", "stdio.dwg", "stdio.dxf", "stdio.json", "stdio.pdf", "stdio.png", "stdio.svg", "stdio.txt", "stdio.xml"]
}
#[path = "🗺️exchange/🦀️.rs"]
pub mod exchange;

//#region 🎹️DerivedComposition
pub mod derived_composition {
    use crate::standards::v1::subsets::any::io::{exchange, GisMapAnalyzer};
    use crate::GisMapSnapshot;
    use {semio_plugin::io::AnalyzeSource,semio_plugin::ArtifactComposition,semio_plugin::io::ComposeError,semio_plugin::io::ComposeSource,semio_plugin::io::Composition,semio_framework_artifact_reference::Dialect,semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};

    const DIALECT: Dialect = Dialect { artifact_kind: "s.gis.gismap", standard: StandardId("1"), subset: SubsetId("*") };
    const DEP_DWG: Dialect = Dialect { artifact_kind: "s.stdio.dwg", standard: StandardId("ac1024"), subset: SubsetId("*") };
    const DEP_DXF: Dialect = Dialect { artifact_kind: "s.stdio.dxf", standard: StandardId("r12"), subset: SubsetId("*") };
    const DEP_JSON: Dialect = Dialect { artifact_kind: "s.stdio.json", standard: StandardId("rfc8259"), subset: SubsetId("*") };
    const DEP_GEOJSON: Dialect = Dialect { artifact_kind: "s.stdio.json", standard: StandardId("rfc8259"), subset: SubsetId("geojson") };
    const DEP_TXT: Dialect = Dialect { artifact_kind: "s.stdio.txt", standard: StandardId("utf-8"), subset: SubsetId("*") };

    pub struct GisMapComposerComposition;

    impl ArtifactComposition for GisMapComposerComposition {
        type Snapshot = GisMapSnapshot;
        const WRITES: Dialect = DIALECT;

        fn reads() -> &'static [Dialect] {
            &[DIALECT, DEP_DWG, DEP_DXF, DEP_GEOJSON, DEP_JSON, DEP_TXT, exchange::CSV_DIALECT, exchange::GPX_DIALECT, exchange::KML_DIALECT]
        }

        fn compose(sources: &[ComposeSource<'_>]) -> Result<Composition<Self::Snapshot>, ComposeError> {
            use crate::standards::v1::subsets::any::io::import::deserializers::artifacts::{dwg::v_ac1024::any as dwg, dxf::v_r12::any as dxf, json::v_rfc8259::any as json, json::v_rfc8259::geojson, txt::v_utf_8::any as txt};
            let mut diagnostics = Vec::new();
            for source in sources {
                let bytes: &[u8] = match &source.payload {
                    AnalyzeSource::Text(text) => text.as_bytes(),
                    AnalyzeSource::Binary(bytes) => bytes,
                };
                if source.dialect == DIALECT {
                    let analysis = match json::bounded_source("gismap", bytes) {
                        Ok(_) => GisMapAnalyzer::analyze(&[match &source.payload {
                            AnalyzeSource::Text(text) => AnalyzeSource::Text(text),
                            AnalyzeSource::Binary(bytes) => AnalyzeSource::Binary(bytes),
                        }]),
                        Err(error) => {
                            diagnostics.push(semio_framework_diagnostic::Diagnostic::error("compose.import", error.span, error.to_string()));
                            continue;
                        }
                    };
                    match analysis.parts.snapshot.map(|snapshot| json::checked_import("gismap", snapshot)) {
                        Some(Ok(snapshot)) => return Ok(Composition { snapshot, confidence: analysis.confidence, diagnostics: analysis.diagnostics }),
                        Some(Err(error)) => diagnostics.push(semio_framework_diagnostic::Diagnostic::error("compose.import", error.span, error.to_string())),
                        None => diagnostics.extend(analysis.diagnostics),
                    }
                    continue;
                }
                let read: fn(&[u8]) -> Result<GisMapSnapshot, semio_framework_diagnostic::TextError> = match source.dialect {
                    dialect if dialect == DEP_DWG => dwg::deserialize_bytes,
                    dialect if dialect == DEP_DXF => dxf::deserialize_bytes,
                    dialect if dialect == DEP_GEOJSON => geojson::deserialize_bytes,
                    dialect if dialect == DEP_JSON => json::deserialize_bytes,
                    dialect if dialect == DEP_TXT => txt::deserialize_bytes,
                    dialect => match exchange::reader(dialect) {
                        Some(reader) => reader,
                        None => continue,
                    },
                };
                match read(bytes) {
                    Ok(snapshot) => return Ok(Composition { snapshot, confidence: semio_plugin::io::Confidence::Medium, diagnostics: Vec::new() }),
                    Err(error) => diagnostics.push(semio_framework_diagnostic::Diagnostic::error("compose.import", error.span, error.to_string())),
                }
            }
            let reasons = diagnostics.iter().map(|diagnostic| diagnostic.message.as_str()).collect::<Vec<_>>().join("; ");
            let message = if reasons.is_empty() { "GisMapComposerComposition: no source in a known read dialect".to_string() } else { format!("GisMapComposerComposition: {reasons}") };
            Err(ComposeError { message, diagnostics })
        }
    }
}
pub use derived_composition::*;
//#endregion 🎹️DerivedComposition

//#region 🚪️IoRegistry
/// 🧭️ Relocated from the artifact's `⚙️engine` (ticket
/// 26/08/12/ENGINELESS-ARTIFACTS-AND-APP-STATE-MACHINES) — export-direction `ComposerEntry` rows
/// wrapping this artifact's own `📤️export/🧵️serializers` leaves. Callers MUST reach `entries()`
/// through this fully-qualified path (`…standards::v1::subsets::any::io::io_registry`), never the
/// bare `io_registry` name: both artifact-root `🦀️.rs` files also define their own
/// `io_registry` wrapper (a `&[&ComposerEntry]` view, different type) which shadows a bare call.
pub mod io_registry {
    use crate::standards::v1::subsets::any::io::GisMapComposer as GisMapAnyComposer;
    use crate::standards::v1::subsets::any::io::GismapBuilder as GisMapAnyBuilder;
    use {semio_plugin::composer_entry_of,semio_plugin::ArtifactBuilder,semio_plugin::io::ComposeError,semio_plugin::io::ComposedArtifact,semio_plugin::io::ComposerEntry,semio_framework_artifact_reference::Dialect,semio_plugin::io::ErasedComposeSource,semio_plugin::io::IoPayload,semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};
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
    const GISMAP_DIALECT: Dialect = Dialect { artifact_kind: "s.gis.gismap", standard: StandardId("1"), subset: SubsetId("*") };
    const GISMAP_JSON_BRIDGE_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.json", standard: StandardId("rfc8259"), subset: SubsetId("*") };

    /// 🔁️ The gismap snapshot an export row reads: the native source, else its json bridge.
    pub fn rebuild_native_snapshot(sources: &[ErasedComposeSource]) -> Result<crate::GisMapSnapshot, ComposeError> {
        if let Some(source) = sources.iter().find(|s| s.dialect == GISMAP_DIALECT) {
            let builder = match &source.payload {
                IoPayload::Text(t) => GisMapAnyBuilder::from_text(t).map_err(|e| ComposeError { message: e.to_string(), diagnostics: Vec::new() })?,
                IoPayload::Binary(b) => GisMapAnyBuilder::from_binary(b).map_err(|e| ComposeError { message: e.to_string(), diagnostics: Vec::new() })?,
            };
            return builder.build().map_err(|diagnostics| ComposeError { message: "GisMapComposer export: build() failed".into(), diagnostics });
        }
        if let Some(source) = sources.iter().find(|s| s.dialect == GISMAP_JSON_BRIDGE_DIALECT) {
            let bytes: Vec<u8> = match &source.payload {
                IoPayload::Text(t) => t.as_bytes().to_vec(),
                IoPayload::Binary(b) => b.clone(),
            };
            return crate::standards::v1::subsets::any::io::import::deserializers::artifacts::json::v_rfc8259::any::deserialize_bytes(&bytes).map_err(|e| ComposeError { message: e.to_string(), diagnostics: Vec::new() });
        }
        Err(ComposeError { message: "GisMapComposer export: no native or json-bridge source provided".into(), diagnostics: Vec::new() })
    }

    const EXPORT_TXT_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.txt", standard: StandardId("utf-8"), subset: SubsetId("*") };
    fn compose_export_txt(sources: &[ErasedComposeSource]) -> semio_plugin::io::ComposeFuture<'_> {
        Box::pin(async move {
            let snapshot = rebuild_native_snapshot(sources)?;
            let bytes = crate::standards::v1::subsets::any::io::export::serializers::artifacts::txt::v_utf_8::any::serialize_bytes(&snapshot).map_err(|e| ComposeError { message: e.to_string(), diagnostics: Vec::new() })?;
            Ok(ComposedArtifact { dialect: EXPORT_TXT_DIALECT, payload: IoPayload::Binary(bytes), diagnostics: Vec::new(), confidence: semio_plugin::io::Confidence::High })
        })
    }
    const EXPORT_SVG_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.svg", standard: StandardId("1.1"), subset: SubsetId("*") };
    fn compose_export_svg(sources: &[ErasedComposeSource]) -> semio_plugin::io::ComposeFuture<'_> {
        Box::pin(async move {
            let snapshot = rebuild_native_snapshot(sources)?;
            let bytes = crate::standards::v1::subsets::any::io::export::serializers::artifacts::svg::v1_1::any::serialize_bytes(&snapshot).map_err(|e| ComposeError { message: e.to_string(), diagnostics: Vec::new() })?;
            Ok(ComposedArtifact { dialect: EXPORT_SVG_DIALECT, payload: IoPayload::Binary(bytes), diagnostics: Vec::new(), confidence: semio_plugin::io::Confidence::Medium })
        })
    }
    const EXPORT_PNG_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.png", standard: StandardId("1.2"), subset: SubsetId("*") };
    fn compose_export_png(sources: &[ErasedComposeSource]) -> semio_plugin::io::ComposeFuture<'_> {
        Box::pin(async move {
            let snapshot = rebuild_native_snapshot(sources)?;
            let bytes = crate::standards::v1::subsets::any::io::export::serializers::artifacts::png::v1_2::any::serialize_bytes(&snapshot).map_err(|e| ComposeError { message: e.to_string(), diagnostics: Vec::new() })?;
            Ok(ComposedArtifact { dialect: EXPORT_PNG_DIALECT, payload: IoPayload::Binary(bytes), diagnostics: Vec::new(), confidence: semio_plugin::io::Confidence::Medium })
        })
    }
    const EXPORT_JSON_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.json", standard: StandardId("rfc8259"), subset: SubsetId("*") };
    fn compose_export_json(sources: &[ErasedComposeSource]) -> semio_plugin::io::ComposeFuture<'_> {
        Box::pin(async move {
            let snapshot = rebuild_native_snapshot(sources)?;
            let bytes = crate::standards::v1::subsets::any::io::export::serializers::artifacts::json::v_rfc8259::any::serialize_bytes(&snapshot).map_err(|e| ComposeError { message: e.to_string(), diagnostics: Vec::new() })?;
            Ok(ComposedArtifact { dialect: EXPORT_JSON_DIALECT, payload: IoPayload::Binary(bytes), diagnostics: Vec::new(), confidence: semio_plugin::io::Confidence::Medium })
        })
    }
    const EXPORT_GEOJSON_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.json", standard: StandardId("rfc8259"), subset: SubsetId("geojson") };
    fn compose_export_geojson(sources: &[ErasedComposeSource]) -> semio_plugin::io::ComposeFuture<'_> {
        Box::pin(async move {
            let snapshot = rebuild_native_snapshot(sources)?;
            let bytes = crate::standards::v1::subsets::any::io::export::serializers::artifacts::json::v_rfc8259::geojson::serialize_bytes(&snapshot).map_err(|e| ComposeError { message: e.to_string(), diagnostics: Vec::new() })?;
            Ok(ComposedArtifact { dialect: EXPORT_GEOJSON_DIALECT, payload: IoPayload::Binary(bytes), diagnostics: Vec::new(), confidence: semio_plugin::io::Confidence::Medium })
        })
    }
    const EXPORT_DWG_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.dwg", standard: StandardId("ac1024"), subset: SubsetId("*") };
    fn compose_export_dwg(sources: &[ErasedComposeSource]) -> semio_plugin::io::ComposeFuture<'_> {
        Box::pin(async move {
            let snapshot = rebuild_native_snapshot(sources)?;
            let bytes = crate::standards::v1::subsets::any::io::export::serializers::artifacts::dwg::v_ac1024::any::serialize_bytes(&snapshot).map_err(|e| ComposeError { message: e.to_string(), diagnostics: Vec::new() })?;
            Ok(ComposedArtifact { dialect: EXPORT_DWG_DIALECT, payload: IoPayload::Binary(bytes), diagnostics: Vec::new(), confidence: semio_plugin::io::Confidence::Medium })
        })
    }
    const EXPORT_DXF_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.dxf", standard: StandardId("r12"), subset: SubsetId("*") };
    fn compose_export_dxf(sources: &[ErasedComposeSource]) -> semio_plugin::io::ComposeFuture<'_> {
        Box::pin(async move {
            let snapshot = rebuild_native_snapshot(sources)?;
            let bytes = crate::standards::v1::subsets::any::io::export::serializers::artifacts::dxf::v_r12::any::serialize_bytes(&snapshot).map_err(|e| ComposeError { message: e.to_string(), diagnostics: Vec::new() })?;
            Ok(ComposedArtifact { dialect: EXPORT_DXF_DIALECT, payload: IoPayload::Binary(bytes), diagnostics: Vec::new(), confidence: semio_plugin::io::Confidence::Medium })
        })
    }
    //#endregion 🔖️ExportEntries

    #[cfg(test)]
    mod text_export_tests {
        use super::*;
        use std::future::Future;
        use std::task::{Context, Poll, Waker};

        #[test]
        fn a_refused_import_carries_its_reason() {
            use semio_plugin::io::{AnalyzeSource, ComposeSource};
            use semio_plugin::ArtifactComposition;
            let dialect = Dialect { artifact_kind: "s.stdio.json", standard: StandardId("rfc8259"), subset: SubsetId("geojson") };
            let source = [ComposeSource { dialect, payload: AnalyzeSource::Text(r#"{"type":"Feature","properties":null,"geometry":{"type":"Point","coordinates":[0,500]}}"#) }];
            let Err(error) = crate::standards::v1::subsets::any::io::GisMapComposerComposition::compose(&source) else { panic!("latitude 500 is refused") };
            assert!(error.message.contains("gismap←geojson"), "{}", error.message);
            assert_eq!(error.diagnostics.len(), 1);
        }

        #[test]
        fn registered_text_export_serializes_the_original_snapshot() {
            assert!(crate::standards::v1::subsets::any::artifact_declaration::declaration().is_ok());
            let snapshot = crate::GisMapSnapshot::default();
            let source = [ErasedComposeSource { dialect: GISMAP_DIALECT, payload: IoPayload::Binary(<crate::GisMapSnapshot as pack::snapshot::ArtifactPack>::encode_pack(&snapshot)) }];
            let matches: Vec<_> = entries().iter().filter(|entry| entry.writes == EXPORT_TXT_DIALECT && entry.reads == &[GISMAP_DIALECT]).collect();
            assert_eq!(matches.len(), 1);
            let keys = store::io::composer_entries_by_key(entries().iter()).expect("GIS IO keys must not conflict");
            let key = store::io::IoKey::from_owner_counterpart(GISMAP_DIALECT, EXPORT_TXT_DIALECT, store::io::IoDirection::Export);
            assert!(keys.contains_key(&key));
            let mut future = (matches[0].compose)(&source);
            let output = match future.as_mut().poll(&mut Context::from_waker(Waker::noop())) { Poll::Ready(Ok(value)) => value, _ => panic!("text exporter did not produce its result") };
            assert_eq!(output.dialect, EXPORT_TXT_DIALECT);
            let IoPayload::Binary(bytes) = output.payload else { panic!("text export requires bytes") };
            let text = std::str::from_utf8(&bytes).expect("UTF-8 text export");
            assert_eq!(text, <crate::GisMapSnapshot as pack::snapshot::ArtifactDsl>::print_dsl(&snapshot));
            let decoded = <crate::GisMapSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(text).expect("canonical GIS text");
            assert_eq!(<crate::GisMapSnapshot as pack::snapshot::ArtifactPack>::encode_pack(&decoded), <crate::GisMapSnapshot as pack::snapshot::ArtifactPack>::encode_pack(&snapshot));
        }
    }

    pub fn entries() -> &'static [ComposerEntry] {
        ENTRIES
            .get_or_init(|| {
                let mut rows = vec![
                    composer_entry_of::<GisMapAnyComposer>(),
                    ComposerEntry { writes: EXPORT_TXT_DIALECT, reads: &[GISMAP_DIALECT], compose: compose_export_txt },
                    ComposerEntry { writes: EXPORT_SVG_DIALECT, reads: &[GISMAP_DIALECT], compose: compose_export_svg },
                    ComposerEntry { writes: EXPORT_PNG_DIALECT, reads: &[GISMAP_DIALECT], compose: compose_export_png },
                    ComposerEntry { writes: EXPORT_JSON_DIALECT, reads: &[GISMAP_DIALECT], compose: compose_export_json },
                    ComposerEntry { writes: EXPORT_GEOJSON_DIALECT, reads: &[GISMAP_DIALECT], compose: compose_export_geojson },
                    ComposerEntry { writes: EXPORT_DWG_DIALECT, reads: &[GISMAP_DIALECT], compose: compose_export_dwg },
                    ComposerEntry { writes: EXPORT_DXF_DIALECT, reads: &[GISMAP_DIALECT], compose: compose_export_dxf },
                ];
                rows.extend(super::exchange::rows());
                rows
            })
            .as_slice()
    }
}
//#endregion 🚪️IoRegistry

//#region 🧪️Tests

//#endregion 🧪️Tests

pub mod binary {
    pub use semio_s_artifact_gis_gismap_schema::standards::v1::subsets::any::io::binary::*;
    pub use semio_s_artifact_gis_gismap_snapshot::standards::v1::subsets::any::io::binary::diff;
    pub use semio_s_artifact_gis_gismap_snapshot::standards::v1::subsets::any::io::binary::inferences;
    pub use semio_s_artifact_gis_gismap_mutations::standards::v1::subsets::any::io::binary::mutations;
}

pub mod text {
    pub use semio_s_artifact_gis_gismap_tests::standards::v1::subsets::any::io::text::*;
    pub use semio_s_artifact_gis_gismap_snapshot::standards::v1::subsets::any::io::text::diff;
    pub use semio_s_artifact_gis_gismap_snapshot::standards::v1::subsets::any::io::text::inferences;
}

pub use semio_s_artifact_gis_gismap_mutations::standards::v1::subsets::any::io::sqlite;

pub mod derived_construction {
    use crate::{GisMapDiff, GisMapMutation, GisMapSnapshot};
    use semio_plugin::ArtifactBuilder;

    #[derive(Clone, Debug, Default)]
    pub struct GismapBuilderConstruction {
        snapshot: GisMapSnapshot,
        diagnostics: Vec<semio_framework_diagnostic::Diagnostic>,
    }

    impl ArtifactBuilder for GismapBuilderConstruction {
        type Snapshot = GisMapSnapshot;
        type Mutation = GisMapMutation;
        type Diff = GisMapDiff;
        fn empty() -> Self {
            Self { snapshot: GisMapSnapshot::default(), diagnostics: Vec::new() }
        }
        fn from_snapshot(snapshot: Self::Snapshot) -> Self {
            Self { snapshot, diagnostics: Vec::new() }
        }
        fn from_text(text: &str) -> Result<Self, semio_framework_diagnostic::TextError> {
            Ok(Self::from_snapshot(<GisMapSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(text)?))
        }
        fn from_binary(bytes: &[u8]) -> Result<Self, store::PackError> {
            Ok(Self::from_snapshot(<GisMapSnapshot as pack::snapshot::ArtifactPack>::decode_pack(bytes)?))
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
    use crate::GisMapSnapshot;
    use {semio_plugin::io::Analysis,semio_plugin::io::AnalyzeSource,semio_plugin::ArtifactAnalysis,semio_framework_artifact_reference::Dialect,semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};

    #[derive(Clone, Debug, Default)]
    pub struct GisMapParts {
        pub snapshot: Option<GisMapSnapshot>,
    }

    pub struct GisMapAnalyzerAnalysis;

    impl ArtifactAnalysis for GisMapAnalyzerAnalysis {
        type Parts = GisMapParts;
        const DIALECT: Dialect = Dialect { artifact_kind: "s.gis.gismap", standard: StandardId("1"), subset: SubsetId("*") };

        fn sniff(_source: &AnalyzeSource<'_>) -> semio_plugin::io::Confidence {
            semio_plugin::io::Confidence::Medium
        }

        fn analyze(sources: &[AnalyzeSource<'_>]) -> Analysis<Self::Parts> {
            let mut parts = GisMapParts::default();
            let mut diagnostics = Vec::new();
            let mut confidence = semio_plugin::io::Confidence::High;
            for source in sources {
                match source {
                    AnalyzeSource::Text(text) => match <GisMapSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(text) {
                        Ok(snapshot) => parts.snapshot = Some(snapshot),
                        Err(err) => {
                            confidence = semio_plugin::io::Confidence::Low;
                            diagnostics.push(semio_framework_diagnostic::Diagnostic::error("analyze.text", semio_framework_diagnostic::TextSpan::at(1, 1), err.to_string()));
                        }
                    },
                    AnalyzeSource::Binary(bytes) => match <GisMapSnapshot as pack::snapshot::ArtifactPack>::decode_pack(bytes) {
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
    pub spec GismapBuilderFacets {
        construction: GismapBuilderConstruction,
        analysis: GisMapAnalyzerAnalysis,
        composition: GisMapComposerComposition,
    }
    builder: GismapBuilder,
    analyzer: GisMapAnalyzer,
    composer: GisMapComposer,
);
