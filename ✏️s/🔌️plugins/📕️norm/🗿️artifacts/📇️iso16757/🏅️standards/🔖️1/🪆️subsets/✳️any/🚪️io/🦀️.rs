//! 🚪️ IO s.norm-product-data.iso16757 (1/✳️any) — no stdio format bridges. W5a (ticket 26/08/11/SEMIO-ARTIFACT-UNIFIED-IMPORT-EXPORT-AND-MEDIA-FORMAT-RETIREMENT) deleted the five
//! degenerate leaves (csv/json/txt/xlsx/zip) that either fabricated a one-cell-CSV/raw-DSL-dump
//! shape or silently defaulted to `Iso16757Snapshot::default()` on import (an honesty bug, not a
//! real codec). Iso16757Snapshot is a compliance document (scalar fields plus a handful of nested
//! records), not a flat row/column table, so no honest whole-artifact CSV round-trip exists to
//! re-register in their place. Registration flows through 🎹️composer::register (called once from
//! ⚙️engine::register) for the native `s.norm-product-data.iso16757` dialect only.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;
pub fn import_stdio_kinds() -> &'static [&'static str] {
    semio_s_artifact_norm_iso16757_model::ISO16757_IMPORT_STDIO_KINDS
}
pub fn export_stdio_kinds() -> &'static [&'static str] {
    semio_s_artifact_norm_iso16757_model::ISO16757_EXPORT_STDIO_KINDS
}
//#region 🎹️DerivedComposition
pub mod derived_composition {
    use crate::Iso16757Analyzer;
    use semio_s_artifact_norm_iso16757_model::Iso16757Snapshot;
    use {semio_plugin::io::AnalyzeSource,semio_plugin::ArtifactComposition,semio_plugin::io::ComposeError,semio_plugin::io::ComposeSource,semio_plugin::io::Composition,semio_framework_artifact_reference::Dialect,semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};

    const DIALECT: Dialect = Dialect { artifact_kind: "s.norm-product-data.iso16757", standard: StandardId("1"), subset: SubsetId("*") };

    pub struct Iso16757ComposerComposition;

    impl ArtifactComposition for Iso16757ComposerComposition {
        type Snapshot = Iso16757Snapshot;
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
                    let analysis = Iso16757Analyzer::analyze(&[native]);
                    if let Some(snapshot) = analysis.parts.snapshot {
                        return Ok(Composition { snapshot, confidence: analysis.confidence, diagnostics: analysis.diagnostics });
                    }
                }
            }
            Err(ComposeError { message: "Iso16757ComposerComposition: no source in a known read dialect".into(), diagnostics: Vec::new() })
        }
    }
}
pub use crate::derived_composition::*;
//#endregion 🎹️DerivedComposition

//#region 🚪️JsonSerializers
/// 🚪️ Whole-artifact JSON serializers (ticket 26/08/12/ENGINELESS-ARTIFACTS-AND-APP-STATE-MACHINES) —
/// relocated verbatim from the deleted `⚙️engine`; serialization is exactly what `🚪️io` is for.
use semio_s_plugin_norm_compliance::NormError;

pub mod io {
    use crate::*;

    pub fn catalogue_to_json(catalogue: &semio_s_artifact_norm_iso16757_model::part_1::Catalogue) -> Result<String, NormError> {
        Ok(semio_framework_pack_json::to_string_pretty(&semio_framework_pack_json::from_dsl_value(&semio_framework_value::ToValue::to_value(catalogue))))
    }

    /// 🏛️ Exports the catalogue as an IFC4 type library.
    pub fn catalogue_to_ifc4(catalogue: &semio_s_artifact_norm_iso16757_model::part_1::Catalogue) -> Result<String, NormError> {
        semio_s_artifact_norm_iso16757_checks_common::part_libraries::part_5::export_ifc_step(catalogue)
            .map_err(|error| NormError::InvalidValue { field: "catalogue".into(), reason: error.messages().0 })
    }

    pub fn catalogue_from_json(json: &str) -> Result<semio_s_artifact_norm_iso16757_model::part_1::Catalogue, NormError> {
        semio_framework_pack_json::from_json_str(json, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|e| NormError::InvalidValue { field: "catalogue".into(), reason: e.to_string() })
    }

    pub fn dictionary_to_json(dictionary: &semio_s_artifact_norm_iso16757_model::part_4::Dictionary) -> Result<String, NormError> {
        Ok(semio_framework_pack_json::to_string_pretty(&semio_framework_pack_json::from_dsl_value(&semio_framework_value::ToValue::to_value(dictionary))))
    }
}

//#endregion 🚪️JsonSerializers

//#region 🚪️IoRegistry
/// 🚪️ Composer registry — relocated verbatim from the deleted `⚙️engine`; io is exactly where
/// composer dispatch belongs.
pub mod io_registry {
    use crate::Iso16757Composer as Iso16757AnyComposer;
    use semio_plugin::{composer_entry_of, io::ComposerEntry};
    use std::sync::OnceLock;

    static ENTRIES: OnceLock<Vec<ComposerEntry>> = OnceLock::new();

    pub fn entries() -> &'static [ComposerEntry] {
        ENTRIES.get_or_init(|| vec![composer_entry_of::<Iso16757AnyComposer>()]).as_slice()
    }
}
//#endregion 🚪️IoRegistry

//#region 🧪️JsonSerializersTests
#[cfg(test)]
#[path = "🧪️tests/🔬️json-serializers/🦀️.rs"]
mod json_serializers_tests;
//#endregion 🧪️JsonSerializersTests

#[path = "💾️binary/🦀️.rs"]
pub mod binary;

pub use semio_s_artifact_norm_iso16757_io_text as text;

pub use semio_s_artifact_norm_iso16757_model::sqlite;

pub mod derived_construction {
    use semio_s_artifact_norm_iso16757_diff::Iso16757Diff;
    use semio_s_artifact_norm_iso16757_mutations::Iso16757Mutation;
    use semio_s_artifact_norm_iso16757_model::Iso16757Snapshot;
    use semio_plugin::ArtifactBuilder;

    #[derive(Clone, Debug, Default)]
    pub struct Iso16757BuilderConstruction {
        snapshot: Iso16757Snapshot,
        diagnostics: Vec<semio_framework_diagnostic::Diagnostic>,
    }

    impl ArtifactBuilder for Iso16757BuilderConstruction {
        type Snapshot = Iso16757Snapshot;
        type Mutation = Iso16757Mutation;
        type Diff = Iso16757Diff;
        fn empty() -> Self {
            Self { snapshot: Iso16757Snapshot::default(), diagnostics: Vec::new() }
        }
        fn from_snapshot(snapshot: Self::Snapshot) -> Self {
            Self { snapshot, diagnostics: Vec::new() }
        }
        fn from_text(text: &str) -> Result<Self, semio_framework_diagnostic::TextError> {
            Ok(Self::from_snapshot(<Iso16757Snapshot as pack::snapshot::ArtifactDsl>::parse_dsl(text)?))
        }
        fn from_binary(bytes: &[u8]) -> Result<Self, store::PackError> {
            Ok(Self::from_snapshot(<Iso16757Snapshot as pack::snapshot::ArtifactPack>::decode_pack(bytes)?))
        }
        fn mutate(mut self, mutation: Self::Mutation) -> (Self, protocol::MutationOutcome<Self::Diff>) {
            let outcome = <Iso16757Mutation as protocol::ColdMutation<Iso16757Snapshot>>::diff(&mutation, &self.snapshot);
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
pub use crate::derived_construction::*;

pub mod derived_analysis {
    use semio_s_artifact_norm_iso16757_model::Iso16757Snapshot;
    use {semio_plugin::io::Analysis,semio_plugin::io::AnalyzeSource,semio_plugin::ArtifactAnalysis,semio_framework_artifact_reference::Dialect,semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};

    #[derive(Clone, Debug, Default)]
    pub struct Iso16757Parts {
        pub snapshot: Option<Iso16757Snapshot>,
    }

    pub struct Iso16757AnalyzerAnalysis;

    impl ArtifactAnalysis for Iso16757AnalyzerAnalysis {
        type Parts = Iso16757Parts;
        const DIALECT: Dialect = Dialect { artifact_kind: "s.norm-product-data.iso16757", standard: StandardId("1"), subset: SubsetId("*") };

        fn sniff(_source: &AnalyzeSource<'_>) -> semio_plugin::io::Confidence {
            semio_plugin::io::Confidence::Medium
        }

        fn analyze(sources: &[AnalyzeSource<'_>]) -> Analysis<Self::Parts> {
            let mut parts = Iso16757Parts::default();
            let mut diagnostics = Vec::new();
            let mut confidence = semio_plugin::io::Confidence::High;
            for source in sources {
                match source {
                    AnalyzeSource::Text(text) => match <Iso16757Snapshot as pack::snapshot::ArtifactDsl>::parse_dsl(text) {
                        Ok(snapshot) => parts.snapshot = Some(snapshot),
                        Err(err) => {
                            confidence = semio_plugin::io::Confidence::Low;
                            diagnostics.push(semio_framework_diagnostic::Diagnostic::error("analyze.text", semio_framework_diagnostic::TextSpan::at(1, 1), err.to_string()));
                        }
                    },
                    AnalyzeSource::Binary(bytes) => match <Iso16757Snapshot as pack::snapshot::ArtifactPack>::decode_pack(bytes) {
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
pub use crate::derived_analysis::*;

semio_plugin::derive_artifact_facets!(
    pub spec Iso16757BuilderFacets {
        construction: Iso16757BuilderConstruction,
        analysis: Iso16757AnalyzerAnalysis,
        composition: Iso16757ComposerComposition,
    }
    builder: Iso16757Builder,
    analyzer: Iso16757Analyzer,
    composer: Iso16757Composer,
);

pub use semio_s_artifact_norm_iso16757_mutations::mutation_bridge::*;

//#region 🔖️HubEdges
/// 🏷️ The native dialect every hub edge of this artifact starts from or ends in.
pub const NATIVE: semio_framework_artifact_reference::Dialect = semio_framework_artifact_reference::Dialect { artifact_kind: "s.norm-product-data.iso16757", standard: semio_framework_artifact_reference::StandardId("1"), subset: semio_framework_artifact_reference::SubsetId::ANY };

/// 🛤️ The hub edges of this artifact: semio value both ways, semio table and document and box mesh out.
pub fn io_entries() -> &'static [semio_os_kernel::io::io_mechanism::IoEntry] {
    use semio_s_artifact_norm_iso16757_model::Iso16757Snapshot;
    static ENTRIES: std::sync::OnceLock<Vec<semio_os_kernel::io::io_mechanism::IoEntry>> = std::sync::OnceLock::new();
    ENTRIES.get_or_init(|| semio_s_plugin_norm_io::entries::<Iso16757Snapshot>(NATIVE).into_iter().chain([semio_os_kernel::io::io_mechanism::serializer_entry::<Iso16757Snapshot, MeshHub>(NATIVE)]).collect()).as_slice()
}
//#endregion 🔖️HubEdges

#[path = "📤️export/🧊️mesh/🦀️.rs"]
mod export_mesh;
pub use export_mesh::MeshHub;
