//! 🧾️ Bounded and resumable proof catalogs of the VCS play app. See [`super`].

use super::*;

//#region 🔖️VcsPlayApp
//#region 🧾️ProofCatalogs
pub struct VcsBoundedProofs;

impl VcsBoundedProofs {
    pub fn proofs() -> Vec<semio_plugin::ArtifactBoundedFirstStepProof> { Self::bounded_first_step_tool_proofs() }

    semio_plugin::bounded_first_step_tool_proofs! {
        owner: EditorApp<VcsPlayApp>,
        owner_file: "✏️s/🔌️plugins/🌿️vcs/🗿️artifacts/🌿️vcs/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs",
        controller: "s.vcs.vcs@1/*#editor",
        artifact_schema: "vcs.vcs",
        factory: "VcsBoundedCommandJobFactory",
        factory_type: VcsBoundedCommandJobFactory,
        tools: {
            "incrementCounter" => ToolExecutionContract::bounded_first_step(8_192, 32, 32, 16_384, 7_500),
            "renameVcs" => ToolExecutionContract::bounded_first_step(8_192, 32, 32, 16_384, 7_500),
            "changeCounter" => ToolExecutionContract::bounded_first_step(8_192, 32, 32, 16_384, 7_500),
            "changeStatus" => ToolExecutionContract::bounded_first_step(8_192, 32, 32, 16_384, 7_500),
            "changeNotes" => ToolExecutionContract::bounded_first_step(8_192, 32, 32, 16_384, 7_500),
            "noOperation" => ToolExecutionContract::bounded_first_step(8_192, 32, 32, 16_384, 7_500),
            "canvasPointerDown" => ToolExecutionContract::bounded_first_step(8_192, 32, 32, 16_384, 7_500),
            "canvasPointerMove" => ToolExecutionContract::bounded_first_step(8_192, 32, 32, 16_384, 7_500),
            "canvasPointerUp" => ToolExecutionContract::bounded_first_step(8_192, 32, 32, 16_384, 7_500),
            "canvasWheel" => ToolExecutionContract::bounded_first_step(8_192, 32, 32, 16_384, 7_500),
            "setActiveExample" => ToolExecutionContract::bounded_first_step(8_192, 32, 32, 16_384, 7_500),
        }
    }
}

pub struct VcsResumableProofs;

impl VcsResumableProofs {
    pub fn proofs() -> Vec<semio_plugin::ArtifactBoundedFirstStepProof> { Self::bounded_first_step_tool_proofs() }

    semio_plugin::bounded_first_step_tool_proofs! {
        owner: EditorApp<VcsPlayApp>,
        owner_file: "✏️s/🔌️plugins/🌿️vcs/🗿️artifacts/🌿️vcs/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs",
        controller: "s.vcs.vcs@1/*#editor",
        artifact_schema: "vcs.vcs",
        factory: "VcsResumableCommandJobFactory",
        factory_type: VcsResumableCommandJobFactory,
        tools: {
            "textEdit" => ToolExecutionContract::resumable(8_192, 16_400, 1, 16_384, 7_500, 1, 1),
            "edit" => ToolExecutionContract::resumable(8_192, 16_400, 1, 16_384, 7_500, 1, 1),
        }
    }
}

pub struct VcsFileProofs;

impl VcsFileProofs {
    pub fn proofs() -> Vec<semio_plugin::ArtifactBoundedFirstStepProof> { Self::bounded_first_step_tool_proofs() }

    semio_plugin::bounded_first_step_tool_proofs! {
        owner: EditorApp<VcsPlayApp>,
        owner_file: "✏️s/🔌️plugins/🌿️vcs/🗿️artifacts/🌿️vcs/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs",
        controller: "s.vcs.vcs@1/*#editor",
        artifact_schema: "vcs.vcs",
        factory: "VcsFileCommandJobFactory",
        factory_type: VcsFileCommandJobFactory,
        tools: {
            "exportFile" => vcs_file_contract(),
            "importFileRequest" => vcs_file_contract(),
            "importFile" => vcs_file_contract(),
        }
    }
}
//#endregion 🧾️ProofCatalogs
//#endregion 🔖️VcsPlayApp
