//! 🧮️ BIM schedule window: a user-defined schedule as a `Table` surface in the `elements` interaction domain, so a row pick selects its element everywhere. The window is bound to one schedule by its
//! config. Without one it lists the schedules of the model with the presets that create new ones; with one it shows the inferred table (items, group subtotals, grand total) or, in editing mode, the
//! definition as a second table: the column picker, sort keys, filters, grouping and scope as rows whose buttons and inputs emit the `editSchedule` command. The table stores and computes nothing:
//! every cell is read from the `schedules` inference. A cell that stands for a settable field or property of placed elements
//! is an input that emits `setField` or `setProperty`; every other cell is plain text.

#[path = "🎚️config/🦀️.rs"]
pub mod config;

use semio_s_artifact_bim_model_interaction::editor::bim::interaction::BIM_ELEMENT_DOMAIN;
use crate::editor::bim::kit::bim_window_action;
use semio_s_artifact_bim_model_tests::editor::bim::terminology::BimLabels;
use semio_s_artifact_bim_model_quantities::standards::v1::subsets::any::schema::inferences::schedules::{RowKind, ScheduleCell, ScheduleTable};
use semio_s_artifact_bim_model_quantities::standards::v1::subsets::any::schema::inferences::schedules::live::live;
use semio_s_artifact_bim_model_quantities::standards::v1::subsets::any::schema::inferences::schedules::rows::computed;
use semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::ModelInference;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::{ModelSnapshot, Schedule};
use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::{Phase, ScheduleField, ScheduleKey, ScheduleOp};
use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::OpeningKind;
use semio_s_artifact_bim_model_entities::editor::bim::entities::{fields_of, kind_holding};
use semio_s_artifact_bim_model_interaction::editor::bim::modes::edit::windows::schedule::vocabulary;
use semio_plugin::DslValue;
use semio_plugin::SurfaceKind;
use semio_plugin::TableCell;
use semio_plugin::UiTreeActionPlacement;
use semio_plugin::UiTreeItemAction;
use semio_plugin::WindowKindDefinition;
use semio_plugin::WindowOptions;
use semio_ui_locale::Label;
use std::borrow::Cow;

//#region 🔖️Constants
pub const WINDOW_KIND_ID: &str = "bim-edit-schedule";
pub const BODY_KEY: &str = "bim.edit.schedule";
const SURFACE_ID: &str = "bim.edit.schedule/table";
//#endregion 🔖️Constants

//#region 🔖️Definition
/// 🧱️ Stitched into the app manifest by `crate::editor::bim::create_bim_app`.
pub fn definition() -> WindowKindDefinition {
    WindowKindDefinition {
        initial_utility_id: None,
        id: WINDOW_KIND_ID.into(),
        label: BimLabels::localized(|labels| labels.window_schedule),
        body_key: BODY_KEY.into(),
        surface_kind: SurfaceKind::Table,
        icon_id: "table".into(),
        options: WindowOptions::default(),
        actions: Vec::new(),
        utilities: Vec::new(),
        interactions: vec![semio_plugin::InteractionRef::new(BIM_ELEMENT_DOMAIN)],
        params_schema: None,
        artifact_snapshot_schema: None,
        input_event_schema: None,
        output_schema: None,
        capabilities: Vec::new(),
    }
}
//#endregion 🔖️Definition

//#region 🔖️Cells
pub fn text(value: impl Into<String>) -> TableCell {
    TableCell::Text { value: value.into() }
}

fn number(value: f64) -> TableCell {
    TableCell::Number { value }
}

fn object<'a>(entries: impl IntoIterator<Item = (&'a str, &'a str)>) -> DslValue {
    DslValue::object(entries.into_iter().map(|(key, value)| (key.to_string(), DslValue::String(value.to_string()))))
}

fn button(icon: &str, label: &str, action: &str, args: DslValue) -> UiTreeItemAction {
    UiTreeItemAction { icon_id: icon.into(), label: Some(Label::data(label.to_string())), action: bim_window_action(action, Some(args)), placement: Some(UiTreeActionPlacement::Row), disabled: false, reason: None }
}

fn edit_button(id: &str, icon: &str, label: &str, part: &str, op: &str, key: &str, value: &str) -> UiTreeItemAction {
    let strings = [("id", id), ("part", part), ("op", op), ("key", key), ("value", value)];
    button(icon, label, "editSchedule", object(strings))
}

fn view_button(icon: &str, label: &str, field: &str, value: &str) -> UiTreeItemAction {
    button(icon, label, "setView", object([("field", field), ("value", value)]))
}

pub fn row(id: &str, cells: Vec<(String, TableCell)>) -> DslValue {
    let mut entries = vec![("id".to_string(), DslValue::String(id.to_string()))];
    entries.extend(cells.into_iter().map(|(column, cell)| (column, semio_framework_value::ToValue::to_value(&cell))));
    DslValue::object(entries)
}

fn column_value(id: &str, label: &str) -> DslValue {
    DslValue::object([("id".to_string(), DslValue::String(id.into())), ("label".to_string(), DslValue::String(label.into())), ("sortable".to_string(), DslValue::Bool(false))])
}

fn table(columns: Vec<DslValue>, rows: Vec<DslValue>, granularity: Option<&str>, selected: &[String], locale: semio_plugin::Locale) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    let mut scene = semio_plugin::TableScene::base(semio_framework_pack_json::to_json_string(&DslValue::Array(columns)), semio_framework_pack_json::to_json_string(&DslValue::Array(rows)));
    if let Some(granularity) = granularity {
        scene.domain_id = Some(BIM_ELEMENT_DOMAIN.into());
        scene.domain_granularity_id = Some(granularity.into());
        let ids = DslValue::Array(selected.iter().map(|id| DslValue::String(id.clone())).collect());
        scene.selection_json = Some(semio_framework_pack_json::to_json_string(&DslValue::object([("selectedIds".to_string(), ids)])));
    }
    semio_plugin::scene_surface(SURFACE_ID, semio_ui_contract::SurfaceKind::Table, &scene, semio_plugin::surface_name(locale, "Schedule", "Bauteilliste"), None)
}
//#endregion 🔖️Cells

/// ⏳️ A value the background run has not brought up to the model yet, said in words so a screen reader hears it too.
fn outdated(labels: &BimLabels, value: impl std::fmt::Display) -> TableCell {
    text(format!("{value} · {}", labels.status_updating.as_str()))
}

/// 📋️ The table of schedule `id`: the one of the last run, or, while that is still being brought up to the model, one whose rows and authored cells are read from the snapshot (see [`live`]).
fn current<'a>(snapshot: &ModelSnapshot, schedule: &Schedule, inference: &'a ModelInference, id: &str, updating: bool) -> Option<Cow<'a, ScheduleTable>> {
    let last = inference.schedules.get(id);
    if !updating {
        return last.map(Cow::Borrowed);
    }
    Some(Cow::Owned(live(snapshot, schedule, &inference.quantities.elements, last)))
}

//#region 🔖️List
/// 📋️ The list of the schedules of the model and the presets that create one: a row per schedule (name, category, number of rows) with show and delete buttons, then a row per preset with a create button.
pub fn list_rows(snapshot: &ModelSnapshot, inference: &ModelInference, labels: &BimLabels, updating: bool) -> Vec<DslValue> {
    let mut rows: Vec<DslValue> = snapshot
        .schedules
        .iter()
        .map(|(id, schedule)| {
            let items = current(snapshot, schedule, inference, id, updating).map_or(0, |found| found.items);
            let counted = updating && (schedule.category.is_material() || schedule.category.is_finish() || schedule.filter.iter().any(|filter| computed(schedule.category, &filter.key)));
            row(
                id,
                vec![
                    ("name".into(), text(&schedule.name)),
                    ("detail".into(), text(vocabulary::category_label(labels, schedule.category))),
                    ("rows".into(), if counted { outdated(labels, items) } else { number(f64::from(items)) }),
                    ("actions".into(), TableCell::Buttons { buttons: vec![view_button("table", labels.sch_show.as_str(), "schedule", id), button("download", labels.sch_export_csv.as_str(), "exportScheduleCsv", object([("id", id.as_str())])), button("frame", labels.sch_place_on_sheet.as_str(), "createEntity", object([("kind", "viewport"), ("parent", ""), ("name", id.as_str())])), button("trash", &BimLabels::named(labels.act_delete_named, &schedule.name), "deleteSelection", DslValue::object([("ids".to_string(), DslValue::Array(vec![DslValue::String(id.clone())]))]))] }),
                ],
            )
        })
        .collect();
    for key in semio_s_artifact_bim_model_ramp_runs::editor::bim::modes::edit::windows::schedule::edit::presets() {
        let name = preset_label(labels, key);
        let args = object([("kind", "schedule"), ("parent", key), ("name", name.as_str())]);
        rows.push(row(&format!("preset:{key}"), vec![("name".into(), text(&name)), ("detail".into(), text("")), ("rows".into(), text("")), ("actions".into(), TableCell::Buttons { buttons: vec![button("plus", &BimLabels::named(labels.act_new_named, &name), "createEntity", args)] })]));
    }
    rows
}

/// 🏷️ The localized name of the preset `key`.
pub fn preset_label(labels: &BimLabels, key: &str) -> String {
    match key {
        "door" => labels.sp_door,
        "window" => labels.sp_window,
        "room" => labels.sp_room,
        "finish" => labels.sp_finish,
        "envelope" => labels.sp_envelope,
        "wall" => labels.sp_wall,
        _ => labels.sp_material,
    }
    .as_str()
    .to_string()
}

fn list_surface(snapshot: &ModelSnapshot, inference: &ModelInference, labels: &BimLabels, locale: semio_plugin::Locale, updating: bool) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    let columns = vec![column_value("name", labels.column_name.as_str()), column_value("detail", labels.field_category.as_str()), column_value("rows", labels.sch_rows.as_str()), column_value("actions", labels.sch_actions.as_str())];
    table(columns, list_rows(snapshot, inference, labels, updating), None, &[], locale)
}
//#endregion 🔖️List

//#region 🔖️Table
/// ✏️ The action an edited cell of column `key` over the elements `ids` emits: the set field or property command, none when an element has nothing settable there.
fn cell_action(snapshot: &ModelSnapshot, key: &ScheduleKey, ids: &[String]) -> Option<semio_plugin::ActionDescriptor> {
    let rows: Vec<_> = ids.iter().map(|id| kind_holding(snapshot, id).filter(|row| !row.library).map(|row| (id, row))).collect::<Option<_>>()?;
    let (_, first) = rows.first()?;
    let listed = DslValue::Array(ids.iter().cloned().map(DslValue::String).collect());
    let text = |value: &str| DslValue::String(value.to_string());
    let (action, args) = match key {
        ScheduleKey::Property { set, name } => ("setProperty", vec![("ids", listed), ("pset", text(set)), ("property", text(name)), ("value", text(""))]),
        ScheduleKey::Field { field } => {
            let wanted = match field {
                ScheduleField::Name => "name".to_string(),
                ScheduleField::Number => "number".to_string(),
                ScheduleField::Usage => "usage".to_string(),
                ScheduleField::Width => "width".to_string(),
                ScheduleField::Height => "height".to_string(),
                ScheduleField::Type if first.kind == "opening" => "kind".to_string(),
                ScheduleField::Type => format!("{}_type", first.kind.replace('-', "_")),
                _ => return None,
            };
            let settable = rows.iter().all(|(id, row)| {
                let void = *field == ScheduleField::Type && snapshot.openings.get(id.as_str()).is_some_and(|opening| matches!(opening.kind, OpeningKind::Void { .. }));
                !void && fields_of(row).any(|found| found.key == wanted && found.write.is_some())
            });
            if !settable {
                return None;
            }
            ("setField", vec![("ids", listed), ("field", text(&wanted)), ("value", text(""))])
        }
    };
    Some(bim_window_action(action, Some(DslValue::object(args.into_iter().map(|(key, value)| (key.to_string(), value))))))
}

/// 🧾️ The columns and rows of the inferred table of `schedule`, texts localized: an item row is keyed by its element id (a pick selects it), a group row `group:<n>`, the grand total `total`.
pub fn table_parts(snapshot: &ModelSnapshot, schedule: &Schedule, inference: &ModelInference, id: &str, labels: &BimLabels, updating: bool) -> (Vec<DslValue>, Vec<DslValue>) {
    table_rows(snapshot, schedule, current(snapshot, schedule, inference, id, updating).as_deref(), labels, updating)
}

fn table_rows(snapshot: &ModelSnapshot, schedule: &Schedule, found: Option<&ScheduleTable>, labels: &BimLabels, updating: bool) -> (Vec<DslValue>, Vec<DslValue>) {
    let columns: Vec<DslValue> = schedule.columns.iter().enumerate().map(|(index, column)| column_value(&format!("c{index}"), &vocabulary::heading(labels, column))).collect();
    let Some(found) = found else { return (columns, Vec::new()) };
    let rows = found
        .rows
        .iter()
        .enumerate()
        .map(|(position, found_row)| {
            let row_id = match found_row.kind {
                RowKind::Item => found_row.elements.first().cloned().unwrap_or_else(|| format!("item:{position}")),
                RowKind::Group => format!("group:{position}"),
                RowKind::Total => "total".to_string(),
            };
            let mut shown_total = found_row.kind != RowKind::Total;
            let cells = found_row
                .cells
                .iter()
                .zip(&schedule.columns)
                .enumerate()
                .map(|(index, (cell, column))| {
                    let action = if found_row.kind == RowKind::Item { cell_action(snapshot, &column.key, &found_row.elements) } else { None };
                    let stale = updating && computed(schedule.category, &column.key);
                    let cell = match (action, cell) {
                        (Some(action), cell) => TableCell::EditableText { value: vocabulary::cell_text(labels, &column.key, cell), action },
                        (None, ScheduleCell::Empty) if !shown_total => {
                            shown_total = true;
                            text(labels.row_total.as_str())
                        }
                        (None, ScheduleCell::Empty) if stale && found_row.kind == RowKind::Item => text(labels.status_updating.as_str()),
                        (None, ScheduleCell::Number { .. } | ScheduleCell::Text { .. }) if stale => outdated(labels, vocabulary::cell_text(labels, &column.key, cell)),
                        (None, ScheduleCell::Number { value }) => number(*value),
                        (None, other) => text(vocabulary::cell_text(labels, &column.key, other)),
                    };
                    (format!("c{index}"), cell)
                })
                .collect();
            row(&row_id, cells)
        })
        .collect();
    (columns, rows)
}

/// 🎯️ The granularity a row of the table is picked under: the kind of the elements its item rows stand for, none when they are not placed elements (a material take-off picks nothing).
pub fn row_kind(snapshot: &ModelSnapshot, inference: &ModelInference, id: &str) -> Option<String> {
    picked_kind(snapshot, inference.schedules.get(id)?)
}

fn picked_kind(snapshot: &ModelSnapshot, found: &ScheduleTable) -> Option<String> {
    let element = found.rows.iter().filter(|row| row.kind == RowKind::Item).find_map(|row| row.elements.first())?;
    semio_s_artifact_bim_model_entities::editor::bim::entities::kind_holding(snapshot, element).filter(|row| !row.library).map(|row| row.kind.to_string())
}

fn table_surface(snapshot: &ModelSnapshot, inference: &ModelInference, config: &config::BimScheduleWindowConfig, selected: &[String], labels: &BimLabels, locale: semio_plugin::Locale, updating: bool) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    let Some(schedule) = snapshot.schedules.get(&config.schedule) else { return list_surface(snapshot, inference, labels, locale, updating) };
    let found = current(snapshot, schedule, inference, &config.schedule, updating);
    let (columns, rows) = table_rows(snapshot, schedule, found.as_deref(), labels, updating);
    table(columns, rows, found.and_then(|found| picked_kind(snapshot, &found)).as_deref(), selected, locale)
}
//#endregion 🔖️Table

//#region 🔖️Editor
fn push(rows: &mut Vec<DslValue>, part: &str, item: String, value: TableCell, buttons: Vec<UiTreeItemAction>) {
    let position = rows.len();
    rows.push(editor_row(position, part, item, value, buttons));
}

fn editor_row(position: usize, part: &str, item: String, value: TableCell, buttons: Vec<UiTreeItemAction>) -> DslValue {
    row(&format!("edit:{position}"), vec![("part".into(), text(part)), ("item".into(), text(item)), ("value".into(), value), ("actions".into(), TableCell::Buttons { buttons })])
}

fn field_pool(schedule: &Schedule) -> Vec<ScheduleKey> {
    ScheduleField::ALL.into_iter().filter(|field| field.available(schedule.category)).map(ScheduleKey::field).collect()
}

fn property_keys(schedule: &Schedule) -> Vec<ScheduleKey> {
    schedule.columns.iter().map(|column| &column.key).chain(schedule.sort.iter().map(|sort| &sort.key)).chain(schedule.filter.iter().map(|filter| &filter.key)).chain(schedule.group.iter().map(|group| &group.key)).filter(|key| matches!(key, ScheduleKey::Property { .. })).cloned().collect()
}

/// 🧾️ The rows of the definition editor of schedule `id`: name, category, the column picker (every available key once, with add or remove, move and sum buttons), the sort keys, the filters, the grouping, the
/// itemization and the storey and phase scope.
pub fn editor_rows(snapshot: &ModelSnapshot, id: &str, labels: &BimLabels) -> Vec<DslValue> {
    let Some(schedule) = snapshot.schedules.get(id) else { return Vec::new() };
    let mut rows: Vec<DslValue> = Vec::new();
    let name_action = bim_window_action("editSchedule", Some(object([("id", id), ("part", "name"), ("op", "set"), ("key", "")])));
    push(&mut rows, labels.sf_name.as_str(), String::new(), TableCell::EditableText { value: schedule.name.clone(), action: name_action }, Vec::new());
    let categories: Vec<UiTreeItemAction> = semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::ScheduleCategory::ALL.into_iter().filter(|category| *category != schedule.category).map(|category| edit_button(id, "table", &vocabulary::category_label(labels, category), "category", "set", "", category.token())).collect();
    push(&mut rows, labels.field_category.as_str(), vocabulary::category_label(labels, schedule.category), text(schedule.category.token()), categories);
    let mut keys = field_pool(schedule);
    keys.extend(property_keys(schedule));
    keys.dedup();
    for key in &keys {
        let token = key.token();
        let shown = schedule.columns.iter().position(|column| column.key == *key);
        let mut buttons = Vec::new();
        match shown {
            Some(index) => {
                buttons.push(edit_button(id, "minus", labels.act_remove.as_str(), "column", "remove", &token, ""));
                if index > 0 {
                    buttons.push(edit_button(id, "arrow-up", labels.act_up.as_str(), "column", "up", &token, ""));
                }
                if index + 1 < schedule.columns.len() {
                    buttons.push(edit_button(id, "arrow-down", labels.act_down.as_str(), "column", "down", &token, ""));
                }
                buttons.push(edit_button(id, "sigma", labels.act_total.as_str(), "column", "total", &token, ""));
            }
            None => buttons.push(edit_button(id, "plus", labels.act_add.as_str(), "column", "add", &token, "")),
        }
        let state = shown.map_or_else(String::new, |index| format!("{} {}{}", labels.sch_shown.as_str(), index + 1, if schedule.columns[index].total { " Σ" } else { "" }));
        push(&mut rows, labels.field_columns.as_str(), vocabulary::key_label(labels, key), text(state), buttons);
    }
    for (index, sort) in schedule.sort.iter().enumerate() {
        let token = sort.key.token();
        let mut buttons = vec![edit_button(id, "minus", labels.act_remove.as_str(), "sort", "remove", &token, ""), edit_button(id, "arrow-up-down", labels.act_descending.as_str(), "sort", "descending", &token, "")];
        if index > 0 {
            buttons.push(edit_button(id, "arrow-up", labels.act_up.as_str(), "sort", "up", &token, ""));
        }
        if index + 1 < schedule.sort.len() {
            buttons.push(edit_button(id, "arrow-down", labels.act_down.as_str(), "sort", "down", &token, ""));
        }
        push(&mut rows, labels.field_sort.as_str(), vocabulary::key_label(labels, &sort.key), text(if sort.descending { "↓" } else { "↑" }), buttons);
    }
    for (index, group) in schedule.group.iter().enumerate() {
        let token = group.key.token();
        let mut buttons = vec![edit_button(id, "minus", labels.act_remove.as_str(), "group", "remove", &token, "")];
        if index > 0 {
            buttons.push(edit_button(id, "arrow-up", labels.act_up.as_str(), "group", "up", &token, ""));
        }
        if index + 1 < schedule.group.len() {
            buttons.push(edit_button(id, "arrow-down", labels.act_down.as_str(), "group", "down", &token, ""));
        }
        push(&mut rows, labels.field_group.as_str(), vocabulary::key_label(labels, &group.key), text(format!("{}", index + 1)), buttons);
    }
    for (index, filter) in schedule.filter.iter().enumerate() {
        let position = index.to_string();
        let buttons = vec![edit_button(id, "minus", labels.act_remove.as_str(), "filter", "remove", &position, ""), edit_button(id, "refresh-cw", labels.act_next_comparison.as_str(), "filter", "op", &position, "")];
        let value = if filter.op == ScheduleOp::Empty || filter.op == ScheduleOp::NotEmpty {
            text(vocabulary::op_label(labels, filter.op))
        } else {
            TableCell::EditableText { value: filter.value.clone(), action: bim_window_action("editSchedule", Some(object([("id", id), ("part", "filter"), ("op", "value"), ("key", position.as_str()), ("value", "")]))) }
        };
        push(&mut rows, labels.field_filter.as_str(), format!("{} · {}", vocabulary::key_label(labels, &filter.key), vocabulary::op_label(labels, filter.op)), value, buttons);
    }
    let pool: Vec<ScheduleKey> = keys.iter().filter(|key| !schedule.sort.iter().any(|sort| sort.key == **key)).cloned().collect();
    let sort_adds: Vec<UiTreeItemAction> = pool.iter().take(6).map(|key| edit_button(id, "plus", &format!("{} {}", labels.field_sort.as_str(), vocabulary::key_label(labels, key)), "sort", "add", &key.token(), "")).collect();
    push(&mut rows, labels.field_sort.as_str(), labels.act_add.as_str().to_string(), text(""), sort_adds);
    let group_adds: Vec<UiTreeItemAction> = keys.iter().filter(|key| !schedule.group.iter().any(|group| group.key == **key)).take(6).map(|key| edit_button(id, "plus", &format!("{} {}", labels.field_group.as_str(), vocabulary::key_label(labels, key)), "group", "add", &key.token(), "")).collect();
    push(&mut rows, labels.field_group.as_str(), labels.act_add.as_str().to_string(), text(""), group_adds);
    let filter_adds: Vec<UiTreeItemAction> = keys.iter().take(6).map(|key| edit_button(id, "plus", &format!("{} {}", labels.field_filter.as_str(), vocabulary::key_label(labels, key)), "filter", "add", &key.token(), "")).collect();
    push(&mut rows, labels.field_filter.as_str(), labels.act_add.as_str().to_string(), text(""), filter_adds);
    push(&mut rows, labels.field_itemize.as_str(), String::new(), text(schedule.itemize.to_string()), vec![edit_button(id, "list", labels.act_toggle.as_str(), "itemize", "toggle", "", "")]);
    for (storey_id, storey) in &snapshot.storeys {
        let on = schedule.storeys.contains(storey_id);
        push(&mut rows, labels.field_scope_storeys.as_str(), storey.name.clone(), text(on.to_string()), vec![edit_button(id, "layers", labels.act_toggle.as_str(), "storey", "toggle", storey_id, "")]);
    }
    for phase in [Phase::Existing, Phase::New, Phase::Demolished, Phase::Temporary] {
        let token = format!("{phase:?}");
        push(&mut rows, labels.field_scope_phases.as_str(), vocabulary::phase_label(labels, phase), text(schedule.phases.contains(&phase).to_string()), vec![edit_button(id, "clock", labels.act_toggle.as_str(), "phase", "toggle", &token, "")]);
    }
    rows
}

fn editor_surface(snapshot: &ModelSnapshot, config: &config::BimScheduleWindowConfig, labels: &BimLabels, locale: semio_plugin::Locale) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    let columns = vec![column_value("part", labels.sch_part.as_str()), column_value("item", labels.sch_item.as_str()), column_value("value", labels.sch_value.as_str()), column_value("actions", labels.sch_actions.as_str())];
    table(columns, editor_rows(snapshot, &config.schedule, labels), None, &[], locale)
}
//#endregion 🔖️Editor

//#region 🔖️Render
/// 🧮️ Renders the schedule window: the list without a chosen schedule, else its table (the `selected` elements marked) or its definition editor.
pub fn render(snapshot: &ModelSnapshot, inference: &ModelInference, config: &config::BimScheduleWindowConfig, selected: &[String], labels: &BimLabels, locale: semio_plugin::Locale, updating: bool) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    if !snapshot.schedules.contains_key(&config.schedule) {
        return list_surface(snapshot, inference, labels, locale, updating);
    }
    if config.editing {
        editor_surface(snapshot, config, labels, locale)
    } else {
        table_surface(snapshot, inference, config, selected, labels, locale, updating)
    }
}

//#endregion 🔖️Render


