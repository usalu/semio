//! 🔏️ Drawing proof catalogs: the gesture, region, image, export and bounded command proof records.

use super::{DrawingAddLayerCommandJobFactory, DrawingBoundedCommandJobFactory, DrawingExportCommandJobFactory, DrawingGestureOperationJobFactory, DrawingImageCommandJobFactory, DrawingRegionCommandJobFactory,DrawingPlayApp, DrawingImportCommandJobFactory};

//#region 🧾️ProofCatalogs
/// 🧾️ One `bounded_first_step_tool_proofs!` invocation per owned factory — the macro emits the whole
/// `bounded_first_step_tool_proofs()` body for a single factory, so an app with two factories declares
/// two catalogs and concatenates them in its `ArtifactEditor` item (process3d/flow precedent).
struct DrawingGestureProofs;

impl DrawingGestureProofs {
    semio_plugin::bounded_first_step_tool_proofs! {
        owner: semio_plugin::EditorApp<DrawingPlayApp>,
        owner_file: "✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs",
        controller: "s.draw.drawing@1/*#editor",
        artifact_schema: "drawing.document",
        factory: "DrawingGestureOperationJobFactory",
        factory_type: DrawingGestureOperationJobFactory,
        contract: super::gesture_jobs::DRAWING_GESTURE_CONTRACT,
        tools: ["canvasPointerDown", "canvasPointerMove", "canvasPointerUp", "canvasDoubleClick", "canvasCommitDraft", "canvasDraftBackspace", "canvasEscape"]
    }
}

struct DrawingRegionProofs;

impl DrawingRegionProofs {
    semio_plugin::bounded_first_step_tool_proofs! {
        owner: semio_plugin::EditorApp<DrawingPlayApp>,
        owner_file: "✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs",
        controller: "s.draw.drawing@1/*#editor",
        artifact_schema: "drawing.document",
        factory: "DrawingRegionCommandJobFactory",
        factory_type: DrawingRegionCommandJobFactory,
        contract: semio_framework::ToolExecutionContract::resumable(65_536, 4_096, 1, 262_144, 7_500, 1, 1),
        tools: ["outlineStroke", "flattenBoolean", "offsetPath", "erasePaths", "simplifyPaths", "previewPathOperation", "editSelection", "fitArtboardToDrawing", "setArtboardSize"]
    }
}

struct DrawingImageProofs;

impl DrawingImageProofs {
    semio_plugin::bounded_first_step_tool_proofs! {
        owner: semio_plugin::EditorApp<DrawingPlayApp>,
        owner_file: "✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs",
        controller: "s.draw.drawing@1/*#editor",
        artifact_schema: "drawing.document",
        factory: "DrawingImageCommandJobFactory",
        factory_type: DrawingImageCommandJobFactory,
        contract: semio_framework::ToolExecutionContract::resumable(89_481_584, 4_096, 1, 262_144, 7_500, 1, 1),
        tools: ["importImage"]
    }
}

struct DrawingImportProofs;

impl DrawingImportProofs {
    semio_plugin::bounded_first_step_tool_proofs! {
        owner: semio_plugin::EditorApp<DrawingPlayApp>,
        owner_file: "✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs",
        controller: "s.draw.drawing@1/*#editor",
        artifact_schema: "drawing.document",
        factory: "DrawingImportCommandJobFactory",
        factory_type: DrawingImportCommandJobFactory,
        contract: semio_framework::ToolExecutionContract::resumable(22_373_976, 4_096, 1, 262_144, 7_500, 1, 1),
        tools: ["importDocument"]
    }
}

struct DrawingExportProofs;

impl DrawingExportProofs {
    semio_plugin::bounded_first_step_tool_proofs! {
        owner: semio_plugin::EditorApp<DrawingPlayApp>,
        owner_file: "✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs",
        controller: "s.draw.drawing@1/*#editor",
        artifact_schema: "drawing.document",
        factory: "DrawingExportCommandJobFactory",
        factory_type: DrawingExportCommandJobFactory,
        contract: super::export_job::EXECUTION_CONTRACT,
        tools: ["exportDocument"]
    }
}

struct DrawingAddLayerProofs;
impl DrawingAddLayerProofs {
    semio_plugin::bounded_first_step_tool_proofs! {
        owner: semio_plugin::EditorApp<DrawingPlayApp>,
        owner_file: "✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs",
        controller: "s.draw.drawing@1/*#editor", artifact_schema: "drawing.document",
        factory: "DrawingAddLayerCommandJobFactory", factory_type: DrawingAddLayerCommandJobFactory,
        contract: super::bounded_commands::DRAWING_ADD_LAYER_CONTRACT, tools: ["addLayer"]
    }
}

struct DrawingBoundedProofs;

impl DrawingBoundedProofs {
    semio_plugin::bounded_first_step_tool_proofs! {
        owner: semio_plugin::EditorApp<DrawingPlayApp>,
        owner_file: "✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs",
        controller: "s.draw.drawing@1/*#editor",
        artifact_schema: "drawing.document",
        factory: "DrawingBoundedCommandJobFactory",
        factory_type: DrawingBoundedCommandJobFactory,
        contract: semio_framework::ToolExecutionContract::bounded_first_step(65_536, 4_096, 1, 262_144, 7_500),
        tools: [
            "replaceDocument", "commitDocument", "loadDocumentJson", "setActiveExample", "setSelectedOpacity", "engagementSubmit",
            "dropLayerKind", "moveLayer", "dropOnLayerTree", "deleteLayer", "duplicateLayer", "toggleLayerVisible", "combineBoolean",
            "patchLayer", "patchLayers", "setCamera", "setCameraZoom", "engagementInput", "editFill", "editPath", "copyStyle", "pasteStyle", "setSnapObjects", "setSnapGrid", "zoomIn", "zoomOut", "zoomActual", "fitArtboard", "fitDrawing", "fitSelection", "setGridVisible", "setRulersVisible", "setGridSpacing", "setToolOption", "setKeepToolActive", "editText", "textEditInput", "textEditCommit", "textEditCancel",
            "deleteSelection",
    "nudgeSelectionLeft", "nudgeSelectionLeftFast", "nudgeSelectionRight", "nudgeSelectionRightFast", "nudgeSelectionUp", "nudgeSelectionUpFast", "nudgeSelectionDown", "nudgeSelectionDownFast", "gestureNext", "gesturePrevious",
        ]
    }
}
pub(super) fn drawing_bounded_proofs() -> Vec<semio_plugin::ArtifactBoundedFirstStepProof> {
    DrawingGestureProofs::bounded_first_step_tool_proofs()
        .into_iter()
        .chain(DrawingBoundedProofs::bounded_first_step_tool_proofs())
        .chain(DrawingAddLayerProofs::bounded_first_step_tool_proofs())
        .chain(DrawingRegionProofs::bounded_first_step_tool_proofs())
        .chain(DrawingImageProofs::bounded_first_step_tool_proofs())
        .chain(DrawingImportProofs::bounded_first_step_tool_proofs())
        .chain(DrawingExportProofs::bounded_first_step_tool_proofs())
        .collect()
}
//#endregion 🧾️ProofCatalogs
