//! 🚪️ IO s.process3d (1/✳️any) — the artifact declaration owns this composer table.

extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;

//#region 🧩️Modules
#[path = "."]
pub mod import {
    #[path = "."]
    pub mod deserializers {
        #[path = "."]
        pub mod artifacts {
            #[path = "."]
            pub mod step {
                #[path = "."]
                pub mod v_ap214 {
                    #[path = "."]
                    pub mod any {
                        #[path = "📥️import/🧩️deserializers/🗿️artifacts/📐️step/🔖️ap214/✳️any/🦀️.rs"]
                        mod component;
                        pub use component::*;
                    }
                }
            }
            #[path = "."]
            pub mod gltf {
                #[path = "."]
                pub mod v2_0 {
                    #[path = "."]
                    pub mod any {
                        #[path = "📥️import/🧩️deserializers/🗿️artifacts/🎬️gltf/🔖️2.0/✳️any/🦀️.rs"]
                        mod component;
                        pub use component::*;
                    }
                }
            }
            #[path = "."]
            pub mod obj {
                #[path = "."]
                pub mod v3_0 {
                    #[path = "."]
                    pub mod any {
                        #[path = "📥️import/🧩️deserializers/🗿️artifacts/🧊️obj/🔖️3.0/✳️any/🦀️.rs"]
                        mod component;
                        pub use component::*;
                    }
                }
            }
            #[path = "."]
            pub mod stl {
                #[path = "."]
                pub mod v_ascii {
                    #[path = "."]
                    pub mod any {
                        #[path = "📥️import/🧩️deserializers/🗿️artifacts/🔺️stl/🔖️ascii/✳️any/🦀️.rs"]
                        mod component;
                        pub use component::*;
                    }
                }
            }
            #[path = "."]
            pub mod ply {
                #[path = "."]
                pub mod v1_0 {
                    #[path = "."]
                    pub mod any {
                        #[path = "📥️import/🧩️deserializers/🗿️artifacts/🧱️ply/🔖️1.0/✳️any/🦀️.rs"]
                        mod component;
                        pub use component::*;
                    }
                }
            }
            #[path = "."]
            pub mod dwg {
                #[path = "."]
                pub mod v_ac1024 {
                    #[path = "."]
                    pub mod any {
                        #[path = "📥️import/🧩️deserializers/🗿️artifacts/🖊️dwg/🔖️ac1024/✳️any/🦀️.rs"]
                        mod component;
                        pub use component::*;
                    }
                }
            }
            #[path = "."]
            pub mod dxf {
                #[path = "."]
                pub mod v_r12 {
                    #[path = "."]
                    pub mod any {
                        #[path = "📥️import/🧩️deserializers/🗿️artifacts/🖋️dxf/🔖️r12/✳️any/🦀️.rs"]
                        mod component;
                        pub use component::*;
                    }
                }
            }
            #[path = "."]
            pub mod txt {
                #[path = "."]
                pub mod v_utf_8 {
                    #[path = "."]
                    pub mod any {
                        #[path = "📥️import/🧩️deserializers/🗿️artifacts/🔤️txt/🔖️utf-8/✳️any/🦀️.rs"]
                        mod component;
                        pub use component::*;
                    }
                }
            }
            #[path = "."]
            pub mod json {
                #[path = "."]
                pub mod v_rfc8259 {
                    #[path = "."]
                    pub mod any {
                        #[path = "📥️import/🧩️deserializers/🗿️artifacts/🔣️json/🔖️rfc8259/✳️any/🦀️.rs"]
                        mod component;
                        pub use component::*;
                    }
                }
            }
        }
    }
}
#[path = "."]
pub mod export {
    #[path = "."]
    pub mod serializers {
        #[path = "."]
        pub mod artifacts {
            #[path = "."]
            pub mod step {
                #[path = "."]
                pub mod v_ap214 {
                    #[path = "."]
                    pub mod any {
                        #[path = "📤️export/🧵️serializers/🗿️artifacts/📐️step/🔖️ap214/✳️any/🦀️.rs"]
                        mod component;
                        pub use component::*;
                    }
                }
            }
            #[path = "."]
            pub mod gltf {
                #[path = "."]
                pub mod v2_0 {
                    #[path = "."]
                    pub mod any {
                        #[path = "📤️export/🧵️serializers/🗿️artifacts/🎬️gltf/🔖️2.0/✳️any/🦀️.rs"]
                        mod component;
                        pub use component::*;
                    }
                }
            }
            #[path = "."]
            pub mod obj {
                #[path = "."]
                pub mod v3_0 {
                    #[path = "."]
                    pub mod any {
                        #[path = "📤️export/🧵️serializers/🗿️artifacts/🧊️obj/🔖️3.0/✳️any/🦀️.rs"]
                        mod component;
                        pub use component::*;
                    }
                }
            }
            #[path = "."]
            pub mod stl {
                #[path = "."]
                pub mod v_ascii {
                    #[path = "."]
                    pub mod any {
                        #[path = "📤️export/🧵️serializers/🗿️artifacts/🔺️stl/🔖️ascii/✳️any/🦀️.rs"]
                        mod component;
                        pub use component::*;
                    }
                }
            }
            #[path = "."]
            pub mod ply {
                #[path = "."]
                pub mod v1_0 {
                    #[path = "."]
                    pub mod any {
                        #[path = "📤️export/🧵️serializers/🗿️artifacts/🧱️ply/🔖️1.0/✳️any/🦀️.rs"]
                        mod component;
                        pub use component::*;
                    }
                }
            }
            #[path = "."]
            pub mod dwg {
                #[path = "."]
                pub mod v_ac1024 {
                    #[path = "."]
                    pub mod any {
                        #[path = "📤️export/🧵️serializers/🗿️artifacts/🖊️dwg/🔖️ac1024/✳️any/🦀️.rs"]
                        mod component;
                        pub use component::*;
                    }
                }
            }
            #[path = "."]
            pub mod dxf {
                #[path = "."]
                pub mod v_r12 {
                    #[path = "."]
                    pub mod any {
                        #[path = "📤️export/🧵️serializers/🗿️artifacts/🖋️dxf/🔖️r12/✳️any/🦀️.rs"]
                        mod component;
                        pub use component::*;
                    }
                }
            }
            #[path = "."]
            pub mod png {
                #[path = "."]
                pub mod v1_2 {
                    #[path = "."]
                    pub mod any {
                        #[path = "📤️export/🧵️serializers/🗿️artifacts/📷️png/🔖️1.2/✳️any/🦀️.rs"]
                        mod component;
                        pub use component::*;
                    }
                }
            }
            #[path = "."]
            pub mod txt {
                #[path = "."]
                pub mod v_utf_8 {
                    #[path = "."]
                    pub mod any {
                        #[path = "📤️export/🧵️serializers/🗿️artifacts/🔤️txt/🔖️utf-8/✳️any/🦀️.rs"]
                        mod component;
                        pub use component::*;
                    }
                }
            }
            #[path = "."]
            pub mod json {
                #[path = "."]
                pub mod v_rfc8259 {
                    #[path = "."]
                    pub mod any {
                        #[path = "📤️export/🧵️serializers/🗿️artifacts/🔣️json/🔖️rfc8259/✳️any/🦀️.rs"]
                        mod component;
                        pub use component::*;
                    }
                }
            }
        }
    }
}
//#endregion 🧩️Modules

/// 📥️ The stdio kinds with a mounted import leaf.
pub fn import_stdio_kinds() -> &'static [&'static str] {
    semio_s_artifact_process_process3d_model::snapshot::PROCESS3D_IMPORT_STDIO_KINDS
}
/// 📤️ The stdio kinds with a mounted export leaf.
pub fn export_stdio_kinds() -> &'static [&'static str] {
    semio_s_artifact_process_process3d_model::snapshot::PROCESS3D_EXPORT_STDIO_KINDS
}
//#region 🎹️DerivedComposition
pub mod derived_composition {
    use crate::Process3dAnalyzer;
    use semio_s_artifact_process_process3d_model::snapshot::Process3dSnapshot;
    use {semio_plugin::io::AnalyzeSource,semio_plugin::ArtifactComposition,semio_plugin::io::ComposeError,semio_plugin::io::ComposeSource,semio_plugin::io::Composition,semio_framework_artifact_reference::Dialect,semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};

    const DIALECT: Dialect = Dialect { artifact_kind: "s.process.process3d", standard: StandardId("1"), subset: SubsetId("*") };
    const DEPENDENCIES: &[(Dialect, &str)] = &[
        (Dialect { artifact_kind: "s.stdio.step", standard: StandardId("ap214"), subset: SubsetId("*") }, "stdio.step"),
        (Dialect { artifact_kind: "s.stdio.gltf", standard: StandardId("2.0"), subset: SubsetId("*") }, "stdio.gltf"),
        (Dialect { artifact_kind: "s.stdio.obj", standard: StandardId("3.0"), subset: SubsetId("*") }, "stdio.obj"),
        (Dialect { artifact_kind: "s.stdio.stl", standard: StandardId("ascii"), subset: SubsetId("*") }, "stdio.stl"),
        (Dialect { artifact_kind: "s.stdio.ply", standard: StandardId("1.0"), subset: SubsetId("*") }, "stdio.ply"),
        (Dialect { artifact_kind: "s.stdio.dwg", standard: StandardId("ac1024"), subset: SubsetId("*") }, "stdio.dwg"),
        (Dialect { artifact_kind: "s.stdio.dxf", standard: StandardId("r12"), subset: SubsetId("*") }, "stdio.dxf"),
        (Dialect { artifact_kind: "s.stdio.json", standard: StandardId("rfc8259"), subset: SubsetId("*") }, "stdio.json"),
        (Dialect { artifact_kind: "s.stdio.txt", standard: StandardId("utf-8"), subset: SubsetId("*") }, "stdio.txt"),
    ];

    pub struct Process3dComposerComposition;

    impl ArtifactComposition for Process3dComposerComposition {
        type Snapshot = Process3dSnapshot;
        const WRITES: Dialect = DIALECT;

        fn reads() -> &'static [Dialect] {
            static READS: std::sync::LazyLock<Vec<Dialect>> = std::sync::LazyLock::new(|| std::iter::once(DIALECT).chain(DEPENDENCIES.iter().map(|(dialect, _)| *dialect)).collect());
            &READS
        }

        fn compose(sources: &[ComposeSource<'_>]) -> Result<Composition<Self::Snapshot>, ComposeError> {
            for source in sources {
                let bytes: &[u8] = match &source.payload {
                    AnalyzeSource::Text(t) => t.as_bytes(),
                    AnalyzeSource::Binary(b) => b,
                };
                if source.dialect == DIALECT {
                    let native = match &source.payload {
                        AnalyzeSource::Text(t) => AnalyzeSource::Text(t),
                        AnalyzeSource::Binary(b) => AnalyzeSource::Binary(b),
                    };
                    let analysis = Process3dAnalyzer::analyze(&[native]);
                    if let Some(snapshot) = analysis.parts.snapshot {
                        return Ok(Composition { snapshot, confidence: analysis.confidence, diagnostics: analysis.diagnostics });
                    }
                }
                if let Some((_, kind)) = DEPENDENCIES.iter().find(|(dialect, _)| source.dialect == *dialect) {
                    if let Ok(import) = crate::exchange::import_process3d_bytes(kind, bytes) {
                        return Ok(Composition { snapshot: import.snapshot, confidence: semio_plugin::io::Confidence::Medium, diagnostics: crate::exchange::loss_diagnostics(&import.losses) });
                    }
                }
            }
            Err(ComposeError { message: "Process3dComposerComposition: no source in a known read dialect".into(), diagnostics: Vec::new() })
        }
    }
}
pub use derived_composition::*;
//#endregion 🎹️DerivedComposition

#[path = "🔀️exchange/🦀️.rs"]
pub mod exchange;
pub use exchange::*;

//#region 🚪️DerivedIoRegistry
pub mod io_registry {
    use crate::Process3dBuilder as Process3dAnyBuilder;
    use crate::Process3dComposer as Process3dAnyComposer;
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
    const PROCESS3D_DIALECT: Dialect = Dialect { artifact_kind: "s.process.process3d", standard: StandardId("1"), subset: SubsetId("*") };
    const PROCESS3D_JSON_BRIDGE_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.json", standard: StandardId("rfc8259"), subset: SubsetId("*") };

    fn rebuild_native_snapshot(sources: &[ErasedComposeSource]) -> Result<semio_s_artifact_process_process3d_model::snapshot::Process3dSnapshot, ComposeError> {
        if let Some(source) = sources.iter().find(|s| s.dialect == PROCESS3D_DIALECT) {
            let builder = match &source.payload {
                IoPayload::Text(t) => Process3dAnyBuilder::from_text(t).map_err(|e| ComposeError { message: e.to_string(), diagnostics: Vec::new() })?,
                IoPayload::Binary(b) => Process3dAnyBuilder::from_binary(b).map_err(|e| ComposeError { message: e.to_string(), diagnostics: Vec::new() })?,
            };
            return builder.build().map_err(|diagnostics| ComposeError { message: "Process3dComposer export: build() failed".into(), diagnostics });
        }
        if let Some(source) = sources.iter().find(|s| s.dialect == PROCESS3D_JSON_BRIDGE_DIALECT) {
            let bytes: Vec<u8> = match &source.payload {
                IoPayload::Text(t) => t.as_bytes().to_vec(),
                IoPayload::Binary(b) => b.clone(),
            };
            return crate::import::deserializers::artifacts::json::v_rfc8259::any::deserialize_bytes(&bytes).map_err(|e| ComposeError { message: e.to_string(), diagnostics: Vec::new() });
        }
        Err(ComposeError { message: "Process3dComposer export: no native or json-bridge source provided".into(), diagnostics: Vec::new() })
    }
    const EXPORT_STEP_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.step", standard: StandardId("ap214"), subset: SubsetId("*") };
    const EXPORT_GLTF_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.gltf", standard: StandardId("2.0"), subset: SubsetId("*") };
    const EXPORT_OBJ_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.obj", standard: StandardId("3.0"), subset: SubsetId("*") };
    const EXPORT_STL_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.stl", standard: StandardId("ascii"), subset: SubsetId("*") };
    const EXPORT_PLY_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.ply", standard: StandardId("1.0"), subset: SubsetId("*") };
    const EXPORT_DWG_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.dwg", standard: StandardId("ac1024"), subset: SubsetId("*") };
    const EXPORT_DXF_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.dxf", standard: StandardId("r12"), subset: SubsetId("*") };
    const EXPORT_PNG_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.png", standard: StandardId("1.2"), subset: SubsetId("*") };
    const EXPORT_JSON_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.json", standard: StandardId("rfc8259"), subset: SubsetId("*") };
    const EXPORT_TXT_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.txt", standard: StandardId("utf-8"), subset: SubsetId("*") };

    fn compose_export<'a>(sources: &'a [ErasedComposeSource], dialect: Dialect, format: &'static str) -> semio_plugin::ComposeFuture<'a> {
        Box::pin(async move {
            let failed = |message: String| ComposeError { message, diagnostics: Vec::new() };
            let snapshot = rebuild_native_snapshot(sources)?;
            let export = crate::exchange::export_process3d_model(&snapshot, None, format).map_err(failed)?.ok_or_else(|| failed("no workpiece remains to export".into()))?;
            let semio_framework::DslValue::String(data) = export.data else { return Err(failed("the export carries no file".into())) };
            let bytes = if export.encoding.is_some() { base64_codec::base64_standard_decode(data.as_bytes()).map_err(|error| failed(error.to_string()))? } else { data.into_bytes() };
            Ok(ComposedArtifact { dialect, payload: IoPayload::Binary(bytes), diagnostics: crate::exchange::loss_diagnostics(&export.losses), confidence: semio_plugin::io::Confidence::Medium })
        })
    }
    fn compose_export_step(sources: &[ErasedComposeSource]) -> semio_plugin::ComposeFuture<'_> {
        compose_export(sources, EXPORT_STEP_DIALECT, "step")
    }
    fn compose_export_gltf(sources: &[ErasedComposeSource]) -> semio_plugin::ComposeFuture<'_> {
        compose_export(sources, EXPORT_GLTF_DIALECT, "glb")
    }
    fn compose_export_obj(sources: &[ErasedComposeSource]) -> semio_plugin::ComposeFuture<'_> {
        compose_export(sources, EXPORT_OBJ_DIALECT, "obj")
    }
    fn compose_export_stl(sources: &[ErasedComposeSource]) -> semio_plugin::ComposeFuture<'_> {
        compose_export(sources, EXPORT_STL_DIALECT, "stl")
    }
    fn compose_export_ply(sources: &[ErasedComposeSource]) -> semio_plugin::ComposeFuture<'_> {
        compose_export(sources, EXPORT_PLY_DIALECT, "ply")
    }
    fn compose_export_dwg(sources: &[ErasedComposeSource]) -> semio_plugin::ComposeFuture<'_> {
        compose_export(sources, EXPORT_DWG_DIALECT, "dwg")
    }
    fn compose_export_dxf(sources: &[ErasedComposeSource]) -> semio_plugin::ComposeFuture<'_> {
        compose_export(sources, EXPORT_DXF_DIALECT, "dxf")
    }
    fn compose_export_png(sources: &[ErasedComposeSource]) -> semio_plugin::ComposeFuture<'_> {
        compose_export(sources, EXPORT_PNG_DIALECT, "png")
    }
    fn compose_export_json(sources: &[ErasedComposeSource]) -> semio_plugin::ComposeFuture<'_> {
        compose_export(sources, EXPORT_JSON_DIALECT, "json")
    }
    fn compose_export_txt(sources: &[ErasedComposeSource]) -> semio_plugin::ComposeFuture<'_> {
        compose_export(sources, EXPORT_TXT_DIALECT, "txt")
    }
    //#endregion 🔖️ExportEntries

    pub fn entries() -> &'static [ComposerEntry] {
        ENTRIES
            .get_or_init(|| {
                vec![
                    composer_entry_of::<Process3dAnyComposer>(),
                    ComposerEntry { writes: EXPORT_STEP_DIALECT, reads: &[PROCESS3D_DIALECT], compose: compose_export_step },
                    ComposerEntry { writes: EXPORT_GLTF_DIALECT, reads: &[PROCESS3D_DIALECT], compose: compose_export_gltf },
                    ComposerEntry { writes: EXPORT_OBJ_DIALECT, reads: &[PROCESS3D_DIALECT], compose: compose_export_obj },
                    ComposerEntry { writes: EXPORT_STL_DIALECT, reads: &[PROCESS3D_DIALECT], compose: compose_export_stl },
                    ComposerEntry { writes: EXPORT_PLY_DIALECT, reads: &[PROCESS3D_DIALECT], compose: compose_export_ply },
                    ComposerEntry { writes: EXPORT_DWG_DIALECT, reads: &[PROCESS3D_DIALECT], compose: compose_export_dwg },
                    ComposerEntry { writes: EXPORT_DXF_DIALECT, reads: &[PROCESS3D_DIALECT], compose: compose_export_dxf },
                    ComposerEntry { writes: EXPORT_PNG_DIALECT, reads: &[PROCESS3D_DIALECT], compose: compose_export_png },
                    ComposerEntry { writes: EXPORT_JSON_DIALECT, reads: &[PROCESS3D_DIALECT], compose: compose_export_json },
                    ComposerEntry { writes: EXPORT_TXT_DIALECT, reads: &[PROCESS3D_DIALECT], compose: compose_export_txt },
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

#[path = "🛰️hubs/🦀️.rs"]
pub mod hubs;


pub mod derived_construction {
    use semio_s_artifact_process_process3d_model_diff::Process3dDiff;
    use semio_s_artifact_process_process3d_mutations::Process3dMutation;
    use semio_s_artifact_process_process3d_model::snapshot::Process3dSnapshot;
    use semio_plugin::ArtifactBuilder;

    #[derive(Clone, Debug, Default)]
    pub struct Process3dBuilderConstruction {
        snapshot: Process3dSnapshot,
        diagnostics: Vec<semio_framework_diagnostic::Diagnostic>,
    }

    impl ArtifactBuilder for Process3dBuilderConstruction {
        type Snapshot = Process3dSnapshot;
        type Mutation = Process3dMutation;
        type Diff = Process3dDiff;
        fn empty() -> Self {
            Self { snapshot: Process3dSnapshot::default(), diagnostics: Vec::new() }
        }
        fn from_snapshot(snapshot: Self::Snapshot) -> Self {
            Self { snapshot, diagnostics: Vec::new() }
        }
        fn from_text(text: &str) -> Result<Self, semio_framework_diagnostic::TextError> {
            Ok(Self::from_snapshot(<Process3dSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(text)?))
        }
        fn from_binary(bytes: &[u8]) -> Result<Self, store::PackError> {
            Ok(Self::from_snapshot(<Process3dSnapshot as pack::snapshot::ArtifactPack>::decode_pack(bytes)?))
        }
        fn mutate(mut self, mutation: Self::Mutation) -> (Self, protocol::MutationOutcome<Self::Diff>) {
            let outcome = <Process3dMutation as protocol::ColdMutation<Process3dSnapshot>>::diff(&mutation, &self.snapshot);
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
    use semio_s_artifact_process_process3d_model::snapshot::Process3dSnapshot;
    use {semio_plugin::io::Analysis,semio_plugin::io::AnalyzeSource,semio_plugin::ArtifactAnalysis,semio_framework_artifact_reference::Dialect,semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};

    #[derive(Clone, Debug, Default)]
    pub struct Process3dParts {
        pub snapshot: Option<Process3dSnapshot>,
    }

    pub struct Process3dAnalyzerAnalysis;

    impl ArtifactAnalysis for Process3dAnalyzerAnalysis {
        type Parts = Process3dParts;
        const DIALECT: Dialect = Dialect { artifact_kind: "s.process.process3d", standard: StandardId("1"), subset: SubsetId("*") };

        fn sniff(_source: &AnalyzeSource<'_>) -> semio_plugin::io::Confidence {
            semio_plugin::io::Confidence::Medium
        }

        fn analyze(sources: &[AnalyzeSource<'_>]) -> Analysis<Self::Parts> {
            let mut parts = Process3dParts::default();
            let mut diagnostics = Vec::new();
            let mut confidence = semio_plugin::io::Confidence::High;
            for source in sources {
                match source {
                    AnalyzeSource::Text(text) => match <Process3dSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(text) {
                        Ok(snapshot) => parts.snapshot = Some(snapshot),
                        Err(err) => {
                            confidence = semio_plugin::io::Confidence::Low;
                            diagnostics.push(semio_framework_diagnostic::Diagnostic::error("analyze.text", semio_framework_diagnostic::TextSpan::at(1, 1), err.to_string()));
                        }
                    },
                    AnalyzeSource::Binary(bytes) => match <Process3dSnapshot as pack::snapshot::ArtifactPack>::decode_pack(bytes) {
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
    pub spec Process3dBuilderFacets {
        construction: Process3dBuilderConstruction,
        analysis: Process3dAnalyzerAnalysis,
        composition: Process3dComposerComposition,
    }
    builder: Process3dBuilder,
    analyzer: Process3dAnalyzer,
    composer: Process3dComposer,
);

#[cfg(test)]
#[path = "🧪️tests/🔬️exchange/🦀️.rs"]
mod exchange_tests;
