//! 🧾️ Typed, unit-aware properties inspector of the norm app surface, replacing the blind value-tree walker. See [`super`].

use crate::*;
use semio_framework_value::DslValue;
use semio_s_plugin_norm_structural_scene::projection::SITE_ENTITY;

#[path = "🎛️controls/🦀️.rs"]
mod controls;
pub use controls::*;


#[path = "🗃️bulk-inspector/🦀️.rs"]
mod bulk_inspector;
pub use bulk_inspector::*;

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;

//#region 🧾️Options
/// 🧾️ Window-level inspector options: the unit system, the disclosure tier, whether clause rows open the clause panel, the outliner state fed by the host and the selected check whose parameters get a section.
#[derive(Clone, Debug, PartialEq)]
pub struct InspectorOptions {
    pub preset: UnitSystem,
    pub tier: Tier,
    pub clause_links: bool,
    pub unit_picker: bool,
    pub outliner: OutlinerState,
    pub annex_parameters: Option<AnnexParametersView>,
    pub check: Option<usize>,
}

impl InspectorOptions {
    /// 🧾️ Options with the two choices every window must make explicitly (unit system and disclosure tier); the remaining fields start empty.
    pub fn new(preset: UnitSystem, tier: Tier) -> Self {
        Self { preset, tier, clause_links: false, unit_picker: false, outliner: OutlinerState::default(), annex_parameters: None, check: None }
    }
}

/// 🏳️ Which registry rows the inspector lists as "Annex parameters": the id prefix of the family (`ndp.en1993.`) and the annex of the document; [`render_inspector`] derives it from the family and the document when unset.
#[derive(Clone, Debug, PartialEq)]
pub struct AnnexParametersView {
    pub prefix: String,
    pub annex: semio_s_plugin_norm_compliance::AnnexChoice,
}

struct InspectorContext<'a, 'w> {
    outliner: OutlinerContext<'a, 'w>,
    meta_fn: Option<NormFieldMetaFn>,
    preset: UnitSystem,
    tier: Tier,
    clause_links: bool,
    root: &'a DslValue,
    pinned: Option<String>,
    opened: Option<String>,
    site: bool,
}
//#endregion 🧾️Options

//#region 🧾️FieldViews
fn leaf_key(path: &str) -> &str {
    path.rsplit('.').next().unwrap_or(path)
}

fn collection_options(root: &DslValue, name: &str) -> Vec<FieldOption> {
    let DslValue::Object(entries) = root else { return Vec::new() };
    let Some((_, DslValue::Array(items))) = entries.iter().find(|(key, _)| key == name) else { return Vec::new() };
    items.iter().enumerate().filter(|(_, item)| !entity_id(item).is_empty()).map(|(index, item)| FieldOption { value: entity_id(item), label: entity_title(item, index) }).collect()
}

fn reference_collection(root: &DslValue, key: &str) -> Option<String> {
    let stem = key.strip_suffix("Id")?;
    let DslValue::Object(entries) = root else { return None };
    [format!("{stem}s"), format!("{stem}es"), stem.to_string()].into_iter().find(|name| entries.iter().any(|(key, value)| key == name && matches!(value, DslValue::Array(_))))
}

fn choice_options(choices: &[NormFieldChoice], locale: Locale) -> Vec<FieldOption> {
    choices.iter().map(|choice| FieldOption { value: choice.value.to_string(), label: chrome(choice.label_en, choice.label_de, locale) }).collect()
}

fn inferred_control(key: &str, value: &DslValue, root: &DslValue) -> FieldControl {
    match value {
        DslValue::Bool(_) => FieldControl::Toggle,
        DslValue::Number(number) if number.is_integer() => FieldControl::Int,
        DslValue::Number(_) => FieldControl::Quantity { unit: UnitDisplay::plain() },
        _ => match reference_collection(root, key) {
            Some(to) => FieldControl::EntityRef { options: collection_options(root, &to), to },
            None => FieldControl::Text,
        },
    }
}

/// 🧾️ Resolves how a document value is edited from its field spec (kind, unit, range, step, help, clause, annex parameter), falling back to the value type and the surrounding entity collections.
pub fn field_view(path: &str, value: &DslValue, root: &DslValue, locale: Locale, meta_fn: Option<NormFieldMetaFn>, system: UnitSystem) -> FieldView {
    let spec = resolve_row_meta(path, root, meta_fn);
    let label = field_label(path, spec, locale);
    let unit = spec.and_then(|spec| UnitDisplay::of_spec(&spec, system));
    let control = match (spec.map(|spec| spec.kind), unit) {
        (_, Some(unit)) => FieldControl::Quantity { unit },
        (Some(FieldKind::Text), _) => FieldControl::Text,
        (Some(FieldKind::Bool), _) => FieldControl::Toggle,
        (Some(FieldKind::Int), _) => FieldControl::Int,
        (Some(FieldKind::Choice(choices)), _) => FieldControl::Choice(choice_options(choices, locale)),
        (Some(FieldKind::EntityRef { to }), _) => FieldControl::EntityRef { to: to.to_owned(), options: collection_options(root, to) },
        _ => inferred_control(leaf_key(path), value, root),
    };
    let mut view = FieldView::new(path, label, control);
    view.read_only = spec.is_none_or(|spec| spec.read_only);
    view.precision = match (&view.control, spec) {
        (FieldControl::Int, _) => 0,
        (_, Some(spec)) => u16::from(spec.precision),
        _ => 3,
    };
    if let Some(spec) = spec {
        view.range = spec.range.map(|range| (range.min, range.max));
        view.soft_range = spec.soft_range.map(|range| (range.min, range.max));
        view.step = spec.step;
        view.help = spec.help.map(|help| help.resolve(locale).to_owned());
        view.clause = spec.clause;
        view.ndp = spec.ndp.map(|ndp| NdpBadge { symbol: ndp.symbol.to_owned(), clause: ndp.clause, default: ndp.default });
    }
    view
}

fn scalar_text(value: &DslValue) -> String {
    match value {
        DslValue::String(text) => text.clone(),
        DslValue::Bool(on) => on.to_string(),
        DslValue::Number(number) => number.as_f64().to_string(),
        _ => String::new(),
    }
}

/// 👀️ Whether the inspector draws a field at all: its condition over the sibling fields holds and the tier reaches it.
pub fn shown_in(spec: Option<FieldSpec>, siblings: &[(String, DslValue)], tier: Tier) -> bool {
    let Some(spec) = spec else { return true };
    let predicate = spec.visible_if.is_none_or(|predicate| {
        let equal = siblings.iter().find(|(key, _)| key == predicate.path).is_some_and(|(_, value)| scalar_text(value) == predicate.value);
        equal == (predicate.op == PredicateOp::Equals)
    });
    predicate && spec.tier.rank() <= tier.rank()
}
//#endregion 🧾️FieldViews

//#region 🧾️Render
fn si_hint(field: &FieldView, value: &DslValue, locale: Locale) -> Option<String> {
    match (&field.control, value) {
        (FieldControl::Quantity { unit }, DslValue::Number(number)) if unit.factor != 1.0 => Some(format!("SI: {} {}", format_number(number.as_f64(), 6, locale), unit.si)),
        _ => None,
    }
}

fn field_row(context: &InspectorContext<'_, '_>, field: &FieldView, value: &DslValue) -> UiAssemblyResult<BuiltNode> {
    let locale = context.outliner.locale;
    let controller_id = context.outliner.controller_id;
    let row_id = format!("norm-inputs.{}", field.path);
    let badge = field.ndp.as_ref().map(|ndp| format!(" [NDP {}]", ndp.symbol)).unwrap_or_default();
    let mut item = ui::tree_item(norm_ui_label(format!("{}{badge}", field.labelled()))?).try_id(&row_id).map_err(|_| ui_error("ui.node.id"))?;
    if let Some(description) = field.help.clone().or_else(|| si_hint(field, value, locale)) {
        item = item.description(ui_text(description)?);
    }
    for control in field_controls(field, value, &row_id, controller_id, locale, context.outliner.windows)? {
        item = item.try_child(control).map_err(|_| ui_error("ui.node.child"))?;
    }
    let optional_measurement = (field.path.starts_with("zones[") && field.path.contains(".localThermalComfort."))
        || (field.path.starts_with("ventSystems[") && (field.path.ends_with(".inspectionEvidence.supplyAirflowM3H")
            || field.path.ends_with(".inspectionEvidence.extractAirflowM3H")));
    if controller_id == "s.norm-energy.din16798@1/*#editor" && optional_measurement && matches!(value, DslValue::Number(_)) && !field.read_only {
        let args = action_args_map(vec![("path", ui_value_text(&field.path)?), ("value", UiValue::Null)])?;
        let clear = tree_item_with_action(format!("{row_id}.clear"), norm_ui_label(chrome("Clear measurement", "Messwert löschen", locale))?, None, norm_action(controller_id, "setField", Some(args))?)?;
        item = item.try_child(clear).map_err(|_| ui_error("ui.node.child"))?;
    }
    if let Some(message) = if let DslValue::Number(number) = value { field.violation(number.as_f64(), locale) } else { None } {
        item = item.try_child(tree_item_desc(format!("{row_id}.violation"), norm_ui_label(message)?, None)?).map_err(|_| ui_error("ui.node.child"))?;
    }
    if let Some(clause) = field.clause.or(field.ndp.as_ref().map(|ndp| ndp.clause)) {
        let clause = ClauseId::new(clause.family, clause.part, clause.section);
        item = item.try_child(clause_link_row(format!("{row_id}.clause"), &clause, locale, context.clause_links.then_some(controller_id))?).map_err(|_| ui_error("ui.node.child"))?;
    }
    if let Some(default) = field.ndp.as_ref().and_then(|ndp| ndp.default).filter(|_| !field.read_only) {
        if !matches!(value, DslValue::Number(number) if (number.as_f64() - default).abs() < f64::EPSILON) {
            let args = action_args_map(vec![("path", ui_value_text(&field.path)?), ("value", UiValue::Number(default))])?;
            let reset = tree_item_with_action(format!("{row_id}.ndp-reset"), norm_ui_label(chrome("Reset to annex default", "Auf Anhangswert zurücksetzen", locale))?, None, norm_action(controller_id, "setField", Some(args))?)?;
            item = item.try_child(reset).map_err(|_| ui_error("ui.node.child"))?;
        }
    }
    if let Some(feedback) = field_feedback(context.outliner.report, &field.path, locale) {
        item = item.try_child(utilization_bar(format!("{row_id}.utilisation"), feedback.status, feedback.utilization, &feedback.title, locale)?).map_err(|_| ui_error("ui.node.child"))?;
        if let Some(chip) = &feedback.remedy {
            let mut chip = chip.clone();
            chip.applicable &= !field.read_only;
            item = item.try_child(remedy_chip(format!("{row_id}.remedy"), &chip, controller_id, locale)?).map_err(|_| ui_error("ui.node.child"))?;
            if chip.applicable && controller_is_live(controller_id) {
                item = item.try_child(preview_row(format!("{row_id}.remedy.preview"), &chip.check_id, chip.remedy_index, 0, &chip.action, controller_id, locale)?).map_err(|_| ui_error("ui.node.child"))?;
                item = item.try_child(clear_preview_row(format!("{row_id}.remedy.preview-clear"), controller_id, locale)?).map_err(|_| ui_error("ui.node.child"))?;
            }
        }
    }
    item.try_build().map_err(|_| ui_error("ui.node.build"))
}

fn entries_section(context: &InspectorContext<'_, '_>, path: &str, label: String, entries: &[(String, DslValue)], default_open: bool, depth: usize) -> UiAssemblyResult<BuiltNode> {
    let locale = context.outliner.locale;
    let child_path_of = |key: &String| if path.is_empty() { key.clone() } else { format!("{path}.{key}") };
    let inspection_missing = ("inspectionEvidence".to_string(), DslValue::Null);
    let local_missing = ("localThermalComfort".to_string(), DslValue::Null);
    let hourly_missing = ("hourlyComfort".to_string(), DslValue::Null);
    let mut pairs: Vec<(&String, &DslValue)> = entries.iter().filter(|(key, _)| shown_in(resolve_field_meta(&child_path_of(key), context.meta_fn), entries, context.tier)).map(|(key, child)| (key, child)).collect();
    if context.outliner.controller_id == "s.norm-energy.din16798@1/*#editor" && path.starts_with("zones[") && path.ends_with(']') && !path.contains("].") {
        for entry in [&local_missing, &hourly_missing] {
            if !entries.iter().any(|(key, _)| key == &entry.0) { pairs.push((&entry.0, &entry.1)); }
        }
    }
    if context.outliner.controller_id == "s.norm-energy.din16798@1/*#editor" && path.starts_with("ventSystems[") && path.ends_with(']') && !path.contains("].") && !entries.iter().any(|(key, _)| key == &inspection_missing.0) {
        pairs.push((&inspection_missing.0, &inspection_missing.1));
    }
    tree_window_section_or_placeholder(
        context.outliner.windows,
        &inputs_section_id(if path.is_empty() && context.site { SITE_ENTITY } else { path }),
        norm_ui_label(format!("{label} ({})", pairs.len()))?,
        default_open,
        &pairs,
        |(key, child)| {
            render_node(context, &child_path_of(key), child, depth + 1)
        },
        norm_ui_label(chrome("Empty object", "Leeres Objekt", locale))?,
    )
}

fn scalar_list(context: &InspectorContext<'_, '_>, path: &str, label: String, items: &[DslValue], depth: usize) -> UiAssemblyResult<BuiltNode> {
    let locale = context.outliner.locale;
    let controller_id = context.outliner.controller_id;
    let indexed: Vec<(usize, &DslValue)> = items.iter().enumerate().collect();
    let section_id = inputs_section_id(path);
    let list = tree_window_section_or_placeholder(
        context.outliner.windows,
        &section_id,
        norm_ui_label(format!("{label} ({})", items.len()))?,
        false,
        &indexed,
        |(index, child)| {
            let child_path = list_element_path(path, child, *index);
            let remove_args = action_args_map(vec![("path", ui_value_text(path)?), ("index", UiValue::Number(*index as f64))])?;
            let mut row = UiFixedList::default();
            row.try_push(render_node(context, &child_path, child, depth + 1)?).map_err(|_| ui_error("ui.fixed-capacity"))?;
            if context.meta_fn.and_then(|lookup| lookup(path)).is_some_and(|meta| meta.can_remove) {
            row.try_push(tree_item_with_action(format!("norm-inputs.{path}.remove-{index}"), norm_ui_label(chrome("Remove", "Entfernen", locale))?, None, norm_action(controller_id, "removeItem", Some(remove_args))?)?).map_err(|_| ui_error("ui.fixed-capacity"))?;
            }
            tree_group(format!("norm-inputs.{path}.row-{index}"), norm_ui_label(list_element_selector(child, *index))?, false, row)
        },
        norm_ui_label(chrome("Empty list", "Leere Liste", locale))?,
    )?;
    if !context.outliner.windows.is_open(&section_id, false) {
        return Ok(list);
    }
    let mut children = UiFixedList::default();
    children.try_push(list).map_err(|_| ui_error("ui.fixed-capacity"))?;
    if context.meta_fn.and_then(|lookup| lookup(path)).is_some_and(|meta| meta.can_insert) {
    let insert_args = action_args_map(vec![("path", ui_value_text(path)?), ("index", UiValue::Number(items.len() as f64))])?;
    let add = tree_item_with_action(format!("norm-inputs.{path}.add"), norm_ui_label(chrome("Add item", "Eintrag hinzufügen", locale))?, None, norm_action(controller_id, "insertItem", Some(insert_args))?)?;
        children.try_push(add).map_err(|_| ui_error("ui.fixed-capacity"))?;
    }
    tree_group(format!("norm-inputs.{path}.editor"), norm_ui_label(label)?, true, children)
}

fn hourly_comfort_summary(context: &InspectorContext<'_, '_>, path: &str, value: &DslValue) -> UiAssemblyResult<BuiltNode> {
    let locale = context.outliner.locale;
    let count = value.get("samples").and_then(DslValue::as_array).map_or(0, |samples| samples.len());
    let present = matches!(value, DslValue::Object(_));
    let description = if present {
        format!("{}: {count}", chrome("Hourly samples", "Stundenwerte", locale))
    } else {
        chrome("No hourly evidence recorded. A year of hourly values cannot be entered here yet.", "Kein Stundennachweis erfasst. Ein Jahr mit Stundenwerten lässt sich hier noch nicht eingeben.", locale)
    };
    let mut rows = UiFixedList::default();
    rows.try_push(tree_item_desc(format!("norm-inputs.{path}.summary"), norm_ui_label(chrome("Hourly comfort evidence", "Stundennachweis zum Raumklima", locale))?, Some(description))?).map_err(|_| ui_error("ui.fixed-capacity"))?;
    if present {
        let args = action_args_map(vec![("path", ui_value_text(path)?), ("value", UiValue::Null)])?;
        rows.try_push(tree_item_with_action(format!("norm-inputs.{path}.clear"), norm_ui_label(chrome("Remove hourly evidence", "Stundennachweis entfernen", locale))?, None, norm_action(context.outliner.controller_id, "setField", Some(args))?)?).map_err(|_| ui_error("ui.fixed-capacity"))?;
    }
    tree_group(format!("norm-inputs.{path}"), norm_ui_label(chrome("Hourly comfort", "Stündliches Raumklima", locale))?, true, rows)
}

fn local_thermal_comfort(context: &InspectorContext<'_, '_>, path: &str, value: &DslValue, depth: usize) -> UiAssemblyResult<BuiltNode> {
    let locale = context.outliner.locale;
    let label = chrome("Local thermal comfort evidence", "Nachweis der lokalen thermischen Behaglichkeit", locale);
    let mut rows = UiFixedList::default();
    if let DslValue::Object(entries) = value {
        rows.try_push(entries_section(context, path, label.clone(), entries, true, depth)?).map_err(|_| ui_error("ui.fixed-capacity"))?;
        let args = action_args_map(vec![("path", ui_value_text(path)?), ("value", UiValue::Null)])?;
        rows.try_push(tree_item_with_action(format!("norm-inputs.{path}.remove"), norm_ui_label(chrome("Remove local comfort evidence", "Nachweis der lokalen Behaglichkeit entfernen", locale))?, None, norm_action(context.outliner.controller_id, "setField", Some(args))?)?).map_err(|_| ui_error("ui.fixed-capacity"))?;
    } else {
        let initial = action_args_map(vec![
            ("occupiedZoneBasis", ui_value_text("")?),
            ("headAirTemperatureC", UiValue::Null), ("ankleAirTemperatureC", UiValue::Null), ("floorSurfaceTemperatureC", UiValue::Null),
            ("warmCeilingAsymmetryK", UiValue::Null), ("coolWallAsymmetryK", UiValue::Null), ("coolCeilingAsymmetryK", UiValue::Null), ("warmWallAsymmetryK", UiValue::Null),
        ])?;
        let args = action_args_map(vec![("path", ui_value_text(path)?), ("value", initial)])?;
        rows.try_push(tree_item_with_action(format!("norm-inputs.{path}.add"), norm_ui_label(chrome("Add local comfort evidence", "Nachweis der lokalen Behaglichkeit hinzufügen", locale))?, None, norm_action(context.outliner.controller_id, "setField", Some(args))?)?).map_err(|_| ui_error("ui.fixed-capacity"))?;
    }
    tree_group(format!("norm-inputs.{path}.editor"), norm_ui_label(label)?, true, rows)
}

fn inspection_evidence(context: &InspectorContext<'_, '_>, path: &str, value: &DslValue, depth: usize) -> UiAssemblyResult<BuiltNode> {
    let locale = context.outliner.locale;
    let label = chrome("Inspection evidence", "Inspektionsnachweise", locale);
    let mut rows = UiFixedList::default();
    let (verb, en, de, next) = if let DslValue::Object(entries) = value {
        rows.try_push(entries_section(context, path, label.clone(), entries, true, depth)?).map_err(|_| ui_error("ui.fixed-capacity"))?;
        ("remove", "Remove inspection evidence", "Inspektionsnachweise entfernen", UiValue::Null)
    } else {
        let initial = action_args_map(vec![
            ("originalDocuments", ui_value_text("unknown")?), ("subsequentAlterations", ui_value_text("unknown")?),
            ("originalDocumentsBasis", ui_value_text("")?), ("subsequentAlterationsBasis", ui_value_text("")?),
            ("designDocumentation", ui_value_text("")?), ("systemCharacteristics", ui_value_text("")?),
            ("operationsAndMaintenance", ui_value_text("")?), ("visualSurvey", ui_value_text("")?),
            ("inspectionReport", ui_value_text("")?), ("recommendations", ui_value_text("")?),
            ("supplyAirflowM3H", UiValue::Null), ("supplyAirflowReference", ui_value_text("")?),
            ("extractAirflowM3H", UiValue::Null), ("extractAirflowReference", ui_value_text("")?),
        ])?;
        ("add", "Add inspection evidence", "Inspektionsnachweise hinzufügen", initial)
    };
    let args = action_args_map(vec![("path", ui_value_text(path)?), ("value", next)])?;
    rows.try_push(tree_item_with_action(format!("norm-inputs.{path}.{verb}"), norm_ui_label(chrome(en, de, locale))?, None, norm_action(context.outliner.controller_id, "setField", Some(args))?)?).map_err(|_| ui_error("ui.fixed-capacity"))?;
    tree_group(format!("norm-inputs.{path}.editor"), norm_ui_label(label)?, true, rows)
}

/// 🔽️ Whether an object's section starts open: the document while nothing is pinned, and every group of the pinned row.
fn opens_by_default(context: &InspectorContext<'_, '_>, path: &str) -> bool {
    (path.is_empty() && context.pinned.is_none()) || path.rsplit_once('.').is_some_and(|(parent, _)| context.opened.as_deref() == Some(parent))
}

/// 🪆️ Whether `path` lies inside the selected row: its lists start open, so that their rows are in reach.
fn within_opened(context: &InspectorContext<'_, '_>, path: &str) -> bool {
    context.opened.as_deref().is_some_and(|owner| !owner.is_empty() && path.strip_prefix(owner).is_some_and(|rest| rest.starts_with('.')))
}

fn render_node(context: &InspectorContext<'_, '_>, path: &str, value: &DslValue, depth: usize) -> UiAssemblyResult<BuiltNode> {
    if context.outliner.controller_id == "s.norm-energy.din16798@1/*#editor" && path.starts_with("ventSystems[") && path.ends_with(".inspectionEvidence") {
        return inspection_evidence(context, path, value, depth);
    }
    if context.outliner.controller_id == "s.norm-energy.din16798@1/*#editor" && path.starts_with("zones[") && path.ends_with(".localThermalComfort") {
        return local_thermal_comfort(context, path, value, depth);
    }
    if context.outliner.controller_id == "s.norm-energy.din16798@1/*#editor" && path.starts_with("zones[") && path.ends_with(".hourlyComfort") {
        return hourly_comfort_summary(context, path, value);
    }
    let locale = context.outliner.locale;
    if depth > 24 {
        return tree_item_desc(format!("norm-inputs.{path}"), norm_ui_label(path)?, Some("…".into()));
    }
    let meta = resolve_field_meta(path, context.meta_fn);
    let label = field_label(path, meta, locale);
    match value {
        DslValue::Object(entries) => entries_section(context, path, if path.is_empty() { chrome("Document", "Dokument", locale) } else { label }, entries, opens_by_default(context, path), depth),
        DslValue::Array(items) if is_entity_collection(items) => render_collection(&context.outliner, path, &label, items, within_opened(context, path), context.meta_fn, |row| {
            let selected = context.outliner.state.selected.iter().any(|selected| *selected == row.path || (!row.id.is_empty() && *selected == row.id));
            let DslValue::Object(entries) = row.value else { return render_node(context, &row.path, row.value, depth + 1) };
            if context.pinned.as_deref() == Some(row.path.as_str()) {
                return tree_item_desc(format!("norm-inputs.{}.pinned", row.path), norm_ui_label(chrome("Properties", "Eigenschaften", locale))?, Some(chrome("Shown at the top of this window.", "Oben in diesem Fenster angezeigt.", locale).into()));
            }
            entries_section(context, &row.path, chrome("Properties", "Eigenschaften", locale), entries, selected || row.id.is_empty() || is_nested(row), depth + 1)
        }),
        DslValue::Array(items) => scalar_list(context, path, label, items, depth),
        DslValue::Bytes(bytes) => tree_item_desc(format!("norm-inputs.{path}"), norm_ui_label(label)?, Some(format!("{} {}", bytes.len(), chrome("bytes", "Bytes", locale)))),
        scalar => field_row(context, &field_view(path, scalar, context.root, locale, context.meta_fn, context.preset), scalar),
    }
}

/// 📏️ The unit picker: one row per unit system (the chosen one marked) writing the view lane through `viewportAct`; the document stays in its stored units.
fn unit_picker(chosen: UnitSystem, locale: Locale, controller_id: &'static str) -> UiAssemblyResult<BuiltNode> {
    let mut rows = UiFixedList::default();
    for (key, en, de, system) in [("engineering", "Engineering units (mm, kN, MPa)", "Ingenieureinheiten (mm, kN, MPa)", UnitSystem::Engineering), ("si", "SI base units (m, N, Pa)", "SI-Basiseinheiten (m, N, Pa)", UnitSystem::Si)] {
        let args = action_args_map(vec![("action", ui_value_text(VIEW_ACTION_UNITS)?), ("text", ui_value_text(key)?)])?;
        let label = format!("{} {}", if system == chosen { "●" } else { "○" }, chrome(en, de, locale));
        rows.try_push(tree_item_with_action(format!("norm-inputs.units.{key}"), norm_ui_label(label)?, None, norm_action(controller_id, "viewportAct", Some(args))?)?).map_err(|_| ui_error("ui.fixed-capacity"))?;
    }
    tree_group("norm-inputs.units".to_string(), norm_ui_label(chrome("Units", "Einheiten", locale))?, true, rows)
}

/// 🏳️ Registry text of a value: the number with its unit, the table or formula text, or a dash when the annex gives none.
fn ndp_value_text(value: semio_s_plugin_norm_compliance::NdpValue, unit: &str, locale: Locale) -> String {
    match value {
        semio_s_plugin_norm_compliance::NdpValue::Number(number) if unit.is_empty() => format_number(number, 6, locale),
        semio_s_plugin_norm_compliance::NdpValue::Number(number) => format!("{} {unit}", format_number(number, 6, locale)),
        semio_s_plugin_norm_compliance::NdpValue::Text(text) => text.to_string(),
        semio_s_plugin_norm_compliance::NdpValue::Unset => "—".to_string(),
    }
}

/// 🏳️ Numeric document fields bound to a registry id through `FieldSpec.ndp.id`: (id, path, stored value).
fn bound_fields(context: &InspectorContext<'_, '_>, path: &str, value: &DslValue, out: &mut Vec<(&'static str, String, f64)>, depth: usize) {
    if depth > 24 {
        return;
    }
    match value {
        DslValue::Object(entries) => {
            for (key, child) in entries {
                bound_fields(context, &if path.is_empty() { key.clone() } else { format!("{path}.{key}") }, child, out, depth + 1);
            }
        }
        DslValue::Array(items) => {
            for (index, child) in items.iter().enumerate() {
                bound_fields(context, &list_element_path(path, child, index), child, out, depth + 1);
            }
        }
        DslValue::Number(number) => {
            if let Some(id) = resolve_field_meta(path, context.meta_fn).filter(|spec| !spec.read_only).and_then(|spec| spec.ndp).and_then(|ndp| ndp.id) {
                out.push((id, path.to_string(), number.as_f64()));
            }
        }
        _ => {}
    }
}

/// 🏳️ The "Annex parameters" section: every registry row of the family with its symbol and clause, the active value of the document annex, the EN and DE values, the verified or unverified badge, the source, and a reset to the active annex value for each document field bound to the row through `FieldSpec.ndp.id`. `None` when the family registers no parameter.
fn annex_parameters_section(context: &InspectorContext<'_, '_>, view: &AnnexParametersView) -> UiAssemblyResult<Option<BuiltNode>> {
    use semio_s_plugin_norm_compliance::{annex_parameter_rows, AnnexChoice, NdpStatus, NdpValue};
    let locale = context.outliner.locale;
    let controller_id = context.outliner.controller_id;
    let rows = annex_parameter_rows(&view.prefix, view.annex);
    if rows.is_empty() {
        return Ok(None);
    }
    let mut bound = Vec::new();
    bound_fields(context, "", context.root, &mut bound, 0);
    let section = tree_window_section_or_placeholder(
        context.outliner.windows,
        &inputs_section_id("annex-parameters"),
        norm_ui_label(format!("{} ({})", chrome("Annex parameters", "Anhangsparameter", locale), rows.len()))?,
        false,
        &rows,
        |row| {
            let entry = row.entry;
            let row_id = format!("norm-inputs.annex-parameters.{}", entry.id);
            let (en, de) = if view.annex == AnnexChoice::En { (row.active, row.other) } else { (row.other, row.active) };
            let badge = match entry.status {
                NdpStatus::Verified => chrome("verified", "geprüft", locale),
                NdpStatus::Unverified => chrome("unverified", "ungeprüft", locale),
            };
            let marker = if row.differs { "≠" } else { "=" };
            let description = format!(
                "{} {}: {} · EN {} / DE {} {marker}",
                chrome("Active", "Aktiv", locale),
                view.annex.label(),
                ndp_value_text(row.active, entry.unit, locale),
                ndp_value_text(en, entry.unit, locale),
                ndp_value_text(de, entry.unit, locale),
            );
            let mut item = ui::tree_item(norm_ui_label(format!("{} · {} [{badge}]", entry.symbol, semio_s_plugin_norm_compliance::designator(entry.clause, &locale)))?).try_id(&row_id).map_err(|_| ui_error("ui.node.id"))?.description(ui_text(description)?);
            item = item.try_child(tree_item_desc(format!("{row_id}.source"), norm_ui_label(chrome("Source", "Quelle", locale))?, Some(semio_s_plugin_norm_compliance::source_text(&entry.source, &locale)))?).map_err(|_| ui_error("ui.node.child"))?;
            if let NdpValue::Number(active) = row.active {
                for (index, (_, path, value)) in bound.iter().filter(|(id, _, value)| *id == entry.id && (value - active).abs() > f64::EPSILON).enumerate() {
                    let args = action_args_map(vec![("path", ui_value_text(path)?), ("value", UiValue::Number(active))])?;
                    let reset = tree_item_with_action(format!("{row_id}.reset-{index}"), norm_ui_label(format!("{} ({path}: {})", chrome("Reset to annex value", "Auf Anhangswert zurücksetzen", locale), format_number(*value, 6, locale)))?, None, norm_action(controller_id, "setField", Some(args))?)?;
                    item = item.try_child(reset).map_err(|_| ui_error("ui.node.child"))?;
                }
            }
            item.try_build().map_err(|_| ui_error("ui.node.build"))
        },
        norm_ui_label(chrome("No annex parameters", "Keine Anhangsparameter", locale))?,
    )?;
    Ok(Some(section))
}

/// 📏️ The nodes a finished Properties tree may have: what the reconciler admits, less the root and the wrapper the surface adds.
pub const PROPERTIES_NODE_LIMIT: usize = semio_plugin::TREE_WINDOW_BODY_NODE_BUDGET + semio_plugin::TREE_WINDOW_FIXED_NODE_HEADROOM + 1 - 2;

/// 📏️ The reconciliation items a finished Properties tree may have: short of the reconciler's 4,097, and few enough that its 8 MiB are not reached at the 2.3 KiB an item costs at most (1.8 KiB measured over every norm).
pub const PROPERTIES_ITEM_LIMIT: usize = 3_600;

fn node_count(node: &BuiltNode) -> usize {
    1 + node.children.iter().map(node_count).sum::<usize>()
}

/// ✂️ Removes the last built row of the last windowed container that has more than `keep`, sparing the containers the visitor scrolled into unless `scrolled`; the window keeps its full extent, so the row arrives again on scrolling.
fn trim_last_row(node: &mut BuiltNode, keep: usize, scrolled: bool) -> bool {
    if node.children.iter_mut().rev().any(|child| trim_last_row(child, keep, scrolled)) {
        return true;
    }
    let window = match &node.component {
        semio_plugin::Component::TreeSection(props) => props.window.as_ref(),
        semio_plugin::Component::TreeItem(props) => props.window.as_ref(),
        _ => None,
    };
    if !window.is_some_and(|window| scrolled || window.offset == 0) || node.children.len() <= keep {
        return false;
    }
    if let Some(row) = node.children.pop() {
        semio_plugin::retire_unplaced(row);
    }
    true
}

/// 📏️ Makes a finished tree one the reconciler admits, whatever the ledger did not charge: rows give way from the end, and rows a visitor scrolled to give way last.
pub fn fit_surface(mut tree: BuiltNode) -> UiAssemblyResult<BuiltNode> {
    for (keep, scrolled) in [(1, false), (0, false), (1, true), (0, true)] {
        while node_count(&tree) > PROPERTIES_NODE_LIMIT || TreeWindows::chrome_items(&tree)? > PROPERTIES_ITEM_LIMIT {
            if !trim_last_row(&mut tree, keep, scrolled) {
                break;
            }
        }
    }
    Ok(tree)
}

/// 🧾️ Renders the typed inspector and outliner for a document value tree against a check report.
pub fn render_inspector_value(tree: &DslValue, report: &CheckReport, locale: Locale, controller_id: &'static str, meta_fn: Option<NormFieldMetaFn>, windows: &TreeWindows<'_>, options: &InspectorOptions) -> UiAssemblyResult<BuiltNode> {
    publish_host_selection(tree, &options.outliner.selected);
    if let Some(domain) = options.outliner.interaction_domain {
        publish_visible_rows(domain, tree, &options.outliner.filter);
    }
    let context = InspectorContext { outliner: OutlinerContext { report, locale, controller_id, windows, state: &options.outliner }, meta_fn, preset: options.preset, tier: options.tier, clause_links: options.clause_links, root: tree, pinned: None, opened: None, site: false };
    let entity = selected_entity(tree, report, &options.outliner.selected);
    let context = InspectorContext { opened: entity.as_ref().map(|(path, _)| path.clone()), site: entity.as_ref().is_some_and(|(path, _)| path.is_empty()), ..context };
    let pinned = match &entity {
        Some((path, value @ DslValue::Object(entries))) if !path.is_empty() => Some(entries_section(&context, path, selected_title(path, value, locale), entries, true, 1)?),
        _ => None,
    };
    let context = InspectorContext { pinned: entity.map(|(path, _)| path).filter(|path| !path.is_empty()), ..context };
    let mut root = render_node(&context, "", tree, 0)?;
    if let Some(pinned) = pinned {
        root = ui::column().try_children([pinned, root]).map_err(|_| ui_error("ui.node.children"))?.try_build().map_err(|_| ui_error("ui.node.build"))?;
    }
    if let Some(bulk) = render_selection_inspector(tree, &options.outliner.selected, locale, controller_id, meta_fn, options.preset, windows)? {
        root = ui::column().try_children([bulk, root]).map_err(|_| ui_error("ui.node.children"))?.try_build().map_err(|_| ui_error("ui.node.build"))?;
    }
    let checked = options.check.map(|index| check_parameters_section(report, index, tree, windows, locale, controller_id)).transpose()?.flatten();
    let annexed = options.annex_parameters.as_ref().map(|view| annex_parameters_section(&context, view)).transpose()?.flatten();
    let sections: Vec<BuiltNode> = checked.into_iter().chain(annexed).collect();
    if !sections.is_empty() {
        root = ui::column().try_children(std::iter::once(root).chain(sections)).map_err(|_| ui_error("ui.node.children"))?.try_build().map_err(|_| ui_error("ui.node.build"))?;
    }
    if !(options.unit_picker && controller_is_live(controller_id)) {
        return fit_surface(in_bottom_sheet(root)?);
    }
    let picker = unit_picker(options.preset, locale, controller_id)?;
    fit_surface(in_bottom_sheet(ui::column().try_children([picker, root]).map_err(|_| ui_error("ui.node.children"))?.try_build().map_err(|_| ui_error("ui.node.build"))?)?)
}

/// 🏷️ What a reader calls the entity at `path`: its name or label in `locale`, else its id.
fn selected_title(path: &str, value: &DslValue, locale: Locale) -> String {
    let text = |value: &DslValue| match value {
        DslValue::String(text) if !text.is_empty() => Some(text.clone()),
        DslValue::Object(_) => value.get(if matches!(locale, Locale::De) { "de" } else { "en" }).and_then(DslValue::as_str).map(str::to_owned),
        _ => None,
    };
    ["name", "label"].iter().find_map(|field| value.get(field).and_then(text)).or_else(|| object_id_field(value).map(str::to_owned)).unwrap_or_else(|| path.to_owned())
}

/// 🏳️ The annex parameters of a family: the registry prefix of its code (`EN 1993` is `ndp.en1993.`) and the annex the document selects (`annex` at the root, EN when absent).
fn annex_parameters_of<F: NormFamily>(tree: &DslValue) -> AnnexParametersView {
    let prefix = format!("ndp.{}.", F::family_id().label().to_ascii_lowercase().replace(' ', ""));
    let annex = match tree {
        DslValue::Object(entries) => entries.iter().find(|(key, _)| key == "annex").map(|(_, value)| value.clone()),
        _ => None,
    };
    let de = matches!(&annex, Some(DslValue::String(text)) if text.eq_ignore_ascii_case("de") || text.eq_ignore_ascii_case("de-na"));
    AnnexParametersView { prefix, annex: if de { semio_s_plugin_norm_compliance::AnnexChoice::De } else { semio_s_plugin_norm_compliance::AnnexChoice::En } }
}

/// 🧾️ The inputs window of a norm app: typed inspector and outliner over the host's document, with inline utilisation from its report.
pub fn render_inspector<F: NormFamily>(host: &NormHost<F>, locale: Locale, controller_id: &'static str, meta_fn: Option<NormFieldMetaFn>, windows: &TreeWindows<'_>, options: &InspectorOptions) -> UiAssemblyResult<BuiltNode> {
    render_inspector_projected(host, locale, controller_id, meta_fn, windows, options, |tree| tree)
}

/// 🧾️ [`render_inspector`] over the document value tree after `project` (views such as empty case-input rows that are not part of the document).
pub fn render_inspector_projected<F: NormFamily>(host: &NormHost<F>, locale: Locale, controller_id: &'static str, meta_fn: Option<NormFieldMetaFn>, windows: &TreeWindows<'_>, options: &InspectorOptions, project: impl FnOnce(DslValue) -> DslValue) -> UiAssemblyResult<BuiltNode> {
    let tree = project(semio_framework_value::ToValue::to_value(host.document()));
    let options = InspectorOptions { annex_parameters: options.annex_parameters.clone().or_else(|| Some(annex_parameters_of::<F>(&tree))), ..options.clone() };
    render_inspector_value(&tree, host.report(), locale, controller_id, meta_fn, windows, &options)
}
//#endregion 🧾️Render

/// 🧾️ Paint-path inputs window for a norm app: reads the settled live report for the document, then renders [`render_inspector`] with engineering units and the expert tier.
pub fn render_inspector_for<F: NormFamily>(document: &F::Document, locale: Locale, controller_id: &'static str, meta_fn: Option<NormFieldMetaFn>, windows: &TreeWindows<'_>, request: &LiveRequest) -> UiAssemblyResult<BuiltNode> {
    render_inspector(&NormHost::<F>::live(document.clone(), request), locale, controller_id, meta_fn, windows, &InspectorOptions::new(UnitSystem::Engineering, Tier::Expert))
}
