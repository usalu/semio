//! 🚪️ IO — composer + subset validator registration for `stdio.semio.graph`, mirroring every
//! other semio subset's convention. Registration flows through `register()`, called from this
//! standard's `⚙️engine::register()`.
//!
//! ⚠️ OUT OF SCOPE for this wave (deliberately, per `🔤️text`'s own precedent): any format-bridge
//! `📥️import`/`📤️export` leaves. That is hub routing, a separate concern for a later wave —
//! `io_entries()` below is empty and `reads()` only advertises this subset's own native dialect.
//#region 🌉️Conversions
#[path = "."]
pub mod conversions {
    #[path = "."]
    pub mod table {
        #[path = "📤️export/🧵️serializers/🗿️artifacts/🧿️semio/🔖️v1/📊️table/🦀️.rs"]
        mod to;
        #[path = "📥️import/🧩️deserializers/🗿️artifacts/🧿️semio/🔖️v1/📊️table/🦀️.rs"]
        mod from;
        pub use from::*;
        pub use to::*;
    }
    #[path = "."]
    pub mod json {
        #[path = "📤️export/🧵️serializers/🗿️artifacts/🧾️json/🔖️rfc8259/🦀️.rs"]
        mod to;
        #[path = "📥️import/🧩️deserializers/🗿️artifacts/🧾️json/🔖️rfc8259/🦀️.rs"]
        mod from;
        pub use from::*;
        pub use to::*;
    }
    #[cfg(test)]
    #[path = "🧪️tests/🌉️hub-conversions/🦀️.rs"]
    mod hub_conversion_tests;
}
//#endregion 🌉️Conversions

//#region 🎹️DerivedComposition
pub mod derived_composition {
    use crate::schema::snapshot::SemioGraphSnapshot;
    use crate::io::SemioGraphAnalyzer;
    use {semio_plugin::io::register_composer_entries,semio_plugin::io::register_subset_validator,semio_plugin::io::subset_validator_entry_of,semio_plugin::io::AnalyzeSource,semio_plugin::ArtifactComposition,semio_plugin::io::ComposeError,semio_plugin::io::ComposeSource,semio_plugin::io::ComposerEntry,semio_plugin::io::Composition,semio_framework_artifact_reference::Dialect,semio_plugin::io::IoPayload,semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId,semio_plugin::io::SubsetValidator,semio_plugin::io::SubsetValidatorEntry};

    const DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.semio", standard: StandardId("v1"), subset: SubsetId("graph") };

    //#region 🔖️Composer
    pub struct SemioGraphComposerComposition;

    impl ArtifactComposition for SemioGraphComposerComposition {
        type Snapshot = SemioGraphSnapshot;
        const WRITES: Dialect = DIALECT;

        fn reads() -> &'static [Dialect] {
            &[DIALECT]
        }

        fn compose(sources: &[ComposeSource<'_>]) -> Result<Composition<Self::Snapshot>, ComposeError> {
            let native: Vec<AnalyzeSource<'_>> = sources
                .iter()
                .filter(|s| s.dialect == DIALECT)
                .map(|s| match &s.payload {
                    AnalyzeSource::Text(t) => AnalyzeSource::Text(t),
                    AnalyzeSource::Binary(b) => AnalyzeSource::Binary(b),
                })
                .collect();
            if native.is_empty() {
                return Err(ComposeError { message: "SemioGraphComposerComposition: no source in a known read dialect".into(), diagnostics: Vec::new() });
            }
            let analysis = SemioGraphAnalyzer::analyze(&native);
            let snapshot = analysis.parts.snapshot.ok_or_else(|| ComposeError { message: "SemioGraphComposerComposition: analysis produced no snapshot".into(), diagnostics: analysis.diagnostics.clone() })?;
            Ok(Composition { snapshot, confidence: analysis.confidence, diagnostics: analysis.diagnostics })
        }
    }
    //#endregion 🔖️Composer

    //#region 🔖️SubsetValidator
    /// 🛡️ Decode-only validator (no referential-invariant diagnostics — `graph` is a leaf with no
    /// child/link slots, so there is nothing cross-referential to check).
    pub struct SemioGraphValidator;

    impl SubsetValidator for SemioGraphValidator {
        const DIALECT: Dialect = DIALECT;
        async fn validate(payload: &IoPayload) -> Vec<semio_framework_diagnostic::Diagnostic> {
            let decoded = match payload {
                IoPayload::Binary(bytes) => <SemioGraphSnapshot as pack::snapshot::ArtifactPack>::decode_pack(bytes).ok(),
                IoPayload::Text(text) => <SemioGraphSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(text).ok(),
            };
            match decoded {
                Some(_) => Vec::new(),
                None => vec![semio_framework_diagnostic::Diagnostic::error("stdio.semio_graph.validate-decode-failed", semio_framework_diagnostic::TextSpan::at(1, 1), "SemioGraphValidator: payload did not decode as a SemioGraphSnapshot".to_string())],
            }
        }
    }

    static VALIDATOR_ENTRY: std::sync::OnceLock<SubsetValidatorEntry> = std::sync::OnceLock::new();
    // 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
    fn validator_entry() -> &'static SubsetValidatorEntry {
        VALIDATOR_ENTRY.get_or_init(subset_validator_entry_of::<SemioGraphValidator>)
    }
    //#endregion 🔖️SubsetValidator

    //#region 🔖️IoEntries
    /// 🚪️ Empty — no format bridges in this wave (see module doc comment).
    // 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
    fn io_entries() -> &'static [ComposerEntry] {
        &[]
    }
    //#endregion 🔖️IoEntries

    //#region 🔖️Register
    /// 📌️ Registers this subset's schema descriptor, document codec, and SubsetValidator. Called
    /// from this artifact's standard-level `engine::register()`.
    // 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
    pub fn register() {
        ::semio_framework_schema_registry::register_artifact_schema_descriptor(crate::schema::semio_graph_artifact_schema_descriptor()).expect("schema descriptor publication");
        semio_plugin::io::register_native_snapshot_codec(Dialect { artifact_kind: "s.stdio.semio", standard: StandardId("v1"), subset: SubsetId("graph") }, store::artifact_codec::<SemioGraphSnapshot, crate::schema::mutations::SemioGraphMutation>(
            crate::schema::snapshot::STDIO_SEMIOGRAPH_DOCUMENT_SCHEMA,
        ))
        .expect("static Stdio registration must be available and conflict-free");
        register_subset_validator(validator_entry()).expect("static Stdio registration must be available and conflict-free");
        register_composer_entries(io_entries()).expect("static Stdio registration must be available and conflict-free");
        register_artifact_inferences();
    }

    /// 🧾️ The declarative twin of [`register`]: this subset's schema, document codec, `SubsetValidator`, composers
    /// (those writing semio, [`crate::semio_written`]) and inference descriptor as rows of [`crate::declaration`].
    // 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
    pub fn declare(builder: semio_plugin::app::ArtifactDeclarationBuilder<semio_plugin::app::DeclarationReady>) -> semio_plugin::app::ArtifactDeclarationBuilder<semio_plugin::app::DeclarationReady> {
        static COMPOSERS: std::sync::OnceLock<Vec<ComposerEntry>> = std::sync::OnceLock::new();
        builder
            .schemas([crate::schema::semio_graph_artifact_schema_descriptor()])
            .document_codec_bare::<SemioGraphSnapshot, crate::schema::mutations::SemioGraphMutation>(crate::schema::snapshot::STDIO_SEMIOGRAPH_DOCUMENT_SCHEMA, Dialect { artifact_kind: "s.stdio.semio", standard: StandardId("v1"), subset: SubsetId("graph") })
            .subset_validators(std::slice::from_ref(validator_entry()))
            .snapshot_inference::<crate::schema::inferences::SemioGraphInference, _>(crate::schema::inferences::semio_graph_artifact_inference_descriptor())
            .composers(semio_s_artifact_stdio_semio_base::semio_written(io_entries(), &COMPOSERS))
    }

    /// 💡️ Registers `stdio.semio.graph.inference`'s facet leaves into the OS-wide inference
    /// catalog — sibling to `register_artifact_schema_descriptor` above (separate registry,
    /// ticket 26/08/12/INTRODUCE-INFERENCE-SCHEMA-FAMILY-WITH-DEPENDENCY-AWARE-CACHING).
    // 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
    pub fn register_artifact_inferences() {
        ::semio_framework_schema_registry::register_artifact_inference_descriptor(crate::schema::inferences::semio_graph_artifact_inference_descriptor()).expect("schema descriptor publication");
    }
    //#endregion 🔖️Register

    //#region 🔖️Tests
    #[cfg(test)]
    include!("🧪️tests/🔬️derived-composition-unit/🦀️.rs");
    //#endregion 🔖️Tests
}
pub use derived_composition::*;
//#endregion 🎹️DerivedComposition

pub mod binary {
    pub use semio_s_artifact_stdio_semio_graph_schema::io::binary::*;
    pub use semio_s_artifact_stdio_semio_graph_snapshot::io::binary::diff;
    pub use semio_s_artifact_stdio_semio_graph_examples::io::binary::inferences;
    pub use semio_s_artifact_stdio_semio_graph_editor::io::binary::mutations;
    pub use semio_s_artifact_stdio_semio_graph_snapshot::io::binary::snapshot;
}

pub mod text {
    pub use semio_s_artifact_stdio_semio_graph_schema::io::text::*;
    pub use semio_s_artifact_stdio_semio_graph_examples::io::text::inferences;
    pub use semio_s_artifact_stdio_semio_graph_editor::io::text::mutations;
}

pub mod sqlite {
    pub use semio_s_artifact_stdio_semio_graph_examples::io::sqlite::*;
    pub use semio_s_artifact_stdio_semio_graph_snapshot::io::sqlite::snapshot;
}

pub mod derived_construction {
    use semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint2;
    use crate::schema::diff::SemioGraphDiff;
    use crate::schema::mutations::SemioGraphMutation;
    use crate::schema::snapshot::{GraphEdgeId, GraphNodeId, SemioGraphEdge, SemioGraphNode, SemioGraphPort, SemioGraphSnapshot};
    use semio_s_artifact_stdio_semio_value_model::schema::snapshot::SemioValueEntry;
    use semio_plugin::ArtifactBuilder;

    #[derive(Clone, Debug, Default)]
    pub struct SemioGraphBuilderConstruction {
        snapshot: SemioGraphSnapshot,
    }

    //#region 🔖️TypedConstructors
    impl SemioGraphBuilderConstruction {
        /// 🏗️ Starts a fresh, empty graph document.
        pub fn new() -> Self {
            Self { snapshot: SemioGraphSnapshot::default() }
        }
        /// 🏗️ Appends one node, in insertion order (id-keyed set — order carries no display
        /// meaning, but insertion order is preserved for determinism).
        pub fn add_node(mut self, id: impl Into<String>, kind: impl Into<String>, label: impl Into<String>, position: SemioPoint2, ports: Vec<SemioGraphPort>, properties: Vec<SemioValueEntry>) -> Self {
            self.snapshot.nodes.push(SemioGraphNode { id: GraphNodeId::new(id), kind: kind.into(), label: label.into(), position, width: 0.0, height: 0.0, ports, properties });
            self
        }
        /// 🏗️ Appends one edge, in insertion order.
        pub fn add_edge(mut self, id: impl Into<String>, source: impl Into<String>, target: impl Into<String>, kind: impl Into<String>, label: impl Into<String>) -> Self {
            self.snapshot.edges.push(SemioGraphEdge { id: GraphEdgeId::new(id), source: GraphNodeId::new(source), target: GraphNodeId::new(target), kind: kind.into(), label: label.into(), source_port: None, target_port: None, properties: Vec::new() });
            self
        }
    }
    //#endregion 🔖️TypedConstructors

    impl ArtifactBuilder for SemioGraphBuilderConstruction {
        type Snapshot = SemioGraphSnapshot;
        type Mutation = SemioGraphMutation;
        type Diff = SemioGraphDiff;
        fn empty() -> Self {
            Self { snapshot: SemioGraphSnapshot::default() }
        }
        fn from_snapshot(snapshot: Self::Snapshot) -> Self {
            Self { snapshot }
        }
        fn from_text(text: &str) -> Result<Self, semio_framework_diagnostic::TextError> {
            Ok(Self::from_snapshot(<SemioGraphSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(text)?))
        }
        fn from_binary(bytes: &[u8]) -> Result<Self, store::PackError> {
            Ok(Self::from_snapshot(<SemioGraphSnapshot as pack::snapshot::ArtifactPack>::decode_pack(bytes)?))
        }
        fn mutate(self, mutation: Self::Mutation) -> (Self, protocol::MutationOutcome<Self::Diff>) {
            let outcome = <SemioGraphMutation as protocol::ColdMutation<SemioGraphSnapshot>>::diff(&mutation, &self.snapshot);
            match protocol::apply_diff_cold(outcome.diff(), &self.snapshot) {
                Ok(snapshot) => (Self { snapshot, ..self }, outcome),
                Err(error) => (self, protocol::MutationOutcome::fatal(error.code, error.message, error.target)),
            }
        }
        fn absorb(mut self, diff: Self::Diff) -> protocol::MutationApplyResult<Self> {
            self.snapshot = protocol::apply_diff_cold(&diff, &self.snapshot)?;
            Ok(self)
        }
        fn build(self) -> Result<Self::Snapshot, Vec<semio_framework_diagnostic::Diagnostic>> {
            Ok(self.snapshot)
        }
    }

    //#region 🔖️Tests
    #[cfg(test)]
    include!("🧪️tests/🔬️derived-construction-unit/🦀️.rs");
    //#endregion 🔖️Tests
}
pub use derived_construction::*;

pub mod derived_analysis {
    use crate::schema::snapshot::{SemioGraphSnapshot, STDIO_SEMIOGRAPH_DOCUMENT_SCHEMA};
    use {semio_plugin::io::Analysis,semio_plugin::io::AnalyzeSource,semio_plugin::ArtifactAnalysis,semio_framework_artifact_reference::Dialect,semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};

    #[derive(Clone, Debug, Default)]
    pub struct SemioGraphParts {
        pub snapshot: Option<SemioGraphSnapshot>,
    }

    pub struct SemioGraphAnalyzerAnalysis;

    impl ArtifactAnalysis for SemioGraphAnalyzerAnalysis {
        type Parts = SemioGraphParts;
        const DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.semio", standard: StandardId("v1"), subset: SubsetId("graph") };

        fn sniff(source: &AnalyzeSource<'_>) -> semio_plugin::io::Confidence {
            match source {
                AnalyzeSource::Binary(bytes) => {
                    let marker = STDIO_SEMIOGRAPH_DOCUMENT_SCHEMA.as_bytes();
                    if bytes.windows(marker.len().max(1)).any(|w| w == marker) {
                        semio_plugin::io::Confidence::High
                    } else {
                        semio_plugin::io::Confidence::Low
                    }
                }
                AnalyzeSource::Text(text) => {
                    if text.contains(STDIO_SEMIOGRAPH_DOCUMENT_SCHEMA) {
                        semio_plugin::io::Confidence::High
                    } else {
                        semio_plugin::io::Confidence::Low
                    }
                }
            }
        }

        fn analyze(sources: &[AnalyzeSource<'_>]) -> Analysis<Self::Parts> {
            let mut parts = SemioGraphParts::default();
            let mut diagnostics = Vec::new();
            let mut confidence = semio_plugin::io::Confidence::High;
            for source in sources {
                match source {
                    AnalyzeSource::Text(text) => match <SemioGraphSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(text) {
                        Ok(snapshot) => parts.snapshot = Some(snapshot),
                        Err(err) => {
                            confidence = semio_plugin::io::Confidence::Low;
                            diagnostics.push(semio_framework_diagnostic::Diagnostic::error("stdio.analyze.graph", semio_framework_diagnostic::TextSpan::at(1, 1), err.to_string()));
                        }
                    },
                    AnalyzeSource::Binary(bytes) => match <SemioGraphSnapshot as pack::snapshot::ArtifactPack>::decode_pack(bytes) {
                        Ok(snapshot) => parts.snapshot = Some(snapshot),
                        Err(err) => {
                            confidence = semio_plugin::io::Confidence::Low;
                            diagnostics.push(semio_framework_diagnostic::Diagnostic::error("stdio.analyze.binary", semio_framework_diagnostic::TextSpan::at(1, 1), err.to_string()));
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
    pub spec SemioGraphBuilderFacets {
        construction: SemioGraphBuilderConstruction,
        analysis: SemioGraphAnalyzerAnalysis,
        composition: SemioGraphComposerComposition,
    }
    builder: SemioGraphBuilder,
    analyzer: SemioGraphAnalyzer,
    composer: SemioGraphComposer,
);
