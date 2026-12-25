//! 🎛️ BIM window chrome: the status line of every window and the measures that set its view parameters (the plan's and the section's view, the world's projection, storey isolation
//! and section plane). Both are keyed by the window instance the view addresses, read that window's own config, and dispatch `setView`.

use crate::editor::bim::gestures::snap::SnapKind;
use crate::editor::bim::tool_options::{self, ToolGroup};
use semio_s_artifact_bim_model_tests::editor::bim::config::BimConfig;
use semio_s_artifact_bim_model_kit::editor::bim::utilities;
use semio_s_artifact_bim_model_authored::editor::bim::entities::field_codecs::ordered_storeys;
use semio_s_artifact_bim_model_entities::editor::bim::entities::{storey_of_row, ENTITIES};
use semio_s_artifact_bim_model_kit::editor::bim::kit::{bim_window_action, Shown};
use semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::{plan, section, sheet, world};
use semio_s_artifact_bim_model_tests::editor::bim::terminology::{bim_labels, BimLabels};
use semio_s_artifact_bim_model_components::standards::v1::subsets::any::schema::inferences::diagnostics::SeverityCounts;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
use semio_plugin::ConfigView;
use semio_plugin::DslValue;
use semio_plugin::MeasureSelectItem;
use semio_plugin::ViewModel;
use semio_plugin::WindowEngagement;
use semio_plugin::WindowEngagementInput;
use semio_plugin::WindowEngagementStatus;
use semio_plugin::WindowMeasure;
use std::collections::HashMap;

#[path = "🪜️prompts/🦀️.rs"]
pub mod prompts;

/// 🪟️ The kind of the window instance a view addresses.
pub fn addressed_kind(view_state: &ViewModel) -> Option<&str> {
    let id = view_state.window_id.as_deref()?;
    view_state.window_instances.iter().find(|window| window.id == id).map(|window| window.window_kind_id.as_str())
}

//#region 🔖️Status
fn count_on(snapshot: &ModelSnapshot, storey: &str) -> usize {
    ENTITIES.iter().filter(|row| !row.library && !matches!(row.kind, "site" | "building" | "storey" | "grid" | "view" | "curtain-panel-override")).map(|row| (row.ids)(snapshot).iter().filter(|id| storey_of_row(snapshot, row, id).as_deref() == Some(storey)).count()).sum()
}

/// 🧾️ What the status line reads beside the model: the storey of a plan, the numbers of selected and hidden elements, the step of the armed gesture, the selected library entries and the
/// stored tool options.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Facts {
    pub plan_storey: Option<String>,
    pub selected: usize,
    pub hidden: usize,
    pub stage: u8,
    /// ⏳️ How far the checks are, in percent, while they are not current.
    pub checking: Option<u8>,
    pub library: Vec<String>,
    pub options: Vec<(String, String)>,
    /// 👪️ The name of the group whose members are being edited.
    pub group: Option<String>,
}

/// 🧾️ The facts of the addressed window that its own config and the app config hold; the caller adds the selection, the step and the library.
pub fn facts(snapshot: &ModelSnapshot, cfg: &ConfigView<'_, BimConfig>, view_state: &ViewModel) -> Facts {
    let count = |hidden: &[String], isolated: &[String]| Shown::of(snapshot, hidden, isolated).hidden_count();
    let hidden = match addressed_kind(view_state) {
        Some(plan::WINDOW_KIND_ID) => {
            let config = plan::config::current(cfg);
            count(&config.hidden_elements, &config.isolated_elements)
        }
        Some(section::WINDOW_KIND_ID) => {
            let config = section::config::current(cfg);
            count(&config.hidden_elements, &config.isolated_elements)
        }
        Some(world::WINDOW_KIND_ID) => {
            let config = world::config::current(cfg);
            count(&config.hidden_elements, &config.isolated_elements)
        }
        _ => 0,
    };
    Facts { plan_storey: plan_storey(snapshot, cfg, view_state), hidden, options: cfg.snapshot.entries(), group: snapshot.groups.get(&cfg.snapshot.entered_group).map(|group| group.name.clone()), ..Facts::default() }
}

/// 🪛️ The armed tool of the addressed window: its row, when the window is one the tool works in.
fn armed(view_state: &ViewModel) -> Option<&'static utilities::UtilityRow> {
    let id = utilities::active(view_state);
    let kind = addressed_kind(view_state)?;
    utilities::draws(id).then(|| utilities::UTILITIES.iter().find(|row| row.id == id && row.windows.contains(&kind))).flatten()
}

/// 🪜️ The line that says which tool is armed, its shortcut and what to do next.
pub fn tool_step(labels: &BimLabels, row: &utilities::UtilityRow, stage: u8) -> String {
    let name = (row.label)(labels).as_str().to_string();
    let name = row.keys.map_or_else(|| name.clone(), |keys| format!("{name} ({})", prompts::shortcut(keys)));
    let mut parts = vec![name];
    parts.extend(prompts::step_of(row.id, stage).map(|step| (step.prompt)(labels).to_string()));
    parts.extend(prompts::keys_of(row.id, stage).into_iter().map(|key| key(labels).to_string()));
    parts.join(" · ")
}

fn family_label(labels: &BimLabels, family: tool_options::Family) -> &str {
    use tool_options::Family;
    match family {
        Family::Wall => labels.kind_wall_type.as_str(),
        Family::CurtainWall => labels.kind_curtain_wall_type.as_str(),
        Family::Column => labels.kind_column_type.as_str(),
        Family::Beam => labels.kind_beam_type.as_str(),
        Family::Slab => labels.kind_slab_type.as_str(),
        Family::Ceiling => labels.kind_ceiling_type.as_str(),
        Family::Roof => labels.kind_roof_type.as_str(),
        Family::Window => labels.kind_window_type.as_str(),
        Family::Door => labels.kind_door_type.as_str(),
        Family::Component => labels.kind_family.as_str(),
    }
}

/// 🧱️ The line that names the type the armed tool draws with, or says that the library has none.
pub fn type_in_use(snapshot: &ModelSnapshot, labels: &BimLabels, group: ToolGroup, facts: &Facts) -> String {
    let kind = family_label(labels, group.family);
    tool_options::in_use(&group.family.types(snapshot), &facts.options, group, &facts.library).map_or_else(|| BimLabels::named(if matches!(group.family, tool_options::Family::Component) { labels.option_create_type } else { labels.option_no_type }, kind), |(_, name)| format!("{kind}: {name}"))
}

/// 📟️ The status line of the addressed window: the storey it shows (or all), how many elements that is, how many are selected and how many are hidden.
pub fn status(snapshot: &ModelSnapshot, view_state: &ViewModel, plan_storey: Option<&str>, selected: usize, hidden: usize) -> String {
    let labels = bim_labels(view_state);
    let mut parts = Vec::new();
    match plan_storey.and_then(|storey| snapshot.storeys.get(storey).map(|row| (storey, row))) {
        Some((storey, row)) => {
            parts.push(BimLabels::named(labels.status_storey, &row.name));
            parts.push(BimLabels::counted(labels.status_elements, count_on(snapshot, storey)));
        }
        None => parts.push(labels.status_all_storeys.as_str().to_string()),
    }
    parts.push(BimLabels::counted(labels.status_selected, selected));
    if hidden > 0 {
        parts.push(BimLabels::counted(labels.status_hidden, hidden));
    }
    parts.join(" · ")
}

/// 🚨️ The problems line of the status: the findings of the diagnostics by severity, or that there are none. The same line in every window, so the author sees the health of the model wherever they work.
pub fn problems(labels: &BimLabels, counts: &SeverityCounts) -> String {
    if counts.total() == 0 {
        return labels.status_no_problems.as_str().to_string();
    }
    [(counts.error, labels.status_errors), (counts.warning, labels.status_warnings), (counts.info, labels.status_notes)].into_iter().filter(|(count, _)| *count > 0).map(|(count, label)| BimLabels::counted(label, count as usize)).collect::<Vec<_>>().join(" · ")
}

/// ⌨️ The entry field of a window: the keyboard twin of the pointer. Typing keeps the line (window transient and presence), Enter gives it to the armed utility as a click, Escape cancels
/// the gesture and empties the field. The host holds the line while it is typed, so the field publishes no value of its own. The placeholder says what the current step takes.
pub fn entry(window: &str, placeholder: &str) -> WindowEngagementInput {
    WindowEngagementInput {
        id: Some(format!("{window}.entry")),
        value: None,
        placeholder: Some(placeholder.to_string()),
        disabled: None,
        on_change: Some(bim_window_action("engagementInput", None)),
        on_submit: Some(bim_window_action("engagementSubmit", None)),
        on_repeat_last: None,
        on_abort: Some(bim_window_action("canvasEscape", None)),
    }
}

/// 📟️ The engagement of the addressed window: the armed tool with its next step and type, the status line, the problems line (`found` is `None` while the checks are not current yet, and the line then says so, never an old count) and, for every window that has gestures, the entry field.
pub fn engagements<'a>(snapshot: &ModelSnapshot, view_state: &ViewModel, facts: &Facts, found: impl Into<Option<&'a SeverityCounts>>) -> HashMap<String, WindowEngagement> {
    let Some(window) = view_state.window_id.clone() else { return HashMap::new() };
    let labels = bim_labels(view_state);
    let kind = addressed_kind(view_state);
    let armed = armed(view_state);
    let line = |id: &str, text: String| WindowEngagementStatus { id: id.to_string(), text };
    let mut lines = Vec::new();
    if let Some(row) = armed {
        lines.push(line("engagement-step", tool_step(labels, row, facts.stage)));
        if let Some(group) = tool_options::group_of(row.id) {
            lines.push(line(&format!("{window}.type"), type_in_use(snapshot, labels, group, facts)));
        }
    }
    if let Some(group) = &facts.group {
        let id = if armed.is_some() { format!("{window}.group") } else { "engagement-step".to_string() };
        lines.push(line(&id, BimLabels::named(labels.status_group, group)));
    }
    lines.push(line(&format!("{window}.status"), status(snapshot, view_state, facts.plan_storey.as_deref(), facts.selected, facts.hidden)));
    lines.push(match found.into() {
        Some(found) => line("engagement-result", problems(labels, found)),
        None => line("engagement-progress", facts.checking.map_or_else(|| labels.status_checking.as_str().to_string(), |percent| BimLabels::counted(labels.status_checking_progress, usize::from(percent)))),
    });
    let placeholder = armed.and_then(|row| prompts::step_of(row.id, facts.stage)).map_or_else(|| labels.entry_placeholder.as_str(), |step| (step.hint)(labels));
    let input = matches!(kind, Some(plan::WINDOW_KIND_ID | world::WINDOW_KIND_ID | section::WINDOW_KIND_ID | sheet::WINDOW_KIND_ID)).then(|| entry(&window, placeholder));
    HashMap::from([(window, WindowEngagement { session_active: Some(armed.is_some()), options: None, input, control: None, controls: None, status: Some(lines), possible_engagements: None, requested_utility: None })])
}
//#endregion 🔖️Status

//#region 🔖️Measures
fn view_action(field: &str) -> semio_plugin::ActionDescriptor {
    bim_window_action("setView", Some(DslValue::object([("field".to_string(), DslValue::String(field.to_string()))])))
}

fn view_action_with(field: &str, value: &str) -> semio_plugin::ActionDescriptor {
    bim_window_action("setView", Some(DslValue::object([("field".to_string(), DslValue::String(field.to_string())), ("value".to_string(), DslValue::String(value.to_string()))])))
}

fn select(id: &str, label: &str, value: &str, items: Vec<(String, String)>, field: &str) -> WindowMeasure {
    WindowMeasure::Select { id: id.to_string(), label: Some(label.to_string()), value: value.to_string(), items: items.into_iter().map(|(value, label)| MeasureSelectItem { id: value.clone(), value, label }).collect(), on_change: view_action(field) }
}

fn number(id: &str, label: &str, value: f64, min: Option<f64>, step: f64, field: &str) -> WindowMeasure {
    WindowMeasure::Number { id: id.to_string(), label: Some(label.to_string()), value, min, max: None, step: Some(step), ready: None, loading: None, waiting: None, disabled: None, on_change: view_action(field) }
}

fn storey_items(snapshot: &ModelSnapshot) -> Vec<(String, String)> {
    snapshot.buildings.keys().flat_map(|building| ordered_storeys(snapshot, building)).map(|storey| (storey.clone(), snapshot.storeys.get(&storey).map_or(storey.clone(), |row| row.name.clone()))).collect()
}

fn view_items(snapshot: &ModelSnapshot, ids: Vec<String>) -> Vec<(String, String)> {
    ids.into_iter().map(|id| (snapshot.views.get(&id).map_or_else(|| id.clone(), |row| row.name.clone()), id)).map(|(name, id)| (id, name)).collect()
}

fn plan_measures(snapshot: &ModelSnapshot, config: &semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::plan::config::BimPlanWindowConfig, labels: &BimLabels) -> Vec<WindowMeasure> {
    let view = semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::plan::active_view(snapshot, config).unwrap_or_default();
    let mut measures = vec![select("bim.measure.plan.view", labels.measure_view.as_str(), &view, view_items(snapshot, plan::plan_views(snapshot)), "view")];
    measures.push(storey_button("plan", if snapshot.storeys.is_empty() { labels.action_start_ground_floor.as_str() } else { labels.action_add_storey_above.as_str() }));
    measures.extend(show_all("plan", &config.hidden_elements, &config.isolated_elements, labels));
    measures
}

/// 🏢️ The button that adds a storey above the top one; in an empty model it brings the site, the building, the ground floor and its plan.
fn storey_button(window: &str, label: &str) -> WindowMeasure {
    WindowMeasure::Toggle { id: format!("bim.measure.{window}.storey"), icon_id: "plus".into(), label: Some(label.to_string()), pressed: false, text: None, on_change: bim_window_action("createEntity", Some(DslValue::object([("kind".to_string(), DslValue::String("storey".to_string()))]))) }
}

/// 👁️ The way back from hiding and isolating, offered by a window only while it hides something.
fn show_all(window: &str, hidden: &[String], isolated: &[String], labels: &BimLabels) -> Option<WindowMeasure> {
    (!(hidden.is_empty() && isolated.is_empty())).then(|| WindowMeasure::Toggle { id: format!("bim.measure.{window}.show-all"), icon_id: "eye".into(), label: Some(labels.clash_show_all.as_str().to_string()), pressed: true, text: None, on_change: bim_window_action("showAllElements", None) })
}

/// 📤️ One download toggle per export format: each runs the stepped, cancellable `exportModel` job.
fn export_toggles(labels: &BimLabels) -> Vec<WindowMeasure> {
    [("ifc2x3", labels.export_ifc2x3.as_str()), ("ifc4", labels.export_ifc4.as_str()), ("ifc4x3", labels.export_ifc4x3.as_str()), ("energy", labels.export_energy.as_str()), ("dxf", labels.export_dxf.as_str()), ("dwg", labels.export_dwg.as_str()), ("xlsx", labels.export_xlsx.as_str()), ("bcf", labels.export_bcf.as_str()), ("json", labels.export_json.as_str()), ("gbxml", labels.export_gbxml.as_str()), ("glb", labels.export_glb.as_str()), ("svg", labels.export_svg.as_str()), ("csv", labels.export_csv.as_str())]
        .into_iter()
        .map(|(format, label)| WindowMeasure::Toggle { id: format!("bim.measure.world.export.{format}"), icon_id: "download".into(), label: Some(label.to_string()), pressed: false, text: None, on_change: bim_window_action("exportModel", Some(DslValue::object([("format".to_string(), DslValue::String(format.to_string())), ("locale".to_string(), DslValue::String(labels.locale().as_str().to_string()))]))) })
        .collect()
}

fn world_measures(snapshot: &ModelSnapshot, config: &semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::world::config::BimWorldWindowConfig, labels: &BimLabels) -> Vec<WindowMeasure> {
    let projection = vec![
        ("threePoint".to_string(), labels.projection_three_point.as_str().to_string()),
        ("orthographic".to_string(), labels.projection_orthographic.as_str().to_string()),
        ("axonometric".to_string(), labels.projection_axonometric.as_str().to_string()),
        ("onePoint".to_string(), labels.projection_one_point.as_str().to_string()),
        ("twoPoint".to_string(), labels.projection_two_point.as_str().to_string()),
    ];
    let mut isolate = vec![(String::new(), labels.measure_all_storeys.as_str().to_string())];
    isolate.extend(storey_items(snapshot));
    let phases = vec![
        ("all".to_string(), labels.phase_all.as_str().to_string()),
        ("existing".to_string(), labels.phase_existing.as_str().to_string()),
        ("new".to_string(), labels.phase_new.as_str().to_string()),
        ("demolished".to_string(), labels.phase_demolished.as_str().to_string()),
        ("temporary".to_string(), labels.phase_temporary.as_str().to_string()),
    ];
    let energy_modes = vec![("u_value".to_string(), labels.env_mode_u_value.as_str().to_string()), ("boundary".to_string(), labels.env_mode_boundary.as_str().to_string())];
    let axes = vec![("x".to_string(), labels.axis_x.as_str().to_string()), ("y".to_string(), labels.axis_y.as_str().to_string()), ("z".to_string(), labels.axis_z.as_str().to_string())];
    let storeys = storey_items(snapshot)
        .into_iter()
        .map(|(storey, name)| WindowMeasure::Toggle { id: format!("bim.measure.world.hide.{storey}"), icon_id: "eye-off".into(), label: Some(BimLabels::named(labels.measure_hide_storey, &name)), pressed: config.hidden_storeys.contains(&storey), text: None, on_change: view_action_with("hidden_storey", &storey) })
        .collect();
    vec![
        select("bim.measure.world.projection", labels.measure_projection.as_str(), &config.projection.kind, projection, "projection"),
        select("bim.measure.world.isolate", labels.measure_isolate.as_str(), &config.isolated_storey, isolate, "isolated_storey"),
        select("bim.measure.world.phase", labels.measure_view_phase.as_str(), world::view_phase(config).key(), phases, "view_phase"),
        WindowMeasure::measure_group("bim.measure.world.storeys", labels.measure_visible_storeys.as_str(), storeys),
        WindowMeasure::Toggle { id: "bim.measure.world.section".into(), icon_id: "scissors".into(), label: Some(labels.measure_section_enabled.as_str().to_string()), pressed: config.section_enabled, text: None, on_change: view_action("section_enabled") },
        select("bim.measure.world.section-axis", labels.measure_section_axis.as_str(), &config.section_axis, axes, "section_axis"),
        number("bim.measure.world.section-offset", labels.measure_section_offset.as_str(), config.section_offset, None, 0.1, "section_offset"),
        WindowMeasure::Toggle { id: "bim.measure.world.energy".into(), icon_id: "thermometer".into(), label: Some(labels.measure_env_overlay.as_str().to_string()), pressed: config.energy_overlay, text: Some(world::envelope::legend_text(labels, labels.locale().as_str().starts_with("de"), world::envelope::mode(config))), on_change: view_action("energy_overlay") },
        select("bim.measure.world.energy-mode", labels.measure_env_mode.as_str(), world::envelope::mode(config).key(), energy_modes, "energy_mode"),
        WindowMeasure::Toggle { id: "bim.measure.world.show-all".into(), icon_id: "eye".into(), label: Some(labels.clash_show_all.as_str().to_string()), pressed: !(config.hidden_elements.is_empty() && config.isolated_elements.is_empty() && config.section_box.is_empty()), text: None, on_change: bim_window_action("showAllElements", None) },
        WindowMeasure::Toggle { id: "bim.measure.world.analyse".into(), icon_id: "refresh".into(), label: Some(labels.measure_analyse.as_str().to_string()), pressed: false, text: None, on_change: bim_window_action("analyseModel", None) },
        WindowMeasure::measure_group("bim.measure.world.export", labels.measure_export.as_str(), export_toggles(labels)),
    ]
}

fn section_measures(snapshot: &ModelSnapshot, config: &semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::section::config::BimSectionWindowConfig, labels: &BimLabels) -> Vec<WindowMeasure> {
    let view = semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::section::active_view(snapshot, config).unwrap_or_default();
    let mut measures = vec![select("bim.measure.section.view", labels.measure_view.as_str(), &view, view_items(snapshot, section::vertical_views(snapshot)), "view")];
    measures.extend(show_all("section", &config.hidden_elements, &config.isolated_elements, labels));
    measures
}

fn schedule_measures(snapshot: &ModelSnapshot, config: &semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::schedule::config::BimScheduleWindowConfig, labels: &BimLabels) -> Vec<WindowMeasure> {
    let mut items = vec![(String::new(), labels.sch_back.as_str().to_string())];
    items.extend(snapshot.schedules.iter().map(|(id, row)| (id.clone(), row.name.clone())));
    let mut measures = vec![select("bim.measure.schedule.shown", labels.kind_schedule.as_str(), &config.schedule, items, "schedule")];
    if snapshot.schedules.contains_key(&config.schedule) {
        measures.push(WindowMeasure::Toggle { id: "bim.measure.schedule.export".into(), icon_id: "download".into(), label: Some(labels.sch_export_csv.as_str().to_string()), pressed: false, text: None, on_change: bim_window_action("exportScheduleCsv", Some(DslValue::object([("id".to_string(), DslValue::String(config.schedule.clone()))]))) });
        measures.push(WindowMeasure::Toggle { id: "bim.measure.schedule.editing".into(), icon_id: "pencil".into(), label: Some(labels.sch_edit.as_str().to_string()), pressed: config.editing, text: None, on_change: view_action("editing") });
    }
    measures
}

fn sheet_measures(snapshot: &ModelSnapshot, config: &semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::sheet::config::BimSheetWindowConfig, labels: &BimLabels) -> Vec<WindowMeasure> {
    let shown = semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::sheet::active_sheet(snapshot, config).unwrap_or_default();
    let items = semio_s_artifact_bim_model_entities::editor::bim::entities::sheets::sheet_choices(snapshot, labels);
    let export = |format: &str, only: Option<&str>, label: &str, id: &str| {
        let mut args = vec![("format".to_string(), DslValue::String(format.to_string())), ("locale".to_string(), DslValue::String(labels.locale().as_str().to_string()))];
        if let Some(sheet) = only {
            args.push(("sheet".to_string(), DslValue::String(sheet.to_string())));
        }
        WindowMeasure::Toggle { id: format!("bim.measure.sheet.export.{id}"), icon_id: "download".into(), label: Some(label.to_string()), pressed: false, text: None, on_change: bim_window_action("exportSheets", Some(DslValue::object(args))) }
    };
    let mut measures = vec![select("bim.measure.sheet.shown", labels.kind_sheet.as_str(), &shown, items, "sheet")];
    if !shown.is_empty() {
        measures.push(WindowMeasure::measure_group("bim.measure.sheet.export", labels.measure_export_sheets.as_str(), vec![export("svg", Some(shown.as_str()), labels.export_sheet_svg.as_str(), "svg"), export("pdf", None, labels.export_sheets_pdf.as_str(), "pdf")]));
    }
    measures
}

fn option_action(group: ToolGroup, option: &str) -> semio_plugin::ActionDescriptor {
    bim_window_action("setToolOption", Some(DslValue::object([("tool".to_string(), DslValue::String(group.id.to_string())), ("option".to_string(), DslValue::String(option.to_string()))])))
}

fn option_select(group: ToolGroup, option: &str, label: &str, value: &str, items: Vec<(String, String)>) -> WindowMeasure {
    WindowMeasure::Select { id: format!("bim.option.{}.{option}", group.id), label: Some(label.to_string()), value: value.to_string(), items: items.into_iter().map(|(value, label)| MeasureSelectItem { id: value.clone(), value, label }).collect(), on_change: option_action(group, option) }
}

fn option_length(group: ToolGroup, option: &str, label: &str, entries: &[(String, String)]) -> WindowMeasure {
    let value = tool_options::chosen(entries, group.id, option).and_then(|value| value.parse().ok()).unwrap_or(0.0);
    WindowMeasure::Number { id: format!("bim.option.{}.{option}", group.id), label: Some(label.to_string()), value, min: None, max: None, step: Some(0.05), ready: None, loading: None, waiting: None, disabled: None, on_change: option_action(group, option) }
}

/// 🪜️ The options of the fillet and stair tools, which draw with no library type.
fn shaping_options(labels: &BimLabels, tool: &str, entries: &[(String, String)]) -> WindowMeasure {
    let action = |option: &str| bim_window_action("setToolOption", Some(DslValue::object([("tool".to_string(), DslValue::String(tool.to_string())), ("option".to_string(), DslValue::String(option.to_string()))])));
    let number = |option: &str, label: &str, fallback: f64| {
        let value = tool_options::chosen(entries, tool, option).and_then(|value| value.parse().ok()).unwrap_or(fallback);
        WindowMeasure::Number { id: format!("bim.option.{tool}.{option}"), label: Some(label.to_string()), value, min: None, max: None, step: Some(0.05), ready: None, loading: None, waiting: None, disabled: None, on_change: action(option) }
    };
    let select = |option: &str, label: &str, items: &[(&str, &str)]| {
        let value = tool_options::chosen(entries, tool, option).unwrap_or(items[0].0).to_string();
        WindowMeasure::Select { id: format!("bim.option.{tool}.{option}"), label: Some(label.to_string()), value, items: items.iter().map(|(value, label)| MeasureSelectItem { id: value.to_string(), value: value.to_string(), label: label.to_string() }).collect(), on_change: action(option) }
    };
    let children = if tool == "fillet" {
        vec![number("radius", labels.option_radius.as_str(), 0.5)]
    } else {
        vec![
            select("shape", labels.field_flight_shape.as_str(), &[("straight", labels.choice_straight.as_str()), ("l-turn", labels.choice_l_turn.as_str()), ("u-turn", labels.choice_u_turn.as_str())]),
            select("turn", labels.field_flight_turn.as_str(), &[("left", labels.choice_left.as_str()), ("right", labels.choice_right.as_str())]),
            number("split", labels.field_flight_split.as_str(), 0.5),
            number("gap", labels.field_flight_gap.as_str(), 0.1),
            number("landing", labels.field_landing_depth.as_str(), 1.0),
        ]
    };
    let mut measure = WindowMeasure::measure_group(format!("bim.option.{tool}"), labels.option_group.as_str(), children);
    if let WindowMeasure::Group { active_utility_id, .. } = &mut measure {
        *active_utility_id = Some(tool.to_string());
    }
    measure
}

/// 🧰️ The options of the armed tool for the framework's Utility Options rail: the type (or the offer to create one when the library has none) and, for walls, the location line, the height
/// and the base offset.
pub fn tool_option_measures(snapshot: &ModelSnapshot, labels: &BimLabels, utility: &str, entries: &[(String, String)]) -> Option<WindowMeasure> {
    if matches!(utility, "fillet" | "stair") {
        return Some(shaping_options(labels, utility, entries));
    }
    let group = tool_options::group_of(utility)?;
    let types = group.family.types(snapshot);
    let kind = family_label(labels, group.family);
    let mut children = Vec::new();
    if types.is_empty() {
        children.push(WindowMeasure::Toggle { id: format!("bim.option.{}.create", group.id), icon_id: "plus".into(), label: Some(BimLabels::named(labels.option_create_type, kind)), pressed: false, text: None, on_change: bim_window_action("createEntity", Some(DslValue::object([("kind".to_string(), DslValue::String(group.family.kind().to_string()))]))) });
    } else {
        let chosen = tool_options::chosen(entries, group.id, "type").filter(|chosen| types.iter().any(|(id, _)| id == chosen)).unwrap_or_default().to_string();
        let items = std::iter::once((String::new(), labels.option_automatic.as_str().to_string())).chain(types).collect();
        children.push(option_select(group, "type", kind, &chosen, items));
    }
    if group.wall_shape {
        let lines = [("center", labels.option_location_center.as_str()), ("interior", labels.option_location_interior.as_str()), ("exterior", labels.option_location_exterior.as_str()), ("core", labels.option_location_core.as_str())];
        let location = tool_options::chosen(entries, group.id, "location").unwrap_or("center").to_string();
        children.push(option_select(group, "location", labels.option_location.as_str(), &location, lines.iter().map(|(value, label)| (value.to_string(), label.to_string())).collect()));
        children.push(option_length(group, "height", labels.option_height.as_str(), entries));
        children.push(option_length(group, "offset", labels.option_offset.as_str(), entries));
    }
    let mut measure = WindowMeasure::measure_group(format!("bim.option.{}", group.id), labels.option_group.as_str(), children);
    if let WindowMeasure::Group { active_utility_id, .. } = &mut measure {
        *active_utility_id = Some(utility.to_string());
    }
    Some(measure)
}

/// 🧲️ One toggle per snap kind; a kind the author switched off reads as released.
fn snap_group(labels: &BimLabels, entries: &[(String, String)]) -> WindowMeasure {
    let name = |kind: SnapKind| match kind {
        SnapKind::Endpoint => labels.snap_endpoint.as_str(),
        SnapKind::Intersection => labels.snap_intersection.as_str(),
        SnapKind::Midpoint => labels.snap_midpoint.as_str(),
        SnapKind::Opening => labels.snap_opening.as_str(),
        SnapKind::Perpendicular => labels.snap_perpendicular.as_str(),
        SnapKind::Grid => labels.snap_grid.as_str(),
        SnapKind::Edge => labels.snap_edge.as_str(),
        SnapKind::Face => labels.snap_face.as_str(),
        SnapKind::Underlay => labels.snap_underlay.as_str(),
        SnapKind::Extension => labels.snap_extension.as_str(),
        SnapKind::Orthogonal => labels.snap_orthogonal.as_str(),
        SnapKind::Free => "",
    };
    let toggles = SnapKind::SWITCHABLE.into_iter().map(|kind| WindowMeasure::Toggle { id: format!("bim.measure.snap.{}", kind.key()), icon_id: "magnet".into(), label: Some(name(kind).to_string()), pressed: tool_options::chosen(entries, "snap", &kind.key()) != Some("off"), text: None, on_change: bim_window_action("toggleSnap", Some(DslValue::object([("kind".to_string(), DslValue::String(kind.key()))]))) }).collect();
    WindowMeasure::measure_group("bim.measure.snap", labels.measure_snapping.as_str(), toggles)
}

/// 🎚️ The measures of the addressed window, from that window's own config, and the options of its armed tool from the app config.
pub fn measures(snapshot: &ModelSnapshot, cfg: &ConfigView<'_, BimConfig>, view_state: &ViewModel) -> HashMap<String, Vec<WindowMeasure>> {
    let (Some(window), Some(kind)) = (view_state.window_id.clone(), addressed_kind(view_state)) else { return HashMap::new() };
    let labels = bim_labels(view_state);
    let measures = match kind {
        semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::plan::WINDOW_KIND_ID => plan_measures(snapshot, &semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::plan::config::current(cfg), labels),
        semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::world::WINDOW_KIND_ID => world_measures(snapshot, &semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::world::config::current(cfg), labels),
        semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::section::WINDOW_KIND_ID => section_measures(snapshot, &semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::section::config::current(cfg), labels),
        semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::schedule::WINDOW_KIND_ID => schedule_measures(snapshot, &semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::schedule::config::current(cfg), labels),
        semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::sheet::WINDOW_KIND_ID => sheet_measures(snapshot, &semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::sheet::config::current(cfg), labels),
        _ => Vec::new(),
    };
    let mut measures = measures;
    if snapshot.storeys.is_empty() && matches!(kind, world::WINDOW_KIND_ID | section::WINDOW_KIND_ID) {
        measures.insert(0, storey_button(if kind == world::WINDOW_KIND_ID { "world" } else { "section" }, labels.action_start_ground_floor.as_str()));
    }
    if matches!(kind, plan::WINDOW_KIND_ID | world::WINDOW_KIND_ID) {
        measures.push(snap_group(labels, &cfg.snapshot.entries()));
    }
    measures.extend(armed(view_state).and_then(|row| tool_option_measures(snapshot, labels, row.id, &cfg.snapshot.entries())));
    HashMap::from([(window, measures)])
}

/// 🪜️ The storey the addressed plan window shows, for its status line.
pub fn plan_storey(snapshot: &ModelSnapshot, cfg: &ConfigView<'_, BimConfig>, view_state: &ViewModel) -> Option<String> {
    (addressed_kind(view_state) == Some(semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::plan::WINDOW_KIND_ID)).then(|| semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::plan::active_storey(snapshot, &semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::plan::config::current(cfg))).flatten()
}
//#endregion 🔖️Measures


