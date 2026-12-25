//! 🚪️ IO s.norm-eurocode.en1990 (1/✳️any) — universal semio DSL/pack import+export for the native `s.norm-eurocode.en1990`
//! dialect. Registration flows through 🎹️composer::register (called once from ⚙️engine::register).

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

use semio_s_artifact_norm_en1990_model::En1990Snapshot;

pub fn import_stdio_kinds() -> &'static [&'static str] {
    semio_s_artifact_norm_en1990_model::EN1990_IMPORT_STDIO_KINDS
}
pub fn export_stdio_kinds() -> &'static [&'static str] {
    semio_s_artifact_norm_en1990_model::EN1990_EXPORT_STDIO_KINDS
}

/// 📖️ Parses `.en1990` DSL bytes into a snapshot.
pub fn en1990_from_dsl_bytes(bytes: &[u8]) -> Result<En1990Snapshot, semio_framework_diagnostic::TextError> {
    let text = std::str::from_utf8(bytes).map_err(|error| semio_framework_diagnostic::TextError::new(semio_framework_value::ValueRefusalKind::InvalidValue, error.to_string(), semio_framework_diagnostic::TextSpan::at(1, 1)))?;
    text::snapshot::parse_dsl(text)
}

/// 🖨️ Prints a snapshot to `.en1990` DSL bytes.
pub fn en1990_to_dsl_bytes(snapshot: &En1990Snapshot) -> Vec<u8> {
    text::snapshot::print_dsl(snapshot).into_bytes()
}

/// 📦️ Decodes a semio pack into a snapshot.
pub fn en1990_from_pack(bytes: &[u8]) -> Result<En1990Snapshot, store::PackError> {
    <En1990Snapshot as pack::snapshot::ArtifactPack>::decode_pack(bytes)
}

/// 📦️ Encodes a snapshot as a semio pack.
pub fn en1990_to_pack(snapshot: &En1990Snapshot) -> Vec<u8> {
    pack::snapshot::ArtifactPack::encode_pack(snapshot)
}

//#region 🎹️DerivedComposition
pub mod derived_composition {
    use crate::En1990Analyzer;
    use semio_s_artifact_norm_en1990_model::En1990Snapshot;
    use {semio_plugin::io::AnalyzeSource,semio_plugin::ArtifactComposition,semio_plugin::io::ComposeError,semio_plugin::io::ComposeSource,semio_plugin::io::Composition,semio_framework_artifact_reference::Dialect,semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};

    const DIALECT: Dialect = Dialect { artifact_kind: "s.norm-eurocode.en1990", standard: StandardId("1"), subset: SubsetId("*") };

    pub struct En1990ComposerComposition;

    impl ArtifactComposition for En1990ComposerComposition {
        type Snapshot = En1990Snapshot;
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
                    let analysis = En1990Analyzer::analyze(&[native]);
                    if let Some(snapshot) = analysis.parts.snapshot {
                        return Ok(Composition { snapshot, confidence: analysis.confidence, diagnostics: analysis.diagnostics });
                    }
                }
            }
            Err(ComposeError { message: "En1990ComposerComposition: no source in a known read dialect".into(), diagnostics: Vec::new() })
        }
    }
}
pub use crate::derived_composition::*;
//#endregion 🎹️DerivedComposition

//#region 🚪️IoRegistry
/// 🚪️ Composer registry (ticket 26/08/12/ENGINELESS-ARTIFACTS-AND-APP-STATE-MACHINES) — relocated
/// verbatim from the deleted `⚙️engine`; io is exactly where composer dispatch belongs.
pub mod io_registry {
    use crate::En1990Composer as En1990AnyComposer;
    use semio_plugin::{composer_entry_of, io::ComposerEntry};
    use std::sync::OnceLock;

    static ENTRIES: OnceLock<Vec<ComposerEntry>> = OnceLock::new();

    pub fn entries() -> &'static [ComposerEntry] {
        ENTRIES.get_or_init(|| vec![composer_entry_of::<En1990AnyComposer>()]).as_slice()
    }
}
//#endregion 🚪️IoRegistry

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;

#[path = "💾️binary/🦀️.rs"]
pub mod binary;

pub use semio_s_artifact_norm_en1990_io_text as text;

pub use semio_s_artifact_norm_en1990_model::sqlite;

pub mod derived_construction {
    use semio_s_artifact_norm_en1990_diff::En1990Diff;
    use semio_s_artifact_norm_en1990_mutations::En1990Mutation;
    use semio_s_artifact_norm_en1990_model::En1990Snapshot;
    use semio_plugin::ArtifactBuilder;

    #[derive(Clone, Debug)]
    pub struct En1990BuilderConstruction {
        snapshot: En1990Snapshot,
        diagnostics: Vec<semio_framework_diagnostic::Diagnostic>,
    }

    impl ArtifactBuilder for En1990BuilderConstruction {
        type Snapshot = En1990Snapshot;
        type Mutation = En1990Mutation;
        type Diff = En1990Diff;
        fn empty() -> Self {
            Self { snapshot: En1990Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De), diagnostics: Vec::new() }
        }
        fn from_snapshot(snapshot: Self::Snapshot) -> Self {
            Self { snapshot, diagnostics: Vec::new() }
        }
        fn from_text(text: &str) -> Result<Self, semio_framework_diagnostic::TextError> {
            Ok(Self::from_snapshot(<En1990Snapshot as pack::snapshot::ArtifactDsl>::parse_dsl(text)?))
        }
        fn from_binary(bytes: &[u8]) -> Result<Self, store::PackError> {
            Ok(Self::from_snapshot(<En1990Snapshot as pack::snapshot::ArtifactPack>::decode_pack(bytes)?))
        }
        fn mutate(mut self, mutation: Self::Mutation) -> (Self, protocol::MutationOutcome<Self::Diff>) {
            let outcome = <En1990Mutation as protocol::ColdMutation<En1990Snapshot>>::diff(&mutation, &self.snapshot);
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
    use semio_s_artifact_norm_en1990_model::En1990Snapshot;
    use {semio_plugin::io::Analysis,semio_plugin::io::AnalyzeSource,semio_plugin::ArtifactAnalysis,semio_framework_artifact_reference::Dialect,semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};

    #[derive(Clone, Debug, Default)]
    pub struct En1990Parts {
        pub snapshot: Option<En1990Snapshot>,
    }

    pub struct En1990AnalyzerAnalysis;

    impl ArtifactAnalysis for En1990AnalyzerAnalysis {
        type Parts = En1990Parts;
        const DIALECT: Dialect = Dialect { artifact_kind: "s.norm-eurocode.en1990", standard: StandardId("1"), subset: SubsetId("*") };

        fn sniff(_source: &AnalyzeSource<'_>) -> semio_plugin::io::Confidence {
            semio_plugin::io::Confidence::Medium
        }

        fn analyze(sources: &[AnalyzeSource<'_>]) -> Analysis<Self::Parts> {
            let mut parts = En1990Parts::default();
            let mut diagnostics = Vec::new();
            let mut confidence = semio_plugin::io::Confidence::High;
            for source in sources {
                match source {
                    AnalyzeSource::Text(text) => match <En1990Snapshot as pack::snapshot::ArtifactDsl>::parse_dsl(text) {
                        Ok(snapshot) => parts.snapshot = Some(snapshot),
                        Err(err) => {
                            confidence = semio_plugin::io::Confidence::Low;
                            diagnostics.push(semio_framework_diagnostic::Diagnostic::error("analyze.text", semio_framework_diagnostic::TextSpan::at(1, 1), err.to_string()));
                        }
                    },
                    AnalyzeSource::Binary(bytes) => match <En1990Snapshot as pack::snapshot::ArtifactPack>::decode_pack(bytes) {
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
    pub spec En1990BuilderFacets {
        construction: En1990BuilderConstruction,
        analysis: En1990AnalyzerAnalysis,
        composition: En1990ComposerComposition,
    }
    builder: En1990Builder,
    analyzer: En1990Analyzer,
    composer: En1990Composer,
);

pub use semio_s_artifact_norm_en1990_mutations::mutation_bridge::*;

//#region 🔖️HubEdges
/// 🏷️ The native dialect every hub edge of this artifact starts from or ends in.
pub const NATIVE: semio_framework_artifact_reference::Dialect = semio_framework_artifact_reference::Dialect { artifact_kind: "s.norm-eurocode.en1990", standard: semio_framework_artifact_reference::StandardId("1"), subset: semio_framework_artifact_reference::SubsetId::ANY };

/// 🛤️ The hub edges of this artifact: semio value both ways, semio table and document out.
pub fn io_entries() -> &'static [semio_os_kernel::io::io_mechanism::IoEntry] {
    use semio_s_artifact_norm_en1990_model::En1990Snapshot;
    static ENTRIES: std::sync::OnceLock<Vec<semio_os_kernel::io::io_mechanism::IoEntry>> = std::sync::OnceLock::new();
    ENTRIES.get_or_init(|| semio_s_plugin_norm_io::entries::<En1990Snapshot>(NATIVE)).as_slice()
}
//#endregion 🔖️HubEdges
