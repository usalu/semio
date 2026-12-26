//! 🗂️ The schema-driven half of the inspection panel: the form of any catalogue family, its add and delete verbs,
//! the sourced library, and the live problems whose rows select what they name.

use super::*;
use crate::editor_commands::{CREATE_ENTITY_ACTION_ID, DELETE_ENTITY_ACTION_ID, ENERGY_MODEL_EDITOR_CONTROLLER_ID, INSERT_LIBRARY_ITEM_ACTION_ID, SET_ENTITY_FIELD_ACTION_ID};
use crate::editor_interaction::catalogue::{self, library, problems, Family, Field, InputType};
use crate::editor_interaction::ENERGY_MODEL_INTERACTION_DOMAIN;
use crate::snapshot::state::EnergyModelView;
use semio_framework_value::DslValue;
use semio_plugin::row_target;
use semio_plugin::INTERACTION_SELECT_ACTION_ID;

#[path = "../🎁️bundles/🦀️.rs"]
pub(super) mod bundles;

fn language(locale: Locale) -> &'static str {
    if locale == Locale::De {
        "de"
    } else {
        "en"
    }
}

/// 🗺️ A string argument map; the keys are given in ascending order.
fn args(entries: &[(&str, &str)]) -> UiAssemblyResult<UiValue> {
    let mut map = UiMapBuilder::try_new().ok_or_else(|| ui_error("ui.value.map"))?;
    for (key, value) in entries {
        map.push((*key).to_string(), ui_value_text(value)?).map_err(|_| ui_error("ui.value.map.entry"))?;
    }
    Ok(UiValue::Map(map.finish()))
}

fn verb_row(row_id: &str, label: &str, description: Option<String>, action: &str, entries: &[(&str, &str)]) -> UiAssemblyResult<BuiltNode> {
    let label = semio_ui_contract::Label(UiText::clipped(label));
    tree_item_with_action(row_id, label, description, energy_model_action(action, Some(args(entries)?))?)
}

fn shown_number(value: f64) -> String {
    let rounded = (value * 1e9).round() / 1e9;
    format!("{rounded}")
}

fn plain(value: &DslValue) -> String {
    match value {
        DslValue::Null => String::new(),
        DslValue::Bool(value) => value.to_string(),
        DslValue::Number(number) => shown_number(number.as_f64()),
        DslValue::String(text) => text.clone(),
        DslValue::Array(values) if values.iter().any(|value| value.as_array().is_some()) => values.iter().map(plain).collect::<Vec<_>>().join("; "),
        DslValue::Array(values) => values.iter().map(plain).collect::<Vec<_>>().join(", "),
        DslValue::Object(entries) => entries.iter().map(|(key, value)| format!("{key} {}", plain(value))).collect::<Vec<_>>().join(", "),
        DslValue::Bytes(bytes) => bytes.len().to_string(),
    }
}

/// 🏷️ A field's caption: the schema's label and unit, and what a run makes of the field.
fn caption(family: &Family, field: &Field, locale: Locale) -> String {
    let mut caption = field.input.as_ref().map_or_else(|| field.name.replace('_', " "), |input| input.label.get(locale).to_string());
    if let Some(unit) = field.input.as_ref().map(|input| input.unit.as_str()).filter(|unit| !unit.is_empty()) {
        caption = format!("{caption} ({unit})");
    }
    match catalogue::field_note(&family.family, &field.name, locale) {
        Some(note) => format!("{caption} · {note}"),
        None => caption,
    }
}

fn reference_value(value: &DslValue, options: &[(String, String)]) -> String {
    let Some(id) = value.as_u64() else { return String::new() };
    let scheduled = format!("s{id}");
    if options.iter().any(|(option, _)| *option == scheduled) {
        scheduled
    } else {
        id.to_string()
    }
}

fn referable(kinds: &[String]) -> bool {
    kinds.iter().any(|kind| catalogue::families().iter().any(|family| family.reference_kind.as_deref() == Some(kind) || (kind == "schedule" && family.id_space == "schedule")))
}

/// 🎛️ The control of one plain field.
fn field_row(windows: &TreeWindows<'_>, view: &EnergyModelView<'_>, family: &Family, field: &Field, id: &str, locale: Locale, system: UnitSystem) -> UiAssemblyResult<BuiltNode> {
    let suffix = format!("entity.{}", field.name);
    let label = caption(family, field, locale);
    let action = SET_ENTITY_FIELD_ACTION_ID;
    let Some(input) = field.input.as_ref().filter(|_| field.editable) else { return read_only_row(&suffix, &label, clipped(&plain(&field.value))) };
    if !input.references.is_empty() && input.ty == InputType::Integer && referable(&input.references) {
        let mut options = catalogue::targets(view, &input.references, locale);
        let current = reference_value(&field.value, &options);
        if input.optional {
            options.insert(0, (String::new(), say(locale, "None", "Keine").to_string()));
        }
        return reference_row(windows, &suffix, &label, &current, options, action, &field.name, id);
    }
    let dimension = Dimension::of_field(&input.unit, &field.name).filter(|_| system == UnitSystem::Ip);
    let named = || match catalogue::field_note(&family.family, &field.name, locale) {
        Some(note) => clipped(&format!("{} · {note}", input.label.get(locale))),
        None => input.label.get(locale).to_string(),
    };
    let target = units::Target { system, action, field: &field.name, id: Some(id) };
    match input.ty {
        InputType::Boolean => toggle_row(&suffix, &label, field.value.as_bool().unwrap_or(false), action, &field.name, id),
        InputType::Choice => {
            let options = input.options.iter().map(|(value, text)| (value.clone(), text.get(locale).to_string())).collect();
            select_row(&suffix, &label, field.value.as_str().unwrap_or(""), options, action, &field.name, id)
        }
        InputType::Number | InputType::Integer => {
            if let (Some(dimension), Some(held)) = (dimension, field.value.as_f64()) {
                return units::number_row(&suffix, &named(), dimension, (held * input.factor * 1e9).round() / 1e9, 1.0, Trigger::Commit, target);
            }
            let value = field.value.as_f64().map(|value| shown_number(value * input.factor)).unwrap_or_default();
            typed_row(&suffix, &label, InputKind::Number, &value, action, &field.name, id)
        }
        InputType::Text | InputType::Array => {
            let value = plain(&field.value);
            if UiText::try_from_str(&value).is_none() {
                return read_only_row(&suffix, &label, clipped(&value));
            }
            if let Some(dimension) = dimension.filter(|_| input.ty == InputType::Array) {
                return units::text_row(&suffix, &named(), dimension, &value, target);
            }
            typed_row(&suffix, &label, InputKind::Text, &value, action, &field.name, id)
        }
    }
}

fn clipped(value: &str) -> String {
    UiText::clipped(value).as_str().to_string()
}

fn typed_row(suffix: &str, label: &str, kind: InputKind, value: &str, action: &str, field: &str, id: &str) -> UiAssemblyResult<BuiltNode> {
    let row_id = format!("{ROOT}.{suffix}");
    let control = ui_id(ui::input(kind).value(ui_text(value)?).commit(ui_text("blur")?), format!("{row_id}.input"))?;
    control_row(&row_id, &clipped(label), ui_build(bind_on(control, Trigger::Commit, action, field, id)?)?)
}

/// 📋️ A list field: one row per member with its removal, and the control that adds another.
fn list_section(builder: PanelTreeBuilder, windows: &TreeWindows<'_>, view: &EnergyModelView<'_>, family: &Family, field: &Field, id: &str, locale: Locale) -> UiAssemblyResult<PanelTreeBuilder> {
    let members: Vec<DslValue> = field.value.as_array().map(<[DslValue]>::to_vec).unwrap_or_default();
    let kinds = field.input.as_ref().map(|input| input.references.clone()).unwrap_or_else(|| catalogue::reference_kinds(&family.family, &field.name));
    let options = catalogue::targets(view, &kinds, locale);
    let key = format!("{ROOT}.entity.{}", field.name);
    let by_position = matches!(field.name.as_str(), "layer_material_ids" | "rules");
    let title = format!("{} ({})", caption(family, field, locale), members.len());
    let positions: Vec<usize> = (0..members.len() + 1).collect();
    builder.window_section(windows, &key, Some(semio_ui_contract::Label(UiText::clipped(&title))), true, &positions, |at| {
        let row_id = format!("{key}.{at}");
        let remove = format!("remove:{}", field.name);
        let Some(member) = members.get(*at) else {
            let add = format!("add:{}", field.name);
            return match field.name.as_str() {
                "rules" => verb_row(&row_id, say(locale, "Add a rule for the whole year", "Regel für das ganze Jahr hinzufügen"), None, SET_ENTITY_FIELD_ACTION_ID, &[("field", &add), ("target", id), ("value", "")]),
                "holiday_dates" => typed_row(&format!("entity.{}.add", field.name), say(locale, "Add holiday (year-month-day)", "Feiertag hinzufügen (Jahr-Monat-Tag)"), InputKind::Text, "", SET_ENTITY_FIELD_ACTION_ID, &add, id),
                _ if referable(&kinds) => {
                    let mut choices = vec![(String::new(), say(locale, "Choose to add", "Zum Hinzufügen wählen").to_string())];
                    choices.extend(options.clone());
                    reference_row(windows, &format!("entity.{}.add", field.name), say(locale, "Add", "Hinzufügen"), "", choices, SET_ENTITY_FIELD_ACTION_ID, &add, id)
                }
                _ => {
                    let held: Vec<String> = members.iter().map(plain).collect();
                    let mut choices = vec![(String::new(), say(locale, "Choose to add", "Zum Hinzufügen wählen").to_string())];
                    choices.extend(catalogue::component_choices(view, &family.family, &field.name, &held, locale));
                    reference_row(windows, &format!("entity.{}.add", field.name), say(locale, "Add", "Hinzufügen"), "", choices, SET_ENTITY_FIELD_ACTION_ID, &add, id)
                }
            };
        };
        let value = match member {
            DslValue::Array(parts) => parts.iter().map(plain).collect::<Vec<_>>().join("-"),
            other => plain(other),
        };
        let named = options.iter().find(|(option, _)| *option == value || option.strip_prefix('s') == Some(value.as_str())).map_or_else(|| if referable(&kinds) || matches!(field.name.as_str(), "rules" | "holiday_dates") { value.clone() } else { catalogue::component_label(&value, locale) }, |(_, name)| name.clone());
        let operand = if by_position { at.to_string() } else { value };
        let label = format!("{} · {named}", at + 1);
        verb_row(&row_id, &label, Some(say(locale, "Remove", "Entfernen").to_string()), SET_ENTITY_FIELD_ACTION_ID, &[("field", &remove), ("target", id), ("value", &operand)])
    })
}

/// 🗓️ The seven day slots of a weekly schedule, Sunday first.
fn week_rows(windows: &TreeWindows<'_>, view: &EnergyModelView<'_>, field: &Field, id: &str, locale: Locale) -> UiAssemblyResult<UiFixedList<BuiltNode>> {
    let days = [("Sunday", "Sonntag"), ("Monday", "Montag"), ("Tuesday", "Dienstag"), ("Wednesday", "Mittwoch"), ("Thursday", "Donnerstag"), ("Friday", "Freitag"), ("Saturday", "Samstag")];
    let options = catalogue::targets(view, &["dailySchedule".to_string()], locale);
    let mut rows = UiFixedList::default();
    for (slot, (day, value)) in days.iter().zip(field.value.as_array().unwrap_or(&[])).enumerate() {
        let current = reference_value(value, &options);
        push(&mut rows, reference_row(windows, &format!("entity.{}.{slot}", field.name), say(locale, day.0, day.1), &current, options.clone(), SET_ENTITY_FIELD_ACTION_ID, &format!("{}:{slot}", field.name), id))?;
    }
    Ok(rows)
}

fn is_list(family: &Family, field: &Field) -> bool {
    field.members || (family.family == "annual" && matches!(field.name.as_str(), "rules" | "holiday_dates"))
}

/// 🗂️ The whole form of a family the hand-written sections do not cover.
pub(super) fn family_sections(mut builder: PanelTreeBuilder, windows: &TreeWindows<'_>, view: &EnergyModelView<'_>, family: &Family, index: usize, id: &str, locale: Locale, system: UnitSystem) -> UiAssemblyResult<PanelTreeBuilder> {
    let row = catalogue::row(view, &family.family, index).ok_or_else(|| ui_error("ui.document"))?;
    let fields = catalogue::fields(family, &row);
    let plain_fields: Vec<&Field> = fields.iter().filter(|field| !is_list(family, field) && !(family.family == "weekly" && field.name == "daily_schedule_ids")).collect();
    let title = catalogue::title(view, family, &row, index, locale);
    builder = builder.window_section(windows, &format!("{ROOT}.entity"), Some(semio_ui_contract::Label(UiText::clipped(&title))), true, &plain_fields, |field| field_row(windows, view, family, field, id, locale, system))?;
    for field in &fields {
        if is_list(family, field) {
            builder = list_section(builder, windows, view, family, field, id, locale)?;
        } else if family.family == "weekly" && field.name == "daily_schedule_ids" {
            builder = builder.section(format!("{ROOT}.entity.week"), Some(ui_label(say(locale, "Days", "Tage"))?), true, week_rows(windows, view, field, id, locale)?)?;
        }
    }
    Ok(builder)
}

/// 🚦️ The note a family carries while a run does not take all of it at face value.
pub(super) fn coverage_section(builder: PanelTreeBuilder, family: &Family, locale: Locale) -> UiAssemblyResult<PanelTreeBuilder> {
    let Some(note) = catalogue::family_note(&family.family, locale) else { return Ok(builder) };
    let mut rows = UiFixedList::default();
    push(&mut rows, read_only_row("coverage.family", family.plural.get(locale), note))?;
    builder.section(format!("{ROOT}.coverage"), Some(ui_label(say(locale, "Simulation", "Simulation"))?), true, rows)
}

/// ↔️ Connects a selected surface with an adjacent one.
pub(super) fn adjacency_section(builder: PanelTreeBuilder, windows: &TreeWindows<'_>, view: &EnergyModelView<'_>, id: &str, locale: Locale) -> UiAssemblyResult<PanelTreeBuilder> {
    let mut choices = vec![(String::new(), say(locale, "Choose to connect", "Zum Verbinden wählen").to_string())];
    choices.extend(catalogue::targets(view, &["surface".to_string()], locale).into_iter().filter(|(target, _)| target != id));
    let mut rows = UiFixedList::default();
    push(&mut rows, reference_row(windows, "adjacency.add", say(locale, "Adjacent surface", "Angrenzende Fläche"), "", choices, SET_ENTITY_FIELD_ACTION_ID, "add:adjacent", id))?;
    builder.section(format!("{ROOT}.adjacency"), Some(ui_label(say(locale, "Adjacency", "Nachbarschaft"))?), false, rows)
}

/// 🎯️ The verbs of a selected entity: what can be added next to or inside it, and its removal.
pub(super) fn entity_actions(builder: PanelTreeBuilder, windows: &TreeWindows<'_>, family: &Family, id: &str, locale: Locale) -> UiAssemblyResult<PanelTreeBuilder> {
    let inside: &[&str] = match family.family.as_str() {
        "zones" => &["surfaces", "spaces", "people", "lighting", "equipment", "infiltrations", "mechanical_ventilations", "thermostats", "humidistats", "ideal_loads", "zone_equipment", "daylight_zones", "sizing_objects", "room_air_models"],
        "surfaces" => &["fenestrations", "adjacency_pairs"],
        "air_loops" => &["outdoor_air_systems", "setpoint_managers"],
        "ideal_loads" => &["faults"],
        _ => &[],
    };
    let mut offered: Vec<&Family> = vec![family];
    offered.extend(inside.iter().filter_map(|key| catalogue::family(key)));
    let mut positions: Vec<usize> = (0..offered.len()).collect();
    positions.push(offered.len());
    let delete = match family.family.as_str() {
        "zones" => Some((DELETE_ZONE_ACTION_ID, "zone")),
        "surfaces" => Some((DELETE_SURFACE_ACTION_ID, "surface")),
        _ => None,
    };
    builder.window_section(windows, &format!("{ROOT}.actions"), Some(ui_label(say(locale, "Actions", "Aktionen"))?), true, &positions, |at| match offered.get(*at) {
        Some(other) => {
            let name = other.label.get(locale);
            let label = format!("{}: {name}", say(locale, "Add", "Hinzufügen"));
            verb_row(&format!("{ROOT}.actions.add.{}", other.family), &label, None, CREATE_ENTITY_ACTION_ID, &[("family", &other.family), ("name", name), ("parent", id)])
        }
        None => {
            let row_id = format!("{ROOT}.actions.delete");
            let label = say(locale, "Delete", "Löschen");
            match delete {
                Some((action, key)) => verb_row(&row_id, label, None, action, &[(key, id)]),
                None => verb_row(&row_id, label, None, DELETE_ENTITY_ACTION_ID, &[("target", id)]),
            }
        }
    })
}

/// 📚️ The library entries that fit: those a zone takes while one is selected, else the ones that stand alone.
pub(super) fn library_section(builder: PanelTreeBuilder, windows: &TreeWindows<'_>, zone: Option<&str>, locale: Locale) -> UiAssemblyResult<PanelTreeBuilder> {
    let entries: Vec<&library::Item> = library::items().iter().filter(|item| item.zone == zone.is_some()).collect();
    let parent = zone.unwrap_or("");
    builder.window_section(windows, &format!("{ROOT}.library"), Some(ui_label(say(locale, "Library", "Bibliothek"))?), false, &entries, |item| {
        let source = match &item.note {
            Some(note) => format!("{} {} {}", say(locale, "Source:", "Quelle:"), item.source, note.get(locale)),
            None => format!("{} {}", say(locale, "Source:", "Quelle:"), item.source),
        };
        verb_row(&format!("{ROOT}.library.{}", item.item), item.label.get(locale), Some(clipped(&source)), INSERT_LIBRARY_ITEM_ACTION_ID, &[("item", &item.item), ("language", language(locale)), ("parent", parent)])
    })
}

/// ➕️ One add verb per family, under the family's group.
pub(super) fn add_section(builder: PanelTreeBuilder, windows: &TreeWindows<'_>, locale: Locale) -> UiAssemblyResult<PanelTreeBuilder> {
    let entries: Vec<&Family> = catalogue::families().iter().collect();
    builder.window_section(windows, &format!("{ROOT}.add"), Some(ui_label(say(locale, "Add", "Hinzufügen"))?), false, &entries, |family| {
        let name = family.label.get(locale);
        let group = catalogue::groups().iter().find(|group| group.group == family.group).map(|group| group.label.get(locale).to_string());
        verb_row(&format!("{ROOT}.add.{}", family.family), name, group, CREATE_ENTITY_ACTION_ID, &[("family", &family.family), ("name", name), ("parent", "")])
    })
}

/// 👆️ A row that selects `target` when activated.
fn select_row_of(row_id: &str, label: &str, view: &EnergyModelView<'_>, target: &str) -> UiAssemblyResult<BuiltNode> {
    let row = ui::tree_item(semio_ui_contract::Label(UiText::clipped(label)));
    let mut row = ui_id(row, row_id)?;
    if let Some((family, _)) = catalogue::resolve(view, target) {
        let picks = DslValue::Array(vec![DslValue::object([("granularity".to_string(), DslValue::String(family.granularity.clone())), ("id".to_string(), DslValue::String(target.to_string()))])]);
        let picks = semio_framework_pack_json::to_json_string(&picks);
        let map = args(&[("domainId", ENERGY_MODEL_INTERACTION_DOMAIN), ("merge", "replace"), ("method", "pick"), ("targets", &picks)])?;
        row = row.target(row_target(ENERGY_MODEL_EDITOR_CONTROLLER_ID, Some(map), Some(INTERACTION_SELECT_ACTION_ID))?);
    }
    ui_build(row)
}

/// 🩺️ The live problems of the model; activating one selects the entity it names.
pub(super) fn problems_section(builder: PanelTreeBuilder, windows: &TreeWindows<'_>, view: &EnergyModelView<'_>, key: Option<&catalogue::findings::cache::RevisionKey>, locale: Locale) -> UiAssemblyResult<PanelTreeBuilder> {
    let found = catalogue::findings::cache::problems_for(key, view);
    let title = format!("{} ({})", say(locale, "Problems", "Probleme"), found.len());
    let positions: Vec<usize> = (0..found.len().max(1)).collect();
    builder.window_section(windows, &format!("{ROOT}.problems"), Some(ui_label(&title)?), true, &positions, |at| match found.get(*at) {
        Some(problem) => select_row_of(&format!("{ROOT}.problems.{at}"), if locale == Locale::De { &problem.de } else { &problem.en }, view, &problem.target),
        None => read_only_row("problems.none", say(locale, "Model", "Modell"), say(locale, "No problems", "Keine Probleme")),
    })
}

/// 🌡️ The ground temperatures: twelve months below the building and shallow, and the deep value.
pub(super) fn ground_section(builder: PanelTreeBuilder, windows: &TreeWindows<'_>, view: &EnergyModelView<'_>, locale: Locale, system: UnitSystem) -> UiAssemblyResult<PanelTreeBuilder> {
    let ground = view.ground_temperature;
    let slots: Vec<usize> = (0..25).collect();
    let building = *ground.building_surface_c.get();
    let shallow = *ground.shallow_c.get();
    builder.window_section(windows, &format!("{ROOT}.ground"), Some(ui_label(units::caption(say(locale, "Ground temperature", "Bodentemperatur"), Dimension::Temperature, system))?), false, &slots, |slot| {
        let (label, value, field) = match *slot {
            0 => (say(locale, "Deep", "Tief").to_string(), ground.deep_c, "deep".to_string()),
            month @ 1..=12 => (format!("{} {month}", say(locale, "Below building, month", "Unter dem Gebäude, Monat")), building[month - 1], format!("building:{month}")),
            other => {
                let month = other - 12;
                (format!("{} {month}", say(locale, "Shallow, month", "Oberflächennah, Monat")), shallow[month - 1], format!("shallow:{month}"))
            }
        };
        units::number_row(&format!("ground.{slot}"), &label, Dimension::Temperature, (value * 1e9).round() / 1e9, 1.0, Trigger::Commit, units::Target { system, action: SET_ENTITY_FIELD_ACTION_ID, field: &field, id: Some("ground") })
    })
}
