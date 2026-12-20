//! 📄️ Process 3d play app panel — the document tree: the stock piece, the step that consumes it, the pieces that step yields, and so on down the derivation tree ([`ProcessTree`]).

use semio_s_artifact_process_process3d_inferences::tree::{TreeMeasureKind, AttachmentNode, PieceNode, PieceState, ProcessTree, StepNode, StepState};
use semio_s_artifact_process_process3d_inferences::tree::{attachment_id, piece_id, piece_producer, BoundingBox};
use semio_s_artifact_process_process3d_kit::editor::process3d::terminology::Process3dLabels;
use semio_s_artifact_process_process3d_kit::piece_actions::{VERB_DELETE_BRANCH, VERB_DELETE_STEP, VERB_ISOLATE_PIECE, VERB_SELECT_PIECE, VERB_SET_STEP_ENABLED, VERB_SHOW_ALL_PIECES, VERB_SHOW_STATE_AFTER_STEP};
use semio_s_artifact_process_process3d_kit::{process3d_step_drag_payload, ui_label, ui_value_bool, ui_value_map, ui_value_text, PROCESS3D_GRANULARITY_OBJECT, PROCESS3D_INTERACTION_DOMAIN, PROCESS_3D_PLAY_CONTROLLER_ID, TREE_ROW_REORDER_MIME};
use semio_s_artifact_process_process3d_model::snapshot::{process_working_scene_from_snapshot, Process3dSnapshot};
use semio_plugin::{row_action, row_target, tree_window_item};
use semio_framework_value::DslValue;
use semio_plugin::{AppActionRegistry, ContextMenuItemSpec, ContextMenuRequest, Menu};
use semio_plugin::{Buildable, BuiltNode, HasBase};
use semio_ui_locale::LocalizedLabel;
use semio_plugin::PanelGroup;
use semio_plugin::PanelTabDefinition;
use semio_plugin::PanelTabKind;
use semio_plugin::PanelTreeBuilder;
use semio_plugin::PluginAssemblyError;
use semio_plugin::RowActionPlacement;
use semio_plugin::TreeWindows;
use semio_plugin::UiAssemblyResult;
use semio_plugin::UiText;
use semio_plugin::FRAMEWORK_PANEL_TAB_ARTIFACT_ID;
use semio_plugin::FRAMEWORK_PANEL_TAB_ARTIFACT_LABEL;
use semio_ui_contract as ui;
use std::collections::HashMap;

//#region 🔖️Constants
pub const PROCESS_3D_PLAY_BODY_ARTIFACT: &str = "process.play.artifact";
pub const PROCESS_3D_PLAY_DOCUMENT_TREE: &str = "process3d-play-document.tree";
pub const PROCESS_3D_PLAY_DOCUMENT_DETACHED: &str = "process3d-play-document.detached";
//#endregion 🔖️Constants

//#region 🔖️Definition
pub fn definition() -> PanelTabDefinition {
    PanelTabDefinition {
        kind: PanelTabKind::App(FRAMEWORK_PANEL_TAB_ARTIFACT_ID.into()),
        label: LocalizedLabel::native(FRAMEWORK_PANEL_TAB_ARTIFACT_LABEL, "Dokument"),
        group: PanelGroup::Workbench,
        body_key: Some(PROCESS_3D_PLAY_BODY_ARTIFACT.into()),
        children: Vec::new(),
    }
}
//#endregion 🔖️Definition

//#region 🔖️Tree
/// 🌱️ The tree the panel shows when the kernel evaluation fails: the same shape read off the document alone (every step `failed`, no volumes), so the document stays navigable and editable.
pub fn structural_tree(snapshot: &Process3dSnapshot, cursor: usize) -> ProcessTree {
    let steps = &snapshot.step_payloads;
    let producer_known = |input: &str| input == snapshot.stock_id || piece_producer(input).is_some_and(|(producer, _)| steps.iter().any(|step| step.id == producer));
    fn piece(snapshot: &Process3dSnapshot, cursor: usize, id: String) -> PieceNode {
        let steps = &snapshot.step_payloads;
        let consumer = steps.iter().enumerate().find(|(_, step)| step.input == id);
        let (producer, index) = piece_producer(&id).map_or((None, 0), |(producer, index)| (Some(producer.to_owned()), index as u64));
        let node = consumer.map(|(position, step)| {
            let mut outputs: Vec<usize> = std::iter::once(0).chain(steps.iter().filter_map(|other| piece_producer(&other.input).filter(|(producer, _)| *producer == step.id).map(|(_, index)| index))).collect();
            outputs.sort_unstable();
            outputs.dedup();
            let state = if position >= cursor { StepState::Pending } else if !step.enabled { StepState::Disabled } else { StepState::Failed };
            Box::new(structural_step(snapshot, cursor, step, state, outputs.into_iter().map(|index| piece_id(&step.id, index)).collect()))
        });
        let state = if producer.as_deref().is_some_and(|producer| steps.iter().position(|step| step.id == producer).is_some_and(|position| position >= cursor)) { PieceState::Pending } else if node.is_some() { PieceState::Consumed } else { PieceState::Leaf };
        PieceNode { id, producer, index, state, volume: 0.0, bounds: BoundingBox::default(), step: node }
    }
    fn structural_step(snapshot: &Process3dSnapshot, cursor: usize, step: &semio_s_artifact_process_process3d_model::snapshot::ProcessStep, state: StepState, outputs: Vec<String>) -> StepNode {
        use semio_s_artifact_process_process3d_inferences::tree::TreeMeasureKind;
        use semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure;
        let kind = match step.measure {
            ProcessMeasure::Cut { .. } | ProcessMeasure::RoutedPass { .. } | ProcessMeasure::Countersink { .. } => TreeMeasureKind::Cut,
            ProcessMeasure::Drill { .. } => TreeMeasureKind::Drill,
            ProcessMeasure::Attach { .. } => TreeMeasureKind::Attach,
            ProcessMeasure::CuringCompoundSpray { .. } => TreeMeasureKind::CuringCompoundSpray,
            ProcessMeasure::FloorSawCrosscut { .. } => TreeMeasureKind::FloorSawCrosscut,
            ProcessMeasure::CncRouterSlotRoute { .. } => TreeMeasureKind::CncRouterSlotRoute,
            ProcessMeasure::RotaryHammerAnchorBore { .. } => TreeMeasureKind::RotaryHammerAnchorBore,
            ProcessMeasure::WetCure { .. } => TreeMeasureKind::WetCure,
            ProcessMeasure::ToolChange { .. } => TreeMeasureKind::ToolChange,
            ProcessMeasure::VibrateConcrete { .. } => TreeMeasureKind::VibrateConcrete,
            ProcessMeasure::ShearSheet { .. } => TreeMeasureKind::ShearSheet,
            ProcessMeasure::AirBend { .. } => TreeMeasureKind::AirBend,
            ProcessMeasure::BandSawCurve { .. } => TreeMeasureKind::BandSawCurve,
            ProcessMeasure::AnnularDrill { .. } => TreeMeasureKind::AnnularDrill,
            ProcessMeasure::ThroughProfile { .. } => TreeMeasureKind::ThroughProfile,
            ProcessMeasure::PlaceMember { .. } => TreeMeasureKind::PlaceMember,
            ProcessMeasure::SpotWeld { .. } => TreeMeasureKind::SpotWeld,
            ProcessMeasure::BlindRivet { .. } => TreeMeasureKind::BlindRivet,
            ProcessMeasure::WallChaserTwinKerf { .. } => TreeMeasureKind::WallChaserTwinKerf,
            ProcessMeasure::BiscuitJoinerSlot { .. } => TreeMeasureKind::BiscuitJoinerSlot,
            ProcessMeasure::NailGunContact { .. } => TreeMeasureKind::NailGunContact,
            ProcessMeasure::ScrewGunDrive { .. } => TreeMeasureKind::ScrewGunDrive,
            ProcessMeasure::HollowChiselMortise { .. } => TreeMeasureKind::HollowChiselMortise,
            ProcessMeasure::PillarCounterbore { .. } => TreeMeasureKind::PillarCounterbore,
            ProcessMeasure::ForstnerBore { .. } => TreeMeasureKind::ForstnerBore,
            ProcessMeasure::TwistDrill { .. } => TreeMeasureKind::TwistDrill,
            ProcessMeasure::MoveMember { .. } => TreeMeasureKind::MoveMember,
            ProcessMeasure::DadoCut { .. } => TreeMeasureKind::DadoCut,
            ProcessMeasure::PlungeGroove { .. } => TreeMeasureKind::PlungeGroove,
            ProcessMeasure::HorizontalBandCrosscut { .. } => TreeMeasureKind::HorizontalBandCrosscut,
            ProcessMeasure::ChainBarCrosscut { .. } => TreeMeasureKind::ChainBarCrosscut,
            ProcessMeasure::DiamondWireCrosscut { .. } => TreeMeasureKind::DiamondWireCrosscut,
            ProcessMeasure::TableRip { .. } => TreeMeasureKind::TableRip,
            ProcessMeasure::ColdSawCrosscut { .. } => TreeMeasureKind::ColdSawCrosscut,
            ProcessMeasure::ThicknesserPass { .. } => TreeMeasureKind::ThicknesserPass,
            ProcessMeasure::PocketJigDrill { .. } => TreeMeasureKind::PocketJigDrill,
            ProcessMeasure::WallSawPanel { .. } => TreeMeasureKind::WallSawPanel,
            ProcessMeasure::PalletizeLayer { .. } => TreeMeasureKind::PalletizeLayer,
            ProcessMeasure::JointerPass { .. } => TreeMeasureKind::JointerPass,
            ProcessMeasure::DiamondPowerCrosscut { .. } => TreeMeasureKind::DiamondPowerCrosscut,
            ProcessMeasure::AngleGrinderParting { .. } => TreeMeasureKind::AngleGrinderParting,
            ProcessMeasure::CircularCrosscut { .. } => TreeMeasureKind::CircularCrosscut,
            ProcessMeasure::OrbitalSand { .. } => TreeMeasureKind::OrbitalSand,
            ProcessMeasure::SlidingMiter { .. } => TreeMeasureKind::SlidingMiter,
        };
        let attachment = matches!(step.measure, ProcessMeasure::Attach { .. }).then(|| AttachmentNode { id: attachment_id(&step.id), step: step.id.clone(), volume: 0.0, bounds: BoundingBox::default() });
        StepNode { id: step.id.clone(), label: step.label.clone(), kind, input: step.input.clone(), enabled: step.enabled, state, attachment, outputs: outputs.into_iter().map(|id| piece(snapshot, cursor, id)).collect() }
    }
    let detached = steps
        .iter()
        .filter(|step| !producer_known(&step.input))
        .map(|step| structural_step(snapshot, cursor, step, StepState::MissingInput, Vec::new()))
        .collect();
    let root = piece(snapshot, cursor, snapshot.stock_id.clone());
    let mut leaves = Vec::new();
    fn collect(piece: &PieceNode, into: &mut Vec<String>) {
        match &piece.step {
            Some(step) => step.outputs.iter().for_each(|output| collect(output, into)),
            None if piece.state == PieceState::Leaf => into.push(piece.id.clone()),
            None => {}
        }
    }
    collect(&root, &mut leaves);
    ProcessTree { root, leaves, detached }
}

/// 🌳️ The derivation tree of `snapshot` at the replay cursor: the kernel's [`process_tree`](semio_s_artifact_process_process3d_inferences::process_tree), or its structural twin when the evaluation fails.
pub fn tree_of(snapshot: &Process3dSnapshot, resolved_up_to: Option<usize>) -> ProcessTree {
    let scene = process_working_scene_from_snapshot(snapshot);
    semio_s_artifact_process_process3d_inferences::process_tree(&scene, resolved_up_to).unwrap_or_else(|_| structural_tree(snapshot, resolved_up_to.unwrap_or(snapshot.step_payloads.len())))
}
/// 🧭️ Every row id of `tree`, in the order the panel lists them: a piece, its step, that step's attachment and output pieces, then the detached steps.
pub fn row_ids(tree: &ProcessTree) -> Vec<String> {
    fn step(step: &StepNode, into: &mut Vec<String>) {
        into.push(step.id.clone());
        into.extend(step.attachment.iter().map(|attachment| attachment.id.clone()));
        step.outputs.iter().for_each(|output| piece(output, into));
    }
    fn piece(node: &PieceNode, into: &mut Vec<String>) {
        into.push(node.id.clone());
        node.step.iter().for_each(|node| step(node, into));
    }
    let mut ids = Vec::new();
    piece(&tree.root, &mut ids);
    tree.detached.iter().for_each(|node| step(node, &mut ids));
    ids
}
//#endregion 🔖️Tree

//#region 🔖️Render
/// 🎨️ The icon a derivation-tree step renders with, by its measure family.
fn process3d_tree_measure_icon(kind: TreeMeasureKind) -> &'static str {
    match kind {
        TreeMeasureKind::Cut => "scissors",
        TreeMeasureKind::Drill => "circle-dot",
        TreeMeasureKind::Attach => "plus",
        TreeMeasureKind::CuringCompoundSpray => "droplets",
        TreeMeasureKind::FloorSawCrosscut => "scissors",
        TreeMeasureKind::CncRouterSlotRoute => "cpu",
        TreeMeasureKind::RotaryHammerAnchorBore => "hammer",
        TreeMeasureKind::WetCure => "layers",
        TreeMeasureKind::ToolChange => "wrench",
        TreeMeasureKind::VibrateConcrete => "sparkles",
        TreeMeasureKind::ShearSheet => "scissors",
        TreeMeasureKind::AirBend => "fold-vertical",
        TreeMeasureKind::BandSawCurve => "scissors",
        TreeMeasureKind::AnnularDrill => "circle-dot",
        TreeMeasureKind::ThroughProfile => "scissors",
        TreeMeasureKind::PlaceMember => "box",
        TreeMeasureKind::SpotWeld => "combine",
        TreeMeasureKind::BlindRivet => "wrench",
        TreeMeasureKind::WallChaserTwinKerf => "scissors",
        TreeMeasureKind::BiscuitJoinerSlot => "scissors",
        TreeMeasureKind::NailGunContact => "hammer",
        TreeMeasureKind::ScrewGunDrive => "wrench",
        TreeMeasureKind::HollowChiselMortise => "circle-dot",
        TreeMeasureKind::PillarCounterbore => "circle-dot",
        TreeMeasureKind::ForstnerBore => "circle-dot",
        TreeMeasureKind::TwistDrill => "circle-dot",
        TreeMeasureKind::MoveMember => "move",
        TreeMeasureKind::DadoCut => "circle" ,
        TreeMeasureKind::PlungeGroove => "circle",
        TreeMeasureKind::HorizontalBandCrosscut => "scissors",
        TreeMeasureKind::ChainBarCrosscut => "scissors",
        TreeMeasureKind::DiamondWireCrosscut => "scissors",
        TreeMeasureKind::TableRip => "scissors",
        TreeMeasureKind::ColdSawCrosscut => "scissors",
        TreeMeasureKind::ThicknesserPass => "layers",
        TreeMeasureKind::PocketJigDrill => "circle-dot",
        TreeMeasureKind::WallSawPanel => "circle-dot",
        TreeMeasureKind::PalletizeLayer => "component",
        TreeMeasureKind::JointerPass => "layers",
        TreeMeasureKind::DiamondPowerCrosscut => "scissors",
        TreeMeasureKind::AngleGrinderParting => "scissors",
        TreeMeasureKind::CircularCrosscut => "scissors",
        TreeMeasureKind::OrbitalSand => "circle-dot",
        TreeMeasureKind::SlidingMiter => "scissors",
    }
}
fn admission(scope: &'static str) -> PluginAssemblyError {
    PluginAssemblyError::new("ui.fixed-capacity", scope)
}

fn ui_key(value: &str) -> UiAssemblyResult<UiText> {
    UiText::try_from_str(value).ok_or_else(|| admission("process tree key"))
}

fn volume_text(volume: f64) -> String {
    match volume {
        value if value > 0.0 && value < 0.00005 => format!("{value:.4e} m³"),
        value => format!("{value:.4} m³"),
    }
}

/// 🧭️ What one row of the derivation tree is, owned by the walk that builds it.
enum Child<'a> {
    Attachment(&'a AttachmentNode),
    Piece(&'a PieceNode),
}

struct Rows<'a> {
    labels: &'a Process3dLabels,
    numbers: HashMap<&'a str, usize>,
    isolated: Option<&'a str>,
    drop: Option<(&'a str, semio_plugin::ActionId)>,
}

impl<'a> Rows<'a> {
    fn number(&mut self, piece: &'a PieceNode) {
        if piece.producer.is_some() {
            let next = self.numbers.len() + 1;
            self.numbers.insert(&piece.id, next);
        }
        if let Some(step) = &piece.step {
            step.outputs.iter().for_each(|output| self.number(output));
        }
    }

    fn actions(&self, item: ui::TreeItemBuilder, actions: impl IntoIterator<Item = UiAssemblyResult<ui::RowAction>>) -> UiAssemblyResult<ui::TreeItemBuilder> {
        actions.into_iter().try_fold(item, |item, action| item.try_row_action(action?).map_err(|_| admission("process tree row actions")))
    }

    fn droppable(&self, item: ui::TreeItemBuilder) -> UiAssemblyResult<ui::TreeItemBuilder> {
        match &self.drop {
            Some((_, action)) => item.try_on(semio_plugin::Trigger::Drop, action.clone()).map_err(|_| admission("process tree drop binding")),
            None => Ok(item),
        }
    }

    fn base(&self, id: &str, label: &str, icon: &str) -> UiAssemblyResult<ui::TreeItemBuilder> {
        Ok(ui::tree_item(ui_label(label)?).try_id(id).map_err(|_| admission("process tree row id"))?.icon(ui_key(icon)?).granularity(ui_key(PROCESS3D_GRANULARITY_OBJECT)?))
    }

    fn finish(item: ui::TreeItemBuilder) -> UiAssemblyResult<BuiltNode> {
        item.try_build().map_err(|_| admission("process tree row"))
    }

    fn target(&self, id: &str, enabled: Option<bool>) -> UiAssemblyResult<semio_plugin::RowTarget> {
        let args = match enabled {
            Some(enabled) => ui_value_map([("enabled", ui_value_bool(enabled)), ("id", ui_value_text(id)?)])?,
            None => ui_value_map([("id", ui_value_text(id)?)])?,
        };
        row_target(PROCESS_3D_PLAY_CONTROLLER_ID, Some(args), None)
    }

    fn piece_label(&self, piece: &PieceNode) -> String {
        match piece.producer {
            None => self.labels.stock.as_str().to_owned(),
            Some(_) => format!("{} {}", self.labels.piece.as_str(), self.numbers.get(piece.id.as_str()).copied().unwrap_or(piece.index as usize + 1)),
        }
    }

    fn piece_row(&self, windows: &TreeWindows<'_>, piece: &'a PieceNode) -> UiAssemblyResult<BuiltNode> {
        let labels = self.labels;
        let leaf = piece.state == PieceState::Leaf;
        let icon = if piece.producer.is_none() || leaf { "box" } else { "boxes" };
        let mut item = self.base(&piece.id, &self.piece_label(piece), icon)?.dimmed(piece.state == PieceState::Pending).target(self.target(&piece.id, None)?);
        let description = match piece.state {
            PieceState::Pending => Some(labels.state_pending.as_str().to_owned()),
            _ if piece.volume > 0.0 => Some(volume_text(piece.volume)),
            _ => None,
        };
        if let Some(description) = description {
            item = item.description(UiText::try_from_string(description).map_err(|_| admission("process tree piece description"))?);
        }
        let menu = |icon: &str, label: &str, verb: &str| row_action(icon, label, verb, RowActionPlacement::Menu);
        let mut actions = if piece.state == PieceState::Pending { Vec::new() } else { vec![menu("mouse-pointer", labels.select.as_str(), VERB_SELECT_PIECE)] };
        if leaf {
            if self.isolated != Some(piece.id.as_str()) {
                actions.push(menu("focus", labels.isolate.as_str(), VERB_ISOLATE_PIECE));
            }
        }
        if self.isolated.is_some() {
            actions.push(menu("eye", labels.show_all.as_str(), VERB_SHOW_ALL_PIECES));
        }
        item = self.actions(item, actions)?;
        if leaf {
            item = self.droppable(item)?;
        }
        let steps = piece.step.as_slice();
        if steps.is_empty() {
            return Self::finish(item);
        }
        tree_window_item(windows, item, &piece.id, true, steps, |step| self.step_row(windows, step))
    }

    fn step_state_text(&self, step: &StepNode) -> Option<&'static str> {
        let labels = self.labels;
        match step.state {
            StepState::Evaluated => None,
            StepState::Disabled => Some(labels.state_disabled.as_str()),
            StepState::Pending => Some(labels.state_pending.as_str()),
            StepState::MissingInput => Some(labels.state_missing_input.as_str()),
            StepState::Failed => Some(labels.state_failed.as_str()),
        }
    }

    fn step_row(&self, windows: &TreeWindows<'_>, step: &'a StepNode) -> UiAssemblyResult<BuiltNode> {
        let labels = self.labels;
        let icon = match step.state {
            StepState::Failed => "triangle-alert",
            StepState::MissingInput => "unlink",
            StepState::Pending => "clock",
            _ => process3d_tree_measure_icon(step.kind),
        };
        let mut item = self.base(&step.id, &step.label, icon)?.dimmed(!step.enabled || matches!(step.state, StepState::Pending | StepState::MissingInput)).target(self.target(&step.id, Some(!step.enabled))?);
        if let Some(text) = self.step_state_text(step) {
            item = item.description(ui_key(text)?);
        }
        let menu = |icon: &str, label: &str, verb: &str| row_action(icon, label, verb, RowActionPlacement::Menu);
        let toggle = if step.enabled { labels.disable.as_str() } else { labels.enable.as_str() };
        let actions = vec![
            row_action(if step.enabled { "eye" } else { "eye-off" }, labels.enabled.as_str(), VERB_SET_STEP_ENABLED, RowActionPlacement::Row).map(|action| action.pressed(step.enabled)),
            menu("mouse-pointer", labels.select.as_str(), VERB_SELECT_PIECE),
            menu("eye", toggle, VERB_SET_STEP_ENABLED),
            menu("clock", labels.show_state_after.as_str(), VERB_SHOW_STATE_AFTER_STEP),
            menu("trash", labels.delete_step.as_str(), VERB_DELETE_STEP),
            menu("trash-2", labels.delete_branch.as_str(), VERB_DELETE_BRANCH),
        ];
        item = self.actions(item, actions)?;
        if let Some((document_id, _)) = &self.drop {
            let mut data = semio_plugin::UiFixedMap::default();
            data.try_insert(ui_key(TREE_ROW_REORDER_MIME)?, UiText::try_from_string(process3d_step_drag_payload(document_id, &step.id)).map_err(|_| admission("process tree drag data"))?).map_err(|_| admission("process tree drag data"))?;
            item = self.droppable(item.draggable(true).drag_data(data))?;
        }
        let children: Vec<Child<'a>> = step.attachment.iter().map(Child::Attachment).chain(step.outputs.iter().map(Child::Piece)).collect();
        if children.is_empty() {
            return Self::finish(item);
        }
        tree_window_item(windows, item, &step.id, true, &children, |child| match child {
            Child::Attachment(attachment) => self.attachment_row(attachment),
            Child::Piece(piece) => self.piece_row(windows, piece),
        })
    }

    fn attachment_row(&self, attachment: &AttachmentNode) -> UiAssemblyResult<BuiltNode> {
        let labels = self.labels;
        let mut item = self.base(&attachment.id, labels.attachment.as_str(), "puzzle")?.target(self.target(&attachment.id, None)?);
        if attachment.volume > 0.0 {
            item = item.description(UiText::try_from_string(volume_text(attachment.volume)).map_err(|_| admission("process tree attachment description"))?);
        }
        let actions = vec![row_action("mouse-pointer", labels.select.as_str(), VERB_SELECT_PIECE, RowActionPlacement::Menu), row_action("trash", labels.delete_attach.as_str(), VERB_DELETE_STEP, RowActionPlacement::Menu)];
        Self::finish(self.actions(item, actions)?)
    }
}

/// 📄️ Renders `tree` as ONE nested, windowed tree — the stock piece, its step, that step's attachment and output pieces, and so on — plus a "Detached" section for the steps whose input does not exist at the cursor.
///
/// 🪟️ Every container (a piece that has a step, a step that has outputs) is WINDOWED against the host's own open and scroll state, so a document of hundreds of pieces scrolls rather than rendering unbounded.
///
/// 🕹️ FIRST-CLASS-HOVER-AND-SELECTION-MECHANISM: row ids are the SAME canonical targets the framework-owned `"geometry"` interaction domain selects — piece ids `{step}#{index}`, step ids, attachment ids `{step}@component` — and every row declares its object `granularity`, so a click and a viewport pick share one selection and a hover on either highlights the other.
pub fn render_tree(tree: &ProcessTree, isolated: Option<&str>, labels: &Process3dLabels, windows: &TreeWindows<'_>, document_id: Option<&str>) -> UiAssemblyResult<BuiltNode> {
    let drop = document_id.map(|document_id| semio_s_artifact_process_process3d_kit::process3d_action("dropStep", None).map(|(action, _)| (document_id, action))).transpose()?;
    let mut rows = Rows { labels, numbers: HashMap::new(), isolated, drop };
    rows.number(&tree.root);
    let root = [&tree.root];
    let mut builder = PanelTreeBuilder::new("process3d-play-document")?.window_section(windows, PROCESS_3D_PLAY_DOCUMENT_TREE, Some(ui_label(labels.process.as_str())?), true, &root, |piece| rows.piece_row(windows, piece))?;
    if !tree.detached.is_empty() {
        builder = builder.window_section(windows, PROCESS_3D_PLAY_DOCUMENT_DETACHED, Some(ui_label(labels.detached.as_str())?), true, &tree.detached, |step| rows.step_row(windows, step))?;
    }
    let builder = builder.interaction_domain(PROCESS_3D_PLAY_CONTROLLER_ID, PROCESS3D_INTERACTION_DOMAIN)?;
    match rows.drop {
        Some((_, action)) => builder.drop_action(action).build(),
        None => builder.build(),
    }
}

/// 📄️ Renders the document tree of `snapshot` at the replay cursor `resolved_up_to`; `isolated` is the piece the viewer isolates.
pub fn render(snapshot: &Process3dSnapshot, resolved_up_to: Option<usize>, isolated: Option<&str>, labels: &Process3dLabels, windows: &TreeWindows<'_>, document_id: Option<&str>) -> UiAssemblyResult<BuiltNode> {
    render_tree(&tree_of(snapshot, resolved_up_to), isolated, labels, windows, document_id)
}
//#endregion 🔖️Render

//#region 🔖️ContextMenu
/// 🏭️ Projects the installed workshop as localized, exact placement addresses.
pub fn capability_menu_items(doc: &Process3dSnapshot, view_state: &semio_plugin::ViewModel, piece: Option<&str>) -> Vec<ContextMenuItemSpec> {
    use crate::preview::{assess, reason, PreviewState};
    use semio_s_artifact_process_process3d_inferences::validation_context_for_stock;
    use semio_s_artifact_process_process3d_model::snapshot::RuleSeverity;
    let labels = semio_s_artifact_process_process3d_kit::editor::process3d::terminology::process3d_labels(view_state);
    let ctx = validation_context_for_stock(&doc.stock_payload);
    doc.workshop.machines.iter().filter_map(|machine| {
        let children: Vec<_> = machine.capabilities.iter().map(|capability| {
            let mut fields = vec![("machineId".into(), DslValue::String(machine.id.clone())), ("capabilityId".into(), DslValue::String(capability.id.clone()))];
            fields.extend(piece.map(|id| ("pieceId".into(), DslValue::String(id.to_owned()))));
            let args = DslValue::Object(fields);
            let row = ContextMenuItemSpec { id: format!("capability:{}:{}", machine.id, capability.id), label: Some(capability.label.resolve(labels.locale()).to_owned()), icon: Some(capability.icon_id.clone()), action: Some("placeCapability".into()), args: Some(args), ..Default::default() };
            let preview = assess(capability, ctx.as_ref());
            if ctx.is_none() { row.disabled_because(labels.no_valid_stock.as_str().to_owned()) }
            else if preview.state == PreviewState::Blocked { row.disabled_because(reason(&preview.outcomes, RuleSeverity::Error, labels)) }
            else { row }
        }).collect();
        (!children.is_empty()).then(|| ContextMenuItemSpec { id: format!("machine:{}", machine.id), label: Some(machine.label.resolve(labels.locale()).to_owned()), icon: Some(machine.icon_id.clone()), children: Some(children), ..Default::default() })
    }).collect()
}

/// 🖱️ Builds the process menu: the verbs of the piece, step or attachment the right-click landed on (else the selected one), then the document-wide rows. Row and viewport menus share the same verbs.
pub fn context_menu_items(registry: &AppActionRegistry, view_state: &semio_plugin::ViewModel, doc: &Process3dSnapshot, isolated: Option<&str>, hits: &[String], selected_ids: &[String]) -> Vec<ContextMenuItemSpec> {
    use semio_s_artifact_process_process3d_kit::piece_actions::{is_available_piece, is_piece, step_of_target, target_object};
    let object = |id: &str| DslValue::Object(vec![("id".to_owned(), DslValue::String(id.to_owned()))]);
    let target = hits.iter().chain(selected_ids).map(|id| target_object(id)).find(|id| is_piece(doc, id) || step_of_target(doc, id).is_some());
    let mut menu = Menu::of(registry, view_state);
    if let Some(id) = target {
        menu = menu.action_args("selectPiece", object(id));
        if is_piece(doc, id) {
            if is_available_piece(doc, id) {
                if isolated != Some(id) {
                    menu = menu.action_args("isolatePiece", object(id));
                }
            }
        } else if let Some(step) = step_of_target(doc, id) {
            let enabled = DslValue::Object(vec![("enabled".to_owned(), DslValue::Bool(!step.enabled)), ("id".to_owned(), DslValue::String(step.id.clone()))]);
            menu = menu.command_args("setStepEnabled", enabled).action_args("showStateAfterStep", object(&step.id)).command_args("removeStep", object(id)).command_args("deleteBranch", object(&step.id));
        }
        if isolated.is_some() {
            menu = menu.action("showAllPieces");
        }
        menu = menu.separator();
    } else if isolated.is_some() {
        menu = menu.action("showAllPieces").separator();
    }
    let capabilities = capability_menu_items(doc, view_state, target.filter(|id| is_available_piece(doc, id)));
    if !capabilities.is_empty() {
        let label = LocalizedLabel::native("Place capability", "Fähigkeit platzieren");
        let labels = semio_s_artifact_process_process3d_kit::editor::process3d::terminology::process3d_labels(view_state);
        menu = menu.item(ContextMenuItemSpec { id: "place-capability".into(), label: Some(label.resolve(semio_ui_locale::Terminology::Native, labels.locale()).to_owned()), icon: Some("crosshair".into()), children: Some(capabilities), ..Default::default() }).separator();
    }
    let mut items = menu.command("undo").command("redo").build();
    items.iter_mut().filter(|item| matches!(item.action.as_deref(), Some("removeStep" | "deleteBranch"))).for_each(|item| item.destructive = Some(true));
    items
}

/// 🎯️ The `geometry` targets a context menu request hit on its surface.
pub fn context_menu_hits(request: &ContextMenuRequest) -> Vec<String> {
    request.surface.iter().flat_map(|surface| surface.hits.iter()).filter(|hit| hit.domain == PROCESS3D_INTERACTION_DOMAIN).map(|hit| hit.id.clone()).collect()
}
//#endregion 🔖️ContextMenu

//#region 🧪️Tests
//#endregion 🧪️Tests
