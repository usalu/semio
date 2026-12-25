//! 🚪️ IO s.program (1/✳️any) — the conversion edges live in `🕸️hubs`.

pub(crate) use semio_s_artifact_architect_program_inferences::standards::v1::subsets::any::io::program_json;

pub fn import_stdio_kinds() -> &'static [&'static str] {
    semio_s_artifact_architect_program_schema::standards::v1::subsets::any::schema::PROGRAM_IMPORT_STDIO_KINDS
}
pub fn export_stdio_kinds() -> &'static [&'static str] {
    semio_s_artifact_architect_program_schema::standards::v1::subsets::any::schema::PROGRAM_EXPORT_STDIO_KINDS
}

//#region 🎹️DerivedComposition
pub mod derived_composition {
    use crate::standards::v1::subsets::any::io::ProgramAnalyzer;
    use crate::standards::v1::subsets::any::schema::snapshot::ProgramSnapshot;
    use {semio_plugin::io::AnalyzeSource,semio_plugin::ArtifactComposition,semio_plugin::io::ComposeError,semio_plugin::io::ComposeSource,semio_plugin::io::Composition,semio_framework_artifact_reference::Dialect,semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};

    const DIALECT: Dialect = Dialect { artifact_kind: "s.architect.program", standard: StandardId("1"), subset: SubsetId("*") };
    const DEP_CSV: Dialect = Dialect { artifact_kind: "s.stdio.csv", standard: StandardId("rfc4180"), subset: SubsetId("*") };
    const DEP_JSON: Dialect = Dialect { artifact_kind: "s.stdio.json", standard: StandardId("rfc8259"), subset: SubsetId("*") };
    const DEP_TXT: Dialect = Dialect { artifact_kind: "s.stdio.txt", standard: StandardId("utf-8"), subset: SubsetId("*") };
    const DEP_TSV: Dialect = Dialect { artifact_kind: "s.stdio.tsv", standard: StandardId("iana"), subset: SubsetId("*") };
    const DEP_XLSX: Dialect = Dialect { artifact_kind: "s.stdio.xlsx", standard: StandardId("ecma-376"), subset: SubsetId("*") };
    const DEP_ZIP: Dialect = Dialect { artifact_kind: "s.stdio.zip", standard: StandardId("2.0"), subset: SubsetId("*") };

    pub struct ProgramComposerComposition;

    impl ArtifactComposition for ProgramComposerComposition {
        type Snapshot = ProgramSnapshot;
        const WRITES: Dialect = DIALECT;

        fn reads() -> &'static [Dialect] {
            &[DIALECT, DEP_CSV, DEP_JSON, DEP_TXT, DEP_TSV, DEP_XLSX, DEP_ZIP]
        }

        fn compose(sources: &[ComposeSource<'_>]) -> Result<Composition<Self::Snapshot>, ComposeError> {
            for source in sources {
                if source.dialect == DIALECT {
                    let native = match &source.payload {
                        AnalyzeSource::Text(t) => AnalyzeSource::Text(t),
                        AnalyzeSource::Binary(b) => AnalyzeSource::Binary(b),
                    };
                    let analysis = ProgramAnalyzer::analyze(&[native]);
                    if let Some(snapshot) = analysis.parts.snapshot {
                        return Ok(Composition { snapshot, confidence: analysis.confidence, diagnostics: analysis.diagnostics });
                    }
                }
                use crate::standards::v1::subsets::any::io::import::deserializers::artifacts as from;
                let decoders: [(Dialect, fn(&[u8]) -> Result<ProgramSnapshot, semio_framework_diagnostic::TextError>); 6] = [
                    (DEP_CSV, from::csv::v_rfc4180::any::deserialize_bytes),
                    (DEP_JSON, from::json::v_rfc8259::any::deserialize_bytes),
                    (DEP_TXT, from::txt::v_utf_8::any::deserialize_bytes),
                    (DEP_TSV, from::tsv::v_iana::any::deserialize_bytes),
                    (DEP_XLSX, from::xlsx::v_ecma_376::any::deserialize_bytes),
                    (DEP_ZIP, from::zip::v2_0::any::deserialize_bytes),
                ];
                if let Some((_, decode)) = decoders.iter().find(|(dialect, _)| *dialect == source.dialect) {
                    let bytes: &[u8] = match &source.payload {
                        AnalyzeSource::Text(t) => t.as_bytes(),
                        AnalyzeSource::Binary(b) => b,
                    };
                    if let Ok(snapshot) = decode(bytes) {
                        return Ok(Composition { snapshot, confidence: semio_plugin::io::Confidence::Medium, diagnostics: Vec::new() });
                    }
                }
            }
            Err(ComposeError { message: "ProgramComposerComposition: no source in a known read dialect".into(), diagnostics: Vec::new() })
        }
    }
}
pub use derived_composition::*;
//#endregion 🎹️DerivedComposition

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests



pub mod text {
    pub use semio_s_artifact_architect_program_tests_3::standards::v1::subsets::any::io::text::*;
    pub use semio_s_artifact_architect_program_catalog::standards::v1::subsets::any::io::text::diff;
    pub use semio_s_artifact_architect_program_mutations::standards::v1::subsets::any::io::text::mutations;
}



pub mod derived_construction {
    use crate::standards::v1::subsets::any::schema::diff::ProgramDiff;
    use crate::standards::v1::subsets::any::schema::mutations::ProgramMutation;
    use crate::standards::v1::subsets::any::schema::snapshot::ProgramSnapshot;
    use semio_plugin::ArtifactBuilder;

    #[derive(Clone, Debug, Default)]
    pub struct ProgramBuilderConstruction {
        snapshot: ProgramSnapshot,
        diagnostics: Vec<semio_framework_diagnostic::Diagnostic>,
    }

    impl ArtifactBuilder for ProgramBuilderConstruction {
        type Snapshot = ProgramSnapshot;
        type Mutation = ProgramMutation;
        type Diff = ProgramDiff;
        fn empty() -> Self {
            Self { snapshot: ProgramSnapshot::default(), diagnostics: Vec::new() }
        }
        fn from_snapshot(snapshot: Self::Snapshot) -> Self {
            Self { snapshot, diagnostics: Vec::new() }
        }
        fn from_text(text: &str) -> Result<Self, semio_framework_diagnostic::TextError> {
            Ok(Self::from_snapshot(<ProgramSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(text)?))
        }
        fn from_binary(bytes: &[u8]) -> Result<Self, store::PackError> {
            Ok(Self::from_snapshot(<ProgramSnapshot as pack::snapshot::ArtifactPack>::decode_pack(bytes)?))
        }
        fn mutate(mut self, mutation: Self::Mutation) -> (Self, protocol::MutationOutcome<Self::Diff>) {
            let outcome = <ProgramMutation as protocol::ColdMutation<ProgramSnapshot>>::diff(&mutation, &self.snapshot);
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
    use crate::standards::v1::subsets::any::schema::snapshot::ProgramSnapshot;
    use {semio_plugin::io::Analysis,semio_plugin::io::AnalyzeSource,semio_plugin::ArtifactAnalysis,semio_framework_artifact_reference::Dialect,semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};

    #[derive(Clone, Debug, Default)]
    pub struct ProgramParts {
        pub snapshot: Option<ProgramSnapshot>,
    }

    pub struct ProgramAnalyzerAnalysis;

    impl ArtifactAnalysis for ProgramAnalyzerAnalysis {
        type Parts = ProgramParts;
        const DIALECT: Dialect = Dialect { artifact_kind: "s.architect.program", standard: StandardId("1"), subset: SubsetId("*") };

        fn sniff(_source: &AnalyzeSource<'_>) -> semio_plugin::io::Confidence {
            semio_plugin::io::Confidence::Medium
        }

        fn analyze(sources: &[AnalyzeSource<'_>]) -> Analysis<Self::Parts> {
            let mut parts = ProgramParts::default();
            let mut diagnostics = Vec::new();
            let mut confidence = semio_plugin::io::Confidence::High;
            for source in sources {
                match source {
                    AnalyzeSource::Text(text) => match <ProgramSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(text) {
                        Ok(snapshot) => parts.snapshot = Some(snapshot),
                        Err(err) => {
                            confidence = semio_plugin::io::Confidence::Low;
                            diagnostics.push(semio_framework_diagnostic::Diagnostic::error("analyze.text", semio_framework_diagnostic::TextSpan::at(1, 1), err.to_string()));
                        }
                    },
                    AnalyzeSource::Binary(bytes) => match <ProgramSnapshot as pack::snapshot::ArtifactPack>::decode_pack(bytes) {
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
    pub spec ProgramBuilderFacets {
        construction: ProgramBuilderConstruction,
        analysis: ProgramAnalyzerAnalysis,
        composition: ProgramComposerComposition,
    }
    builder: ProgramBuilder,
    analyzer: ProgramAnalyzer,
    composer: ProgramComposer,
);

pub use semio_s_artifact_architect_program_mutations::standards::v1::subsets::any::io::tables;

//#region 🔖️MutationBridge
/// 🌉️ The conformance-host seam that applies a program mutation: io code is infrastructure and may call the central applier.
pub mod mutation_bridge {
    /// 🧮️ Applies `mutation` to `snapshot` through the central applier and hands back the next snapshot together with the whole
    /// `protocol::MutationOutcome`, the diagnostics included — the shape an external conformance host needs, since a committed
    /// `🎯️outcome` vector declares a status AND its diagnostic codes. A diff the central applier rejects becomes a fatal message on an
    /// empty outcome and leaves the snapshot unchanged.
    // 🚫️async: E1 pure computation over an in-memory snapshot, consumed from a synchronous external test host — see R9
    pub fn apply_program_mutation_outcome(snapshot: &crate::standards::v1::subsets::any::schema::snapshot::ProgramSnapshot, mutation: &crate::standards::v1::subsets::any::schema::mutations::ProgramMutation) -> (crate::standards::v1::subsets::any::schema::snapshot::ProgramSnapshot, protocol::MutationOutcome<crate::standards::v1::subsets::any::schema::diff::ProgramDiff>) {
        let outcome = <crate::standards::v1::subsets::any::schema::mutations::ProgramMutation as protocol::ColdMutation<crate::standards::v1::subsets::any::schema::snapshot::ProgramSnapshot>>::diff(mutation, snapshot);
        match protocol::apply_diff_cold(outcome.diff(), snapshot) {
            Ok(next) => (next, outcome),
            Err(error) => {
                let (_, mut messages) = outcome.into_parts();
                messages.push(protocol::MutationMessage::fatal(error.code, error.message).at(error.target));
                (snapshot.clone(), protocol::MutationOutcome::empty().absorb_messages(messages))
            }
        }
    }
}
pub use mutation_bridge::apply_program_mutation_outcome;
//#endregion 🔖️MutationBridge
