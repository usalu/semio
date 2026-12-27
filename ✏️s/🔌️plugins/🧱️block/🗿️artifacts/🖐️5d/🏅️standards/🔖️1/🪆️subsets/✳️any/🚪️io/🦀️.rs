//! 🚪️ IO `s.block.block5d` (1/✳️any) — `io() -> IoDeclaration`: this subset's native codecs plus every
//! foreign hop, aggregated from the typed `Serializer<Block5dSnapshot>`/`Deserializer<Block5dSnapshot>`
//! leaves under `📥️import/🧩️deserializers`/`📤️export/🧵️serializers`. Foreign io goes EXCLUSIVELY
//! through the framework's `io_mechanism` registry, reached from the sibling `🪆️subsets/✳️any/🦀️.rs`'s
//! `io: io::io()` — the same wiring `🗒️note`/`🖍️draw` use.
//!
//! The OLD `ComposerEntry`/`io_registry` export channel this file used to carry is DELETED, not
//! shimmed (ticket 26/09/05/BLOCK-PLUGIN-END-TO-END, W3): nothing in the repo ever called its
//! `entries()`, and the `serialize_bytes` free functions it dispatched to handed back this subset's
//! DSL text mislabelled as zip/png/stl/obj bytes. `import_stdio_kinds()`/`export_stdio_kinds()` went
//! with it — the live lists are `artifact_kind()`'s own fields in the artifact root.
//!
//! `derived_composition` below STAYS and is now native-only: it is the `ArtifactComposition` facet
//! `semio_plugin::derive_artifact_facets!` requires in the sibling `🧬️schema/🦀️.rs`, and
//! every foreign-format branch it used to carry now lives in a typed leaf instead.
//!
//! Format coverage:
//!
//! | foreign dialect | direction | fidelity | behaviour |
//! |---|---|---|---|
//! | `s.stdio.txt@utf-8/*` | both | `Exact` | this subset's own `.semio` DSL snapshot text — the exact bytes `📚️examples/**/🗣️.dsl.semio` carry |
//! | `s.stdio.json@rfc8259/*` | both | `Exact` | the `dsl::ToValue` record tree as compact rfc8259 |
//! | `s.stdio.zip@2.0/*` | both | `Exact` | a real zip 2.0 container: `snapshot.block5d.semio` + `snapshot.json` |
//! | `s.stdio.semio@v1/mesh` | both | `Lossy` | embedded glTF representation and grip points |
//! | `s.stdio.semio@v1/drawing` | both | `Lossy` | presentation outline, label and rim grips |
//! | `s.stdio.semio@v1/kit` | both | `Lossy` | the part kind and its grip kinds as types |
//! | `s.stdio.semio@v1/table`, `/graph` | export | `Lossy` | grip rows; kind, grip kinds and compatibility links |
//!
//! Other file formats are reached through these hubs.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🔖️IoDeclaration
/// 🚪️ This subset's complete io declaration — the native `LanguagePair`s and `ArtifactCodec` plus
/// the typed foreign and hub entries. `pilot_languages()` indices are fixed by that function's own
/// literal `vec![document, op, diff, pack, spr]` order, the same role→slot mapping `🗒️note`'s
/// `io()` uses.
pub fn io() -> semio_plugin::app::declarations::IoDeclaration {
    use semio_s_artifact_block_5d_io_write::serializers::artifacts as export;
    use semio_s_artifact_block_5d_io_read::deserializers::artifacts as import;
    use semio_s_artifact_block_5d_io_write::semio_hubs as export_hubs;
    use semio_s_artifact_block_5d_io_read::semio_hubs as import_hubs;
    use semio_s_artifact_block_5d_model::{Block5dSnapshot, BLOCK5D_DIALECT, BLOCK_5D_SCHEMA};
    use semio_s_artifact_block_5d_mutations::Block5dMutation;
    use semio_os_kernel::io::io_mechanism::{deserializer_entry, serializer_entry, IoEntry};
    use semio_plugin::app::declarations::{IoDeclaration, LanguagePair, NativeCodecs};
    use std::sync::OnceLock;

    /// 🎹️ One vtable row per typed leaf, both directions per format — the single place this subset
    /// advertises what it can and cannot convert.
    fn entries() -> &'static [IoEntry] {
        static ENTRIES: OnceLock<Vec<IoEntry>> = OnceLock::new();
        ENTRIES
            .get_or_init(|| {
                vec![
                    serializer_entry::<Block5dSnapshot, export::txt::v_utf_8::any::Block5dIntoTxt>(BLOCK5D_DIALECT),
                    deserializer_entry::<Block5dSnapshot, import::txt::v_utf_8::any::TxtIntoBlock5d>(BLOCK5D_DIALECT),
                    serializer_entry::<Block5dSnapshot, export::json::v_rfc8259::any::Block5dIntoJson>(BLOCK5D_DIALECT),
                    deserializer_entry::<Block5dSnapshot, import::json::v_rfc8259::any::JsonIntoBlock5d>(BLOCK5D_DIALECT),
                    serializer_entry::<Block5dSnapshot, export::zip::v2_0::any::Block5dIntoZip>(BLOCK5D_DIALECT),
                    deserializer_entry::<Block5dSnapshot, import::zip::v2_0::any::ZipIntoBlock5d>(BLOCK5D_DIALECT),
                    serializer_entry::<Block5dSnapshot, export_hubs::Block5dIntoMesh>(BLOCK5D_DIALECT),
                    serializer_entry::<Block5dSnapshot, export_hubs::Block5dIntoDrawing>(BLOCK5D_DIALECT),
                    serializer_entry::<Block5dSnapshot, export_hubs::Block5dIntoTable>(BLOCK5D_DIALECT),
                    serializer_entry::<Block5dSnapshot, export_hubs::Block5dIntoGraph>(BLOCK5D_DIALECT),
                    serializer_entry::<Block5dSnapshot, export_hubs::Block5dIntoKit>(BLOCK5D_DIALECT),
                    deserializer_entry::<Block5dSnapshot, semio_s_artifact_block_5d_io_read::mesh_files::GltfIntoBlock5d>(BLOCK5D_DIALECT),
                    deserializer_entry::<Block5dSnapshot, semio_s_artifact_block_5d_io_read::mesh_files::ObjIntoBlock5d>(BLOCK5D_DIALECT),
                    deserializer_entry::<Block5dSnapshot, semio_s_artifact_block_5d_io_read::mesh_files::StlIntoBlock5d>(BLOCK5D_DIALECT),
                    deserializer_entry::<Block5dSnapshot, semio_s_artifact_block_5d_io_read::mesh_files::PlyIntoBlock5d>(BLOCK5D_DIALECT),
                    deserializer_entry::<Block5dSnapshot, import_hubs::MeshIntoBlock5d>(BLOCK5D_DIALECT),
                    deserializer_entry::<Block5dSnapshot, import_hubs::DrawingIntoBlock5d>(BLOCK5D_DIALECT),
                    deserializer_entry::<Block5dSnapshot, import_hubs::KitIntoBlock5d>(BLOCK5D_DIALECT),
                ]
            })
            .as_slice()
    }

    let langs = crate::pilot_languages();
    IoDeclaration {
        native: NativeCodecs {
            snapshot: LanguagePair { text: Some(&langs[0]), binary: Some(&langs[3]) },
            diff: LanguagePair { text: Some(&langs[2]), binary: None },
            mutations: LanguagePair { text: Some(&langs[1]), binary: Some(&langs[4]) },
            inferences: None,
            codec: store::bare_artifact_codec::<Block5dSnapshot, Block5dMutation>(BLOCK_5D_SCHEMA.to_string()),
        },
        entries: entries(),
    }
}
//#endregion 🔖️IoDeclaration

//#region 🎹️DerivedComposition
pub mod derived_composition {
    use crate::Block5dAnalyzer;
    use semio_s_artifact_block_5d_model::Block5dSnapshot;
    use {store::io::AnalyzeSource,semio_plugin::ArtifactComposition,store::io::ComposeError,store::io::ComposeSource,store::io::Composition,semio_framework_artifact_reference::Dialect,semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};

    const DIALECT: Dialect = Dialect { artifact_kind: "s.block.block5d", standard: StandardId("1"), subset: SubsetId("*") };

    /// 🎹️ The `ArtifactComposition` facet `derive_artifact_facets!` binds in `🧬️schema/🦀️.rs`.
    /// Native-only by design: foreign dialects are the `io_mechanism` entries in `io()` below, not
    /// composer sources.
    pub struct Block5dComposerComposition;

    impl ArtifactComposition for Block5dComposerComposition {
        type Snapshot = Block5dSnapshot;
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
                    let analysis = Block5dAnalyzer::analyze(&[native]);
                    if let Some(snapshot) = analysis.parts.snapshot {
                        return Ok(Composition { snapshot, confidence: analysis.confidence, diagnostics: analysis.diagnostics });
                    }
                }
            }
            Err(ComposeError { message: "Block5dComposerComposition: no source in this artifact's own dialect".into(), diagnostics: Vec::new() })
        }
    }
}
pub use derived_composition::*;
//#endregion 🎹️DerivedComposition



pub mod derived_construction {
    use semio_s_artifact_block_5d_diff::Block5dDiff;
    use semio_s_artifact_block_5d_model::Block5dSnapshot;
    use semio_s_artifact_block_5d_mutations::Block5dMutation;
    use semio_plugin::ArtifactBuilder;

    #[derive(Clone, Debug, Default)]
    pub struct Block5dBuilderConstruction {
        snapshot: Block5dSnapshot,
        diagnostics: Vec<semio_framework_diagnostic::Diagnostic>,
    }

    impl ArtifactBuilder for Block5dBuilderConstruction {
        type Snapshot = Block5dSnapshot;
        type Mutation = Block5dMutation;
        type Diff = Block5dDiff;
        fn empty() -> Self {
            Self { snapshot: Block5dSnapshot::default(), diagnostics: Vec::new() }
        }
        fn from_snapshot(snapshot: Self::Snapshot) -> Self {
            Self { snapshot, diagnostics: Vec::new() }
        }
        fn from_text(text: &str) -> Result<Self, semio_framework_diagnostic::TextError> {
            Ok(Self::from_snapshot(<Block5dSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(text)?))
        }
        fn from_binary(bytes: &[u8]) -> Result<Self, store::PackError> {
            Ok(Self::from_snapshot(<Block5dSnapshot as pack::snapshot::ArtifactPack>::decode_pack(bytes)?))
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
    use semio_s_artifact_block_5d_model::Block5dSnapshot;
    use {store::io::Analysis,store::io::AnalyzeSource,semio_plugin::ArtifactAnalysis,semio_framework_artifact_reference::Dialect,semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};

    #[derive(Clone, Debug, Default)]
    pub struct Block5dParts {
        pub snapshot: Option<Block5dSnapshot>,
    }

    pub struct Block5dAnalyzerAnalysis;

    impl ArtifactAnalysis for Block5dAnalyzerAnalysis {
        type Parts = Block5dParts;
        const DIALECT: Dialect = Dialect { artifact_kind: "s.block.block5d", standard: StandardId("1"), subset: SubsetId("*") };

        fn sniff(_source: &AnalyzeSource<'_>) -> semio_plugin::io::Confidence {
            semio_plugin::io::Confidence::Medium
        }

        fn analyze(sources: &[AnalyzeSource<'_>]) -> Analysis<Self::Parts> {
            let mut parts = Block5dParts::default();
            let mut diagnostics = Vec::new();
            let mut confidence = semio_plugin::io::Confidence::High;
            for source in sources {
                match source {
                    AnalyzeSource::Text(text) => match <Block5dSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(text) {
                        Ok(snapshot) => parts.snapshot = Some(snapshot),
                        Err(err) => {
                            confidence = semio_plugin::io::Confidence::Low;
                            diagnostics.push(semio_framework_diagnostic::Diagnostic::error("analyze.text", semio_framework_diagnostic::TextSpan::at(1, 1), err.to_string()));
                        }
                    },
                    AnalyzeSource::Binary(bytes) => match <Block5dSnapshot as pack::snapshot::ArtifactPack>::decode_pack(bytes) {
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
    pub spec Block5dBuilderFacets {
        construction: Block5dBuilderConstruction,
        analysis: Block5dAnalyzerAnalysis,
        composition: Block5dComposerComposition,
    }
    builder: Block5dBuilder,
    analyzer: Block5dAnalyzer,
    composer: Block5dComposer,
);

/// 📌️ Handcrafted facet grammars (text) and protocols (binary) for in-process execution — built once
/// and leaked to a `&'static` slice since `dsl::passthrough_hooks` isn't `const fn`. `pub` (was
/// private): the new `🪆️subsets/✳️any/🦀️.rs` reads it to build `io_declaration()`'s native
/// codec pairs.
pub fn pilot_languages() -> &'static [semio_framework_dsl::LanguageSpec] {
    static LANGUAGES: std::sync::OnceLock<Vec<semio_framework_dsl::LanguageSpec>> = std::sync::OnceLock::new();
    LANGUAGES
        .get_or_init(|| {
            vec![
                semio_framework_dsl::LanguageSpec {
                    id: "block.block5d",
                    extension: Some("block5d"),
                    role: semio_framework_dsl::LanguageRole::Document,
                    grammar: Some(crate::text::snapshot::COMPONENT_GRAMMAR_SEMIO),
                    grammar_path: Some(crate::text::snapshot::COMPONENT_GRAMMAR_PATH),
                    protocol: Some(crate::binary::snapshot::COMPONENT_PROTOCOL_SEMIO),
                    protocol_path: Some(crate::binary::snapshot::COMPONENT_PROTOCOL_PATH),
                    hooks: semio_framework_dsl::passthrough_hooks("block.block5d"),
                },
                semio_framework_dsl::LanguageSpec {
                    id: "block.block5d.op",
                    extension: None,
                    role: semio_framework_dsl::LanguageRole::Ops,
                    grammar: Some(crate::text::mutations::COMPONENT_GRAMMAR_SEMIO),
                    grammar_path: Some(crate::text::mutations::COMPONENT_GRAMMAR_PATH),
                    protocol: Some(crate::binary::mutations::COMPONENT_PROTOCOL_SEMIO),
                    protocol_path: Some(crate::binary::mutations::COMPONENT_PROTOCOL_PATH),
                    hooks: semio_framework_dsl::passthrough_hooks("block.block5d.op"),
                },
                semio_framework_dsl::LanguageSpec {
                    id: "block.block5d.diff",
                    extension: None,
                    role: semio_framework_dsl::LanguageRole::Diff,
                    grammar: Some(crate::text::diff::COMPONENT_GRAMMAR_SEMIO),
                    grammar_path: Some(crate::text::diff::COMPONENT_GRAMMAR_PATH),
                    protocol: None,
                    protocol_path: None,
                    hooks: semio_framework_dsl::passthrough_hooks("block.block5d.diff"),
                },
                semio_framework_dsl::LanguageSpec {
                    id: "5d.pack",
                    extension: None,
                    role: semio_framework_dsl::LanguageRole::Pack,
                    grammar: None,
                    grammar_path: None,
                    protocol: Some(crate::binary::snapshot::COMPONENT_PROTOCOL_SEMIO),
                    protocol_path: Some(crate::binary::snapshot::COMPONENT_PROTOCOL_PATH),
                    hooks: semio_framework_dsl::passthrough_hooks("5d.pack"),
                },
                semio_framework_dsl::LanguageSpec {
                    id: "5d.spr",
                    extension: None,
                    role: semio_framework_dsl::LanguageRole::Spr,
                    grammar: None,
                    grammar_path: None,
                    protocol: Some(crate::binary::mutations::COMPONENT_PROTOCOL_SEMIO),
                    protocol_path: Some(crate::binary::mutations::COMPONENT_PROTOCOL_PATH),
                    hooks: semio_framework_dsl::passthrough_hooks("5d.spr"),
                },
            ]
        })
        .as_slice()
}

//#region 🪢️Mounts
#[path = "💾️binary/🦀️.rs"]
pub mod binary;
#[cfg(test)]
#[path = "🧪️tests/🧊️mesh-files/🦀️.rs"]
mod mesh_files;
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
#[path = "📝️text/🦀️.rs"]
pub mod text;
//#endregion 🪢️Mounts
