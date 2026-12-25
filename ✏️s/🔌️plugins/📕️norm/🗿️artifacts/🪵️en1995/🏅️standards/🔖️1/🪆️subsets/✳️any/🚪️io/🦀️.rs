//! 🚪️ IO s.norm-eurocode-materials.en1995 (1/✳️any) — no stdio format bridges. W5a (ticket 26/08/11/SEMIO-ARTIFACT-UNIFIED-IMPORT-EXPORT-AND-MEDIA-FORMAT-RETIREMENT) deleted the five
//! degenerate leaves (csv/json/txt/xlsx/zip) that either fabricated a one-cell-CSV/raw-DSL-dump
//! shape or silently defaulted to `En1995Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De)` on import (an honesty bug, not a
//! real codec). En1995Snapshot is a compliance document (scalar fields plus a handful of nested
//! records), not a flat row/column table, so no honest whole-artifact CSV round-trip exists to
//! re-register in their place. Registration flows through 🎹️composer::register (called once from
//! ⚙️engine::register) for the native `s.norm-eurocode-materials.en1995` dialect only.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;
pub fn import_stdio_kinds() -> &'static [&'static str] {
    semio_s_artifact_norm_en1995_model::EN1995_IMPORT_STDIO_KINDS
}
pub fn export_stdio_kinds() -> &'static [&'static str] {
    semio_s_artifact_norm_en1995_model::EN1995_EXPORT_STDIO_KINDS
}
//#region 🎹️DerivedComposition
pub mod derived_composition {
    use crate::En1995Analyzer;
    use semio_s_artifact_norm_en1995_model::En1995Snapshot;
    use {semio_plugin::io::AnalyzeSource,semio_plugin::ArtifactComposition,semio_plugin::io::ComposeError,semio_plugin::io::ComposeSource,semio_plugin::io::Composition,semio_framework_artifact_reference::Dialect,semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};

    const DIALECT: Dialect = Dialect { artifact_kind: "s.norm-eurocode-materials.en1995", standard: StandardId("1"), subset: SubsetId("*") };

    pub struct En1995ComposerComposition;

    impl ArtifactComposition for En1995ComposerComposition {
        type Snapshot = En1995Snapshot;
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
                    let analysis = En1995Analyzer::analyze(&[native]);
                    if let Some(snapshot) = analysis.parts.snapshot {
                        return Ok(Composition { snapshot, confidence: analysis.confidence, diagnostics: analysis.diagnostics });
                    }
                }
            }
            Err(ComposeError { message: "En1995ComposerComposition: no source in a known read dialect".into(), diagnostics: Vec::new() })
        }
    }
}
pub use crate::derived_composition::*;
//#endregion 🎹️DerivedComposition

//#region 🚪️IoRegistry
/// 🚪️ Composer registry (ticket 26/08/12/ENGINELESS-ARTIFACTS-AND-APP-STATE-MACHINES) — relocated
/// verbatim from the deleted `⚙️engine`; io is exactly where composer dispatch belongs.
pub mod io_registry {
    use crate::En1995Composer as En1995AnyComposer;
    use semio_plugin::{composer_entry_of, io::ComposerEntry};
    use std::sync::OnceLock;

    static ENTRIES: OnceLock<Vec<ComposerEntry>> = OnceLock::new();

    pub fn entries() -> &'static [ComposerEntry] {
        ENTRIES.get_or_init(|| vec![composer_entry_of::<En1995AnyComposer>()]).as_slice()
    }
}
//#endregion 🚪️IoRegistry

#[path = "💾️binary/🦀️.rs"]
pub mod binary;

pub use semio_s_artifact_norm_en1995_io_text as text;

pub use semio_s_artifact_norm_en1995_model::sqlite;

pub mod derived_construction {
    use semio_s_artifact_norm_en1995_diff::En1995Diff;
    use semio_s_artifact_norm_en1995_mutations::En1995Mutation;
    use semio_s_artifact_norm_en1995_model::En1995Snapshot;
    use semio_plugin::ArtifactBuilder;

    #[derive(Clone, Debug)]
    pub struct En1995BuilderConstruction {
        snapshot: En1995Snapshot,
        diagnostics: Vec<semio_framework_diagnostic::Diagnostic>,
    }

    impl ArtifactBuilder for En1995BuilderConstruction {
        type Snapshot = En1995Snapshot;
        type Mutation = En1995Mutation;
        type Diff = En1995Diff;
        fn empty() -> Self {
            Self { snapshot: En1995Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De), diagnostics: Vec::new() }
        }
        fn from_snapshot(snapshot: Self::Snapshot) -> Self {
            Self { snapshot, diagnostics: Vec::new() }
        }
        fn from_text(text: &str) -> Result<Self, semio_framework_diagnostic::TextError> {
            Ok(Self::from_snapshot(<En1995Snapshot as pack::snapshot::ArtifactDsl>::parse_dsl(text)?))
        }
        fn from_binary(bytes: &[u8]) -> Result<Self, store::PackError> {
            Ok(Self::from_snapshot(<En1995Snapshot as pack::snapshot::ArtifactPack>::decode_pack(bytes)?))
        }
        fn mutate(mut self, mutation: Self::Mutation) -> (Self, protocol::MutationOutcome<Self::Diff>) {
            let outcome = <En1995Mutation as protocol::ColdMutation<En1995Snapshot>>::diff(&mutation, &self.snapshot);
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
    use semio_s_artifact_norm_en1995_model::En1995Snapshot;
    use {semio_plugin::io::Analysis,semio_plugin::io::AnalyzeSource,semio_plugin::ArtifactAnalysis,semio_framework_artifact_reference::Dialect,semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};

    #[derive(Clone, Debug, Default)]
    pub struct En1995Parts {
        pub snapshot: Option<En1995Snapshot>,
    }

    pub struct En1995AnalyzerAnalysis;

    impl ArtifactAnalysis for En1995AnalyzerAnalysis {
        type Parts = En1995Parts;
        const DIALECT: Dialect = Dialect { artifact_kind: "s.norm-eurocode-materials.en1995", standard: StandardId("1"), subset: SubsetId("*") };

        fn sniff(_source: &AnalyzeSource<'_>) -> semio_plugin::io::Confidence {
            semio_plugin::io::Confidence::Medium
        }

        fn analyze(sources: &[AnalyzeSource<'_>]) -> Analysis<Self::Parts> {
            let mut parts = En1995Parts::default();
            let mut diagnostics = Vec::new();
            let mut confidence = semio_plugin::io::Confidence::High;
            for source in sources {
                match source {
                    AnalyzeSource::Text(text) => match <En1995Snapshot as pack::snapshot::ArtifactDsl>::parse_dsl(text) {
                        Ok(snapshot) => parts.snapshot = Some(snapshot),
                        Err(err) => {
                            confidence = semio_plugin::io::Confidence::Low;
                            diagnostics.push(semio_framework_diagnostic::Diagnostic::error("analyze.text", semio_framework_diagnostic::TextSpan::at(1, 1), err.to_string()));
                        }
                    },
                    AnalyzeSource::Binary(bytes) => match <En1995Snapshot as pack::snapshot::ArtifactPack>::decode_pack(bytes) {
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
    pub spec En1995BuilderFacets {
        construction: En1995BuilderConstruction,
        analysis: En1995AnalyzerAnalysis,
        composition: En1995ComposerComposition,
    }
    builder: En1995Builder,
    analyzer: En1995Analyzer,
    composer: En1995Composer,
);

pub use semio_s_artifact_norm_en1995_mutations::mutation_bridge::*;

//#region 🔖️HubEdges
/// 🏷️ The native dialect every hub edge of this artifact starts from or ends in.
pub const NATIVE: semio_framework_artifact_reference::Dialect = semio_framework_artifact_reference::Dialect { artifact_kind: "s.norm-eurocode-materials.en1995", standard: semio_framework_artifact_reference::StandardId("1"), subset: semio_framework_artifact_reference::SubsetId::ANY };

/// 🛤️ The hub edges of this artifact: semio value both ways, semio table and document out.
pub fn io_entries() -> &'static [semio_os_kernel::io::io_mechanism::IoEntry] {
    use semio_s_artifact_norm_en1995_model::En1995Snapshot;
    static ENTRIES: std::sync::OnceLock<Vec<semio_os_kernel::io::io_mechanism::IoEntry>> = std::sync::OnceLock::new();
    ENTRIES.get_or_init(|| semio_s_plugin_norm_io::entries::<En1995Snapshot>(NATIVE)).as_slice()
}
//#endregion 🔖️HubEdges
