//! 🔍️ The inspection panel: the selected copies with their verbs, one selected part or stock piece with its fields, else the rules.

use crate::editor::nest2d::panels::artifact::{CONTROLLER_ID, DOMAIN};
use crate::Nest2dSnapshot;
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
    Part(String),
    Stock(String),
}

/// 🔎️ Placed copies win over a part, a part over a stock piece.
pub fn inspected(document: &Nest2dSnapshot, selection: &[String]) -> Inspected {
    let copies: Vec<String> = document.placements.iter().map(|placement| placement.key().to_string()).filter(|key| selection.contains(key)).collect();
    if !copies.is_empty() {
        return Inspected::Copies(copies);
    }
    if let Some(part) = document.parts.iter().find(|part| selection.contains(&format!("part:{}", part.id))) {
        return Inspected::Part(part.id.clone());
    }
    document.stock.iter().find(|stock| selection.contains(&format!("stock:{}", stock.id))).map_or(Inspected::Rules, |stock| Inspected::Stock(stock.id.clone()))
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
    let bound = ActionFactory::new(CONTROLLER_ID).action(action, Some(args(&[])?))?;
    tree_item_with_action(format!("{ROOT}.{action}"), label(caption)?, None, bound)
}

fn fact(id: &str, caption: &str, value: String) -> UiAssemblyResult<BuiltNode> {
    tree_item_desc(format!("{ROOT}.{id}"), label(caption)?, Some(value))
}

fn field(id: &str, caption: &str, kind: ui::InputKind, value: &str, action: &str, entries: &[(&'static str, &str)]) -> UiAssemblyResult<BuiltNode> {
    let id = format!("{ROOT}.{id}");
    let input = ui::input(kind).value(text_value(value)?);
    let (mut control, trigger): (BuiltNode, ui::Trigger) = match kind {
        ui::InputKind::Number => (input.into(), ui::Trigger::Change),
        _ => (input.commit(text_value("blur")?).into(), ui::Trigger::Commit),
    };
    control.key = text_value(format!("{id}.control"))?;
    control.accessibility.label = Some(label(caption)?);
    let (action, args) = ActionFactory::new(CONTROLLER_ID).action(action, Some(args(entries)?))?;
    control.bindings.try_push(ui::ActionBinding { trigger, action, args, capability: None }).map_err(refused)?;
    ui::tree_item(label(caption)?).try_id(id).map_err(refused)?.try_child(control).map_err(refused)?.try_build().map_err(refused)
}

/// 🧱️ The rows of what is inspected.
pub fn rows(document: &Nest2dSnapshot, selection: &[String], locale: Locale) -> UiAssemblyResult<Vec<BuiltNode>> {
    use ui::InputKind::{Number, Text};
    let say = |en: &'static str, de: &'static str| semio_plugin::surface_name(locale, en, de);
    let mut out = Vec::new();
    match inspected(document, selection) {
        Inspected::Copies(copies) => {
            if let [only] = copies.as_slice() {
                if let Some(placement) = document.placements.iter().find(|placement| placement.key().to_string() == *only) {
                    out.push(fact("copy", say("Copy", "Stück"), only.clone())?);
                    out.push(fact("sheet", say("Sheet", "Tafel"), format!("{} #{}", placement.stock_id, placement.stock_copy + 1))?);
                    out.push(fact("position", say("Position (mm)", "Position (mm)"), format!("{:.1}, {:.1}", placement.pose.x, placement.pose.y))?);
                    out.push(fact("angle", say("Angle (°)", "Winkel (°)"), format!("{:.1}", placement.pose.angle))?);
                    out.push(fact("state", say("State", "Zustand"), if placement.pinned { say("pinned [P]", "fixiert [P]") } else { say("free", "frei") }.to_string())?);
                }
            } else {
                out.push(fact("copies", say("Selected copies", "Gewählte Stücke"), copies.len().to_string())?);
            }
            for (action, en, de) in [("pin", "Pin", "Fixieren"), ("unpin", "Unpin", "Lösen"), ("rotate-left", "Rotate 90° left", "90° nach links drehen"), ("rotate-right", "Rotate 90° right", "90° nach rechts drehen"), ("mirror", "Mirror", "Spiegeln"), ("duplicate", "Duplicate", "Duplizieren"), ("unplace", "Unplace", "Vom Material nehmen"), ("compact", "Compact", "Verdichten")] {
                out.push(button(say(en, de), action)?);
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
                    ("mirrorable", "Mirrorable (true/false)", "Spiegelbar (true/false)", Text, part.mirrorable.to_string()),
                    ("orientation", "Orientation (fixed, free, step:90, list:0,180)", "Ausrichtung (fixed, free, step:90, list:0,180)", Text, crate::scene::words::orientation_token(&part.orientation)),
                ] {
                    out.push(field(name, say(en, de), kind, &value, "change-part", &[("id", &part.id), ("field", name)])?);
                }
                out.push(button(say("Delete part", "Teil löschen"), "delete-part")?);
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
                    ("margin", "Margin (mm)", "Rand (mm)", Number, stock.margin.left.to_string()),
                ] {
                    out.push(field(name, say(en, de), kind, &value, "change-stock", &[("id", &stock.id), ("field", name)])?);
                }
                out.push(button(say("Delete stock", "Material löschen"), "delete-stock")?);
            }
        }
        Inspected::Rules => {
            let rules = &document.rules;
            for (name, en, de, kind, value) in [
                ("spacing", "Spacing (mm)", "Abstand (mm)", Number, rules.spacing.to_string()),
                ("kerf", "Kerf (mm)", "Schnittfuge (mm)", Number, rules.kerf.to_string()),
                ("objective", "Objective (minimiseExtent, minimiseCount, minimiseCost, maximiseValue)", "Ziel (minimiseExtent, minimiseCount, minimiseCost, maximiseValue)", Text, rules.objective.as_str().to_string()),
                ("startCorner", "Start corner (bottomLeft, bottomRight, topLeft, topRight)", "Startecke (bottomLeft, bottomRight, topLeft, topRight)", Text, rules.start_corner.as_str().to_string()),
                ("partInHole", "Parts in holes (true/false)", "Teile in Löchern (true/false)", Text, rules.part_in_hole.to_string()),
                ("commonLine", "Common-line cutting (true/false)", "Gemeinsame Schnittlinie (true/false)", Text, rules.common_line.to_string()),
                ("guillotine", "Guillotine cuts (true/false)", "Guillotineschnitte (true/false)", Text, rules.guillotine.to_string()),
                ("seed", "Seed", "Startwert", Number, rules.seed.to_string()),
            ] {
                out.push(field(name, say(en, de), kind, &value, "change-rules", &[("field", name)])?);
            }
        }
    }
    Ok(out)
}

/// 🖼️ The inspection tree.
pub fn render(document: &Nest2dSnapshot, selection: &[String], view: &ViewModel) -> UiAssemblyResult<BuiltNode> {
    let rows = semio_plugin::ui_node_list(rows(document, selection, view.locale)?.into_iter().map(Ok))?;
    let title = label(semio_plugin::surface_name(view.locale, "Selection", "Auswahl"))?;
    PanelTreeBuilder::new(ROOT)?.section("nest-nest2d-inspector.rows", Some(title), true, rows)?.interaction_domain(CONTROLLER_ID, DOMAIN)?.build()
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
