//! 🚪️ IO s.model (1/✳️any) — registration now flows through 🎹️composer::register
//! (called once from this file's own `io_registry::register`, below), not per-leaf register().

#![allow(async_fn_in_trait)]
#![allow(clippy::too_many_arguments)]

extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_s_artifact_energy_model_diff as diff;
extern crate semio_s_artifact_energy_model_export as export;
extern crate semio_s_artifact_energy_model_import as import;
extern crate semio_s_artifact_energy_model_mutations as mutations;
extern crate semio_s_artifact_energy_model_snapshot as snapshot;

pub fn import_stdio_kinds() -> &'static [&'static str] {
    snapshot::ENERGY_MODEL_IMPORT_STDIO_KINDS
}
pub fn export_stdio_kinds() -> &'static [&'static str] {
    snapshot::ENERGY_MODEL_EXPORT_STDIO_KINDS
}
#[path = "📇️routes/🦀️.rs"]
pub mod routes;

//#region 🎹️DerivedComposition
pub mod derived_composition {
    use crate::EnergyModelAnalyzer;
    use crate::snapshot::EnergyModelSnapshot;
    use {semio_plugin::io::AnalyzeSource,semio_plugin::ArtifactComposer,semio_plugin::ArtifactAnalyzer,semio_plugin::io::ComposeError,semio_plugin::io::ComposeSource,semio_plugin::io::Composition,semio_framework_artifact_reference::Dialect,semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};

    const DIALECT: Dialect = Dialect { artifact_kind: "s.energy.model", standard: StandardId("1"), subset: SubsetId("*") };
    const DEP_JSON: Dialect = Dialect { artifact_kind: "s.stdio.json", standard: StandardId("rfc8259"), subset: SubsetId("*") };
    const DEP_TXT: Dialect = Dialect { artifact_kind: "s.stdio.txt", standard: StandardId("utf-8"), subset: SubsetId("*") };
    const DEP_IDF: Dialect = Dialect { artifact_kind: "s.stdio.idf", standard: StandardId("25.2"), subset: SubsetId("*") };
    const DEP_ZIP: Dialect = Dialect { artifact_kind: "s.stdio.zip", standard: StandardId("2.0"), subset: SubsetId("*") };
    const DEP_EPJSON: Dialect = Dialect { artifact_kind: "s.stdio.json", standard: StandardId("rfc8259"), subset: SubsetId("epjson") };
    const DEP_XML: Dialect = Dialect { artifact_kind: "s.stdio.xml", standard: StandardId("1.0"), subset: SubsetId("*") };

    fn composed(read: semio_framework_diagnostic::notice::Noticed<EnergyModelSnapshot>) -> Composition<EnergyModelSnapshot> {
        Composition { diagnostics: crate::export::report::warnings(&read.notices), snapshot: read.value, confidence: semio_plugin::io::Confidence::Medium }
    }

    pub struct EnergyModelComposer;

    impl ArtifactComposer for EnergyModelComposer {
        type Snapshot = EnergyModelSnapshot;
        const WRITES: Dialect = DIALECT;

        fn reads() -> &'static [Dialect] {
            &[DIALECT, DEP_JSON, DEP_TXT, DEP_ZIP, DEP_IDF, DEP_EPJSON, DEP_XML]
        }

        fn compose(sources: &[ComposeSource<'_>]) -> Result<Composition<Self::Snapshot>, ComposeError> {
            for source in sources {
                if source.dialect == DIALECT {
                    let native = match &source.payload {
                        AnalyzeSource::Text(t) => AnalyzeSource::Text(t),
                        AnalyzeSource::Binary(b) => AnalyzeSource::Binary(b),
                    };
                    let native_sources = [native];
                    let analysis = EnergyModelAnalyzer::analyze(&native_sources);
                    if let Some(snapshot) = analysis.parts.snapshot {
                        return Ok(Composition { snapshot, confidence: analysis.confidence, diagnostics: analysis.diagnostics });
                    }
                }
                if source.dialect == DEP_JSON {
                    let bytes: Vec<u8> = match &source.payload {
                        AnalyzeSource::Text(t) => t.as_bytes().to_vec(),
                        AnalyzeSource::Binary(b) => b.to_vec(),
                    };
                    if let Ok(read) = crate::import::any::deserialize_json(&bytes) {
                        return Ok(composed(read));
                    }
                }
                if source.dialect == DEP_TXT {
                    let bytes: Vec<u8> = match &source.payload {
                        AnalyzeSource::Text(t) => t.as_bytes().to_vec(),
                        AnalyzeSource::Binary(b) => b.to_vec(),
                    };
                    if let Ok(read) = crate::import::txt::deserialize_bytes(&bytes) {
                        return Ok(composed(read));
                    }
                }
                if source.dialect == DEP_IDF {
                    let bytes: &[u8] = match &source.payload {
                        AnalyzeSource::Text(text) => text.as_bytes(),
                        AnalyzeSource::Binary(bytes) => bytes,
                    };
                    let read = crate::import::idf::deserialize_bytes(bytes).map_err(|error| ComposeError { message: error.to_string(), diagnostics: Vec::new() })?;
                    return Ok(composed(read));
                }
                if source.dialect == DEP_EPJSON || source.dialect == DEP_XML {
                    let bytes: &[u8] = match &source.payload {
                        AnalyzeSource::Text(text) => text.as_bytes(),
                        AnalyzeSource::Binary(bytes) => bytes,
                    };
                    let read = if source.dialect == DEP_EPJSON {
                        crate::import::epjson::deserialize_bytes(bytes).map_err(|error| error.to_string())
                    } else {
                        crate::import::gbxml::deserialize_bytes(bytes).map_err(|error| error.to_string())
                    };
                    return read.map(composed).map_err(|message| ComposeError { message, diagnostics: Vec::new() });
                }
                if source.dialect == DEP_ZIP {
                    let bytes: Vec<u8> = match &source.payload {
                        AnalyzeSource::Text(t) => t.as_bytes().to_vec(),
                        AnalyzeSource::Binary(b) => b.to_vec(),
                    };
                    if let Ok(snapshot) = crate::import::zip::deserialize_bytes(&bytes) {
                        return Ok(Composition { snapshot, confidence: semio_plugin::io::Confidence::Medium, diagnostics: Vec::new() });
                    }
                }
            }
            Err(ComposeError { message: "EnergyModelComposer: no source in a known read dialect".into(), diagnostics: Vec::new() })
        }
    }
}
pub use derived_composition::*;
//#endregion 🎹️DerivedComposition

//#region 🚪️DerivedIoRegistry
/// 🗄️ Relocated from `⚙️engine/🦀️.rs` (ticket
/// 26/08/12/ENGINELESS-ARTIFACTS-AND-APP-STATE-MACHINES) — an artifact is a schema + io system,
/// never an engine; this is the io-registry half rule 5 sends here.
pub mod io_registry {
    use crate::EnergyModelComposer as EnergyModelAnyComposer;
    use {semio_plugin::composer_entry_of,semio_plugin::io::ComposeError,semio_plugin::io::ComposedArtifact,semio_plugin::io::ComposerEntry,semio_framework_artifact_reference::Dialect,semio_plugin::io::ErasedComposeSource,semio_plugin::io::IoPayload,semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};
    use std::sync::OnceLock;

    static ENTRIES: OnceLock<Vec<ComposerEntry>> = OnceLock::new();

    //#region 🔖️ExportEntries
    /// ⏲️ Ticket 26/08/10/STDIO-ARTIFACTS-AND-IO W15: the typed registry (W11-W14) only ever grew
    /// IMPORT-direction entries (each composer's own `reads()`) -- nothing registers the REVERSE
    /// ("this domain artifact can be exported AS format Y"), because `ArtifactComposer` only models
    /// "produce my own snapshot." These entries wrap the artifact's EXISTING `🚪️io/📤️export/🧵️serializers`
    /// leaves (which already convert this artifact's snapshot straight to target-format bytes/text) as
    /// their own `ComposerEntry` rows: `writes` = the target format's dialect, `reads` = just this
    /// artifact's own dialect. `register_composer_entries` already inserts BOTH an Import key (target
    /// reads from us) and an Export key (we export to target) per entry, so no framework change was
    /// needed, only populating the missing direction. Generated by generators/w15_add_export_entries.py
    /// -- hand-validated pattern on note/json first (see that file's own tests), pilot kept as reference.
    const MODEL_DIALECT: Dialect = Dialect { artifact_kind: "s.energy.model", standard: StandardId("1"), subset: SubsetId("*") };

    fn rebuild_native_snapshot(sources: &[ErasedComposeSource]) -> Result<crate::snapshot::EnergyModelSnapshot, ComposeError> {
        if let Some(source) = sources.iter().find(|s| s.dialect == MODEL_DIALECT) {
            let refused = |message: String| ComposeError { message, diagnostics: Vec::new() };
            return match &source.payload {
                IoPayload::Text(text) => <crate::snapshot::EnergyModelSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(text).map_err(|error| refused(error.to_string())),
                IoPayload::Binary(bytes) => <crate::snapshot::EnergyModelSnapshot as pack::snapshot::ArtifactPack>::decode_pack(bytes).map_err(|error| refused(error.to_string())),
            };
        }
        Err(ComposeError { message: "EnergyModelComposer export: no native source provided".into(), diagnostics: Vec::new() })
    }

    const EXPORT_IDF_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.idf", standard: StandardId("25.2"), subset: SubsetId("*") };
    fn compose_export_idf(sources: &[ErasedComposeSource]) -> semio_plugin::ComposeFuture<'_> {
        Box::pin(async move {
            let snapshot = rebuild_native_snapshot(sources)?;
            let written = crate::export::idf::serialize_noticed(&snapshot).map_err(|message| ComposeError { message, diagnostics: Vec::new() })?;
            Ok(ComposedArtifact { dialect: EXPORT_IDF_DIALECT, payload: IoPayload::Text(written.value), diagnostics: crate::export::report::warnings(&written.notices), confidence: semio_plugin::io::Confidence::Medium })
        })
    }
    const EXPORT_ZIP_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.zip", standard: StandardId("2.0"), subset: SubsetId("*") };
    fn compose_export_zip(sources: &[ErasedComposeSource]) -> semio_plugin::ComposeFuture<'_> {
        Box::pin(async move {
            let snapshot = rebuild_native_snapshot(sources)?;
            let bytes = crate::export::zip::serialize_bytes(&snapshot).map_err(|e| ComposeError { message: e.to_string(), diagnostics: Vec::new() })?;
            Ok(ComposedArtifact { dialect: EXPORT_ZIP_DIALECT, payload: IoPayload::Binary(bytes), diagnostics: Vec::new(), confidence: semio_plugin::io::Confidence::Medium })
        })
    }
    const EXPORT_JSON_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.json", standard: StandardId("rfc8259"), subset: SubsetId("*") };
    fn compose_export_json(sources: &[ErasedComposeSource]) -> semio_plugin::ComposeFuture<'_> {
        Box::pin(async move {
            let snapshot = rebuild_native_snapshot(sources)?;
            let bytes = crate::export::json::serialize_bytes(&snapshot).map_err(|e| ComposeError { message: e.to_string(), diagnostics: Vec::new() })?;
            Ok(ComposedArtifact { dialect: EXPORT_JSON_DIALECT, payload: IoPayload::Binary(bytes), diagnostics: Vec::new(), confidence: semio_plugin::io::Confidence::Medium })
        })
    }
    const EXPORT_EPJSON_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.json", standard: StandardId("rfc8259"), subset: SubsetId("epjson") };
    fn compose_export_epjson(sources: &[ErasedComposeSource]) -> semio_plugin::ComposeFuture<'_> {
        Box::pin(async move {
            let snapshot = rebuild_native_snapshot(sources)?;
            let written = crate::export::epjson::serialize_bytes_noticed(&snapshot).map_err(|e| ComposeError { message: e.to_string(), diagnostics: Vec::new() })?;
            Ok(ComposedArtifact { dialect: EXPORT_EPJSON_DIALECT, payload: IoPayload::Binary(written.value), diagnostics: crate::export::report::warnings(&written.notices), confidence: semio_plugin::io::Confidence::Medium })
        })
    }
    //#endregion 🔖️ExportEntries

    pub fn entries() -> &'static [ComposerEntry] {
        ENTRIES
            .get_or_init(|| {
                vec![
                    composer_entry_of::<EnergyModelAnyComposer>(),
                    ComposerEntry { writes: EXPORT_IDF_DIALECT, reads: &[MODEL_DIALECT], compose: compose_export_idf },
                    ComposerEntry { writes: EXPORT_ZIP_DIALECT, reads: &[MODEL_DIALECT], compose: compose_export_zip },
                    ComposerEntry { writes: EXPORT_JSON_DIALECT, reads: &[MODEL_DIALECT], compose: compose_export_json },
                    ComposerEntry { writes: EXPORT_EPJSON_DIALECT, reads: &[MODEL_DIALECT], compose: compose_export_epjson },
                ]
            })
            .as_slice()
    }
}
//#endregion 🚪️DerivedIoRegistry

pub mod derived_analysis {
    use crate::snapshot::EnergyModelSnapshot;
    use {semio_plugin::io::Analysis,semio_plugin::io::AnalyzeSource,semio_plugin::ArtifactAnalyzer,semio_framework_artifact_reference::Dialect,semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};

    #[derive(Debug, Default)]
    pub struct EnergyModelParts {
        pub snapshot: Option<EnergyModelSnapshot>,
    }

    pub struct EnergyModelAnalyzer;

    impl ArtifactAnalyzer for EnergyModelAnalyzer {
        type Parts = EnergyModelParts;
        const DIALECT: Dialect = Dialect { artifact_kind: "s.energy.model", standard: StandardId("1"), subset: SubsetId("*") };

        fn sniff(_source: &AnalyzeSource<'_>) -> semio_plugin::io::Confidence {
            semio_plugin::io::Confidence::Medium
        }

        fn analyze(sources: &[AnalyzeSource<'_>]) -> Analysis<Self::Parts> {
            let mut parts = EnergyModelParts::default();
            let mut diagnostics = Vec::new();
            let mut confidence = semio_plugin::io::Confidence::High;
            for source in sources {
                match source {
                    AnalyzeSource::Text(text) => match <EnergyModelSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(text) {
                        Ok(snapshot) => parts.snapshot = Some(snapshot),
                        Err(err) => {
                            confidence = semio_plugin::io::Confidence::Low;
                            diagnostics.push(semio_framework_diagnostic::Diagnostic::error("analyze.text", semio_framework_diagnostic::TextSpan::at(1, 1), err.to_string()));
                        }
                    },
                    AnalyzeSource::Binary(bytes) => match <EnergyModelSnapshot as pack::snapshot::ArtifactPack>::decode_pack(bytes) {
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

#[cfg(test)]
extern crate semio_s_artifact_energy_model_examples as examples;
#[cfg(test)]
#[path = "🧪️tests/🔬️round-trip/🦀️.rs"]
mod round_trip;

#[cfg(test)]
mod tests {
    #[test]
    fn energyplus_export_refuses_to_drop_a_central_air_design() {
        use semio_framework_pack_json::{parse, JsonMemberPolicy::Reject};
        use semio_framework_value::FromValue;
        let authored = parse(include_str!("../🧪️tests/🧫️fixtures/🌬️central-air/🔣️.json"), Reject).unwrap();
        let designs = |document: &semio_framework_value::DslValue| {
            let rows = document.get("model").and_then(|model| model.get("air_system_designs")).cloned().unwrap();
            Vec::<crate::model::AirSystemDesign>::from_value(rows).unwrap()
        };
        let expected = designs(&authored);
        let snapshot = crate::snapshot::EnergyModelSnapshot::from_document(authored).unwrap();
        let idf = crate::export::idf::serialize_bytes(&snapshot).unwrap_err();
        let epjson = crate::export::epjson::serialize_bytes(&snapshot).unwrap_err().to_string();
        for error in [idf, epjson] {
            assert!(error.contains("Save the Energy model as JSON"));
            assert!(error.contains("zentrale Lüftungsauslegung"));
        }
        let bytes = crate::export::json::serialize_bytes(&snapshot).unwrap();
        let reopened = parse(std::str::from_utf8(&bytes).unwrap(), Reject).unwrap();
        let actual = designs(&reopened);
        assert_eq!(actual.len(), expected.len());
        assert!(actual.iter().zip(&expected).all(|(left, right)| left.same_bits(right)));
    }

    #[test]
    fn exports_admit_native_and_canonical_json_sources() {
        let entries = super::io_registry::entries();
        for (kind, subset) in [("s.stdio.idf", "*"), ("s.stdio.json", "epjson"), ("s.stdio.zip", "*")] {
            let entry = entries.iter().find(|entry| entry.writes.artifact_kind == kind && entry.writes.subset.0 == subset).unwrap();
            assert!(entry.reads.iter().any(|dialect| dialect.artifact_kind == "s.energy.model"));
            assert!(entry.reads.iter().any(|dialect| dialect.artifact_kind == "s.stdio.json" && dialect.standard.0 == "rfc8259"));
            assert!(!entry.reads.contains(&entry.writes));
        }
    }

    #[test]
    fn the_registry_keys_of_every_composer_are_free_of_conflicts() {
        let keys = store::io::composer_entries_by_key(super::io_registry::entries().iter()).expect("one owner per registry key");
        assert!(keys.keys().any(|key| key.format_subset == "epjson" && key.format_kind == "s.stdio.json"));
    }
}
