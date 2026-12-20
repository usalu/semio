//! 🔍️ Process 3d play app panel — the field inspector for whatever is selected: the stock, a process
//! step, or a workshop machine.
//!
//! 🕹️ FIRST-CLASS-HOVER-AND-SELECTION-MECHANISM (26/08/14): `Process3dPlayApp::render_with_request_context`
//! resolves the live `"geometry"` domain selection (`PROCESS3D_INTERACTION_DOMAIN`) once per render and
//! threads the selected ids here — the SAME canonical targets `🗿️artifact`/`🛠️workshop` bind their trees
//! to (`snapshot.stock_id`, a `step_payloads` entry's own `id`, or a workshop machine's `"machine:{id}"`).
//! This panel resolves that id against the document and renders its real fields; an empty selection (or
//! one that resolves to nothing, e.g. a just-deleted step) still falls back to the empty state.

use semio_s_artifact_process_process3d_kit::{editor::process3d::terminology::process3d_measure_label, editor::process3d::terminology::Process3dLabels};
use crate::preview::{assess, checklist, display_factor, display_precision, duration_text, fit, range_lines, range_text, tool_summary, unit_suffix, CapabilityPreview, PreviewState};
use semio_s_artifact_process_process3d_inferences::{estimate_duration_seconds, find_capability, validation_context_for_stock, ValidationContext};
use semio_s_artifact_process_process3d_model::{snapshot::Capability, snapshot::CapabilityParameter, snapshot::Pose, snapshot::Process3dSnapshot, snapshot::ProcessMeasure, snapshot::ProcessStep, snapshot::WorkingSolid, snapshot::WorkshopMachine};
use semio_s_artifact_process_process3d_kit::{process3d_action, ui_label, ui_value_map, ui_value_number, ui_value_text};
use semio_plugin::plugin_app_close_prelude::{input, tree_item_builder, Buildable, HasBase, HasChildren, InputKind, Trigger};
use semio_plugin::{tree_item, tree_item_with_action, PluginAssemblyError, UiText};
use semio_plugin::BuiltNode;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::PanelGroup;
use semio_plugin::PanelTabDefinition;
use semio_plugin::PanelTabKind;
use semio_plugin::PanelTreeBuilder;
use semio_plugin::TreeWindows;
use semio_plugin::UiAssemblyResult;
use semio_plugin::FRAMEWORK_PANEL_TAB_INSPECTION_ID;
use semio_plugin::FRAMEWORK_PANEL_TAB_INSPECTION_LABEL;

//#region 🔖️Constants
pub const PROCESS_3D_PLAY_BODY_INSPECTION: &str = "process.play.inspection";
pub const PROCESS_3D_PLAY_INSPECTOR_SECTION: &str = "process3d-play-inspector.section";
//#endregion 🔖️Constants

//#region 🔖️Definition
pub fn definition() -> PanelTabDefinition {
    PanelTabDefinition {
        kind: PanelTabKind::App(FRAMEWORK_PANEL_TAB_INSPECTION_ID.into()),
        label: LocalizedLabel::native(FRAMEWORK_PANEL_TAB_INSPECTION_LABEL, "Inspektion"),
        group: PanelGroup::Details,
        body_key: Some(PROCESS_3D_PLAY_BODY_INSPECTION.into()),
        children: Vec::new(),
    }
}
//#endregion 🔖️Definition

//#region 🔖️Fields
struct Field {
    id: String,
    label: String,
    value: String,
    hint: Option<String>,
    control: Option<FieldControl>,
}

/// 📏️ The bounds, step and display unit of a numeric field, all in stored SI units except `factor` and `precision`.
#[derive(Clone, Copy)]
struct NumberSpec {
    min: f64,
    max: f64,
    step: f64,
    factor: f64,
    precision: u16,
}

enum FieldControl {
    Edit { name: String, kind: InputKind, number: Option<NumberSpec> },
    Move { index: usize },
}

fn push_field(fields: &mut Vec<Field>, id: impl Into<String>, label: &str, value: impl std::fmt::Display) {
    fields.push(Field { id: id.into(), label: label.into(), value: value.to_string(), hint: None, control: None });
}

fn push_editable(fields: &mut Vec<Field>, id: impl Into<String>, label: &str, value: impl std::fmt::Display, name: impl Into<String>, kind: InputKind) {
    fields.push(Field { id: id.into(), label: label.into(), value: value.to_string(), hint: None, control: Some(FieldControl::Edit { name: name.into(), kind, number: None }) });
}

fn push_bounded(fields: &mut Vec<Field>, id: impl Into<String>, label: &str, value: f64, name: impl Into<String>, number: NumberSpec, hint: String) {
    fields.push(Field { id: id.into(), label: label.into(), value: value.to_string(), hint: Some(hint), control: Some(FieldControl::Edit { name: name.into(), kind: InputKind::Number, number: Some(number) }) });
}

fn field_row(entry: &Field) -> UiAssemblyResult<BuiltNode> {
    let text = if entry.value.is_empty() { entry.label.clone() } else { format!("{}: {}", entry.label, entry.value) };
    tree_item(&entry.id, fit(&text).as_str())
}

fn move_field(id: &str, label: &str, index: usize) -> Field {
    Field { id: id.into(), label: label.into(), value: String::new(), hint: None, control: Some(FieldControl::Move { index }) }
}

fn field_control_error() -> PluginAssemblyError {
    PluginAssemblyError::new("ui.inspection", "fixed inspector field admission failed")
}

fn field_control_row(entry: &Field, target: &str) -> UiAssemblyResult<BuiltNode> {
    let (name, kind, number) = match &entry.control {
        Some(FieldControl::Edit { name, kind, number }) => (name, *kind, *number),
        Some(FieldControl::Move { index }) => {
            let args = ui_value_map([("id", ui_value_text(target)?), ("index", ui_value_number(*index as f64))])?;
            return tree_item_with_action(&entry.id, ui_label(&entry.label)?, None, process3d_action("moveStep", Some(args))?);
        }
        None => return field_row(entry),
    };
    let args = ui_value_map([("target", ui_value_text(target)?), ("field", ui_value_text(name)?)])?;
    let (action, args) = process3d_action("patchInspector", Some(args))?;
    let value = UiText::try_from_str(&entry.value).ok_or_else(field_control_error)?;
    let draft_target = UiText::try_from_str(&format!("{target}:{name}")).ok_or_else(field_control_error)?;
    let mut builder = input(kind).value(value).commit(UiText::clipped("blur")).draft_target(draft_target);
    if let Some(spec) = number {
        builder = builder.min(spec.min).max(spec.max).display_factor(spec.factor).precision(spec.precision);
        if spec.step > 0.0 {
            builder = builder.step(spec.step);
        }
    }
    let control = builder
        .try_id(format!("{}.input", entry.id)).map_err(|_| field_control_error())?
        .try_label(&entry.label).map_err(|_| field_control_error())?;
    let control = match args {
        Some(args) => control.try_on_with(Trigger::Commit, action, args),
        None => control.try_on(Trigger::Commit, action),
    }.map_err(|_| field_control_error())?.try_build().map_err(|_| field_control_error())?;
    let mut row = tree_item_builder(ui_label(&entry.label)?).try_id(&entry.id).map_err(|_| field_control_error())?;
    if let Some(hint) = entry.hint.as_deref().and_then(|hint| UiText::try_from_str(&fit(hint))) {
        row = row.description(hint);
    }
    row.try_child(control).map_err(|_| field_control_error())?.try_build().map_err(|_| field_control_error())
}

/// 🧱️ A `WorkingSolid`'s kind plus its own variant-specific dimensions.
fn push_working_solid_fields(fields: &mut Vec<Field>, prefix: &str, solid: &WorkingSolid, labels: &Process3dLabels) {
    match solid {
        WorkingSolid::Box { width, depth, height } => {
            push_field(fields, format!("{prefix}.kind"), labels.kind_field.as_str(), labels.stock_kind_box.as_str());
            push_editable(fields, format!("{prefix}.width"), labels.field_width.as_str(), width, "width", InputKind::Number);
            push_editable(fields, format!("{prefix}.depth"), labels.field_depth.as_str(), depth, "depth", InputKind::Number);
            push_editable(fields, format!("{prefix}.height"), labels.field_height.as_str(), height, "height", InputKind::Number);
        }
        WorkingSolid::Cylinder { radius, height } => {
            push_field(fields, format!("{prefix}.kind"), labels.kind_field.as_str(), labels.stock_kind_cylinder.as_str());
            push_editable(fields, format!("{prefix}.radius"), labels.field_radius.as_str(), radius, "radius", InputKind::Number);
            push_editable(fields, format!("{prefix}.height"), labels.field_height.as_str(), height, "height", InputKind::Number);
        }
        WorkingSolid::Frustum { bottom_radius, top_radius, height } => {
            push_field(fields, format!("{prefix}.kind"), labels.kind_field.as_str(), labels.stock_kind_frustum.as_str());
            push_field(fields, format!("{prefix}.bottomRadius"), labels.field_bottom_radius.as_str(), bottom_radius.to_string());
            push_field(fields, format!("{prefix}.topRadius"), labels.field_top_radius.as_str(), top_radius.to_string());
            push_field(fields, format!("{prefix}.height"), labels.field_height.as_str(), height.to_string());
        }
        WorkingSolid::Sphere { radius } => {
            push_field(fields, format!("{prefix}.kind"), labels.kind_field.as_str(), labels.stock_kind_sphere.as_str());
            push_editable(fields, format!("{prefix}.radius"), labels.field_radius.as_str(), radius, "radius", InputKind::Number);
        }
        WorkingSolid::ImportedMesh { .. } => {
            push_field(fields, format!("{prefix}.kind"), labels.kind_field.as_str(), labels.stock_kind_imported_mesh.as_str());
        }
        WorkingSolid::ImportedSolid { .. } => {
            push_field(fields, format!("{prefix}.kind"), labels.kind_field.as_str(), labels.stock_kind_imported_solid.as_str());
        }
        WorkingSolid::Reference { reference_id } => {
            push_field(fields, format!("{prefix}.kind"), labels.kind_field.as_str(), labels.stock_kind_reference.as_str());
            push_field(fields, format!("{prefix}.reference"), labels.label_field.as_str(), semio_s_artifact_process_process3d_model::snapshot::reference_solid(reference_id).map_or(reference_id.as_str(), |reference| reference.label));
        }
    }
}

/// 🧭️ A `Pose`'s position, axis and angle.
fn push_pose_fields(fields: &mut Vec<Field>, prefix: &str, pose: &Pose, labels: &Process3dLabels) {
    push_editable(fields, format!("{prefix}.x"), labels.field_pos_x.as_str(), pose.position[0], "posX", InputKind::Number);
    push_editable(fields, format!("{prefix}.y"), labels.field_pos_y.as_str(), pose.position[1], "posY", InputKind::Number);
    push_editable(fields, format!("{prefix}.z"), labels.field_pos_z.as_str(), pose.position[2], "posZ", InputKind::Number);
    push_field(fields, format!("{prefix}.axis"), labels.axis_field.as_str(), format!("[{}, {}, {}]", pose.axis[0], pose.axis[1], pose.axis[2]));
    push_editable(fields, format!("{prefix}.angle"), labels.field_angle.as_str(), pose.angle, "angle", InputKind::Number);
}
//#endregion 🔖️Fields

//#region 🔖️Sections
fn empty_state(labels: &Process3dLabels, windows: &TreeWindows<'_>) -> UiAssemblyResult<BuiltNode> {
    let mut fields = Vec::new();
    push_field(&mut fields, "process3d-play-inspector.empty", labels.no_selection.as_str(), "");
    PanelTreeBuilder::new("process3d-play-inspector")?
        .window_section(windows, PROCESS_3D_PLAY_INSPECTOR_SECTION, Some(semio_s_artifact_process_process3d_kit::ui_label(FRAMEWORK_PANEL_TAB_INSPECTION_LABEL)?), true, &fields, field_row)?
        .build()
}

/// 🪵️ Id, label, `WorkingSolid` dimensions and `Pose` of the selected stock.
fn render_stock(snapshot: &Process3dSnapshot, selected_piece: &str, curing_seconds: Option<f64>, labels: &Process3dLabels, windows: &TreeWindows<'_>) -> UiAssemblyResult<BuiltNode> {
    let mut fields = Vec::new();
    push_field(&mut fields, "process3d-play-inspector.piece.id", if labels.is_de() { "Bauteil-ID" } else { "Piece ID" }, selected_piece);
    push_field(&mut fields, "process3d-play-inspector.stock.id", labels.id_field.as_str(), &snapshot.stock_id);
    push_editable(&mut fields, "process3d-play-inspector.stock.label", labels.label_field.as_str(), &snapshot.stock_label, "label", InputKind::Text);
    push_working_solid_fields(&mut fields, "process3d-play-inspector.stock.solid", &snapshot.stock_payload.solid, labels);
    push_pose_fields(&mut fields, "process3d-play-inspector.stock.pose", &snapshot.stock_pose, labels);
    if let Some(seconds) = curing_seconds { push_field(&mut fields, "process3d-play-inspector.stock.curing", labels.moist_curing_time.as_str(), duration_text(seconds)); }
    PanelTreeBuilder::new("process3d-play-inspector")?
        .window_section(windows, "process3d-play-inspector.stock", Some(ui_label(labels.stock.as_str())?), true, &fields, |field| field_control_row(field, &snapshot.stock_id))?
        .build()
}

/// ☑️ The verdict, estimates and rule checklist of a capability as read-only rows: state, tool size, duration, then one row per rule.
fn push_assessment(fields: &mut Vec<Field>, prefix: &str, capability: &Capability, preview: &CapabilityPreview, measure: &ProcessMeasure, duration_seconds: f64, labels: &Process3dLabels) {
    let status = match preview.state {
        PreviewState::Ok => labels.rule_status_ok.as_str(),
        PreviewState::Warning => labels.validation_warning.as_str(),
        PreviewState::Blocked => labels.placement_blocked.as_str(),
    };
    push_field(fields, format!("{prefix}.state"), labels.rules_field.as_str(), status);
    push_field(fields, format!("{prefix}.tool"), labels.tool_field.as_str(), tool_summary(measure, labels));
    push_field(fields, format!("{prefix}.duration"), labels.duration_field.as_str(), duration_text(duration_seconds));
    for line in checklist(capability, &preview.outcomes, labels) {
        push_field(fields, format!("{prefix}.rule.{}", line.rule_id), &line.text, "");
    }
}

/// 🎞️ Label, enabled flag, origin capability (localized) with its rule checklist and duration estimate, and the `ProcessMeasure` of the selected step.
fn render_step(snapshot: &Process3dSnapshot, step: &ProcessStep, index: usize, total: usize, labels: &Process3dLabels, windows: &TreeWindows<'_>) -> UiAssemblyResult<BuiltNode> {
    let mut fields = Vec::new();
    push_field(&mut fields, "process3d-play-inspector.step.id", labels.id_field.as_str(), &step.id);
    push_editable(&mut fields, "process3d-play-inspector.step.label", labels.label_field.as_str(), &step.label, "label", InputKind::Text);
    push_field(&mut fields, "process3d-play-inspector.step.enabled", labels.enabled.as_str(), step.enabled);
    let found = step.origin.as_ref().and_then(|origin| find_capability(&snapshot.workshop, &origin.machine_id, &origin.capability_id));
    if let Some(origin) = &step.origin {
        let (machine, capability) = origin_labels(origin, found, labels);
        push_field(&mut fields, "process3d-play-inspector.step.machine", labels.machine_field.as_str(), machine);
        push_field(&mut fields, "process3d-play-inspector.step.capability", labels.capability_field.as_str(), capability);
    }
    push_field(&mut fields, "process3d-play-inspector.step.kind", labels.kind_field.as_str(), process3d_measure_label(&step.measure, labels).as_str());
    if let Some((_, capability)) = found {
        let ctx = validation_context_for_stock(&snapshot.stock_payload).map(|ctx| step.measure.pose().map_or(ctx, |pose| ctx.with_world_placement(&snapshot.stock_payload.pose, pose.position)));
        let preview = assess(capability, ctx.as_ref());
        push_assessment(&mut fields, "process3d-play-inspector.step.origin", capability, &preview, &step.measure, estimate_duration_seconds(capability, &step.measure), labels);
    }
    match &step.measure {
        ProcessMeasure::Cut { tool, pose } => {
            push_working_solid_fields(&mut fields, "process3d-play-inspector.step.tool", tool, labels);
            push_pose_fields(&mut fields, "process3d-play-inspector.step.pose", pose, labels);
        }
        ProcessMeasure::RoutedPass { diameter, depth, path, pose } => {
            push_field(&mut fields, "process3d-play-inspector.step.diameter", labels.cutter_diameter.as_str(), diameter);
            push_field(&mut fields, "process3d-play-inspector.step.depth", labels.field_depth.as_str(), depth);
            push_field(&mut fields, "process3d-play-inspector.step.start", labels.route_start.as_str(), format!("[{}, {}, {}]", pose.position[0] + path[0][0], pose.position[1] + path[0][1], pose.position[2]));
            push_field(&mut fields, "process3d-play-inspector.step.end", labels.route_end.as_str(), format!("[{}, {}, {}]", pose.position[0] + path[1][0], pose.position[1] + path[1][1], pose.position[2]));
        }
        ProcessMeasure::Drill { radius, depth, pose } => {
            push_editable(&mut fields, "process3d-play-inspector.step.radius", labels.field_radius.as_str(), radius, "radius", InputKind::Number);
            push_editable(&mut fields, "process3d-play-inspector.step.depth", labels.field_depth.as_str(), depth, "depth", InputKind::Number);
            push_pose_fields(&mut fields, "process3d-play-inspector.step.pose", pose, labels);
        }
        ProcessMeasure::Attach { component, pose } => {
            push_working_solid_fields(&mut fields, "process3d-play-inspector.step.component", component, labels);
            push_pose_fields(&mut fields, "process3d-play-inspector.step.pose", pose, labels);
        }
        ProcessMeasure::Countersink { bore_radius, top_radius, depth, pose } => {
            push_field(&mut fields, "process3d-play-inspector.step.bore-radius", labels.field_bottom_radius.as_str(), bore_radius.to_string());
            push_field(&mut fields, "process3d-play-inspector.step.top-radius", labels.field_top_radius.as_str(), top_radius.to_string());
            push_field(&mut fields, "process3d-play-inspector.step.depth", labels.field_depth.as_str(), depth.to_string());
            push_field(&mut fields, "process3d-play-inspector.step.x", labels.field_pos_x.as_str(), pose.position[0].to_string());
            push_field(&mut fields, "process3d-play-inspector.step.y", labels.field_pos_y.as_str(), pose.position[1].to_string());
            push_field(&mut fields, "process3d-play-inspector.step.z", labels.field_pos_z.as_str(), pose.position[2].to_string());
        }
        ProcessMeasure::PlaceMember {width,depth,height,material,pose} => {
            push_field(&mut fields,"process3d-play-inspector.step.member-width",labels.field_width.as_str(),width);
            push_field(&mut fields,"process3d-play-inspector.step.member-depth",labels.field_depth.as_str(),depth);
            push_field(&mut fields,"process3d-play-inspector.step.member-height",labels.field_height.as_str(),height);
            let name=match (material,labels.is_de()) { (semio_s_artifact_process_process3d_model::snapshot::StockMaterial::Concrete,true)=>"Beton",(semio_s_artifact_process_process3d_model::snapshot::StockMaterial::Concrete,false)=>"Concrete",(semio_s_artifact_process_process3d_model::snapshot::StockMaterial::FreshConcrete,true)=>"Frischbeton",(semio_s_artifact_process_process3d_model::snapshot::StockMaterial::FreshConcrete,false)=>"Fresh concrete",(semio_s_artifact_process_process3d_model::snapshot::StockMaterial::MildSteel,true)=>"Baustahl",(semio_s_artifact_process_process3d_model::snapshot::StockMaterial::MildSteel,false)=>"Mild steel",(semio_s_artifact_process_process3d_model::snapshot::StockMaterial::Timber,true)=>"Holz",(semio_s_artifact_process_process3d_model::snapshot::StockMaterial::Timber,false)=>"Timber" };
            push_field(&mut fields,"process3d-play-inspector.step.member-material",labels.member_material.as_str(),name);
            for (id,label,value) in [("x",labels.field_pos_x.as_str(),pose.position[0]),("y",labels.field_pos_y.as_str(),pose.position[1]),("z",labels.field_pos_z.as_str(),pose.position[2])] {push_field(&mut fields,format!("process3d-play-inspector.step.{id}"),label,value);}
        }
        ProcessMeasure::SlidingMiter {radius,kerf,max_cut_depth,max_cut_width,max_miter_angle,slide_travel,arm_length,pivot_height,lower_angle,raise_angle,min_clamp,min_offcut,blade_clearance,guard_thickness,guard_clearance,fence_thickness,fence_height,arm_width,bed_length,bed_width,slot_length,slot_width,slot_clearance,fence_opening,clamp_size,station,fence,angle,feed} => {for (id,en,de,value) in [("radius","Blade Radius","Sägeblattradius",*radius),("kerf","Kerf","Schnittfuge",*kerf),("maxCutDepth","Max Cut Depth","Maximale Schnitttiefe",*max_cut_depth),("maxCutWidth","Max Cut Width","Maximale Schnittbreite",*max_cut_width),("maxMiterAngle","Maximum Miter Angle","Maximaler Gehrungswinkel",*max_miter_angle),("slideTravel","Slide Travel","Zugweg",*slide_travel),("armLength","Pivot Arm Length","Schwenkarmlänge",*arm_length),("pivotHeight","Pivot Height","Drehpunkthöhe",*pivot_height),("lowerAngle","Lowered Pivot Angle","Abgesenkter Schwenkwinkel",*lower_angle),("raiseAngle","Raised Pivot Angle","Angehobener Schwenkwinkel",*raise_angle),("minClamp","Minimum Clamp Length","Minimale Spannlänge",*min_clamp),("minOffcut","Minimum Offcut Length","Minimale Restlänge",*min_offcut),("bladeClearance","Blade Clearance","Blattfreiraum",*blade_clearance),("guardThickness","Guard Thickness","Schutzhaubendicke",*guard_thickness),("guardClearance","Guard Clearance","Schutzhaubenabstand",*guard_clearance),("fenceThickness","Fence Thickness","Anschlagdicke",*fence_thickness),("fenceHeight","Fence Height","Anschlaghöhe",*fence_height),("armWidth","Arm Width","Armbreite",*arm_width),("bedLength","Bed Length","Tischlänge",*bed_length),("bedWidth","Bed Width","Tischbreite",*bed_width),("slotLength","Slot Length","Schlitzlänge",*slot_length),("slotWidth","Slot Width","Schlitzbreite",*slot_width),("slotClearance","Slot Clearance","Schlitzfreiraum",*slot_clearance),("fenceOpening","Fence Opening","Anschlagöffnung",*fence_opening),("clampX","Clamp X","Spannung X",clamp_size[0]),("clampY","Clamp Y","Spannung Y",clamp_size[1]),("clampZ","Clamp Z","Spannung Z",clamp_size[2]),("station","Cut station","Trennstelle",*station),("fence","Fence","Anschlag",*fence),("angle","Miter angle","Gehrungswinkel",*angle),("feedStart","Feed start","Vorschubanfang",feed[0]),("feedEnd","Feed end","Vorschubende",feed[1])] {push_field(&mut fields,format!("process3d-play-inspector.step.miter-{id}"),if labels.is_de(){de}else{en},value);}}
        ProcessMeasure::ThicknesserPass {radius,width,depth,remaining_web,axis_x,travel,bed_half_width,base_support,roller_radius,roller_width,roller_travel,hood_height,hood_width,hood_length,roller_offsets,feed,..} => {
            push_field(&mut fields,"process3d-play-inspector.step.planer-radius",if labels.is_de(){"Wellenradius"}else{"Drum radius"},*radius);
            push_field(&mut fields,"process3d-play-inspector.step.planer-width",if labels.is_de(){"Messerwellenbreite"}else{"Cutter width"},*width);
            push_field(&mut fields,"process3d-play-inspector.step.planer-depth",if labels.is_de(){"Spanabnahme"}else{"Depth of cut"},*depth);
            push_field(&mut fields,"process3d-play-inspector.step.planer-remaining-web",if labels.is_de(){"Reststärke"}else{"Remaining web"},*remaining_web);
            push_field(&mut fields,"process3d-play-inspector.step.planer-axis-x",if labels.is_de(){"Wellenachse X"}else{"Drum axis X"},*axis_x);
            push_field(&mut fields,"process3d-play-inspector.step.planer-travel",if labels.is_de(){"Vorschubgrenze"}else{"Feed travel limit"},*travel);
            push_field(&mut fields,"process3d-play-inspector.step.planer-bed-half-width",if labels.is_de(){"Halbe Tischbreite"}else{"Bed half width"},*bed_half_width);
            push_field(&mut fields,"process3d-play-inspector.step.planer-base-support",if labels.is_de(){"Tischauflagenlänge"}else{"Bed support length"},*base_support);
            push_field(&mut fields,"process3d-play-inspector.step.planer-roller-radius",if labels.is_de(){"Walzenradius"}else{"Roller radius"},*roller_radius);
            push_field(&mut fields,"process3d-play-inspector.step.planer-roller-width",if labels.is_de(){"Walzenbreite"}else{"Roller width"},*roller_width);
            push_field(&mut fields,"process3d-play-inspector.step.planer-roller-travel",if labels.is_de(){"Walzenhub"}else{"Roller travel"},*roller_travel);
            push_field(&mut fields,"process3d-play-inspector.step.planer-hood-height",if labels.is_de(){"Haubenhöhe"}else{"Hood height"},*hood_height);
            push_field(&mut fields,"process3d-play-inspector.step.planer-hood-width",if labels.is_de(){"Haubenbreite"}else{"Hood width"},*hood_width);
            push_field(&mut fields,"process3d-play-inspector.step.planer-hood-length",if labels.is_de(){"Haubenlänge"}else{"Hood length"},*hood_length);
            push_field(&mut fields,"process3d-play-inspector.step.planer-roller-offsets-0",if labels.is_de(){"Auslaufwalzenversatz"}else{"Outfeed roller offset"},roller_offsets[0]);
            push_field(&mut fields,"process3d-play-inspector.step.planer-roller-offsets-1",if labels.is_de(){"Einlaufwalzenversatz"}else{"Infeed roller offset"},roller_offsets[1]);
            push_field(&mut fields,"process3d-play-inspector.step.planer-feed-0",if labels.is_de(){"Vorschubanfang Y"}else{"Feed start Y"},feed[0]);
            push_field(&mut fields,"process3d-play-inspector.step.planer-feed-1",if labels.is_de(){"Vorschubende Y"}else{"Feed end Y"},feed[1]);
        }
        ProcessMeasure::PocketJigDrill {angle,pocket_radius,pilot_radius,shoulder_depth,stop_depth,web,minimum_stock,guide_inside,guide_outside,guide_near,guide_length,collar_radius,collar_length,pad_spacing,pad_half_width,pad_half_length,pad_offset,pad_height,entry} => {
            push_field(&mut fields,"process3d-play-inspector.step.pocket-angle",if labels.is_de(){"Führungswinkel"}else{"Guide angle"},*angle);
            push_field(&mut fields,"process3d-play-inspector.step.pocket-pocket-radius",if labels.is_de(){"Taschenradius"}else{"Pocket radius"},*pocket_radius);
            push_field(&mut fields,"process3d-play-inspector.step.pocket-pilot-radius",if labels.is_de(){"Pilotbohrerradius"}else{"Pilot radius"},*pilot_radius);
            push_field(&mut fields,"process3d-play-inspector.step.pocket-shoulder-depth",if labels.is_de(){"Absatztiefe"}else{"Shoulder depth"},*shoulder_depth);
            push_field(&mut fields,"process3d-play-inspector.step.pocket-stop-depth",if labels.is_de(){"Anschlagtiefe"}else{"Stop depth"},*stop_depth);
            push_field(&mut fields,"process3d-play-inspector.step.pocket-web",if labels.is_de(){"Mindestreststärke"}else{"Minimum web"},*web);
            push_field(&mut fields,"process3d-play-inspector.step.pocket-minimum-stock",if labels.is_de(){"Mindestbrettdicke"}else{"Minimum board thickness"},*minimum_stock);
            push_field(&mut fields,"process3d-play-inspector.step.pocket-guide-inside",if labels.is_de(){"Führungsinnenradius"}else{"Guide inner radius"},*guide_inside);
            push_field(&mut fields,"process3d-play-inspector.step.pocket-guide-outside",if labels.is_de(){"Führungsaußenradius"}else{"Guide outer radius"},*guide_outside);
            push_field(&mut fields,"process3d-play-inspector.step.pocket-guide-near",if labels.is_de(){"Führungsabstand"}else{"Guide stand-off"},*guide_near);
            push_field(&mut fields,"process3d-play-inspector.step.pocket-guide-length",if labels.is_de(){"Führungslänge"}else{"Guide length"},*guide_length);
            push_field(&mut fields,"process3d-play-inspector.step.pocket-collar-radius",if labels.is_de(){"Anschlagringradius"}else{"Collar radius"},*collar_radius);
            push_field(&mut fields,"process3d-play-inspector.step.pocket-collar-length",if labels.is_de(){"Anschlagringlänge"}else{"Collar length"},*collar_length);
            push_field(&mut fields,"process3d-play-inspector.step.pocket-pad-spacing",if labels.is_de(){"Druckfußabstand"}else{"Pad spacing"},*pad_spacing);
            push_field(&mut fields,"process3d-play-inspector.step.pocket-pad-half-width",if labels.is_de(){"Halbe Druckfußbreite"}else{"Pad half width"},*pad_half_width);
            push_field(&mut fields,"process3d-play-inspector.step.pocket-pad-half-length",if labels.is_de(){"Halbe Druckfußlänge"}else{"Pad half length"},*pad_half_length);
            push_field(&mut fields,"process3d-play-inspector.step.pocket-pad-offset",if labels.is_de(){"Druckfußversatz"}else{"Pad offset"},*pad_offset);
            push_field(&mut fields,"process3d-play-inspector.step.pocket-pad-height",if labels.is_de(){"Druckfußhöhe"}else{"Pad height"},*pad_height);
            push_field(&mut fields,"process3d-play-inspector.step.pocket-entry-0",if labels.is_de(){"Eintritt X"}else{"Entry X"},entry[0]);
            push_field(&mut fields,"process3d-play-inspector.step.pocket-entry-1",if labels.is_de(){"Eintritt Y"}else{"Entry Y"},entry[1]);
            push_field(&mut fields,"process3d-play-inspector.step.pocket-entry-2",if labels.is_de(){"Eintritt Z"}else{"Entry Z"},entry[2]);
        }
        ProcessMeasure::WallSawPanel {blade_radius,kerf,max_cut_depth,exposure,rail_length,rail_offset,rail_width,rail_stand_off,carriage_width,carriage_depth,carriage_height,guard_width,guard_clearance,guard_thickness,spindle_radius,minimum_side,bracket_offset,bracket_width,bracket_height,minimum_support_width,minimum_support_height,front,station,feed,rail,anchors,left_support_min,left_support_max,right_support_min,right_support_max} => {
            push_field(&mut fields,"process3d-play-inspector.step.wall-blade-radius","blade_radius",*blade_radius);
            push_field(&mut fields,"process3d-play-inspector.step.wall-kerf","kerf",*kerf);
            push_field(&mut fields,"process3d-play-inspector.step.wall-max-cut-depth","max_cut_depth",*max_cut_depth);
            push_field(&mut fields,"process3d-play-inspector.step.wall-exposure","exposure",*exposure);
            push_field(&mut fields,"process3d-play-inspector.step.wall-rail-length","rail_length",*rail_length);
            push_field(&mut fields,"process3d-play-inspector.step.wall-rail-offset","rail_offset",*rail_offset);
            push_field(&mut fields,"process3d-play-inspector.step.wall-rail-width","rail_width",*rail_width);
            push_field(&mut fields,"process3d-play-inspector.step.wall-rail-stand-off","rail_stand_off",*rail_stand_off);
            push_field(&mut fields,"process3d-play-inspector.step.wall-carriage-width","carriage_width",*carriage_width);
            push_field(&mut fields,"process3d-play-inspector.step.wall-carriage-depth","carriage_depth",*carriage_depth);
            push_field(&mut fields,"process3d-play-inspector.step.wall-carriage-height","carriage_height",*carriage_height);
            push_field(&mut fields,"process3d-play-inspector.step.wall-guard-width","guard_width",*guard_width);
            push_field(&mut fields,"process3d-play-inspector.step.wall-guard-clearance","guard_clearance",*guard_clearance);
            push_field(&mut fields,"process3d-play-inspector.step.wall-guard-thickness","guard_thickness",*guard_thickness);
            push_field(&mut fields,"process3d-play-inspector.step.wall-spindle-radius","spindle_radius",*spindle_radius);
            push_field(&mut fields,"process3d-play-inspector.step.wall-minimum-side","minimum_side",*minimum_side);
            push_field(&mut fields,"process3d-play-inspector.step.wall-bracket-offset","bracket_offset",*bracket_offset);
            push_field(&mut fields,"process3d-play-inspector.step.wall-bracket-width","bracket_width",*bracket_width);
            push_field(&mut fields,"process3d-play-inspector.step.wall-bracket-height","bracket_height",*bracket_height);
            push_field(&mut fields,"process3d-play-inspector.step.wall-minimum-support-width","minimum_support_width",*minimum_support_width);
            push_field(&mut fields,"process3d-play-inspector.step.wall-minimum-support-height","minimum_support_height",*minimum_support_height);
            push_field(&mut fields,"process3d-play-inspector.step.wall-front","front",*front);
            push_field(&mut fields,"process3d-play-inspector.step.wall-station","station",*station);
            push_field(&mut fields,"process3d-play-inspector.step.wall-feed-0","feed 0",feed[0]);
            push_field(&mut fields,"process3d-play-inspector.step.wall-feed-1","feed 1",feed[1]);
            push_field(&mut fields,"process3d-play-inspector.step.wall-rail-0","rail 0",rail[0]);
            push_field(&mut fields,"process3d-play-inspector.step.wall-rail-1","rail 1",rail[1]);
            push_field(&mut fields,"process3d-play-inspector.step.wall-anchors-0","anchors 0",anchors[0]);
            push_field(&mut fields,"process3d-play-inspector.step.wall-anchors-1","anchors 1",anchors[1]);
            push_field(&mut fields,"process3d-play-inspector.step.wall-left-support-min-0","left_support_min 0",left_support_min[0]);
            push_field(&mut fields,"process3d-play-inspector.step.wall-left-support-min-1","left_support_min 1",left_support_min[1]);
            push_field(&mut fields,"process3d-play-inspector.step.wall-left-support-min-2","left_support_min 2",left_support_min[2]);
            push_field(&mut fields,"process3d-play-inspector.step.wall-left-support-max-0","left_support_max 0",left_support_max[0]);
            push_field(&mut fields,"process3d-play-inspector.step.wall-left-support-max-1","left_support_max 1",left_support_max[1]);
            push_field(&mut fields,"process3d-play-inspector.step.wall-left-support-max-2","left_support_max 2",left_support_max[2]);
            push_field(&mut fields,"process3d-play-inspector.step.wall-right-support-min-0","right_support_min 0",right_support_min[0]);
            push_field(&mut fields,"process3d-play-inspector.step.wall-right-support-min-1","right_support_min 1",right_support_min[1]);
            push_field(&mut fields,"process3d-play-inspector.step.wall-right-support-min-2","right_support_min 2",right_support_min[2]);
            push_field(&mut fields,"process3d-play-inspector.step.wall-right-support-max-0","right_support_max 0",right_support_max[0]);
            push_field(&mut fields,"process3d-play-inspector.step.wall-right-support-max-1","right_support_max 1",right_support_max[1]);
            push_field(&mut fields,"process3d-play-inspector.step.wall-right-support-max-2","right_support_max 2",right_support_max[2]);
        }
        ProcessMeasure::PalletizeLayer {workcell_width,workcell_depth,workcell_height,minimum_lift,maximum_opening,jaw_thickness,jaw_length,jaw_elevation,jaw_height,release_gap,head_half_width,head_half_depth,head_height,head_clearance,maximum_mass,maximum_stack,clearance,payload_mass,lift_z,station,workcell_origin,..} => {
            push_field(&mut fields,"process3d-play-inspector.step.pallet-workcell-width",if labels.is_de(){"Zellenbreite"}else{"Workcell Width"},*workcell_width);
            push_field(&mut fields,"process3d-play-inspector.step.pallet-workcell-depth",if labels.is_de(){"Zellentiefe"}else{"Workcell Depth"},*workcell_depth);
            push_field(&mut fields,"process3d-play-inspector.step.pallet-workcell-height",if labels.is_de(){"Zellenhöhe"}else{"Workcell Height"},*workcell_height);
            push_field(&mut fields,"process3d-play-inspector.step.pallet-minimum-lift",if labels.is_de(){"Mindesthub"}else{"Minimum Lift"},*minimum_lift);
            push_field(&mut fields,"process3d-play-inspector.step.pallet-maximum-opening",if labels.is_de(){"Maximale Greiferöffnung"}else{"Maximum Opening"},*maximum_opening);
            push_field(&mut fields,"process3d-play-inspector.step.pallet-jaw-thickness",if labels.is_de(){"Backendicke"}else{"Jaw Thickness"},*jaw_thickness);
            push_field(&mut fields,"process3d-play-inspector.step.pallet-jaw-length",if labels.is_de(){"Backenlänge"}else{"Jaw Length"},*jaw_length);
            push_field(&mut fields,"process3d-play-inspector.step.pallet-jaw-elevation",if labels.is_de(){"Backenhöhe über Lage"}else{"Jaw Elevation"},*jaw_elevation);
            push_field(&mut fields,"process3d-play-inspector.step.pallet-jaw-height",if labels.is_de(){"Backenhöhe"}else{"Jaw Height"},*jaw_height);
            push_field(&mut fields,"process3d-play-inspector.step.pallet-release-gap",if labels.is_de(){"Freigabespalt"}else{"Release Gap"},*release_gap);
            push_field(&mut fields,"process3d-play-inspector.step.pallet-head-half-width",if labels.is_de(){"Halbe Kopfbreite"}else{"Head Half Width"},*head_half_width);
            push_field(&mut fields,"process3d-play-inspector.step.pallet-head-half-depth",if labels.is_de(){"Halbe Kopftiefe"}else{"Head Half Depth"},*head_half_depth);
            push_field(&mut fields,"process3d-play-inspector.step.pallet-head-height",if labels.is_de(){"Kopfhöhe"}else{"Head Height"},*head_height);
            push_field(&mut fields,"process3d-play-inspector.step.pallet-head-clearance",if labels.is_de(){"Kopfabstand"}else{"Head Clearance"},*head_clearance);
            push_field(&mut fields,"process3d-play-inspector.step.pallet-maximum-mass",if labels.is_de(){"Angenommene Nutzlast"}else{"Maximum Mass"},*maximum_mass);
            push_field(&mut fields,"process3d-play-inspector.step.pallet-maximum-stack",if labels.is_de(){"Maximale Stapelhöhe"}else{"Maximum Stack"},*maximum_stack);
            push_field(&mut fields,"process3d-play-inspector.step.pallet-clearance",if labels.is_de(){"Fahrwegabstand"}else{"Clearance"},*clearance);
            push_field(&mut fields,"process3d-play-inspector.step.pallet-payload-mass",if labels.is_de(){"Angegebene Lagenmasse"}else{"Payload Mass"},*payload_mass);
            push_field(&mut fields,"process3d-play-inspector.step.pallet-lift-z",if labels.is_de(){"Hubhöhe"}else{"Lift Z"},*lift_z);
            push_field(&mut fields,"process3d-play-inspector.step.pallet-station-0",if labels.is_de(){"Position 0"}else{"Station 0"},station[0]);
            push_field(&mut fields,"process3d-play-inspector.step.pallet-station-1",if labels.is_de(){"Position 1"}else{"Station 1"},station[1]);
            push_field(&mut fields,"process3d-play-inspector.step.pallet-origin-0",if labels.is_de(){"Ursprung 0"}else{"Origin 0"},workcell_origin[0]);
            push_field(&mut fields,"process3d-play-inspector.step.pallet-origin-1",if labels.is_de(){"Ursprung 1"}else{"Origin 1"},workcell_origin[1]);
            push_field(&mut fields,"process3d-play-inspector.step.pallet-origin-2",if labels.is_de(){"Ursprung 2"}else{"Origin 2"},workcell_origin[2]);
        }
        ProcessMeasure::JointerPass {radius,width,depth,remaining_web,axis_x,travel,bed_half_width,table_clearance,minimum_support,fence_x,fence_height,guard_overhang,guard_height,guard_length,table_lengths,feed,..} => {
            push_field(&mut fields,"process3d-play-inspector.step.planer-radius",if labels.is_de(){"Wellenradius"}else{"Drum radius"},*radius);
            push_field(&mut fields,"process3d-play-inspector.step.planer-width",if labels.is_de(){"Messerwellenbreite"}else{"Cutter width"},*width);
            push_field(&mut fields,"process3d-play-inspector.step.planer-depth",if labels.is_de(){"Spanabnahme"}else{"Depth of cut"},*depth);
            push_field(&mut fields,"process3d-play-inspector.step.planer-remaining-web",if labels.is_de(){"Reststärke"}else{"Remaining web"},*remaining_web);
            push_field(&mut fields,"process3d-play-inspector.step.planer-axis-x",if labels.is_de(){"Wellenachse X"}else{"Drum axis X"},*axis_x);
            push_field(&mut fields,"process3d-play-inspector.step.planer-travel",if labels.is_de(){"Vorschubgrenze"}else{"Feed travel limit"},*travel);
            push_field(&mut fields,"process3d-play-inspector.step.planer-bed-half-width",if labels.is_de(){"Halbe Tischbreite"}else{"Bed half width"},*bed_half_width);
            push_field(&mut fields,"process3d-play-inspector.step.planer-table-clearance",if labels.is_de(){"Halbe Tischschlitzlänge"}else{"Table throat half length"},*table_clearance);
            push_field(&mut fields,"process3d-play-inspector.step.planer-minimum-support",if labels.is_de(){"Minimale Tischauflage"}else{"Minimum table contact"},*minimum_support);
            push_field(&mut fields,"process3d-play-inspector.step.planer-fence-x",if labels.is_de(){"Anschlag X"}else{"Fence X"},*fence_x);
            push_field(&mut fields,"process3d-play-inspector.step.planer-fence-height",if labels.is_de(){"Anschlaghöhe"}else{"Fence height"},*fence_height);
            push_field(&mut fields,"process3d-play-inspector.step.planer-guard-overhang",if labels.is_de(){"Haubenüberstand"}else{"Guard overhang"},*guard_overhang);
            push_field(&mut fields,"process3d-play-inspector.step.planer-guard-height",if labels.is_de(){"Schutzhaubenhöhe"}else{"Guard height"},*guard_height);
            push_field(&mut fields,"process3d-play-inspector.step.planer-guard-length",if labels.is_de(){"Schutzhaubenlänge"}else{"Guard length"},*guard_length);
            push_field(&mut fields,"process3d-play-inspector.step.planer-table-lengths-0",if labels.is_de(){"Auslauftischlänge"}else{"Outfeed table length"},table_lengths[0]);
            push_field(&mut fields,"process3d-play-inspector.step.planer-table-lengths-1",if labels.is_de(){"Einlauftischlänge"}else{"Infeed table length"},table_lengths[1]);
            push_field(&mut fields,"process3d-play-inspector.step.planer-feed-0",if labels.is_de(){"Vorschubanfang Y"}else{"Feed start Y"},feed[0]);
            push_field(&mut fields,"process3d-play-inspector.step.planer-feed-1",if labels.is_de(){"Vorschubende Y"}else{"Feed end Y"},feed[1]);
        }
        ProcessMeasure::OrbitalSand {grit,coverage,hold,..} => {
            push_field(&mut fields,"process3d-play-inspector.step.orbital-grit",if labels.is_de(){"Körnung"}else{"Grit"},*grit);
            for (id,en,de,value) in [("min-x","Coverage start X","Abdeckung Anfang X",coverage[0][0]),("min-y","Coverage start Y","Abdeckung Anfang Y",coverage[0][1]),("max-x","Coverage end X","Abdeckung Ende X",coverage[1][0]),("max-y","Coverage end Y","Abdeckung Ende Y",coverage[1][1]),("pressure","Assumed pressure (Pa)","Angenommener Druck (Pa)",hold.pressure_delta)] {push_field(&mut fields,format!("process3d-play-inspector.step.orbital-{id}"),if labels.is_de(){de}else{en},value);}
        }
        ProcessMeasure::PillarCounterbore {diameter,depth,pilot_radius,pilot_length,station,..} => {
            for (id,en,de,value) in [("diameter","Cutter Diameter","Senkdurchmesser",*diameter),("depth","Depth","Tiefe",*depth),("pilot-radius","Pilot Radius","Führungszapfenradius",*pilot_radius),("pilot-length","Pilot Length","Führungszapfenlänge",*pilot_length),("x","Station X","Position X",station[0]),("y","Station Y","Position Y",station[1]),("z","Station Z","Position Z",station[2])] {push_field(&mut fields,format!("process3d-play-inspector.step.counterbore-{id}"),if labels.is_de(){de}else{en},value);}
        }
        ProcessMeasure::WallChaserTwinKerf {width,length,depth,radius,kerf,datum,..} => {for (id,en,de,value) in [("width","Chase width","Schlitzbreite",*width),("length","Feed length","Vorschublänge",*length),("depth","Depth","Tiefe",*depth),("radius","Disc radius","Scheibenradius",*radius),("kerf","Disc kerf","Schnittbreite",*kerf),("x","Datum X","Bezug X",datum[0]),("y","Datum Y","Bezug Y",datum[1]),("z","Datum Z","Bezug Z",datum[2])] {push_field(&mut fields,format!("process3d-play-inspector.step.wall-chaser-{id}"),if labels.is_de(){de}else{en},value);}}
        ProcessMeasure::HollowChiselMortise {width,length,depth,chisel_side,datum,..} => {
            for (id,en,de,value) in [("width","Width","Breite",*width),("length","Length","Länge",*length),("depth","Depth","Tiefe",*depth),("chisel","Chisel Side","Meißelseite",*chisel_side),("x","Start X","Start X",datum[0]),("y","Start Y","Start Y",datum[1]),("z","Start Z","Start Z",datum[2])] {push_field(&mut fields,format!("process3d-play-inspector.step.mortiser-{id}"),if labels.is_de(){de}else{en},value);}
        }
        ProcessMeasure::NailGunContact {radius,length,head_radius,datum,contact_depressed,trigger_intent,..} => {for (id,en,de,value) in [("shaft","Nail Radius","Nagelradius",*radius),("length","Nail Length","Nagellänge",*length),("head","Head Radius","Kopfradius",*head_radius),("x","Contact X","Kontakt X",datum[0]),("y","Contact Y","Kontakt Y",datum[1]),("z","Contact Z","Kontakt Z",datum[2]),("contact","Contact Depressed (1=yes)","Kontakt gedrückt (1=ja)",if *contact_depressed {1.0}else{0.0}),("trigger","Trigger Intent (1=yes)","Auslöseabsicht (1=ja)",if *trigger_intent {1.0}else{0.0})] {push_field(&mut fields,format!("process3d-play-inspector.step.nail-{id}"),if labels.is_de(){de}else{en},value);}}
        ProcessMeasure::ScrewGunDrive {shaft_radius,length,head_radius,socket_depth,datum,..} => {
            for (id,en,de,value) in [("shaft","Shaft Radius","Schaftradius",*shaft_radius),("length","Screw Length","Schraubenlänge",*length),("head","Head Radius","Kopfradius",*head_radius),("socket","Socket Depth","Antriebstiefe",*socket_depth),("x","Pilot X","Sackloch X",datum[0]),("y","Pilot Y","Sackloch Y",datum[1]),("z","Pilot Z","Sackloch Z",datum[2])] {push_field(&mut fields,format!("process3d-play-inspector.step.screw-gun-{id}"),if labels.is_de(){de}else{en},value);}
        }
        ProcessMeasure::BiscuitJoinerSlot {radius,thickness,depth,travel,approach,edge_web,bottom_web,datum,..} => {
            for (id,en,de,value) in [
                ("radius","Blade radius","Blattradius",*radius),
                ("thickness","Blade thickness","Blattdicke",*thickness),
                ("depth","Plunge depth","Eintauchtiefe",*depth),
                ("travel","Available stroke","Verfügbarer Hub",*travel),
                ("approach","Approach clearance","Anfahrabstand",*approach),
                ("edge-web","End web","Randsteg",*edge_web),
                ("face-web","Remaining face web","Reststeg an der Fläche",*bottom_web),
                ("datum-x","Edge datum X","Kantenbezug X",datum[0]),
                ("datum-y","Edge datum Y","Kantenbezug Y",datum[1]),
                ("datum-z","Edge datum Z","Kantenbezug Z",datum[2]),
            ] {
                push_field(&mut fields,format!("process3d-play-inspector.step.biscuit-{id}"),if labels.is_de(){de}else{en},value);
            }
        }
        ProcessMeasure::ForstnerBore {radius,flat_depth,spur_radius,spur_depth,clearance,quill_travel,projection,chuck_radius,chuck_height,edge_web,bottom_web,entry} => {
            for (id,en,de,value) in [
                ("radius","Rim radius","Schneidenradius",*radius),
                ("flat-depth","Flat depth","Flachbohrtiefe",*flat_depth),
                ("spur-radius","Spur radius","Zentrierspitzenradius",*spur_radius),
                ("spur-depth","Spur depth","Zentrierspitzentiefe",*spur_depth),
                ("clearance","Approach clearance","Anfahrabstand",*clearance),
                ("travel","Quill travel","Pinolenhub",*quill_travel),
                ("projection","Bit projection","Bohrerüberstand",*projection),
                ("chuck-radius","Chuck radius","Bohrfutterradius",*chuck_radius),
                ("chuck-height","Chuck height","Bohrfutterhöhe",*chuck_height),
                ("edge-web","Edge web","Randsteg",*edge_web),
                ("bottom-web","Bottom web","Grundsteg",*bottom_web),
                ("entry-x","Entry X","Eintritt X",entry[0]),
                ("entry-y","Entry Y","Eintritt Y",entry[1]),
                ("entry-z","Entry Z","Eintritt Z",entry[2]),
            ] {
                push_field(&mut fields,format!("process3d-play-inspector.step.forstner-{id}"),if labels.is_de(){de}else{en},value);
            }
        }
        ProcessMeasure::DiamondPowerCrosscut {radius,kerf,exposure,max_depth,station,feed,supports,..} => {
            for (id,en,de,value) in [("radius","Blade Radius","Scheibenradius",*radius),("kerf","Kerf","Schnittfuge",*kerf),("exposure","Blade Exposure","Scheibenüberstand",*exposure),("rating","Depth Rating","Schnitttiefe",*max_depth),("station","Cut Station X","Trennstelle X",*station),("feed-start","Feed Start Y","Vorschubanfang Y",feed[0]),("feed-end","Feed End Y","Vorschubende Y",feed[1])] {push_field(&mut fields,format!("process3d-play-inspector.step.diamond-power-{id}"),if labels.is_de(){de}else{en},value);}
            for i in 0..2 {for j in 0..2 {for k in 0..3 {push_field(&mut fields,format!("process3d-play-inspector.step.diamond-support-{i}-{j}-{k}"),if labels.is_de(){"Auflagenkoordinate"}else{"Support coordinate"},supports[i][j][k]);}}}
        }
        ProcessMeasure::AngleGrinderParting {wheel_radius,kerf,exposure,max_cut_depth,station,feed,clamp_length,clamp_height,clamp_overhang,..} => {
            for (id,en,de,value) in [("radius","Wheel Radius","Scheibenradius",*wheel_radius),("kerf","Kerf","Schnittfuge",*kerf),("exposure","Wheel Exposure","Scheibenüberstand",*exposure),("rating","Depth Rating","Schnitttiefe",*max_cut_depth),("station","Cut Station X","Trennstelle X",*station),("feed-start","Feed Start Y","Vorschubanfang Y",feed[0]),("feed-end","Feed End Y","Vorschubende Y",feed[1]),("clamp-length","Virtual Clamp Length","Virtuelle Spannlänge",*clamp_length),("clamp-height","Virtual Clamp Height","Virtuelle Spannhöhe",*clamp_height),("clamp-overhang","Virtual Clamp Overhang","Virtueller Spannüberstand",*clamp_overhang)] {push_field(&mut fields,format!("process3d-play-inspector.step.grinder-{id}"),if labels.is_de(){de}else{en},value);}
        }
        ProcessMeasure::CircularCrosscut {radius,kerf,exposure,tilt,travel,min_side,shoe_length,shoe_width,shoe_thickness,slot_length,slot_width,min_shoe_bearing,guard_thickness,guard_start_z,guard_half_width,station,motor_size,motor_offset,feed} => {
            push_field(&mut fields,"process3d-play-inspector.step.circular-radius",if labels.is_de(){"Sägeblattradius"}else{"Blade Radius"},*radius);
            push_field(&mut fields,"process3d-play-inspector.step.circular-kerf",if labels.is_de(){"Schnittfuge"}else{"Kerf"},*kerf);
            push_field(&mut fields,"process3d-play-inspector.step.circular-exposure",if labels.is_de(){"Blattüberstand"}else{"Blade Exposure"},*exposure);
            push_field(&mut fields,"process3d-play-inspector.step.circular-tilt",if labels.is_de(){"Neigungswinkel"}else{"Bevel Angle"},*tilt);
            push_field(&mut fields,"process3d-play-inspector.step.circular-travel",if labels.is_de(){"Vorschubweg"}else{"Feed Travel"},*travel);
            push_field(&mut fields,"process3d-play-inspector.step.circular-min-side",if labels.is_de(){"Minimaler Seitenabstand"}else{"Minimum Side"},*min_side);
            push_field(&mut fields,"process3d-play-inspector.step.circular-shoe-length",if labels.is_de(){"Sohlenlänge"}else{"Shoe Length"},*shoe_length);
            push_field(&mut fields,"process3d-play-inspector.step.circular-shoe-width",if labels.is_de(){"Sohlenbreite"}else{"Shoe Width"},*shoe_width);
            push_field(&mut fields,"process3d-play-inspector.step.circular-shoe-thickness",if labels.is_de(){"Sohlendicke"}else{"Shoe Thickness"},*shoe_thickness);
            push_field(&mut fields,"process3d-play-inspector.step.circular-slot-length",if labels.is_de(){"Schlitzlänge"}else{"Slot Length"},*slot_length);
            push_field(&mut fields,"process3d-play-inspector.step.circular-slot-width",if labels.is_de(){"Schlitzbreite"}else{"Slot Width"},*slot_width);
            push_field(&mut fields,"process3d-play-inspector.step.circular-min-shoe-bearing",if labels.is_de(){"Minimale Sohlenauflage"}else{"Minimum Shoe Bearing"},*min_shoe_bearing);
            push_field(&mut fields,"process3d-play-inspector.step.circular-guard-thickness",if labels.is_de(){"Schutzhaubendicke"}else{"Cover Thickness"},*guard_thickness);
            push_field(&mut fields,"process3d-play-inspector.step.circular-guard-start-z",if labels.is_de(){"Schutzhaubenanfangshöhe"}else{"Cover Start Height"},*guard_start_z);
            push_field(&mut fields,"process3d-play-inspector.step.circular-guard-half-width",if labels.is_de(){"Halbe Schutzhaubenbreite"}else{"Cover Half Width"},*guard_half_width);
            push_field(&mut fields,"process3d-play-inspector.step.circular-station",if labels.is_de(){"Trennstelle X"}else{"Cut Station X"},*station);
            for (id,en,de,value) in [("motor-x","Motor Size X","Motorgröße X",motor_size[0]),("motor-y","Motor Size Y","Motorgröße Y",motor_size[1]),("motor-z","Motor Size Z","Motorgröße Z",motor_size[2]),("offset-x","Motor Offset X","Motorversatz X",motor_offset[0]),("offset-y","Motor Offset Y","Motorversatz Y",motor_offset[1]),("offset-z","Motor Offset Z","Motorversatz Z",motor_offset[2]),("feed-start","Feed Start Y","Vorschubanfang Y",feed[0]),("feed-end","Feed End Y","Vorschubende Y",feed[1])] {push_field(&mut fields,format!("process3d-play-inspector.step.circular-{id}"),if labels.is_de(){de}else{en},value);}
        }
        ProcessMeasure::ColdSawCrosscut {blade_radius,kerf,arm_length,spindle_radius,spindle_width,guard_width,guard_height,arm_width,max_width,max_height,min_clamp_length,min_offcut_length,vise_clearance,jaw_thickness,jaw_length,slot_width,slot_clearance,pivot_height,pivot_offset_x,start_angle,end_angle,pivot_size,slot_x,station} => {
            push_field(&mut fields,"process3d-play-inspector.step.cold-blade-radius",if labels.is_de(){"Sägeblattradius"}else{"Blade Radius"},*blade_radius);
            push_field(&mut fields,"process3d-play-inspector.step.cold-kerf",if labels.is_de(){"Schnittfuge"}else{"Kerf"},*kerf);
            push_field(&mut fields,"process3d-play-inspector.step.cold-arm-length",if labels.is_de(){"Armlänge"}else{"Arm Length"},*arm_length);
            push_field(&mut fields,"process3d-play-inspector.step.cold-spindle-radius",if labels.is_de(){"Spindelradius"}else{"Spindle Radius"},*spindle_radius);
            push_field(&mut fields,"process3d-play-inspector.step.cold-spindle-width",if labels.is_de(){"Spindelbreite"}else{"Spindle Width"},*spindle_width);
            push_field(&mut fields,"process3d-play-inspector.step.cold-guard-width",if labels.is_de(){"Schutzbreite"}else{"Guard Width"},*guard_width);
            push_field(&mut fields,"process3d-play-inspector.step.cold-guard-height",if labels.is_de(){"Schutzhöhe"}else{"Guard Height"},*guard_height);
            push_field(&mut fields,"process3d-play-inspector.step.cold-arm-width",if labels.is_de(){"Armbreite"}else{"Arm Width"},*arm_width);
            push_field(&mut fields,"process3d-play-inspector.step.cold-max-width",if labels.is_de(){"Maximale Breite"}else{"Maximum Width"},*max_width);
            push_field(&mut fields,"process3d-play-inspector.step.cold-max-height",if labels.is_de(){"Maximale Höhe"}else{"Maximum Height"},*max_height);
            push_field(&mut fields,"process3d-play-inspector.step.cold-min-clamp-length",if labels.is_de(){"Minimale Spannlänge"}else{"Minimum Clamp Length"},*min_clamp_length);
            push_field(&mut fields,"process3d-play-inspector.step.cold-min-offcut-length",if labels.is_de(){"Minimale Abschnittlänge"}else{"Minimum Offcut Length"},*min_offcut_length);
            push_field(&mut fields,"process3d-play-inspector.step.cold-vise-clearance",if labels.is_de(){"Schraubstockfreiraum"}else{"Vise Clearance"},*vise_clearance);
            push_field(&mut fields,"process3d-play-inspector.step.cold-jaw-thickness",if labels.is_de(){"Backendicke"}else{"Jaw Thickness"},*jaw_thickness);
            push_field(&mut fields,"process3d-play-inspector.step.cold-jaw-length",if labels.is_de(){"Backenlänge"}else{"Jaw Length"},*jaw_length);
            push_field(&mut fields,"process3d-play-inspector.step.cold-slot-width",if labels.is_de(){"Tischnutbreite"}else{"Table Slot Width"},*slot_width);
            push_field(&mut fields,"process3d-play-inspector.step.cold-slot-clearance",if labels.is_de(){"Tischnutfreiraum"}else{"Table Slot Clearance"},*slot_clearance);
            push_field(&mut fields,"process3d-play-inspector.step.cold-pivot-height",if labels.is_de(){"Drehpunkthöhe"}else{"Pivot Height"},*pivot_height);
            push_field(&mut fields,"process3d-play-inspector.step.cold-pivot-offset-x",if labels.is_de(){"Drehpunktversatz X"}else{"Pivot Offset X"},*pivot_offset_x);
            push_field(&mut fields,"process3d-play-inspector.step.cold-start-angle",if labels.is_de(){"Startwinkel"}else{"Start Angle"},*start_angle);
            push_field(&mut fields,"process3d-play-inspector.step.cold-end-angle",if labels.is_de(){"Endwinkel"}else{"End Angle"},*end_angle);
            for (id,label,value) in [("pivot-x",if labels.is_de(){"Drehpunkt X"}else{"Pivot X"},pivot_size[0]),("pivot-y",if labels.is_de(){"Drehpunkt Y"}else{"Pivot Y"},pivot_size[1]),("pivot-z",if labels.is_de(){"Drehpunkt Z"}else{"Pivot Z"},pivot_size[2]),("slot-start",if labels.is_de(){"Nutanfang X"}else{"Slot start X"},slot_x[0]),("slot-end",if labels.is_de(){"Nutende X"}else{"Slot end X"},slot_x[1]),("station",if labels.is_de(){"Trennstelle Y"}else{"Cut station Y"},*station)] {push_field(&mut fields,format!("process3d-play-inspector.step.cold-{id}"),label,value);}
        }
        ProcessMeasure::TableRip {radius,kerf,exposure,maximum_cut_height,fence_capacity,max_travel,minimum_strip,knife_thickness,knife_gap,knife_length,guard_clearance,guard_thickness,fence_thickness,slot_length,slot_width,slot_clearance,knife_height,table_length,table_width,station,fence,feed} => {for (id,en,de,value) in [("radius","Blade Radius","Sägeblattradius",*radius),("kerf","Kerf","Schnittfuge",*kerf),("exposure","Blade Exposure","Blattüberstand",*exposure),("maximumCutHeight","Max Cut Depth","Maximale Schnitttiefe",*maximum_cut_height),("fenceCapacity","Fence Capacity","Anschlagkapazität",*fence_capacity),("maxTravel","Feed Travel","Vorschubweg",*max_travel),("minimumStrip","Minimum Strip","Minimaler Streifen",*minimum_strip),("knifeThickness","Knife Thickness","Spaltkeildicke",*knife_thickness),("knifeGap","Knife Gap","Spaltkeilabstand",*knife_gap),("knifeLength","Knife Length","Spaltkeillänge",*knife_length),("guardClearance","Guard Clearance","Schutzhaubenabstand",*guard_clearance),("guardThickness","Guard Thickness","Schutzhaubendicke",*guard_thickness),("fenceThickness","Fence Thickness","Anschlagdicke",*fence_thickness),("slotLength","Throat Length","Tischöffnungslänge",*slot_length),("slotWidth","Throat Width","Tischöffnungsbreite",*slot_width),("slotClearance","Throat Clearance","Tischöffnungsabstand",*slot_clearance),("knifeHeight","Knife Height","Spaltkeilhöhe",*knife_height),("tableLength","Table Length","Tischlänge",*table_length),("tableWidth","Table Width","Tischbreite",*table_width),("station","Station Y","Schnittstelle Y",*station),("fence","Fence Y","Anschlag Y",*fence),("feedStart","Feed start","Vorschubanfang",feed[0]),("feedEnd","Feed end","Vorschubende",feed[1])] {push_field(&mut fields,format!("process3d-play-inspector.step.rip-{id}"),if labels.is_de(){de}else{en},value);}}
        ProcessMeasure::DiamondWireCrosscut {wire_diameter,wire_span,max_section,guide_offset,return_offset,approach_clearance,exit_clearance,guide_pitch_radius,drive_pitch_radius,guide_width,drive_width,side_clearance,rail_half_width,drive_housing,station} => {
            for (id,en,de,value) in [
                ("diameter","Wire diameter","Seildurchmesser",*wire_diameter),("span","Maximum wire span","Maximale Seilspanne",*wire_span),
                ("section","Maximum section","Maximaler Querschnitt",*max_section),("guide-offset","Guide offset","Führungsabstand",*guide_offset),
                ("return-offset","Return offset","Rücklaufabstand",*return_offset),("approach","Approach clearance","Anfahrabstand",*approach_clearance),
                ("exit","Exit clearance","Austrittsabstand",*exit_clearance),("guide-radius","Guide pitch radius","Führungswirkradius",*guide_pitch_radius),
                ("drive-radius","Drive pitch radius","Antriebswirkradius",*drive_pitch_radius),("guide-width","Guide width","Führungsbreite",*guide_width),
                ("drive-width","Drive width","Antriebsbreite",*drive_width),("side","Side clearance","Seitlicher Freiraum",*side_clearance),
                ("rail","Rail half-width","Halbe Schienenbreite",*rail_half_width),("housing-x","Motor housing X","Motorgehäuse X",drive_housing[0]),
                ("housing-y","Motor housing Y","Motorgehäuse Y",drive_housing[1]),("housing-z","Motor housing Z","Motorgehäuse Z",drive_housing[2]),
                ("station","Cut station X","Trennstelle X",*station),
            ] {push_field(&mut fields,format!("process3d-play-inspector.step.wire-{id}"),if labels.is_de(){de}else{en},value);}
        }
        ProcessMeasure::ChainBarCrosscut {family:_,kerf,bar_length,max_cut_depth,bar_width,nose_radius,upper_clearance,lower_clearance,housing,handle,station,feed} => {
            for (id,en,de,value) in [
                ("kerf","Kerf","Schnittfuge",*kerf),("bar-length","Bar length","Schwertlänge",*bar_length),
                ("depth","Maximum cut depth","Maximale Schnitttiefe",*max_cut_depth),("bar-width","Bar width","Schwertbreite",*bar_width),
                ("nose","Nose radius","Spitzenradius",*nose_radius),("upper","Upper clearance","Oberer Freiraum",*upper_clearance),
                ("lower","Lower clearance","Unterer Freiraum",*lower_clearance),("station","Cut station Y","Trennstelle Y",*station),
                ("feed-start","Feed start X","Vorschubanfang X",feed[0]),("feed-end","Feed end X","Vorschubende X",feed[1]),
                ("housing-x","Housing X","Gehäuse X",housing[0]),("housing-y","Housing Y","Gehäuse Y",housing[1]),("housing-z","Housing Z","Gehäuse Z",housing[2]),
                ("handle-x","Handle X","Griff X",handle[0]),("handle-y","Handle Y","Griff Y",handle[1]),("handle-z","Handle Z","Griff Z",handle[2]),
            ] {push_field(&mut fields,format!("process3d-play-inspector.step.chain-{id}"),if labels.is_de(){de}else{en},value);}
        }
        ProcessMeasure::HorizontalBandCrosscut {kerf,blade_width,throat_depth,max_cut_height,minimum_clamp_length,minimum_offcut_length,approach_clearance,station} => {
            for (id,en,de,value) in [
                ("kerf","Kerf","Schnittfuge",*kerf),("blade-width","Blade width","Bandbreite",*blade_width),
                ("throat","Throat depth","Ausladung",*throat_depth),("height","Maximum cut height","Maximale Schnitthöhe",*max_cut_height),
                ("clamp","Minimum clamp length","Minimale Spannlänge",*minimum_clamp_length),("offcut","Minimum offcut","Minimaler Abschnitt",*minimum_offcut_length),
                ("clearance","Approach clearance","Anfahrabstand",*approach_clearance),("station","Cut station X","Trennstelle X",*station),
            ] {push_field(&mut fields,format!("process3d-play-inspector.step.horizontal-band-{id}"),if labels.is_de(){de}else{en},value);}
        }
        ProcessMeasure::PlungeGroove {radius,kerf,depth,min_web,travel,start,end} => {
            push_field(&mut fields,"process3d-play-inspector.step.groove-radius",labels.field_radius.as_str(),radius);
            push_field(&mut fields,"process3d-play-inspector.step.groove-kerf",if labels.is_de() {"Schnittbreite"} else {"Kerf"},kerf);
            push_field(&mut fields,"process3d-play-inspector.step.groove-depth",labels.field_depth.as_str(),depth);
            push_field(&mut fields,"process3d-play-inspector.step.groove-web",if labels.is_de() {"Restwandstärke"} else {"Remaining web"},min_web);
            push_field(&mut fields,"process3d-play-inspector.step.groove-travel",if labels.is_de() {"Fahrweg"} else {"Travel"},travel);
            for (id,label,value) in [("start-x","Start X",start[0]),("start-y","Start Y",start[1]),("start-z","Start Z",start[2]),("end-x",if labels.is_de() {"Ende X"} else {"End X"},end[0]),("end-y",if labels.is_de() {"Ende Y"} else {"End Y"},end[1]),("end-z",if labels.is_de() {"Ende Z"} else {"End Z"},end[2])] {push_field(&mut fields,format!("process3d-play-inspector.step.groove-{id}"),label,value);}
        }
        ProcessMeasure::DadoCut {radius,width,exposure,remaining_web,..} => {
            push_field(&mut fields,"process3d-play-inspector.step.dado-radius",labels.field_radius.as_str(),radius);
            push_field(&mut fields,"process3d-play-inspector.step.dado-width",labels.field_width.as_str(),width);
            push_field(&mut fields,"process3d-play-inspector.step.dado-depth",labels.field_depth.as_str(),exposure);
            push_field(&mut fields,"process3d-play-inspector.step.dado-web",if labels.is_de() {"Restwandstärke"} else {"Remaining web"},remaining_web);
        }
        ProcessMeasure::MoveMember { offset } => {
            for (axis, distance) in ["X", "Y", "Z"].into_iter().zip(offset) {
                push_field(&mut fields, &format!("process3d-play-inspector.step.move-{axis}"), axis, distance);
            }
        }
        ProcessMeasure::TwistDrill { radius,point_angle,fluted_depth,stroke,bore_depth,through,.. } => {
            push_field(&mut fields,"process3d-play-inspector.step.drill-radius",labels.field_radius.as_str(),radius);
            push_field(&mut fields,"process3d-play-inspector.step.drill-angle",labels.field_angle.as_str(),point_angle.to_degrees());
            push_field(&mut fields,"process3d-play-inspector.step.drill-flute",if labels.is_de(){"Nutzbare Spannutlänge"}else{"Usable flute depth"},fluted_depth);
            push_field(&mut fields,"process3d-play-inspector.step.drill-stroke",if labels.is_de(){"Spindelhub"}else{"Spindle stroke"},stroke);
            if !through { push_field(&mut fields,"process3d-play-inspector.step.drill-depth",labels.field_depth.as_str(),bore_depth); }
        }
        ProcessMeasure::BlindRivet { lower_input, shank_radius, body_length, mandrel_radius, min_grip, max_grip, .. } => {
            push_field(&mut fields, "process3d-play-inspector.step.rivet-lower", if labels.is_de() { "Unteres Blech" } else { "Lower sheet" }, lower_input);
            for (id, en, de, value) in [("shank-radius", "Shank radius", "Schaftradius", shank_radius),
                ("mandrel-radius", "Mandrel radius", "Dornradius", mandrel_radius),
                ("body-length", "Body length", "Nietlänge", body_length),
                ("minimum-grip", "Minimum grip", "Mindestklemmlänge", min_grip),
                ("maximum-grip", "Maximum grip", "Maximale Klemmlänge", max_grip)] {
                push_field(&mut fields, format!("process3d-play-inspector.step.rivet-{id}"), if labels.is_de() { de } else { en }, value);
            }
        }
        ProcessMeasure::SpotWeld { lower_input, electrode_radius, nugget_radius, max_stack, throat_reach, .. } => {
            push_field(&mut fields, "process3d-play-inspector.step.weld-lower", if labels.is_de() { "Unteres Blech" } else { "Lower sheet" }, lower_input);
            for (id, en, de, value) in [("electrode-radius", "Electrode radius", "Elektrodenradius", electrode_radius),
                ("nugget-radius", "Nugget radius", "Schweißlinsenradius", nugget_radius), ("stack", "Maximum stack", "Maximale Paketdicke", max_stack),
                ("throat-reach", "Throat reach", "Ausladung", throat_reach)] {
                push_field(&mut fields, format!("process3d-play-inspector.step.weld-{id}"), if labels.is_de() { de } else { en }, value);
            }
        }
        ProcessMeasure::ThroughProfile { process,edge_start,kerf,nozzle_diameter,standoff,max_standoff,max_thickness,max_length,path,pose } => {
            let process_label=match (process,labels.is_de()) { (semio_s_artifact_process_process3d_model::snapshot::ProfileProcess::Plasma,_)=>"Plasma",(semio_s_artifact_process_process3d_model::snapshot::ProfileProcess::FiberLaser,true)=>"Faserlaser",(semio_s_artifact_process_process3d_model::snapshot::ProfileProcess::FiberLaser,false)=>"Fiber laser",(semio_s_artifact_process_process3d_model::snapshot::ProfileProcess::OxyFuel,true)=>"Brennschneiden",(semio_s_artifact_process_process3d_model::snapshot::ProfileProcess::OxyFuel,false)=>"Oxy-fuel",(semio_s_artifact_process_process3d_model::snapshot::ProfileProcess::AbrasiveWaterjet,true)=>"Abrasivwasserstrahl",(semio_s_artifact_process_process3d_model::snapshot::ProfileProcess::AbrasiveWaterjet,false)=>"Abrasive waterjet" };
            push_field(&mut fields,"process3d-play-inspector.step.profile-process",labels.profile_process.as_str(),process_label);
            push_field(&mut fields,"process3d-play-inspector.step.profile-edge",labels.profile_edge_start.as_str(),if *edge_start { if labels.is_de(){"Ja"}else{"Yes"} } else if labels.is_de(){"Nein"}else{"No"});
            for (id,en,de,value) in [("kerf","Kerf","Schnittfuge",kerf),("nozzle","Nozzle diameter","Düsendurchmesser",nozzle_diameter),("standoff","Standoff","Düsenabstand",standoff),("max-standoff","Maximum standoff","Maximaler Düsenabstand",max_standoff),("max-thickness","Maximum thickness","Maximale Dicke",max_thickness),("max-length","Maximum pass length","Maximale Schnittlänge",max_length)] {push_field(&mut fields,format!("process3d-play-inspector.step.{id}"),if labels.is_de(){de}else{en},value);}
            for (index,point) in path.iter().enumerate(){push_field(&mut fields,format!("process3d-play-inspector.step.profile-point-{index}"),if labels.is_de(){"Schnittpunkt"}else{"Cut point"},format!("[{}, {}, {}]",pose.position[0]+point[0],pose.position[1]+point[1],pose.position[2]));}
        }
        ProcessMeasure::AnnularDrill { outer_radius, wall_thickness, stroke_depth, required_material, pose } => {
            push_field(&mut fields,"process3d-play-inspector.step.outer-radius",labels.field_radius.as_str(),outer_radius);
            push_field(&mut fields,"process3d-play-inspector.step.annular-wall",labels.annular_wall.as_str(),wall_thickness);
            push_field(&mut fields,"process3d-play-inspector.step.annular-stroke",labels.annular_stroke.as_str(),stroke_depth);
            let material = match (required_material,labels.is_de()) { (semio_s_artifact_process_process3d_model::snapshot::StockMaterial::Concrete,true)=>"Beton",(semio_s_artifact_process_process3d_model::snapshot::StockMaterial::Concrete,false)=>"Concrete",(semio_s_artifact_process_process3d_model::snapshot::StockMaterial::MildSteel,true)=>"Baustahl",(semio_s_artifact_process_process3d_model::snapshot::StockMaterial::MildSteel,false)=>"Mild steel",_=>required_material.key() };
            push_field(&mut fields,"process3d-play-inspector.step.annular-material",labels.annular_material.as_str(),material);
            for (id,label,value) in [("x",labels.field_pos_x.as_str(),pose.position[0]),("y",labels.field_pos_y.as_str(),pose.position[1]),("z",labels.field_pos_z.as_str(),pose.position[2])] { push_field(&mut fields,format!("process3d-play-inspector.step.{id}"),label,value); }
        }
        ProcessMeasure::BandSawCurve { kerf, blade_width, minimum_radius, throat_depth, max_cut_height, path, pose } => {
            for (id,en,de,value) in [("kerf","Kerf","Schnittfuge",kerf),("blade-width","Blade width","Blattbreite",blade_width),("minimum-radius","Minimum radius","Mindestradius",minimum_radius),("throat-depth","Throat depth","Ausladung",throat_depth),("max-cut-height","Maximum cutting height","Maximale Schnitthöhe",max_cut_height)] { push_field(&mut fields, &format!("process3d-play-inspector.step.{id}"), if labels.is_de(){de}else{en}, value.to_string()); }
            for (index,point) in path.iter().enumerate() { push_field(&mut fields, &format!("process3d-play-inspector.step.band-point-{index}"), if labels.is_de(){"Konturpunkt"}else{"Contour point"}, format!("[{}, {}, {}]",pose.position[0]+point[0],pose.position[1]+point[1],pose.position[2])); }
        }
        ProcessMeasure::AirBend { die_opening, bend_length, max_stroke, bend_radius, bend_angle, max_thickness, table_length, pose } => {
            push_editable(&mut fields, "process3d-play-inspector.step.die-opening", labels.die_opening.as_str(), die_opening, "dieOpening", InputKind::Number);
            push_editable(&mut fields, "process3d-play-inspector.step.bend-length", labels.bend_length.as_str(), bend_length, "bendLength", InputKind::Number);
            push_editable(&mut fields, "process3d-play-inspector.step.max-stroke", labels.max_stroke.as_str(), max_stroke, "maxStroke", InputKind::Number);
            push_editable(&mut fields, "process3d-play-inspector.step.bend-radius", labels.bend_radius.as_str(), bend_radius, "bendRadius", InputKind::Number);
            push_editable(&mut fields, "process3d-play-inspector.step.bend-angle", labels.bend_angle.as_str(), bend_angle, "bendAngle", InputKind::Number);
            push_editable(&mut fields, "process3d-play-inspector.step.bend-rating", labels.shear_rating.as_str(), max_thickness, "maxThickness", InputKind::Number);
            push_editable(&mut fields, "process3d-play-inspector.step.table-length", labels.table_length.as_str(), table_length, "tableLength", InputKind::Number);
            push_pose_fields(&mut fields, "process3d-play-inspector.step.pose", pose, labels);
        }
        ProcessMeasure::ShearSheet { gap, length, max_thickness, rake, pose } => {
            push_editable(&mut fields, "process3d-play-inspector.step.shear-gap", labels.shear_gap.as_str(), gap, "gap", InputKind::Number);
            push_editable(&mut fields, "process3d-play-inspector.step.blade-length", labels.blade_length.as_str(), length, "length", InputKind::Number);
            push_editable(&mut fields, "process3d-play-inspector.step.shear-rating", labels.shear_rating.as_str(), max_thickness, "maxThickness", InputKind::Number);
            push_editable(&mut fields, "process3d-play-inspector.step.blade-rake", labels.blade_rake.as_str(), rake, "rake", InputKind::Number);
            push_pose_fields(&mut fields, "process3d-play-inspector.step.pose", pose, labels);
        }
        ProcessMeasure::VibrateConcrete { needle_radius, needle_length, immersion_depth, action_radius, duration_seconds, pose } => {
            push_editable(&mut fields, "process3d-play-inspector.step.needle-radius", labels.needle_radius.as_str(), needle_radius, "needleRadius", InputKind::Number);
            push_editable(&mut fields, "process3d-play-inspector.step.needle-length", labels.needle_length.as_str(), needle_length, "needleLength", InputKind::Number);
            push_editable(&mut fields, "process3d-play-inspector.step.immersion-depth", labels.immersion_depth.as_str(), immersion_depth, "immersionDepth", InputKind::Number);
            push_editable(&mut fields, "process3d-play-inspector.step.action-radius", labels.action_radius.as_str(), action_radius, "actionRadius", InputKind::Number);
            push_editable(&mut fields, "process3d-play-inspector.step.duration", labels.duration_field.as_str(), duration_seconds, "durationSeconds", InputKind::Number);
            push_pose_fields(&mut fields, "process3d-play-inspector.step.pose", pose, labels);
        }
        ProcessMeasure::ToolChange { tool_index, probe_radius, flange_offset, change_seconds, reach, pose } => {
            push_editable(&mut fields, "process3d-play-inspector.step.rack-tool", labels.rack_tool.as_str(), tool_index, "toolIndex", InputKind::Number);
            push_editable(&mut fields, "process3d-play-inspector.step.probe-radius", labels.probe_radius.as_str(), probe_radius, "probeRadius", InputKind::Number);
            push_editable(&mut fields, "process3d-play-inspector.step.flange-offset", labels.flange_offset.as_str(), flange_offset, "flangeOffset", InputKind::Number);
            push_editable(&mut fields, "process3d-play-inspector.step.change-time", labels.duration_field.as_str(), change_seconds, "changeSeconds", InputKind::Number);
            push_editable(&mut fields, "process3d-play-inspector.step.reach", labels.reach.as_str(), reach, "reach", InputKind::Number);
            push_pose_fields(&mut fields, "process3d-play-inspector.step.pose", pose, labels);
        }
        ProcessMeasure::CuringCompoundSpray {width,length,film,delay,standoff,flow,speed,datum,surface_ready,..} => {for (id,en,de,value) in [("width","Spray width","Sprühbreite",*width),("length","Pass length","Bahnlänge",*length),("film","Wet film","Nassfilm",*film),("delay","Delay seconds","Verzögerung Sekunden",*delay),("standoff","Standoff","Abstand",*standoff),("flow","Volume flow m³/s","Volumenstrom m³/s",*flow),("speed","Speed m/s","Geschwindigkeit m/s",*speed),("x","Datum X","Bezug X",datum[0]),("y","Datum Y","Bezug Y",datum[1]),("z","Datum Z","Bezug Z",datum[2]),("ready","Surface ready (1=yes)","Oberfläche bereit (1=ja)",if *surface_ready {1.0}else{0.0})] {push_field(&mut fields,format!("process3d-play-inspector.step.spray-{id}"),if labels.is_de(){de}else{en},value);}}
        ProcessMeasure::FloorSawCrosscut {radius,kerf,max_depth,exposure,feed_travel,datum,..} => {for (id,en,de,value) in [("radius","Disc radius","Scheibenradius",*radius),("kerf","Kerf","Schnittbreite",*kerf),("depth","Maximum depth","Maximale Tiefe",*max_depth),("exposure","Blade exposure","Blattüberstand",*exposure),("travel","Travel","Verfahrweg",*feed_travel),("x","Datum X","Bezug X",datum[0]),("y","Datum Y","Bezug Y",datum[1]),("z","Datum Z","Bezug Z",datum[2])] {push_field(&mut fields,format!("process3d-play-inspector.step.floor-saw-{id}"),if labels.is_de(){de}else{en},value);}}
        ProcessMeasure::CncRouterSlotRoute {width,length,depth,flute_length,stroke,feed_travel,datum,bed_min,bed_max,cup_one,cup_two,cup_three,vacuum_confirmed,..} => {
            for (id,en,de,value) in [
                ("width","Slot width","Nutbreite",*width),("length","Slot length","Nutlänge",*length),("depth","Slot depth","Nuttiefe",*depth),
                ("flute","Flute length","Schneidenlänge",*flute_length),("stroke","Plunge stroke","Tauchhub",*stroke),("travel","Feed travel","Vorschubweg",*feed_travel),
                ("datum-x","Datum X","Bezug X",datum[0]),("datum-y","Datum Y","Bezug Y",datum[1]),("datum-z","Datum Z","Bezug Z",datum[2]),
                ("bed-min-x","Bed minimum X","Tischminimum X",bed_min[0]),("bed-min-y","Bed minimum Y","Tischminimum Y",bed_min[1]),("bed-min-z","Bed minimum Z","Tischminimum Z",bed_min[2]),
                ("bed-max-x","Bed maximum X","Tischmaximum X",bed_max[0]),("bed-max-y","Bed maximum Y","Tischmaximum Y",bed_max[1]),("bed-max-z","Bed maximum Z","Tischmaximum Z",bed_max[2]),
                ("cup-one-x","Cup 1 X","Sauger 1 X",cup_one[0]),("cup-one-y","Cup 1 Y","Sauger 1 Y",cup_one[1]),
                ("cup-two-x","Cup 2 X","Sauger 2 X",cup_two[0]),("cup-two-y","Cup 2 Y","Sauger 2 Y",cup_two[1]),
                ("cup-three-x","Cup 3 X","Sauger 3 X",cup_three[0]),("cup-three-y","Cup 3 Y","Sauger 3 Y",cup_three[1])
            ] {push_field(&mut fields,format!("process3d-play-inspector.step.cnc-slot-{id}"),if labels.is_de(){de}else{en},value);}
            push_field(&mut fields,"process3d-play-inspector.step.cnc-slot-vacuum",if labels.is_de(){"Vakuum bestätigt"}else{"Vacuum confirmed"},if *vacuum_confirmed {if labels.is_de(){"Ja"}else{"Yes"}}else if labels.is_de(){"Nein"}else{"No"});
        }
        ProcessMeasure::RotaryHammerAnchorBore {radius,depth,tip_length,max_drill_depth,usable_bit_length,stop_depth,datum,table_min,table_max,clamp_min,clamp_max,dust_extraction_confirmed,..} => {
            for (id,en,de,value) in [
                ("radius","Bit radius","Bohrerradius",*radius),("depth","Bore depth","Bohrtiefe",*depth),("tip","Tip length","Spitzenlänge",*tip_length),("limit","Maximum drill depth","Maximale Bohrtiefe",*max_drill_depth),("bit","Usable bit length","Nutzbare Bohrerlänge",*usable_bit_length),("stop","Depth stop","Tiefenanschlag",*stop_depth),
                ("datum-x","Datum X","Bezug X",datum[0]),("datum-y","Datum Y","Bezug Y",datum[1]),("datum-z","Datum Z","Bezug Z",datum[2]),
                ("table-min-x","Table minimum X","Tischminimum X",table_min[0]),("table-min-y","Table minimum Y","Tischminimum Y",table_min[1]),("table-min-z","Table minimum Z","Tischminimum Z",table_min[2]),
                ("table-max-x","Table maximum X","Tischmaximum X",table_max[0]),("table-max-y","Table maximum Y","Tischmaximum Y",table_max[1]),("table-max-z","Table maximum Z","Tischmaximum Z",table_max[2]),
                ("clamp-min-x","Clamp minimum X","Spannminimum X",clamp_min[0]),("clamp-min-y","Clamp minimum Y","Spannminimum Y",clamp_min[1]),("clamp-min-z","Clamp minimum Z","Spannminimum Z",clamp_min[2]),
                ("clamp-max-x","Clamp maximum X","Spannmaximum X",clamp_max[0]),("clamp-max-y","Clamp maximum Y","Spannmaximum Y",clamp_max[1]),("clamp-max-z","Clamp maximum Z","Spannmaximum Z",clamp_max[2])
            ] {push_field(&mut fields,format!("process3d-play-inspector.step.rotary-hammer-{id}"),if labels.is_de(){de}else{en},value);}
            push_field(&mut fields,"process3d-play-inspector.step.rotary-hammer-extraction",if labels.is_de(){"Absaugung bestätigt"}else{"Extraction confirmed"},if *dust_extraction_confirmed {if labels.is_de(){"Ja"}else{"Yes"}}else if labels.is_de(){"Nein"}else{"No"});
        }
        ProcessMeasure::WetCure { duration_seconds, blanket_width, blanket_depth, pose } => {
            push_editable(&mut fields, "process3d-play-inspector.step.duration", labels.duration_field.as_str(), duration_seconds, "durationSeconds", InputKind::Number);
            push_editable(&mut fields, "process3d-play-inspector.step.blanket-width", labels.field_width.as_str(), blanket_width, "blanketWidth", InputKind::Number);
            push_editable(&mut fields, "process3d-play-inspector.step.blanket-depth", labels.field_depth.as_str(), blanket_depth, "blanketDepth", InputKind::Number);
            push_pose_fields(&mut fields, "process3d-play-inspector.step.pose", pose, labels);
        }
    }
    if index > 0 {
        fields.push(move_field("process3d-play-inspector.step.move-earlier", labels.move_earlier.as_str(), index - 1));
    }
    if index + 1 < total {
        fields.push(move_field("process3d-play-inspector.step.move-later", labels.move_later.as_str(), index + 1));
    }
    PanelTreeBuilder::new("process3d-play-inspector")?
        .window_section(windows, "process3d-play-inspector.step", Some(ui_label(labels.step_control.as_str())?), true, &fields, |field| field_control_row(field, &step.id))?
        .build()
}

/// 🏷️ The origin's machine and capability as localized labels, falling back to the raw ids once the workshop no longer holds them.
fn origin_labels(origin: &semio_s_artifact_process_process3d_model::snapshot::StepOrigin, found: Option<(&WorkshopMachine, &Capability)>, labels: &Process3dLabels) -> (String, String) {
    match found {
        Some((machine, capability)) => (machine.label.resolve(labels.locale()).to_owned(), capability.label.resolve(labels.locale()).to_owned()),
        None => (origin.machine_id.clone(), origin.capability_id.clone()),
    }
}

/// 🛠️ Label, icon and every capability of the selected workshop machine, one subsection per capability: its parameters as unit-aware bounded numbers with range hints and live range diagnostics, then its rule checklist against the current stock.
fn render_machine(snapshot: &Process3dSnapshot, machine: &WorkshopMachine, labels: &Process3dLabels, windows: &TreeWindows<'_>) -> UiAssemblyResult<BuiltNode> {
    let target = format!("machine:{}", machine.id);
    let mut summary = Vec::new();
    push_field(&mut summary, "process3d-play-inspector.machine.id", labels.id_field.as_str(), &machine.id);
    push_editable(&mut summary, "process3d-play-inspector.machine.label", labels.label_field.as_str(), machine.label.resolve(labels.locale()), "label", InputKind::Text);
    push_field(&mut summary, "process3d-play-inspector.machine.icon", labels.icon_field.as_str(), &machine.icon_id);
    let mut builder = PanelTreeBuilder::new("process3d-play-inspector")?
        .window_section(windows, "process3d-play-inspector.machine", Some(ui_label(labels.machine_field.as_str())?), true, &summary, |field| field_control_row(field, &target))?;
    let stock = validation_context_for_stock(&snapshot.stock_payload);
    for capability in &machine.capabilities {
        let section_id = format!("process3d-play-inspector.capability.{}", capability.id);
        let fields = capability_fields(capability, stock.as_ref(), labels);
        builder = builder.window_section(windows, &section_id, Some(ui_label(capability.label.resolve(labels.locale()))?), false, &fields, |field| field_control_row(field, &target))?;
    }
    builder.build()
}

fn parameter_spec(parameter: &CapabilityParameter) -> NumberSpec {
    NumberSpec { min: parameter.min, max: parameter.max, step: parameter.step, factor: display_factor(parameter.unit), precision: display_precision(parameter.unit) }
}

/// 🔧️ A capability's parameters, then its live range diagnostics and its rule checklist, as inspector rows.
fn capability_fields(capability: &Capability, stock: Option<&ValidationContext>, labels: &Process3dLabels) -> Vec<Field> {
    let mut fields = Vec::new();
    for parameter in &capability.parameters {
        let name = format!("{}.{}", capability.id, parameter.id);
        let label = match unit_suffix(parameter.unit, labels) {
            Some(suffix) => format!("{} ({suffix})", parameter.label.resolve(labels.locale())),
            None => parameter.label.resolve(labels.locale()).to_owned(),
        };
        push_bounded(&mut fields, format!("process3d-play-inspector.capability.{name}"), &label, parameter.value, name, parameter_spec(parameter), format!("{}: {}", labels.range_field.as_str(), range_text(parameter, labels)));
    }
    for line in range_lines(capability, labels) {
        push_field(&mut fields, format!("process3d-play-inspector.capability.{}.range.{}", capability.id, line.rule_id), &line.text, "");
    }
    let preview = assess(capability, stock);
    push_assessment(&mut fields, &format!("process3d-play-inspector.capability.{}", capability.id), capability, &preview, &preview.measure, preview.duration_seconds, labels);
    fields
}
//#endregion 🔖️Sections

//#region 🔖️Render
/// 🔍️ Resolves `selected_ids.first()` against `snapshot` (stock, then a workshop machine's
/// `"machine:{id}"`, then a step) and renders that selection's real fields; an empty or
/// unresolvable selection renders the empty state.
pub fn render(snapshot: &Process3dSnapshot, selected_ids: &[String], cursor: Option<usize>, labels: &Process3dLabels, windows: &TreeWindows<'_>) -> UiAssemblyResult<BuiltNode> {
    let Some(selected_id) = selected_ids.first() else {
        return empty_state(labels, windows);
    };
    if semio_s_artifact_process_process3d_kit::piece_actions::is_piece(snapshot, semio_s_artifact_process_process3d_kit::piece_actions::target_object(selected_id)) {
        let selected_piece = semio_s_artifact_process_process3d_kit::piece_actions::target_object(selected_id);
        let scene = semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot(snapshot);
        let curing = semio_s_artifact_process_process3d_inferences::ProcessPreviewReplay::shared(|replay| replay.pieces(&scene, cursor).ok().and_then(|pieces| pieces.into_iter().find(|piece| piece.id == selected_piece).and_then(|piece| piece.curing).map(|state| state.moist_seconds)));
        return render_stock(snapshot, selected_piece, curing, labels, windows);
    }
    if let Some(machine_id) = selected_id.strip_prefix("machine:") {
        if let Some(machine) = snapshot.workshop.machines.iter().find(|machine| machine.id == machine_id) {
            return render_machine(snapshot, machine, labels, windows);
        }
    }
    let owner = semio_s_artifact_process_process3d_kit::piece_actions::step_of_target(snapshot, selected_id).map(|step| step.id.as_str());
    if let Some((index, step)) = snapshot.step_payloads.iter().enumerate().find(|(_, step)| Some(step.id.as_str()) == owner) {
        return render_step(snapshot, step, index, snapshot.step_payloads.len(), labels, windows);
    }
    empty_state(labels, windows)
}
//#endregion 🔖️Render

//#region 🧪️Tests
//#endregion 🧪️Tests
