//! 🌳️ The piece and step verbs of the process tree: the action ids both the tree rows and the viewport menu fire, and the pure, document-only planners behind them (which piece a verb addresses, what a delete cascades over).

use semio_s_artifact_process_process3d_model::snapshot::{attachment_id, piece_id, piece_producer, Process3dSnapshot, ProcessStep};

//#region 🔖️Verbs
pub const VERB_SELECT_PIECE: &str = "selectPiece";
pub const VERB_ISOLATE_PIECE: &str = "isolatePiece";
pub const VERB_SHOW_ALL_PIECES: &str = "showAllPieces";
pub const VERB_CUT_PIECE: &str = "cutPiece";
pub const VERB_DRILL_PIECE: &str = "drillPiece";
pub const VERB_ATTACH_PIECE: &str = "attachPiece";
pub const VERB_RENAME_STEP: &str = "renameStep";
pub const VERB_SET_STEP_ENABLED: &str = "setStepEnabled";
pub const VERB_SHOW_STATE_AFTER_STEP: &str = "showStateAfterStep";
pub const VERB_INSERT_STEP_BEFORE: &str = "insertStepBefore";
pub const VERB_DELETE_STEP: &str = "removeStep";
pub const VERB_DELETE_BRANCH: &str = "deleteBranch";
//#endregion 🔖️Verbs

//#region 🔖️Targets
/// 🎯️ The piece (or step, or attachment) a pick target names: a face pick `{piece}.face.{n}` addresses its piece.
pub fn target_object(id: &str) -> &str {
    match id.rsplit_once(".face.") {
        Some((head, face)) if !head.is_empty() && !face.is_empty() && face.bytes().all(|byte| byte.is_ascii_digit()) => head,
        _ => id,
    }
}

/// 🧱️ Whether `id` names a piece the document can address: the stock or an output `{step}#{k}` of a step the document holds.
pub fn is_piece(snapshot: &Process3dSnapshot, id: &str) -> bool {
    id == snapshot.stock_id || piece_producer(id).is_some_and(|(producer, _)| snapshot.step_payloads.iter().any(|step| step.id == producer))
}

/// 🔌️ Whether a new step may take piece `id` as its input: the piece exists and no step consumes it yet.
pub fn is_available_piece(snapshot: &Process3dSnapshot, id: &str) -> bool {
    is_piece(snapshot, id) && !snapshot.step_payloads.iter().any(|step| step.input == id)
}

/// 🪜️ The step a row or pick id names: the step itself, or the step owning the attachment `{step}@component`.
pub fn step_of_target<'a>(snapshot: &'a Process3dSnapshot, id: &str) -> Option<&'a ProcessStep> {
    let id = target_object(id);
    snapshot.step_payloads.iter().find(|step| step.id == id || attachment_id(&step.id) == id)
}

/// ➕️ The input a step placed in the viewport consumes: the first selected piece still free to be processed, else the end of the document.
pub fn placement_input(snapshot: &Process3dSnapshot, selected: &[String]) -> String {
    selected.iter().map(|id| target_object(id)).find(|id| is_available_piece(snapshot, id)).map_or_else(|| semio_s_artifact_process_process3d_model::snapshot::process3d_append_input(snapshot), str::to_owned)
}
//#endregion 🔖️Targets

//#region 🔖️Cascade
/// 🗑️ What deleting one step does to the steps below it, in the order the mutations must run: `delete` leaf-first, then `rebind` — the consumer of the step's first output takes the step's own input, which is free only once the step is gone.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DeletePlan {
    pub delete: Vec<String>,
    pub rebind: Option<(String, String)>,
}

fn children_of<'a>(snapshot: &'a Process3dSnapshot, step_id: &str) -> impl Iterator<Item = &'a ProcessStep> + 'a {
    let step_id = step_id.to_owned();
    snapshot.step_payloads.iter().filter(move |step| piece_producer(&step.input).is_some_and(|(producer, _)| producer == step_id))
}

fn subtree_leaf_first(snapshot: &Process3dSnapshot, step_id: &str, into: &mut Vec<String>) {
    for child in children_of(snapshot, step_id) {
        subtree_leaf_first(snapshot, &child.id, into);
    }
    into.push(step_id.to_owned());
}

/// 🪓️ Deleting step `id` and everything below it, leaf-first; `None` when the step does not exist.
pub fn delete_branch_plan(snapshot: &Process3dSnapshot, id: &str) -> Option<DeletePlan> {
    let step = step_of_target(snapshot, id)?;
    let mut delete = Vec::new();
    subtree_leaf_first(snapshot, &step.id, &mut delete);
    Some(DeletePlan { delete, rebind: None })
}

/// 🗑️ Deleting step `id` alone: the consumer of its first output is rebound to the step's own input, the consumers of every other output go with their subtrees; `None` when the step does not exist.
pub fn delete_step_plan(snapshot: &Process3dSnapshot, id: &str) -> Option<DeletePlan> {
    let step = step_of_target(snapshot, id)?;
    let first = piece_id(&step.id, 0);
    let mut delete = Vec::new();
    let mut rebind = None;
    for child in children_of(snapshot, &step.id) {
        if child.input == first {
            rebind = Some((child.id.clone(), step.input.clone()));
        } else {
            subtree_leaf_first(snapshot, &child.id, &mut delete);
        }
    }
    delete.push(step.id.clone());
    Some(DeletePlan { delete, rebind })
}
//#endregion 🔖️Cascade

/// 🌳️ Declares the tree verbs (select, isolate, show-all, cut/drill/attach here, rename, show-state-after, insert-before, delete-branch) with their labels, arguments and descriptions.
#[macro_export]
macro_rules! declare_piece_actions {
    ($builder:expr) => {
        $builder
        .action_with($crate::internal_action("selectPiece", ::semio_ui_locale::LocalizedLabel::native("Select", "Auswählen"), ::semio_plugin::ActionKind::View))
        .action_with($crate::internal_action("isolatePiece", ::semio_ui_locale::LocalizedLabel::native("Isolate", "Isolieren"), ::semio_plugin::ActionKind::View))
        .action_with($crate::internal_action("showAllPieces", ::semio_ui_locale::LocalizedLabel::native("Show all", "Alle zeigen"), ::semio_plugin::ActionKind::View))
        .command($crate::internal_command("cutPiece", ::semio_ui_locale::LocalizedLabel::native("Cut here", "Hier schneiden"), "document", ::semio_plugin::ActionKind::Mutation))
        .command($crate::internal_command("drillPiece", ::semio_ui_locale::LocalizedLabel::native("Drill here", "Hier bohren"), "document", ::semio_plugin::ActionKind::Mutation))
        .command($crate::internal_command("attachPiece", ::semio_ui_locale::LocalizedLabel::native("Attach here", "Hier anbauen"), "document", ::semio_plugin::ActionKind::Mutation))
        .command($crate::internal_command("renameStep", ::semio_ui_locale::LocalizedLabel::native("Rename", "Umbenennen"), "document", ::semio_plugin::ActionKind::Mutation))
        .action_with($crate::internal_action("showStateAfterStep", ::semio_ui_locale::LocalizedLabel::native("Show state after this step", "Zustand nach diesem Schritt zeigen"), ::semio_plugin::ActionKind::View))
        .command($crate::internal_command("insertStepBefore", ::semio_ui_locale::LocalizedLabel::native("Insert step before", "Schritt davor einfügen"), "document", ::semio_plugin::ActionKind::Mutation))
        .command($crate::internal_command("deleteBranch", ::semio_ui_locale::LocalizedLabel::native("Delete branch", "Zweig löschen"), "document", ::semio_plugin::ActionKind::Mutation))
        .action_destructive("deleteBranch")
        .action_args("selectPiece", vec![::semio_plugin::ActionArgDef::text("id", ::semio_ui_locale::LocalizedLabel::native("Piece", "Teil")).required()])
        .action_args("isolatePiece", vec![::semio_plugin::ActionArgDef::text("id", ::semio_ui_locale::LocalizedLabel::native("Piece", "Teil")).required()])
        .command_args("cutPiece", vec![::semio_plugin::ActionArgDef::text("id", ::semio_ui_locale::LocalizedLabel::native("Piece", "Teil")).required()])
        .command_args("drillPiece", vec![::semio_plugin::ActionArgDef::text("id", ::semio_ui_locale::LocalizedLabel::native("Piece", "Teil")).required()])
        .command_args("attachPiece", vec![::semio_plugin::ActionArgDef::text("id", ::semio_ui_locale::LocalizedLabel::native("Piece", "Teil")).required()])
        .command_args("renameStep", vec![::semio_plugin::ActionArgDef::text("id", ::semio_ui_locale::LocalizedLabel::native("Step", "Schritt")).required(), ::semio_plugin::ActionArgDef::text("label", ::semio_ui_locale::LocalizedLabel::native("Label", "Bezeichnung")).required()])
        .action_args("showStateAfterStep", vec![::semio_plugin::ActionArgDef::text("id", ::semio_ui_locale::LocalizedLabel::native("Step", "Schritt")).required()])
        .command_args("insertStepBefore", vec![
                ::semio_plugin::ActionArgDef::text("id", ::semio_ui_locale::LocalizedLabel::native("Step", "Schritt")).required(),
                ::semio_plugin::ActionArgDef::select("measure", ::semio_ui_locale::LocalizedLabel::native("Measure", "Maßnahme"), vec![
                    ::semio_plugin::ActionArgOption::new("cut", ::semio_ui_locale::LocalizedLabel::native("Cut", "Schnitt")),
                    ::semio_plugin::ActionArgOption::new("drill", ::semio_ui_locale::LocalizedLabel::native("Drill", "Bohrung")),
                    ::semio_plugin::ActionArgOption::new("attach", ::semio_ui_locale::LocalizedLabel::native("Attach", "Anbau")),
                ]).default_value(&"cut"),
            ])
        .command_args("deleteBranch", vec![::semio_plugin::ActionArgDef::text("id", ::semio_ui_locale::LocalizedLabel::native("Step", "Schritt")).required()])
        .action_describe("selectPiece", ::semio_ui_locale::LocalizedLabel::native("Selects a piece, step or attachment.", "Wählt ein Teil, einen Schritt oder einen Anbau."))
        .action_describe("isolatePiece", ::semio_ui_locale::LocalizedLabel::native("Shows only this piece in the 3D view (view setting).", "Zeigt nur dieses Teil in der 3D-Ansicht (Ansichtseinstellung)."))
        .action_describe("showAllPieces", ::semio_ui_locale::LocalizedLabel::native("Shows every piece again after an isolate.", "Zeigt nach einem Isolieren wieder alle Teile."))
        .action_describe("cutPiece", ::semio_ui_locale::LocalizedLabel::native("Adds a cut step on the piece.", "Fügt einen Schnittschritt am Teil hinzu."))
        .action_describe("drillPiece", ::semio_ui_locale::LocalizedLabel::native("Adds a drill step on the piece.", "Fügt einen Bohrschritt am Teil hinzu."))
        .action_describe("attachPiece", ::semio_ui_locale::LocalizedLabel::native("Adds an attach step on the piece.", "Fügt einen Anbauschritt am Teil hinzu."))
        .action_describe("renameStep", ::semio_ui_locale::LocalizedLabel::native("Renames a step.", "Benennt einen Schritt um."))
        .action_describe("showStateAfterStep", ::semio_ui_locale::LocalizedLabel::native("Moves the replay cursor just past the step.", "Setzt den Cursor direkt hinter den Schritt."))
        .action_describe("insertStepBefore", ::semio_ui_locale::LocalizedLabel::native("Inserts a new step in front of the step.", "Fügt vor dem Schritt einen neuen ein."))
        .action_describe("deleteBranch", ::semio_ui_locale::LocalizedLabel::native("Deletes a step and everything below it as ONE history entry.", "Löscht einen Schritt samt allem darunter als EINEN Verlaufseintrag."))
    };
}
