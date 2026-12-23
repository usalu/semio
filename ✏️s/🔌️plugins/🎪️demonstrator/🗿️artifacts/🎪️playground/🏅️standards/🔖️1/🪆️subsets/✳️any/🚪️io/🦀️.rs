//! 🚪️ IO s.playground (1/✳️any) — registration now flows through `ArtifactDeclaration::register_all`
//! (`.composers(engine::io_registry::entries())` on the artifact root's `declaration()`), not per-leaf register().
use semio_s_artifact_demonstrator_playground_schema::standards::v1::subsets::any::schema::artifact_items::{PLAYGROUND_EXPORT_STDIO_KINDS, PLAYGROUND_IMPORT_STDIO_KINDS};

pub fn import_stdio_kinds() -> &'static [&'static str] {
    PLAYGROUND_IMPORT_STDIO_KINDS
}
pub fn export_stdio_kinds() -> &'static [&'static str] {
    PLAYGROUND_EXPORT_STDIO_KINDS
}

//#region 🎹️DerivedComposition
pub mod derived_composition {
    use crate::standards::v1::subsets::any::schema::snapshot::PlaygroundSnapshot;
    use crate::standards::v1::subsets::any::io::PlaygroundAnalyzer;
    use {store::io::AnalyzeSource,semio_plugin::ArtifactComposition,store::io::ComposeError,store::io::ComposeSource,store::io::Composition,semio_framework_artifact_reference::Dialect,semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};

    const DIALECT: Dialect = Dialect { artifact_kind: "s.demonstrator.playground", standard: StandardId("1"), subset: SubsetId("*") };
    const DEP_JSON: Dialect = Dialect { artifact_kind: "s.stdio.json", standard: StandardId("rfc8259"), subset: SubsetId("*") };
    const DEP_ZIP: Dialect = Dialect { artifact_kind: "s.stdio.zip", standard: StandardId("2.0"), subset: SubsetId("*") };

    pub struct PlaygroundComposerComposition;

    impl ArtifactComposition for PlaygroundComposerComposition {
        type Snapshot = PlaygroundSnapshot;
        const WRITES: Dialect = DIALECT;

        fn reads() -> &'static [Dialect] {
            &[DIALECT, DEP_JSON, DEP_ZIP]
        }

        fn compose(sources: &[ComposeSource<'_>]) -> Result<Composition<Self::Snapshot>, ComposeError> {
            for source in sources {
                if source.dialect == DIALECT {
                    let native = match &source.payload {
                        AnalyzeSource::Text(t) => AnalyzeSource::Text(t),
                        AnalyzeSource::Binary(b) => AnalyzeSource::Binary(b),
                    };
                    let analysis = PlaygroundAnalyzer::analyze(&[native]);
                    if let Some(snapshot) = analysis.parts.snapshot {
                        return Ok(Composition { snapshot, confidence: analysis.confidence, diagnostics: analysis.diagnostics });
                    }
                }
                if source.dialect == DEP_JSON {
                    let bytes: Vec<u8> = match &source.payload {
                        AnalyzeSource::Text(t) => t.as_bytes().to_vec(),
                        AnalyzeSource::Binary(b) => b.to_vec(),
                    };
                    if let Ok(snapshot) = crate::standards::v1::subsets::any::io::import::deserializers::artifacts::json::v_rfc8259::any::deserialize_bytes(&bytes) {
                        let diagnostics = crate::standards::v1::subsets::any::io::import::deserializers::artifacts::json::v_rfc8259::any::ignored_members(&bytes).unwrap_or_default().into_iter().map(|member| semio_framework_diagnostic::Diagnostic::warning("playground.import.ignored-member", semio_framework_diagnostic::TextSpan::at(1, 1), format!("`{member}` has no place in a playground document and was not read"))).collect();
                        return Ok(Composition { snapshot, confidence: semio_plugin::io::Confidence::Medium, diagnostics });
                    }
                }
                if source.dialect == DEP_ZIP {
                    let bytes: Vec<u8> = match &source.payload {
                        AnalyzeSource::Text(t) => t.as_bytes().to_vec(),
                        AnalyzeSource::Binary(b) => b.to_vec(),
                    };
                    if let Ok(snapshot) = crate::standards::v1::subsets::any::io::import::deserializers::artifacts::zip::v2_0::any::deserialize_bytes(&bytes) {
                        let diagnostics = crate::standards::v1::subsets::any::io::import::deserializers::artifacts::zip::v2_0::any::ignored_members(&bytes).unwrap_or_default().into_iter().map(|member| semio_framework_diagnostic::Diagnostic::warning("playground.import.ignored-member", semio_framework_diagnostic::TextSpan::at(1, 1), format!("`{member}` has no place in a playground document and was not read"))).collect();
                        return Ok(Composition { snapshot, confidence: semio_plugin::io::Confidence::Medium, diagnostics });
                    }
                }
            }
            Err(ComposeError { message: "PlaygroundComposerComposition: no source in a known read dialect".into(), diagnostics: Vec::new() })
        }
    }
}
//#endregion 🎹️DerivedComposition

//#region 🚪️DerivedIoRegistry
pub mod io_registry {
    use crate::standards::v1::subsets::any::io::PlaygroundBuilder as PlaygroundAnyBuilder;
    use crate::standards::v1::subsets::any::io::PlaygroundComposer as PlaygroundAnyComposer;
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
    const PLAYGROUND_DIALECT: Dialect = Dialect { artifact_kind: "s.demonstrator.playground", standard: StandardId("1"), subset: SubsetId("*") };
    const PLAYGROUND_JSON_BRIDGE_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.json", standard: StandardId("rfc8259"), subset: SubsetId("*") };

    async fn rebuild_native_snapshot(sources: &[ErasedComposeSource]) -> Result<crate::standards::v1::subsets::any::schema::snapshot::PlaygroundSnapshot, ComposeError> {
        if let Some(source) = sources.iter().find(|s| s.dialect == PLAYGROUND_DIALECT) {
            let builder = match &source.payload {
                IoPayload::Text(t) => PlaygroundAnyBuilder::from_text(t).map_err(|e| ComposeError { message: e.to_string(), diagnostics: Vec::new() })?,
                IoPayload::Binary(b) => PlaygroundAnyBuilder::from_binary(b).map_err(|e| ComposeError { message: e.to_string(), diagnostics: Vec::new() })?,
            };
            return builder.build().map_err(|diagnostics| ComposeError { message: "PlaygroundComposer export: build() failed".into(), diagnostics });
        }
        if let Some(source) = sources.iter().find(|s| s.dialect == PLAYGROUND_JSON_BRIDGE_DIALECT) {
            let bytes: Vec<u8> = match &source.payload {
                IoPayload::Text(t) => t.as_bytes().to_vec(),
                IoPayload::Binary(b) => b.clone(),
            };
            return crate::standards::v1::subsets::any::io::import::deserializers::artifacts::json::v_rfc8259::any::deserialize_bytes(&bytes).map_err(|e| ComposeError { message: e.to_string(), diagnostics: Vec::new() });
        }
        Err(ComposeError { message: "PlaygroundComposer export: no native or json-bridge source provided".into(), diagnostics: Vec::new() })
    }

    const EXPORT_ZIP_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.zip", standard: StandardId("2.0"), subset: SubsetId("*") };
    fn compose_export_zip(sources: &[ErasedComposeSource]) -> semio_plugin::ComposeFuture<'_> {
        Box::pin(async move {
            let snapshot = rebuild_native_snapshot(sources).await?;
            let bytes = crate::standards::v1::subsets::any::io::export::serializers::artifacts::zip::v2_0::any::serialize_bytes(&snapshot).map_err(|e| ComposeError { message: e.to_string(), diagnostics: Vec::new() })?;
            Ok(ComposedArtifact { dialect: EXPORT_ZIP_DIALECT, payload: IoPayload::Binary(bytes), diagnostics: Vec::new(), confidence: semio_plugin::io::Confidence::Medium })
        })
    }
    const EXPORT_JSON_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.json", standard: StandardId("rfc8259"), subset: SubsetId("*") };
    fn compose_export_json(sources: &[ErasedComposeSource]) -> semio_plugin::ComposeFuture<'_> {
        Box::pin(async move {
            let snapshot = rebuild_native_snapshot(sources).await?;
            let bytes = crate::standards::v1::subsets::any::io::export::serializers::artifacts::json::v_rfc8259::any::serialize_bytes(&snapshot).map_err(|e| ComposeError { message: e.to_string(), diagnostics: Vec::new() })?;
            Ok(ComposedArtifact { dialect: EXPORT_JSON_DIALECT, payload: IoPayload::Binary(bytes), diagnostics: Vec::new(), confidence: semio_plugin::io::Confidence::Medium })
        })
    }
    //#endregion 🔖️ExportEntries

    pub fn entries() -> &'static [ComposerEntry] {
        ENTRIES
            .get_or_init(|| {
                vec![
                    composer_entry_of::<PlaygroundAnyComposer>(),
                    ComposerEntry { writes: EXPORT_ZIP_DIALECT, reads: &[PLAYGROUND_DIALECT], compose: compose_export_zip },
                    ComposerEntry { writes: EXPORT_JSON_DIALECT, reads: &[PLAYGROUND_DIALECT], compose: compose_export_json },
                ]
            })
            .as_slice()
    }
}
//#endregion 🚪️DerivedIoRegistry

#[path = "💾️binary/🦀️.rs"]
pub mod binary;

#[path = "📝️text/🦀️.rs"]
pub mod text;



pub mod derived_construction {
    use crate::standards::v1::subsets::any::schema::diff::PlaygroundDiff;
    use crate::standards::v1::subsets::any::schema::mutations::PlaygroundMutation;
    use crate::standards::v1::subsets::any::schema::snapshot::PlaygroundSnapshot;
    use semio_plugin::ArtifactBuilder;

    #[derive(Clone, Debug, Default)]
    pub struct PlaygroundBuilderConstruction {
        snapshot: PlaygroundSnapshot,
        diagnostics: Vec<semio_framework_diagnostic::Diagnostic>,
    }

    impl ArtifactBuilder for PlaygroundBuilderConstruction {
        type Snapshot = PlaygroundSnapshot;
        type Mutation = PlaygroundMutation;
        type Diff = PlaygroundDiff;
        fn empty() -> Self {
            Self { snapshot: PlaygroundSnapshot::default(), diagnostics: Vec::new() }
        }
        fn from_snapshot(snapshot: Self::Snapshot) -> Self {
            Self { snapshot, diagnostics: Vec::new() }
        }
        fn from_text(text: &str) -> Result<Self, semio_framework_diagnostic::TextError> {
            Ok(Self::from_snapshot(<PlaygroundSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(text)?))
        }
        fn from_binary(bytes: &[u8]) -> Result<Self, store::PackError> {
            Ok(Self::from_snapshot(<PlaygroundSnapshot as pack::snapshot::ArtifactPack>::decode_pack(bytes)?))
        }
        fn mutate(mut self, mutation: Self::Mutation) -> (Self, protocol::MutationOutcome<Self::Diff>) {
            let outcome = <PlaygroundMutation as protocol::ColdMutation<PlaygroundSnapshot>>::diff(&mutation, &self.snapshot);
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

pub mod derived_analysis {
    use crate::standards::v1::subsets::any::schema::snapshot::PlaygroundSnapshot;
    use {store::io::Analysis,store::io::AnalyzeSource,semio_plugin::ArtifactAnalysis,semio_framework_artifact_reference::Dialect,semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};

    #[derive(Clone, Debug, Default)]
    pub struct PlaygroundParts {
        pub snapshot: Option<PlaygroundSnapshot>,
    }

    pub struct PlaygroundAnalyzerAnalysis;

    impl ArtifactAnalysis for PlaygroundAnalyzerAnalysis {
        type Parts = PlaygroundParts;
        const DIALECT: Dialect = Dialect { artifact_kind: "s.demonstrator.playground", standard: StandardId("1"), subset: SubsetId("*") };

        fn sniff(_source: &AnalyzeSource<'_>) -> semio_plugin::io::Confidence {
            semio_plugin::io::Confidence::Medium
        }

        fn analyze(sources: &[AnalyzeSource<'_>]) -> Analysis<Self::Parts> {
            let mut parts = PlaygroundParts::default();
            let mut diagnostics = Vec::new();
            let mut confidence = semio_plugin::io::Confidence::High;
            for source in sources {
                match source {
                    AnalyzeSource::Text(text) => match <PlaygroundSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(text) {
                        Ok(snapshot) => parts.snapshot = Some(snapshot),
                        Err(err) => {
                            confidence = semio_plugin::io::Confidence::Low;
                            diagnostics.push(semio_framework_diagnostic::Diagnostic::error("analyze.text", semio_framework_diagnostic::TextSpan::at(1, 1), err.to_string()));
                        }
                    },
                    AnalyzeSource::Binary(bytes) => match <PlaygroundSnapshot as pack::snapshot::ArtifactPack>::decode_pack(bytes) {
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

semio_plugin::derive_artifact_facets!(
    pub spec PlaygroundBuilderFacets {
        construction: derived_construction::PlaygroundBuilderConstruction,
        analysis: derived_analysis::PlaygroundAnalyzerAnalysis,
        composition: derived_composition::PlaygroundComposerComposition,
    }
    builder: PlaygroundBuilder,
    analyzer: PlaygroundAnalyzer,
    composer: PlaygroundComposer,
);

//#region 🧩️ArtifactItems5
pub mod artifact_items_5 {
use crate::{PlaygroundCapabilityRow};
use crate::{PLAYGROUND_DOCUMENT_SCHEMA};
use crate::{PLAYGROUND_DIALECT};

//#region 🔖️Register
/// 🔖️ Declares the Playground artifact's owned semantic capabilities.
pub fn definition() -> Result<semio_plugin::ArtifactDefinition, semio_plugin::ArtifactDefinitionError> {
    use semio_plugin::{ArtifactCapability, ArtifactCapabilityKind, ArtifactDefinition, ArtifactIdentity, ArtifactIdentityClaim, ArtifactIdentityNamespace, ArtifactLocale, ArtifactLocalization};

    let rows: &[PlaygroundCapabilityRow<'_>] = &[
        ("s.demonstrator.playground.standard.v1", "standard", "1", &[], None),
        ("s.demonstrator.playground.standard.v1.profile.any", "profile", "any", &[], None),
        ("s.demonstrator.playground.schema.artifact", "schema", "s.demonstrator.playground", &[("schema", "s.demonstrator.playground")], None),
        ("s.demonstrator.playground.inference.artifact", "inference", "s.demonstrator.playground.inference", &[("schema", "s.demonstrator.playground.inference")], None),
        ("s.demonstrator.playground.codec.document.v1", "codec", "playground.playground:playground", &[("codec", "playground.playground"), ("codec-extension", "21:playground.playground:playground")], None),
        ("s.demonstrator.playground.composer.native", "composer", "s.demonstrator.playground@1/*", &[("dialect", "s.demonstrator.playground@1/*")], None),
        ("s.demonstrator.playground.composer.format-1", "composer", "s.stdio.zip@2.0/*", &[("composition-route", "29:s.demonstrator.playground@1/*17:s.stdio.zip@2.0/*")], None),
        ("s.demonstrator.playground.composer.format-4", "composer", "s.stdio.json@rfc8259/*", &[("composition-route", "29:s.demonstrator.playground@1/*22:s.stdio.json@rfc8259/*")], None),
        ("s.demonstrator.playground.grammar.1", "grammar", "playground.document", &[("grammar", "playground.document")], None),
        ("s.demonstrator.playground.grammar.2", "grammar", "playground.op", &[("grammar", "playground.op")], None),
        ("s.demonstrator.playground.grammar.3", "grammar", "playground.diff", &[("grammar", "playground.diff")], None),
        ("s.demonstrator.playground.grammar.4", "grammar", "playground.pack", &[("grammar", "playground.pack")], None),
        ("s.demonstrator.playground.grammar.5", "grammar", "playground.spr", &[("grammar", "playground.spr")], None),
        ("s.demonstrator.playground.localization.en", "localization", "Playground", &[], Some(("en", "Playground"))),
        ("s.demonstrator.playground.localization.de", "localization", "Spielplatz", &[], Some(("de", "Spielplatz"))),
    ];
    let mut definition = ArtifactDefinition::new(ArtifactIdentity::parse("s.demonstrator.playground")?);
    for (identity, kind, descriptor, claims, localization) in rows {
        let mut capability = ArtifactCapability::new(ArtifactIdentity::parse(*identity)?, ArtifactCapabilityKind::parse(*kind)?).descriptor(descriptor.as_bytes())?;
        for (namespace, value) in *claims {
            capability = capability.claim(ArtifactIdentityClaim::new(ArtifactIdentityNamespace::parse(*namespace)?, *value)?)?;
        }
        if let Some((locale, text)) = localization {
            capability = capability.localization(ArtifactLocalization::new(ArtifactLocale::parse(*locale)?, *text)?)?;
        }
        definition = definition.capability(capability)?;
    }
    Ok(definition)
}

pub fn declaration() -> Result<semio_plugin::ArtifactDeclaration, semio_plugin::ArtifactDefinitionError> {
    semio_plugin::ArtifactDeclaration::builder(definition()?)
        .schema(crate::standards::v1::subsets::any::schema::playground_artifact_schema_descriptor())
        .document_codec_bare::<crate::standards::v1::subsets::any::schema::snapshot::PlaygroundSnapshot, crate::standards::v1::subsets::any::schema::mutations::PlaygroundMutation>(PLAYGROUND_DOCUMENT_SCHEMA, PLAYGROUND_DIALECT)
        .snapshot_inference::<crate::standards::v1::subsets::any::schema::inferences::PlaygroundInference, _>(crate::standards::v1::subsets::any::schema::inferences::playground_artifact_inference_descriptor())
        .composers(crate::standards::v1::subsets::any::io::io_registry::entries())
        .languages(pilot_languages())
        .try_build()
}

/// 📌️ Handcrafted facet grammars (text) and protocols (binary) for in-process execution — built once
/// and leaked to a `&'static` slice since `dsl::passthrough_hooks` isn't `const fn`. Private:
/// `declaration()` above is its only caller (moved here with it from `⚙️engine`, ticket
/// 26/08/12/ARTIFACTS-ONLY-PLUGIN-ARCHITECTURE reloc-g7 revision — kept unexported, not widened).
pub fn pilot_languages() -> &'static [semio_framework_dsl::LanguageSpec] {
    static LANGUAGES: std::sync::OnceLock<Vec<semio_framework_dsl::LanguageSpec>> = std::sync::OnceLock::new();
    LANGUAGES.get_or_init(build_pilot_languages).as_slice()
}

pub fn build_pilot_languages() -> Vec<semio_framework_dsl::LanguageSpec> {
    vec![playground_document_language(), playground_op_language(), playground_diff_language(), playground_pack_language(), playground_spr_language()]
}

pub fn playground_document_language() -> semio_framework_dsl::LanguageSpec {
    semio_framework_dsl::LanguageSpec {
        id: "playground.document",
        extension: Some("playground"),
        role: semio_framework_dsl::LanguageRole::Document,
        grammar: Some(crate::standards::v1::subsets::any::io::text::snapshot::COMPONENT_GRAMMAR_SEMIO),
        grammar_path: Some(crate::standards::v1::subsets::any::io::text::snapshot::COMPONENT_GRAMMAR_PATH),
        protocol: Some(crate::standards::v1::subsets::any::io::binary::snapshot::COMPONENT_PROTOCOL_SEMIO),
        protocol_path: Some(crate::standards::v1::subsets::any::io::binary::snapshot::COMPONENT_PROTOCOL_PATH),
        hooks: semio_framework_dsl::passthrough_hooks("playground.document"),
    }
}

pub fn playground_op_language() -> semio_framework_dsl::LanguageSpec {
    semio_framework_dsl::LanguageSpec {
        id: "playground.op",
        extension: None,
        role: semio_framework_dsl::LanguageRole::Ops,
        grammar: Some(crate::standards::v1::subsets::any::io::text::mutations::COMPONENT_GRAMMAR_SEMIO),
        grammar_path: Some(crate::standards::v1::subsets::any::io::text::mutations::COMPONENT_GRAMMAR_PATH),
        protocol: Some(crate::standards::v1::subsets::any::io::binary::mutations::COMPONENT_PROTOCOL_SEMIO),
        protocol_path: Some(crate::standards::v1::subsets::any::io::binary::mutations::COMPONENT_PROTOCOL_PATH),
        hooks: semio_framework_dsl::passthrough_hooks("playground.op"),
    }
}

pub fn playground_diff_language() -> semio_framework_dsl::LanguageSpec {
    semio_framework_dsl::LanguageSpec {
        id: "playground.diff",
        extension: None,
        role: semio_framework_dsl::LanguageRole::Diff,
        grammar: Some(crate::standards::v1::subsets::any::io::text::diff::COMPONENT_GRAMMAR_SEMIO),
        grammar_path: Some(crate::standards::v1::subsets::any::io::text::diff::COMPONENT_GRAMMAR_PATH),
        protocol: None,
        protocol_path: None,
        hooks: semio_framework_dsl::passthrough_hooks("playground.diff"),
    }
}

pub fn playground_pack_language() -> semio_framework_dsl::LanguageSpec {
    semio_framework_dsl::LanguageSpec {
        id: "playground.pack",
        extension: None,
        role: semio_framework_dsl::LanguageRole::Pack,
        grammar: None,
        grammar_path: None,
        protocol: Some(crate::standards::v1::subsets::any::io::binary::snapshot::COMPONENT_PROTOCOL_SEMIO),
        protocol_path: Some(crate::standards::v1::subsets::any::io::binary::snapshot::COMPONENT_PROTOCOL_PATH),
        hooks: semio_framework_dsl::passthrough_hooks("playground.pack"),
    }
}

pub fn playground_spr_language() -> semio_framework_dsl::LanguageSpec {
    semio_framework_dsl::LanguageSpec {
        id: "playground.spr",
        extension: None,
        role: semio_framework_dsl::LanguageRole::Spr,
        grammar: None,
        grammar_path: None,
        protocol: Some(crate::standards::v1::subsets::any::io::binary::mutations::COMPONENT_PROTOCOL_SEMIO),
        protocol_path: Some(crate::standards::v1::subsets::any::io::binary::mutations::COMPONENT_PROTOCOL_PATH),
        hooks: semio_framework_dsl::passthrough_hooks("playground.spr"),
    }
}
//#endregion 🔖️Register
}
//#endregion 🧩️ArtifactItems5
