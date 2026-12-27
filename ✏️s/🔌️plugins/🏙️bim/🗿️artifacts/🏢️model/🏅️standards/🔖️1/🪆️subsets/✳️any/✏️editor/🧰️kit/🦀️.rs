//! 🧰️ BIM editor kit: the UI admission helpers every taxonomy node shares, the id mint, and the window-config declaration macro.

use semio_s_artifact_bim_model_tests::editor::bim::terminology::BimLabels;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
use semio_plugin::tree_item_with_action;
use semio_plugin::ActionId;
use semio_plugin::BuiltNode;
use semio_plugin::PluginAssemblyError;
use semio_plugin::UiAssemblyResult;
use semio_plugin::UiValue;
use semio_plugin::DslValue;
use semio_s_artifact_bim_model_plan_linework::render::plan::CANVAS_TEXT_FONT_FAMILY;
pub use semio_s_artifact_bim_model_plan_linework::render::plan::{Colour, Ink, Medium};
use semio_ui_locale::Label;

//#region 🔖️Constants
pub const BIM_EDITOR_CONTROLLER_ID: &str = "s.bim.model@1/*#editor";
//#endregion 🔖️Constants

//#region 🔖️Actions
/// 🎯️ An action descriptor addressed at this app: the one factory every panel, table and window chrome builds its actions with.
pub fn bim_action(action: &str, args: Option<UiValue>) -> UiAssemblyResult<(ActionId, Option<UiValue>)> {
    semio_plugin::ActionFactory::new(BIM_EDITOR_CONTROLLER_ID).action(action, args)
}

/// 🎛️ Addresses host window chrome with its native action descriptor.
pub fn bim_window_action(action: &str, args: Option<DslValue>) -> semio_plugin::ActionDescriptor {
    semio_plugin::ActionDescriptor { controller_id: BIM_EDITOR_CONTROLLER_ID.into(), action: action.into(), args }
}
//#endregion 🔖️Actions

//#region 🔖️Admission
/// 🚧️ Reports fixed-capacity UI admission failure.
pub fn ui_capacity_error() -> PluginAssemblyError {
    PluginAssemblyError::new("bim.ui.capacity", "bim UI admission failed")
}

/// 🏷️ Admits localized text into the semantic UI contract.
pub fn ui_label(value: &str) -> UiAssemblyResult<semio_ui_contract::Label> {
    value.try_into().map_err(|_| PluginAssemblyError::new("ui.label.capacity", "fixed UI label admission failed"))
}

/// 📝️ Admits a fixed UI string.
pub fn ui_text(value: impl AsRef<str>) -> UiAssemblyResult<semio_ui_contract::UiText> {
    semio_ui_contract::UiText::try_from_str(value.as_ref()).ok_or_else(ui_capacity_error)
}

/// 🧱️ Admits one fixed UI text action value.
pub fn ui_value_text(value: impl AsRef<str>) -> UiAssemblyResult<UiValue> {
    semio_plugin::UiText::try_from_str(value.as_ref()).map(UiValue::Text).ok_or_else(|| PluginAssemblyError::new("ui.fixed-capacity", "fixed UI text admission failed"))
}

/// 📚️ Admits one fixed UI list action value.
pub fn ui_value_list(values: impl IntoIterator<Item = UiValue>) -> UiAssemblyResult<UiValue> {
    let mut builder = semio_plugin::UiListBuilder::try_new().ok_or_else(|| PluginAssemblyError::new("ui.fixed-capacity", "fixed UI list admission failed"))?;
    for value in values {
        builder.push(value).map_err(|_| PluginAssemblyError::new("ui.fixed-capacity", "fixed UI list item admission failed"))?;
    }
    Ok(UiValue::List(builder.finish()))
}

/// 🗺️ Admits one ordered fixed UI map action value.
pub fn ui_value_map(values: impl IntoIterator<Item = (&'static str, UiValue)>) -> UiAssemblyResult<UiValue> {
    let mut builder = semio_plugin::UiMapBuilder::try_new().ok_or_else(|| PluginAssemblyError::new("ui.fixed-capacity", "fixed UI map admission failed"))?;
    for (key, value) in values {
        builder.push(key.to_owned(), value).map_err(|_| PluginAssemblyError::new("ui.fixed-capacity", "fixed UI map entry admission failed"))?;
    }
    Ok(UiValue::Map(builder.finish()))
}

/// 🌳️ A tree row with an icon and a click action.
pub fn tree_item_with_icon(id: impl AsRef<str>, label: Label, icon_id: &str, action: UiAssemblyResult<(ActionId, Option<UiValue>)>) -> UiAssemblyResult<BuiltNode> {
    let mut node = tree_item_with_action(id, label.as_str(), None, action?)?;
    if let semio_plugin::Component::TreeItem(props) = &mut node.component {
        props.icon = Some(semio_plugin::UiText::try_from_str(icon_id).ok_or_else(|| PluginAssemblyError::new("ui.tree-item.icon", "fixed tree-item icon admission failed"))?);
    }
    Ok(node)
}

/// ♿️ Gives a built node its accessible name and, when there is one, its description: the name a reader announces for a canvas, a 3D view, a table or a panel that has no visible label of its own.
pub fn accessible(mut node: BuiltNode, name: &str, description: Option<&str>) -> UiAssemblyResult<BuiltNode> {
    node.accessibility.label = Some(ui_label(name)?);
    if let Some(description) = description {
        node.accessibility.description = Some(ui_label(description)?);
    }
    Ok(node)
}
//#endregion 🔖️Admission

//#region 🔖️Faults
/// 🚫️ A refusal of this app with a stable code.
pub fn fault(code: &'static str, message: impl Into<String>) -> semio_plugin::Fault {
    semio_plugin::Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new(code), message)
}

/// 🕹️ Requests the framework's own `interactionSelect` for `targets` (`(granularity, id)` pairs) in `domain`, merged as `merge`: selection is framework state, never a mutation.
pub fn select_effect(domain: &str, targets: &[(String, String)], merge: &str) -> semio_plugin::Effect {
    let items = targets.iter().map(|(granularity, id)| DslValue::object([("granularity".to_string(), DslValue::String(granularity.clone())), ("id".to_string(), DslValue::String(id.clone()))])).collect();
    semio_plugin::Effect::ReplayShellCommand {
        action_id: semio_framework::INTERACTION_SELECT_ACTION_ID.into(),
        args: Some(DslValue::object([
            ("domainId".to_string(), DslValue::String(domain.to_string())),
            ("targets".to_string(), DslValue::String(semio_framework_pack_json::to_json_string(&DslValue::Array(items)))),
            ("merge".to_string(), DslValue::String(merge.to_string())),
            ("method".to_string(), DslValue::String("pick".to_string())),
        ])),
    }
}
//#endregion 🔖️Faults

//#region 🔖️Identity
/// 🪪️ Mints element ids from the authoring seed of the admitted command, so two writers (or two sessions of one) never mint the same id at one base;
/// an ordinal keeps the ids of one command apart from each other and from every id already in the document.
pub struct IdMint {
    seed: String,
    minted: Vec<String>,
}

impl IdMint {
    pub fn new(operation: Option<&semio_plugin::AppOperationContext>) -> Self {
        Self::seeded(operation.map_or("", |operation| operation.authoring_seed.as_str()))
    }

    pub fn seeded(authoring_seed: &str) -> Self {
        Self { seed: authoring_seed.chars().filter(char::is_ascii_alphanumeric).take(8).collect(), minted: Vec::new() }
    }

    pub fn mint(&mut self, prefix: &str, taken: impl Fn(&str) -> bool) -> String {
        let mut ordinal = self.minted.len();
        loop {
            let id = if self.seed.is_empty() { format!("{prefix}-{ordinal}") } else { format!("{prefix}-{}-{ordinal}", self.seed) };
            if !taken(&id) && !self.minted.contains(&id) {
                self.minted.push(id.clone());
                return id;
            }
            ordinal += 1;
        }
    }
}
//#endregion 🔖️Identity

//#region 🔖️CanvasRecords
/// 🖌️ How one canvas record is painted: an optional fill and an optional stroke of `(colour, width in metres, dash)`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Paint {
    pub fill: Option<Colour>,
    pub stroke: Option<(Colour, f64)>,
    pub dash: Option<[f64; 2]>,
}

fn float(value: f64) -> DslValue {
    DslValue::float(value)
}

fn text(value: &str) -> DslValue {
    DslValue::String(value.to_string())
}

fn segment(kind: &str, at: Option<(f64, f64)>) -> DslValue {
    let mut entries = vec![("kind".to_string(), text(kind))];
    if let Some((x, y)) = at {
        entries.push(("to".to_string(), DslValue::Array(vec![float(x), float(y)])));
    }
    DslValue::object(entries)
}

/// 📍️ A path of the points `ring`: move to the first, line to the rest, closed when `closed`.
pub fn path(points: &[[f64; 2]], closed: bool) -> Vec<DslValue> {
    let mut segments: Vec<DslValue> = points.iter().enumerate().map(|(index, [x, y])| segment(if index == 0 { "move" } else { "line" }, Some((*x, *y)))).collect();
    if closed && !points.is_empty() {
        segments.push(segment("close", None));
    }
    segments
}

/// 🖼️ One canvas path record in paint order; coordinates are already in the window's flipped logical space.
pub fn path_record(id: &str, role: &str, segments: Vec<DslValue>, paint: Paint) -> DslValue {
    let stroke = paint.stroke.map_or(DslValue::Null, |(colour, width)| {
        let mut entries = vec![colour.entry(), ("width".to_string(), float(width)), ("cap".to_string(), text("round")), ("join".to_string(), text("round"))];
        if let Some([on, off]) = paint.dash {
            entries.push(("dash".to_string(), DslValue::Array(vec![float(on), float(off)])));
        }
        DslValue::object(entries)
    });
    DslValue::object([
        ("id".to_string(), text(id)),
        ("role".to_string(), text(role)),
        ("transform".to_string(), DslValue::Array([1.0, 0.0, 0.0, 1.0, 0.0, 0.0].iter().map(|component| float(*component)).collect())),
        ("segments".to_string(), DslValue::Array(segments)),
        ("fill".to_string(), paint.fill.map_or(DslValue::Null, |colour| DslValue::object([("kind".to_string(), text("solid")), colour.entry()]))),
        ("stroke".to_string(), stroke),
        ("opacity".to_string(), float(1.0)),
        ("blendMode".to_string(), text("normal")),
        ("visible".to_string(), DslValue::Bool(true)),
        ("fillRule".to_string(), text("evenodd")),
    ])
}

/// 🔤️ One canvas text record anchored at `(x, y)`, `size` metres tall.
pub fn text_record(id: &str, at: (f64, f64), content: &str, size: f64, colour: Colour) -> DslValue {
    DslValue::object([
        ("id".to_string(), text(id)),
        ("role".to_string(), text("overlay")),
        ("transform".to_string(), DslValue::Array([1.0, 0.0, 0.0, 1.0, at.0, at.1].iter().map(|component| float(*component)).collect())),
        ("segments".to_string(), DslValue::Array(Vec::new())),
        ("fill".to_string(), DslValue::object([("kind".to_string(), text("solid")), colour.entry()])),
        ("opacity".to_string(), float(1.0)),
        ("blendMode".to_string(), text("normal")),
        ("visible".to_string(), DslValue::Bool(true)),
        ("text".to_string(), DslValue::object([("content".to_string(), text(content)), ("size".to_string(), float(size)), ("fontFamily".to_string(), text(CANVAS_TEXT_FONT_FAMILY))])),
    ])
}

/// 🧰️ The leading meta record that tells the host which utility is armed.
pub fn meta_record(utility: &str) -> DslValue {
    DslValue::object([("id".to_string(), text("meta:utility")), ("role".to_string(), text("meta")), ("utility".to_string(), text(utility)), ("contextPick".to_string(), DslValue::Bool(true))])
}

/// ✏️ The overlay lane record of the key flags, carrying only those that hold: `gesture` (a gesture runs, so the canvas keeps Escape, Backspace and Space for it) and `gestureCycle` (Tab has a target now, so the canvas keeps Tab for it).
pub fn gesture_record(running: bool, cycles: bool) -> Option<DslValue> {
    let flags: Vec<(String, DslValue)> = [("gesture", running), ("gestureCycle", cycles)].into_iter().filter(|(_, held)| *held).map(|(key, _)| (key.to_string(), DslValue::Bool(true))).collect();
    (!flags.is_empty()).then(|| DslValue::object([("id".to_string(), text("meta:gesture")), ("role".to_string(), text("meta"))].into_iter().chain(flags)))
}

/// 🈳️ The meta record of a canvas with nothing to show: the host draws `message` centred over the canvas and one button per start, each an action of the app (or `loadExample`) with its label and arguments.
pub fn empty_record(message: &str, starts: Vec<(&str, &str, Option<DslValue>)>) -> DslValue {
    DslValue::object([("id".to_string(), text("meta:empty")), ("role".to_string(), text("meta")), ("emptyState".to_string(), empty_state(message, starts))])
}

/// 🫙️ What a surface with nothing to show says, with one button per start: the `emptyState` of a canvas meta record or of a 3D scene's selection.
pub fn empty_state(message: &str, starts: Vec<(&str, &str, Option<DslValue>)>) -> DslValue {
    let actions = starts.into_iter().map(|(action, label, args)| DslValue::object([("action".to_string(), text(action)), ("label".to_string(), text(label))].into_iter().chain(args.map(|args| ("args".to_string(), args)))));
    DslValue::object([("message".to_string(), text(message)), ("actions".to_string(), DslValue::Array(actions.collect()))])
}

/// 🌱️ What a model without storeys offers to begin with: a ground floor, an example or a file.
pub fn model_starts<'a>(snapshot: &ModelSnapshot, labels: &'a BimLabels) -> Vec<(&'a str, &'a str, Option<DslValue>)> {
    if !snapshot.storeys.is_empty() {
        return Vec::new();
    }
    let storey = DslValue::object([("kind".to_string(), DslValue::String("storey".to_string()))]);
    vec![("createEntity", labels.action_start_ground_floor.as_str(), Some(storey)), ("loadExample", labels.action_load_example.as_str(), None), ("openArtifactFile", labels.action_open_file.as_str(), None)]
}

/// 🖼️ Publishes the records as the window's canvas surface, framed on `bounds` until the author has navigated.
pub fn canvas_surface(surface_id: &str, viewport: store::Viewport2d, framing: Option<semio_plugin::Canvas2dFraming>, records: &[DslValue], name: &str) -> UiAssemblyResult<BuiltNode> {
    canvas_surface_json(surface_id, viewport, framing, semio_framework_pack_json::to_json_string(&records.to_vec()), name)
}

/// 🖼️ [`canvas_surface`] for layers already encoded as the JSON array of canvas records, so a window that keeps its static records encoded pays only for what changed.
pub fn canvas_surface_json(surface_id: &str, viewport: store::Viewport2d, framing: Option<semio_plugin::Canvas2dFraming>, layers_json: String, name: &str) -> UiAssemblyResult<BuiltNode> {
    semio_plugin::scene_surface(
        surface_id,
        semio_ui_contract::SurfaceKind::Canvas2d,
        &semio_plugin::Canvas2dScene { framing, camera_x: viewport.x, camera_y: viewport.y, zoom: viewport.zoom, layers_json, snapshot: None, tool_run_trace: None, selection_outline_json: None, overlay_layers_json: None, raster_sources_json: None, lanes: Vec::new() },
        name,
        None,
    )
}
//#endregion 🔖️CanvasRecords

pub use semio_s_artifact_bim_model_window_config::{recalled_pose, remember_pose, OptionSelection, ViewPose, WorksetVisibility};
pub use semio_s_artifact_bim_model_window_config::window_config;

/// 🎚️ The selected option for one group in a window.
pub fn selected_option<'a>(selections: &'a [OptionSelection], group: &str) -> Option<&'a str> {
    selections.iter().find(|selection| selection.group == group).map(|selection| selection.option.as_str())
}

/// 🪟️ The local visibility override of one workset.
pub fn workset_visibility(overrides: &[WorksetVisibility], workset: &str) -> Option<bool> {
    overrides.iter().find(|entry| entry.workset == workset).map(|entry| entry.visible)
}

/// 🧱️ The storey an element stands on: its own, its host's for what has none; none for what stands on every storey.
pub fn element_storey(snapshot: &semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot, id: &str) -> Option<String> {
    semio_s_artifact_bim_model_ramp_runs::standards::v1::subsets::any::schema::mutations::elements::storey_of(snapshot, id).or_else(|| element_host(snapshot, id).and_then(|host| semio_s_artifact_bim_model_ramp_runs::standards::v1::subsets::any::schema::mutations::elements::storey_of(snapshot, host)))
}

/// 📏️ The extent `[x0, y0, x1, y1]` of an element from its authored geometry, its host's for an opening; a stair reaches a whole run around its start.
pub fn element_extent(snapshot: &semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot, levels: &std::collections::BTreeMap<String, semio_s_artifact_bim_model_storey_levels::standards::v1::subsets::any::schema::inferences::storey_levels::StoreyLevel>, id: &str) -> Option<[f64; 4]> {
    let authored = |id: &str| semio_s_artifact_bim_model_ramp_runs::standards::v1::subsets::any::schema::mutations::elements::placement(snapshot, id).and_then(|placement| semio_s_artifact_bim_model_modify::standards::v1::subsets::any::schema::mutations::modify::map::bounds(&placement));
    let extent = authored(id).or_else(|| element_host(snapshot, id).and_then(authored))?;
    let reach = snapshot.stairs.get(id).and_then(|stair| {
        let own = levels.get(&stair.storey)?;
        let run = semio_s_artifact_bim_model_storey_levels::standards::v1::subsets::any::schema::inferences::stair_runs::run_of(stair, own, semio_s_artifact_bim_model_storey_levels::standards::v1::subsets::any::schema::inferences::storey_levels::target_of(&stair.top, levels));
        Some(run.run_length + run.width)
    }).unwrap_or(0.0);
    Some([extent[0] - reach, extent[1] - reach, extent[2] + reach, extent[3] + reach])
}

/// 📶️ The level of every storey from the authored stacking alone.
pub fn levels_of(snapshot: &semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot) -> std::collections::BTreeMap<String, semio_s_artifact_bim_model_storey_levels::standards::v1::subsets::any::schema::inferences::storey_levels::StoreyLevel> {
    let mut levels = std::collections::BTreeMap::new();
    for (id, parent) in semio_s_artifact_bim_model_storey_levels::standards::v1::subsets::any::schema::inferences::storey_levels::stackings(snapshot) {
        let level = semio_s_artifact_bim_model_storey_levels::standards::v1::subsets::any::schema::inferences::storey_levels::resolve(snapshot, &id, parent.and_then(|parent| levels.get(&parent)));
        levels.insert(id, level);
    }
    levels
}

/// 🔝️ The lowest and highest `z` of an element: what its top constraint resolves to, else the range of its storey.
pub fn element_heights(snapshot: &semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot, levels: &std::collections::BTreeMap<String, semio_s_artifact_bim_model_storey_levels::standards::v1::subsets::any::schema::inferences::storey_levels::StoreyLevel>, id: &str) -> Option<(f64, f64)> {
    let own = levels.get(&element_storey(snapshot, id)?)?;
    Some(match semio_s_artifact_bim_model_ramp_runs::standards::v1::subsets::any::schema::mutations::elements::vertical_of(snapshot, element_host(snapshot, id).unwrap_or(id)) {
        Some((offset, top)) => semio_s_artifact_bim_model_storey_levels::standards::v1::subsets::any::schema::inferences::storey_levels::vertical_of(offset, top, own, semio_s_artifact_bim_model_storey_levels::standards::v1::subsets::any::schema::inferences::storey_levels::target_of(top, levels)),
        None => (own.elevation, own.top_elevation),
    })
}

/// 🧭️ The authored design option or workset an element belongs to, its host's when it has none of its own.
fn membership<'a>(snapshot: &'a semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot, id: &str, workset: bool) -> Option<&'a str> {
    let memberships = if workset { &snapshot.element_worksets } else { &snapshot.element_options };
    memberships.get(id).or_else(|| semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::authored::option_rules::host(snapshot, id).and_then(|parent| memberships.get(parent))).map(|record| record.target.as_str())
}

/// 🧭️ The option of `group` shown without a choice: the primary one, else the first.
fn default_option<'a>(snapshot: &'a semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot, group: &str) -> Option<&'a str> {
    snapshot.design_options.iter().filter(|(_, option)| option.group == group).fold(None, |chosen, (id, option)| if option.primary || chosen.is_none() { Some(id) } else { chosen }).map(String::as_str)
}

/// 👁️ Whether the selected design options and visible worksets show an element and its host, from the authored memberships.
pub fn visible_in_options(snapshot: &semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot, id: &str, selections: &[OptionSelection], overrides: &[WorksetVisibility]) -> bool {
    let accepts = |id: &str| {
        membership(snapshot, id, false).is_none_or(|option| snapshot.design_options.get(option).is_some_and(|row| {
            selected_option(selections, &row.group).or_else(|| default_option(snapshot, &row.group)) == Some(option)
        })) && membership(snapshot, id, true).is_none_or(|workset| {
            workset_visibility(overrides, workset).unwrap_or_else(|| snapshot.worksets.get(workset).is_none_or(|row| row.default_visible))
        })
    };
    accepts(id) && semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::authored::option_rules::host(snapshot, id).is_none_or(|parent| accepts(parent))
}

pub use semio_s_artifact_bim_model_tests_5::render::{element_host, shown_under, Shown};
