//! 🔍️ The inspection panel: the selected copies with their verbs, one selected part or stock piece with its fields, else the rules.

use super::artifact::{CONTROLLER_ID, DOMAIN};
use crate::scene::contour_handles;
use crate::schema::snapshot::{inventory_row_source, Nest2dInstanceKey, Nest2dSnapshot, Nest2dStockOutline};
use semio_s_artifact_nest_2d_mut_any::standards::v1::subsets::any::schema::mutations::Nest2dMutation;
use semio_plugin::{tree_item_desc, tree_item_with_action, ActionFactory, BuiltNode, PanelGroup, PanelTabDefinition, PanelTabKind, PanelTreeBuilder, PluginAssemblyError, UiAssemblyResult, UiMapBuilder, UiText, UiValue, ViewModel, FRAMEWORK_PANEL_TAB_INSPECTION_ID, FRAMEWORK_PANEL_TAB_INSPECTION_LABEL};
use semio_ui_contract as ui;
use semio_ui_locale::{Locale, LocalizedLabel};
use ui::{Buildable, HasBase, HasChildren};

/// 🧾️ The body key.
pub const BODY: &str = "nest.nest2d.inspection";
const ROOT: &str = "nest-nest2d-inspector";

/// 🧱️ The panel tab.
pub fn definition() -> PanelTabDefinition {
    PanelTabDefinition { kind: PanelTabKind::App(FRAMEWORK_PANEL_TAB_INSPECTION_ID.into()), label: LocalizedLabel::native(FRAMEWORK_PANEL_TAB_INSPECTION_LABEL, "Inspektion"), group: PanelGroup::Details, body_key: Some(BODY.into()), children: Vec::new() }
}

/// 🔎️ What the selection asks to see.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Inspected {
    Rules,
    Copies(Vec<String>),
    Waiting(Nest2dInstanceKey),
    Linear(String),
    Part(String),
    Stock(String),
}

/// 🔎️ Placed copies win over a part, a part over a stock piece.
pub fn inspected(document: &Nest2dSnapshot, selection: &[String]) -> Inspected {
    use crate::scene::interaction::{parse_copy, parse_linear};
    let selected_copies: std::collections::BTreeMap<_, _> = selection.iter().filter_map(|id| parse_copy(id).map(|key| (key, id))).collect();
    if !selected_copies.is_empty() {
        let copies: Vec<String> = document.placements.iter().filter_map(|row| selected_copies.get(&(row.part_id.as_str(), row.copy)).map(|&id| id.clone())).collect();
        if !copies.is_empty() { return Inspected::Copies(copies); }
    }
    if let Some(plan) = &document.rules.linear {
        let selected_linear: std::collections::BTreeSet<_> = selection.iter().filter_map(|id| parse_linear(id)).collect();
        if !selected_linear.is_empty() {
            if let Some(element) = plan.elements.iter().find(|element| selected_linear.contains(&(element.part_id.as_str(), element.copy))) {
                return Inspected::Linear(element.part_id.clone());
            }
        }
    }
    if document.rules.linear.is_none() {
        let waiting = selection.iter().filter_map(|id| crate::operations::parse_instance(id))
            .find(|key| document.parts.iter().any(|part| part.id == key.part_id && key.copy < part.quantity));
        if let Some(key) = waiting {
            return Inspected::Waiting(key);
        }
    }
    if let Some(part) = document.parts.iter().find(|part| selection.contains(&format!("part:{}", part.id))) {
        return Inspected::Part(part.id.clone());
    }
    crate::scene::selected_stock_target(selection.iter().map(String::as_str))
        .filter(|(id, _)| document.stock.iter().any(|stock| stock.id == *id))
        .map_or(Inspected::Rules, |(id, _)| Inspected::Stock(id.into()))
}

/// ✍️ A stock outline point edit or a move of the local inspection focus.
pub enum OutlinePointCommand {
    Select(String),
    Move(Option<Nest2dMutation>),
}

impl OutlinePointCommand {
    /// ⌨️ Resolves the text committed by the localized outline fields.
    pub fn parse(document: &Nest2dSnapshot, id: &str, field: &str, value: &str) -> Option<Result<Self, semio_plugin::Fault>> {
        let axis = match field {
            "contourAnchor" => None,
            "contourAnchorX" => Some(0),
            "contourAnchorY" => Some(1),
            _ => return None,
        };
        Some(Self::resolve(document, id, axis, value.trim()).ok_or_else(|| {
            crate::operations::fields::refusal("nest2d.stock.anchor", "Invalid stock outline point or coordinate. / Ungültiger Umrisspunkt oder ungültige Koordinate.")
        }))
    }

    fn resolve(document: &Nest2dSnapshot, id: &str, axis: Option<usize>, value: &str) -> Option<Self> {
        let (id, anchor) = match axis {
            Some(_) => contour_handles::parse_target_id(id)?,
            None => (id, value.parse::<u32>().ok()?.checked_sub(1)?),
        };
        let stock = document.stock.iter().find(|stock| stock.id == id)?;
        let Nest2dStockOutline::Contour(contour) = &stock.outline else { return None };
        let point = contour_handles::anchor_point(contour, anchor)?;
        let Some(axis) = axis else { return Some(Self::Select(contour_handles::target_id(id, anchor))) };
        let coordinate = crate::operations::fields::finite(value).ok()?;
        if point[axis] == coordinate {
            return Some(Self::Move(None));
        }
        let mut next = point;
        next[axis] = coordinate;
        let edit = crate::operations::stock::StockAnchorDrag::capture(stock, anchor, [0.0, 0.0], point)?.to_local(next)?;
        Some(Self::Move(Some(Nest2dMutation::MoveStockAnchor(edit))))
    }
}

fn refused<E>(_: E) -> PluginAssemblyError {
    PluginAssemblyError::new("ui.fixed-capacity", "nest2d inspector admission failed")
}

fn label(value: impl AsRef<str>) -> UiAssemblyResult<ui::Label> {
    value.as_ref().try_into().map_err(refused)
}

fn text_value(value: impl AsRef<str>) -> UiAssemblyResult<UiText> {
    UiText::try_from_str(value.as_ref()).ok_or_else(|| refused(()))
}

fn args(entries: &[(&'static str, &str)]) -> UiAssemblyResult<UiValue> {
    let mut sorted = entries.to_vec();
    sorted.sort_by_key(|(key, _)| *key);
    let mut builder = UiMapBuilder::try_new().ok_or_else(|| refused(()))?;
    for (key, value) in sorted {
        builder.push(key.to_owned(), UiValue::Text(text_value(value)?)).map_err(refused)?;
    }
    Ok(UiValue::Map(builder.finish()))
}

fn button(caption: &str, action: &str) -> UiAssemblyResult<BuiltNode> {
    action_row(action, caption, action, &[])
}

fn action_row(id: &str, caption: &str, action: &str, entries: &[(&'static str, &str)]) -> UiAssemblyResult<BuiltNode> {
    let bound = ActionFactory::new(CONTROLLER_ID).action(action, Some(args(entries)?))?;
    tree_item_with_action(format!("{ROOT}.{id}"), label(caption)?, None, bound)
}

fn copy_action(caption: &str, action: &str, key: &str) -> UiAssemblyResult<BuiltNode> {
    let mut keys = semio_plugin::UiListBuilder::try_new().ok_or_else(|| refused(()))?;
    keys.push(UiValue::Text(text_value(key)?)).map_err(refused)?;
    let mut args = UiMapBuilder::try_new().ok_or_else(|| refused(()))?;
    args.push("keys".into(), UiValue::List(keys.finish())).map_err(refused)?;
    let bound = ActionFactory::new(CONTROLLER_ID).action(action, Some(UiValue::Map(args.finish())))?;
    tree_item_with_action(format!("{ROOT}.{action}.{}", inventory_row_source(&key.to_owned())), label(caption)?, None, bound)
}

fn fact(id: &str, caption: &str, value: String) -> UiAssemblyResult<BuiltNode> {
    tree_item_desc(format!("{ROOT}.{id}"), label(caption)?, Some(value))
}

fn field(id: &str, caption: &str, kind: ui::InputKind, value: &str, action: &str, entries: &[(&'static str, &str)]) -> UiAssemblyResult<BuiltNode> {
    let input = ui::input(kind).value(text_value(value)?);
    let field = entries.iter().find_map(|&(key, value)| (key == "field").then_some(value)).unwrap_or_default();
    let guarded = match (action, field) {
        ("change-part", "quantity") | ("change-stock", "quantity" | "width" | "height") => true,
        ("change-rules", field) => crate::operations::fields::retains_rule_draft(field),
        _ => false,
    };
    let (mut control, trigger): (BuiltNode, ui::Trigger) = match kind {
        ui::InputKind::Number | ui::InputKind::Text if guarded => (input.commit(text_value(ui::UI_EXPECTED_VALUE_COMMIT)?).into(), ui::Trigger::Commit),
        ui::InputKind::Number => (input.into(), ui::Trigger::Change),
        _ => (input.commit(text_value("blur")?).into(), ui::Trigger::Commit),
    };
    let id = format!("{ROOT}.{id}");
    control.key = text_value(format!("{id}.control"))?;
    control.accessibility.label = Some(label(caption)?);
    let (action, args) = ActionFactory::new(CONTROLLER_ID).action(action, Some(args(entries)?))?;
    control.bindings.try_push(ui::ActionBinding { trigger, action, args, capability: None }).map_err(refused)?;
    ui::tree_item(label(caption)?).try_id(id).map_err(refused)?.try_child(control).map_err(refused)?.try_build().map_err(refused)
}

fn rule_choice<const N: usize>(id: &'static str, caption: &str, value: &str, choices: [(&str, &str); N]) -> UiAssemblyResult<BuiltNode> {
    let path = format!("{ROOT}.{id}");
    let mut select = ui::select(text_value(value)?);
    for (token, title) in choices {
        select = select.try_item(text_value(token)?, label(title)?).map_err(refused)?;
    }
    let mut control: BuiltNode = select.try_build().map_err(refused)?;
    control.key = text_value(format!("{path}.control"))?;
    control.accessibility.label = Some(label(caption)?);
    let (action, args) = ActionFactory::new(CONTROLLER_ID).action("change-rules", Some(args(&[("field", id)])?))?;
    control.bindings.try_push(ui::ActionBinding { trigger: ui::Trigger::Change, action, args, capability: None }).map_err(refused)?;
    ui::tree_item(label(caption)?).try_id(path).map_err(refused)?.try_child(control).map_err(refused)?.try_build().map_err(refused)
}

fn sheet_scope_hint(is_curve: bool, locale: Locale) -> Option<&'static str> {
    is_curve.then(|| semio_plugin::surface_name(locale, "Seed, work limit, search lanes and sheet options apply to Sheets.", "Startwert, Arbeitslimit, Suchspuren und Plattenoptionen gelten für Platten."))
}

/// 🧱️ The rows of what is inspected.
pub fn rows(document: &Nest2dSnapshot, selection: &[String], locale: Locale) -> UiAssemblyResult<Vec<BuiltNode>> {
    rows_live(document, selection, locale, None)
}

/// 📋️ Builds inspector rows from the current incremental linear result.
pub fn rows_live(document: &Nest2dSnapshot, selection: &[String], locale: Locale, result: Option<&crate::inferences::linear::Nest2dLinearResult>) -> UiAssemblyResult<Vec<BuiltNode>> {
    use ui::InputKind::{Number, Text};
    let say = |en: &'static str, de: &'static str| semio_plugin::surface_name(locale, en, de);
    let mut out = Vec::new();
    match inspected(document, selection) {
        Inspected::Copies(copies) => {
            if let [only] = copies.as_slice() {
                if let Some(placement) = crate::scene::interaction::parse_copy(only).and_then(|(id, copy)| document.placements.iter().find(|row| row.part_id == id && row.copy == copy)) {
                    out.push(fact("copy", say("Copy", "Stück"), placement.key().to_string())?);
                    out.push(fact("sheet", say("Sheet", "Tafel"), format!("{} #{}", placement.stock_id, placement.stock_copy + 1))?);
                    out.push(fact("position", say("Position (mm)", "Position (mm)"), format!("{:.1}, {:.1}", placement.pose.x, placement.pose.y))?);
                    out.push(fact("angle", say("Angle (°)", "Winkel (°)"), format!("{:.1}", placement.pose.angle))?);
                    out.push(fact("state", say("State", "Zustand"), if placement.pinned { say("pinned [P]", "fixiert [P]") } else { say("free", "frei") }.to_string())?);
                }
            } else {
                out.push(fact("copies", say("Selected copies", "Gewählte Stücke"), copies.len().to_string())?);
            }
            for (action, en, de) in [("pin", "Pin", "Fixieren"), ("unpin", "Unpin", "Lösen"), ("rotate-left", "Rotate 90° left", "90° nach links drehen"), ("rotate-right", "Rotate 90° right", "90° nach rechts drehen"), ("mirror", "Mirror", "Spiegeln"), ("duplicate", "Duplicate", "Duplizieren"), ("unplace", "Unplace", "Vom Material nehmen"), ("compact", "Compact", "Verdichten")] {
                let row = match (action, copies.as_slice()) {
                    ("pin" | "unpin", [key]) => copy_action(say(en, de), action, key),
                    _ => button(say(en, de), action),
                };
                out.push(row?);
            }
        }
        Inspected::Linear(id) => {
            if let Some(plan) = &document.rules.linear {
                let group: Vec<_> = plan.elements.iter().filter(|element| element.part_id == id).collect();
                let Some(selected) = group.iter().find(|element| selection.contains(&crate::scene::interaction::linear_id(&element.part_id, element.copy))) else {
                    return Ok(out);
                };
                let placement = result.and_then(|result| result.placements.iter().find(|placement| {
                    placement.instance.part_id == selected.part_id && placement.instance.copy == selected.copy
                }));
                out.push(fact("linear-copy", say("Copy", "Stück"), format!("{}#{}", selected.part_id, selected.copy))?);
                let state = match placement {
                    Some(row) if selected.pinned_distance.is_some() => format!("{:.1} mm · {}", row.distance, say("Pinned", "Fixiert")),
                    Some(row) => format!("{:.1} mm", row.distance),
                    None if selected.pinned_distance.is_some() => format!("{:.1} mm · {}", selected.pinned_distance.unwrap(), say("Pinned", "Fixiert")),
                    None if result.is_some_and(|result| result.unplaced.iter().any(|key| key.part_id == selected.part_id && key.copy == selected.copy)) => say("Unplaced", "Nicht platziert").to_string(),
                    None => say("Waiting", "Wartend").to_string(),
                };
                out.push(fact("linear-state", say("State", "Zustand"), state)?);
                let copy_id = crate::scene::interaction::linear_id(&selected.part_id, selected.copy);
                out.push(field("linear-distance", say("Pin centre distance along target (mm)", "Mittelpunktabstand entlang des Ziels fixieren (mm)"), Number, &selected.pinned_distance.map(|distance| distance.to_string()).unwrap_or_default(), "change-rules", &[("field", &format!("linearDistance:{copy_id}"))])?);
                if placement.is_some() { out.push(copy_action(say("Pin at displayed position", "An angezeigter Position fixieren"), "pin", &copy_id)?); }
                if selected.pinned_distance.is_some() || placement.is_some() { out.push(copy_action(say("Unpin", "Lösen"), "unpin", &copy_id)?); }
                for (name, en, de, value) in [
                    ("Quantity", "Quantity", "Anzahl", group.len().to_string()),
                    ("StartX", "Start X (mm)", "Start X (mm)", selected.start[0].to_string()),
                    ("StartY", "Start Y (mm)", "Start Y (mm)", selected.start[1].to_string()),
                    ("EndX", "End X (mm)", "Ende X (mm)", selected.end[0].to_string()),
                    ("EndY", "End Y (mm)", "Ende Y (mm)", selected.end[1].to_string()),
                ] {
                    let rule = format!("linearGroup{name}:{id}");
                    out.push(field(&format!("linear-group-{name}"), say(en, de), Number, &value, "change-rules", &[("field", &rule)])?);
                }
                out.push(action_row("linear-group-remove", say("Remove group", "Gruppe entfernen"), "change-rules", &[("field", &format!("linearGroupQuantity:{id}")), ("value", "0")])?);
            }
        }
        Inspected::Waiting(key) => {
            if let Some(part) = document.parts.iter().find(|part| part.id == key.part_id) {
                let copy = (u64::from(key.copy) + 1).to_string();
                out.push(fact("waiting-copy", say("Copy", "Stück"), format!("{} · {copy}", part.label.as_deref().unwrap_or(&part.id)))?);
                let reserved = document.waiting_reservations.binary_search(&key).is_ok();
                out.push(fact("state", say("State", "Zustand"), if reserved { say("Reserved [P]", "Fixiert [P]") } else { say("Waiting", "Wartend") }.into())?);
                let target = crate::scene::interaction::copy_id(&key.part_id, key.copy);
                out.push(copy_action(if reserved { say("Unpin", "Lösen") } else { say("Pin", "Fixieren") }, if reserved { "unpin" } else { "pin" }, &target)?);
                out.push(fact("waiting-place", say("Placement", "Platzierung"), say("Drag its row from the parts table to place this copy.", "Ziehe die Teilezeile in die Anordnung, um dieses Stück zu platzieren.").into())?);
                for (index, stock) in document.stock.iter().enumerate().filter(|(_, stock)| part.allows_stock(&stock.id)) {
                    let name: String = stock.label.as_deref().unwrap_or(&stock.id).chars().take(40).collect();
                    let caption = say("Place on {stock}", "Auf {stock} platzieren").replace("{stock}", &name);
                    out.push(action_row(&format!("place-waiting-{index}"), &caption, "place-part", &[("id", &key.part_id), ("stock", &stock.id), ("copy", &copy)])?);
                }
            }
        }
        Inspected::Part(id) => {
            if let Some(part) = document.parts.iter().find(|part| part.id == id) {
                for (name, en, de, kind, value) in [
                    ("label", "Label", "Bezeichnung", Text, part.label.clone().unwrap_or_default()),
                    ("quantity", "Quantity", "Anzahl", Number, part.quantity.to_string()),
                    ("priority", "Priority", "Priorität", Number, part.priority.to_string()),
                    ("value", "Value", "Wert", Number, part.value.to_string()),
                    ("material", "Material", "Werkstoff", Text, part.material.clone().unwrap_or_default()),
                    ("thickness", "Thickness (mm)", "Dicke (mm)", Text, part.thickness.map(|value| value.to_string()).unwrap_or_default()),
                    ("spacing", "Spacing (mm)", "Abstand (mm)", Text, part.spacing.map(|value| value.to_string()).unwrap_or_default()),
                    ("minimumGrade", "Minimum quality grade (blank: any)", "Mindestqualität (leer: beliebig)", Text, part.minimum_grade.map(|value| value.to_string()).unwrap_or_default()),
                    ("grainDegrees", "Grain direction in degrees (optional)", "Faserrichtung in Grad (optional)", Text, part.grain_degrees.map(|value| value.to_string()).unwrap_or_default()),
                    ("mirrorable", "Mirrorable (true/false)", "Spiegelbar (true/false)", Text, part.mirrorable.to_string()),
                    ("orientation", "Orientation (fixed, free, step:90, list:0,180)", "Ausrichtung (fixed, free, step:90, list:0,180)", Text, crate::scene::words::orientation_token(&part.orientation)),
                ] {
                    out.push(field(name, say(en, de), kind, &value, "change-part", &[("id", &part.id), ("field", name)])?);
                }
                let allowed = semio_framework_pack_json::to_json_string(&part.allowed_stock_ids);
                if UiText::try_from_str(&allowed).is_some() {
                    out.push(field("allowedStockIds", say("Allowed stock IDs ([] allows all)", "Zulässige Material-IDs ([] erlaubt alle)"), Text, &allowed, "change-part", &[("id", &part.id), ("field", "allowedStockIds")])?);
                }
                if document.placements.iter().filter(|placement| placement.part_id == part.id).count() < part.quantity as usize {
                    for (index, stock) in document.stock.iter().enumerate().filter(|(_, stock)| part.allows_stock(&stock.id)) {
                        let name: String = stock.label.as_deref().unwrap_or(&stock.id).chars().take(40).collect();
                        let caption = say("Place next copy on {stock}", "Nächstes Stück auf {stock} platzieren").replace("{stock}", &name);
                        out.push(action_row(&format!("place-{index}"), &caption, "place-part", &[("id", &part.id), ("stock", &stock.id)])?);
                    }
                }
                out.push(action_row(&format!("delete-part.{}", inventory_row_source(&part.id)), say("Delete part", "Teil löschen"), "delete-part", &[("id", &part.id)])?);
            }
        }
        Inspected::Stock(id) => {
            if let Some(stock) = document.stock.iter().find(|stock| stock.id == id) {
                for (name, en, de, kind, value) in [
                    ("label", "Label", "Bezeichnung", Text, stock.label.clone().unwrap_or_default()),
                    ("quantity", "Quantity", "Anzahl", Number, stock.quantity.to_string()),
                    ("cost", "Cost", "Kosten", Number, stock.cost.to_string()),
                    ("material", "Material", "Werkstoff", Text, stock.material.clone().unwrap_or_default()),
                    ("thickness", "Thickness (mm)", "Dicke (mm)", Text, stock.thickness.map(|value| value.to_string()).unwrap_or_default()),
                    ("grainDegrees", "Grain direction in degrees (optional)", "Faserrichtung in Grad (optional)", Text, stock.grain_degrees.map(|value| value.to_string()).unwrap_or_default()),
                    ("remnant", "Remnant (true/false)", "Reststück (true/false)", Text, stock.remnant.to_string()),
                    ("marginLeft", "Left margin (mm)", "Linker Rand (mm)", Number, stock.margin.left.to_string()),
                    ("marginRight", "Right margin (mm)", "Rechter Rand (mm)", Number, stock.margin.right.to_string()),
                    ("marginTop", "Top margin (mm)", "Oberer Rand (mm)", Number, stock.margin.top.to_string()),
                    ("marginBottom", "Bottom margin (mm)", "Unterer Rand (mm)", Number, stock.margin.bottom.to_string()),
                ] {
                    out.push(field(name, say(en, de), kind, &value, "change-stock", &[("id", &stock.id), ("field", name)])?);
                }
                if let Nest2dStockOutline::Rectangle(size) = &stock.outline {
                    out.push(field("width", say("Width (mm)", "Breite (mm)"), Number, &size.width.to_string(), "change-stock", &[("id", &stock.id), ("field", "width")])?);
                    out.push(field("height", say("Height (mm)", "Höhe (mm)"), Number, &size.height.to_string(), "change-stock", &[("id", &stock.id), ("field", "height")])?);
                }
                if let Nest2dStockOutline::Contour(contour) = &stock.outline {
                    let count = contour_handles::anchor_count(contour);
                    let anchor = crate::scene::selected_stock_target(selection.iter().map(String::as_str))
                        .and_then(|(_, index)| index).filter(|index| (*index as usize) < count).unwrap_or(0);
                    if let Some(point) = contour_handles::anchor_point(contour, anchor) {
                        let caption = format!("{} (1–{count})", say("Outline point", "Umrisspunkt"));
                        out.push(field("contourAnchor", &caption, Text, &(u64::from(anchor) + 1).to_string(), "change-stock", &[("id", &stock.id), ("field", "contourAnchor")])?);
                        let target = contour_handles::target_id(&stock.id, anchor);
                        for (name, caption, coordinate) in [("contourAnchorX", "X (mm)", point[0]), ("contourAnchorY", "Y (mm)", point[1])] {
                            out.push(field(name, caption, Text, &coordinate.to_string(), "change-stock", &[("id", &target), ("field", name)])?);
                        }
                    }
                }
                let outline = semio_framework_pack_json::to_json_string(&stock.outline);
                if UiText::try_from_str(&outline).is_some() {
                    out.push(field("outline", say("Target outline (JSON)", "Zielumriss (JSON)"), Text, &outline, "change-stock", &[("id", &stock.id), ("field", "outline")])?);
                }
                for (name, en, de, value) in [
                    ("holes", "Holes (JSON)", "Löcher (JSON)", semio_framework_pack_json::to_json_string(&stock.holes)),
                    ("zones", "Defect and quality zones (JSON)", "Fehler- und Qualitätszonen (JSON)", semio_framework_pack_json::to_json_string(&stock.zones)),
                ] {
                    if UiText::try_from_str(&value).is_some() {
                        out.push(field(name, say(en, de), Text, &value, "change-stock", &[("id", &stock.id), ("field", name)])?);
                    }
                }
                out.push(action_row(&format!("delete-stock.{}", inventory_row_source(&stock.id)), say("Delete stock", "Material löschen"), "delete-stock", &[("id", &stock.id)])?);
            }
        }
        Inspected::Rules => {
            let rules = &document.rules;
            if let Some(hint) = sheet_scope_hint(rules.linear.is_some(), locale) {
                out.push(fact("sheet-solver-scope", say("Sheet solver settings", "Einstellungen für Platten"), hint.to_string())?);
            }
            for (name, en, de, kind, value) in [
                ("spacing", "Spacing (mm)", "Abstand (mm)", Number, rules.spacing.to_string()),
                ("kerf", "Kerf (mm)", "Schnittfuge (mm)", Number, rules.kerf.to_string()),
                ("seed", "Seed", "Startwert", Text, rules.seed.to_string()),
                ("workLimit", "Work limit", "Arbeitslimit", Text, rules.work_limit.map(|n| n.to_string()).unwrap_or_default()),
                ("searchLanes", "Search lanes (1–16)", "Suchspuren (1–16)", Text, rules.search_lanes.map(|n| n.to_string()).unwrap_or_default()),
                ("curveTolerance", "Curve tolerance (mm)", "Kurventoleranz (mm)", Text, rules.curve_tolerance.map(|n| n.to_string()).unwrap_or_default()),
            ] {
                out.push(field(name, say(en, de), kind, &value, "change-rules", &[("field", name)])?);
            }
            out.push(rule_choice("objective", say("Solver objective", "Solverziel"), rules.objective.as_str(), [
                ("MinimiseExtent", say("Shortest used length", "Kürzeste belegte Länge")),
                ("MinimiseCount", say("Fewest sheets", "Wenigste Platten")),
                ("MinimiseCost", say("Lowest cost", "Geringste Kosten")),
                ("MaximiseValue", say("Greatest value", "Größter Wert")),
            ])?);
            out.push(rule_choice("startCorner", say("Start corner", "Startecke"), rules.start_corner.as_str(), [
                ("BottomLeft", say("Bottom left", "Unten links")),
                ("BottomRight", say("Bottom right", "Unten rechts")),
                ("TopLeft", say("Top left", "Oben links")),
                ("TopRight", say("Top right", "Oben rechts")),
            ])?);
            out.push(rule_choice("linearEnabled", say("Nesting mode", "Verschachtelungsmodus"), if rules.linear.is_some() { "true" } else { "false" }, [
                ("false", say("Sheets", "Platten")), ("true", say("Curve", "Kurve")),
            ])?);
            let toggles = [("false", say("Off", "Aus")), ("true", say("On", "Ein"))];
            for (name, caption, enabled) in [
                ("partInHole", say("Parts in holes", "Teile in Löchern"), rules.part_in_hole),
                ("commonLine", say("Common-line cutting", "Gemeinsame Schnittlinie"), rules.common_line),
                ("guillotine", say("Guillotine cuts", "Guillotineschnitte"), rules.guillotine),
            ] {
                out.push(rule_choice(name, caption, if enabled { "true" } else { "false" }, toggles)?);
            }
            if let Some(linear) = &rules.linear {
                let curve = crate::operations::linear::curve_points_text(&linear.curve);
                out.push(field("linearGap", say("Linear gap (mm)", "Linearer Abstand (mm)"), Number, &linear.gap.to_string(), "change-rules", &[("field", "linearGap")])?);
                out.push(rule_choice("linearPriority", say("Processing order", "Sortierreihenfolge"), linear.priority.as_str(), [
                    ("Input", say("Input order", "Eingabereihenfolge")),
                    ("LongestFirst", say("Longest first", "Längste zuerst")),
                    ("ShortestFirst", say("Shortest first", "Kürzeste zuerst")),
                ])?);
                out.push(field("linearCurve", say("Target points: x,y; x,y", "Zielpunkte: x,y; x,y"), Text, &curve, "change-rules", &[("field", "linearCurve")])?);
                out.push(field("linearVertex", say("Set target point: number (from 1),x,y", "Zielpunkt setzen: Nummer (ab 1),x,y"), Text, "", "change-rules", &[("field", "linearVertex")])?);
                out.push(field("linearNewGroup", say("Add linear group (name)", "Lineare Gruppe hinzufügen (Name)"), Text, "", "change-rules", &[("field", "linearNewGroup")])?);
                if selection.iter().any(|id| id == "linear:target") {
                    out.push(fact("linear-target-edit", say("Target curve", "Zielkurve"), say("Drag the cross to move the curve or drag a point handle to adjust it. Focus the Nesting layout and use the arrow keys to nudge the target.", "Ziehe das Kreuz, um die Kurve zu verschieben, oder ziehe einen Punktgriff, um die Kurve anzupassen. Setze den Fokus auf die Verschachtelung und verschiebe die Zielkurve mit den Pfeiltasten.").to_string())?);
                }
                if let Some(result) = result {
                    out.push(fact("linear-result", say("Linear placements", "Lineare Platzierungen"), format!("{} / {}", result.placements.len(), linear.elements.len()))?);
                    for (index, placement) in result.placements.iter().filter(|placement| selection.contains(&crate::scene::interaction::linear_id(&placement.instance.part_id, placement.instance.copy))).enumerate() {
                        out.push(fact(&format!("linear-selected-{index}"), &placement.instance.to_string(), format!("{:.1} mm · ({:.1}, {:.1}) · {:.1}°", placement.distance, placement.translation[0], placement.translation[1], placement.angle.to_degrees()))?);
                    }
                }
            }
        }
    }
    Ok(out)
}

/// 🖼️ The inspection tree.
pub fn render(document: &Nest2dSnapshot, selection: &[String], view: &ViewModel) -> UiAssemblyResult<BuiltNode> {
    render_live(document, selection, view, None)
}

/// 🖼️ Renders inspection with the current incremental linear result.
pub fn render_live(document: &Nest2dSnapshot, selection: &[String], view: &ViewModel, result: Option<&crate::inferences::linear::Nest2dLinearResult>) -> UiAssemblyResult<BuiltNode> {
    let rows = semio_plugin::ui_node_list(rows_live(document, selection, view.locale, result)?.into_iter().map(Ok))?;
    let title = label(semio_plugin::surface_name(view.locale, "Selection", "Auswahl"))?;
    PanelTreeBuilder::new(ROOT)?.section("nest-nest2d-inspector.rows", Some(title), true, rows)?.interaction_domain(CONTROLLER_ID, DOMAIN)?.build()
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
