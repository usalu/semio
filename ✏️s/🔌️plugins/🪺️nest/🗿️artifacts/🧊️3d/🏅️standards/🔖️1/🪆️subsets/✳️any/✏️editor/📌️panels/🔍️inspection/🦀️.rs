//! 🔍️ The inspection panel: the selected copies with their verbs, one selected part or container with its fields, else the rules.

use crate::editor::nest3d::panels::artifact::{CONTROLLER_ID, DOMAIN};
use crate::Nest3dSnapshot;
use semio_plugin::{tree_item_desc, tree_item_with_action, ActionFactory, BuiltNode, PanelGroup, PanelTabDefinition, PanelTabKind, PanelTreeBuilder, PluginAssemblyError, UiAssemblyResult, UiMapBuilder, UiText, UiValue, ViewModel, FRAMEWORK_PANEL_TAB_INSPECTION_ID, FRAMEWORK_PANEL_TAB_INSPECTION_LABEL};
use semio_ui_contract as ui;
use semio_ui_locale::{Locale, LocalizedLabel};
use ui::{Buildable, HasBase, HasChildren};

/// 🧾️ The body key.
pub const BODY: &str = "nest.nest3d.inspection";
const ROOT: &str = "nest-nest3d-inspector";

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
    Container(String),
}

/// 🔎️ Copies win over a part, a part over a container.
pub fn inspected(document: &Nest3dSnapshot, selection: &[String]) -> Inspected {
    let copies: Vec<String> = selection.iter().filter(|id| id.contains('#')).cloned().collect();
    if !copies.is_empty() {
        return Inspected::Copies(copies);
    }
    if let Some(part) = document.parts.iter().find(|part| selection.contains(&format!("part:{}", part.id))) {
        return Inspected::Part(part.id.clone());
    }
    document.containers.iter().find(|container| selection.contains(&format!("container:{}", container.id))).map_or(Inspected::Rules, |container| Inspected::Container(container.id.clone()))
}

fn refused<E>(_: E) -> PluginAssemblyError {
    PluginAssemblyError::new("ui.fixed-capacity", "nest3d inspector admission failed")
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
pub fn rows(document: &Nest3dSnapshot, selection: &[String], locale: Locale) -> UiAssemblyResult<Vec<BuiltNode>> {
    use ui::InputKind::{Number, Text};
    let say = |en: &'static str, de: &'static str| semio_plugin::surface_name(locale, en, de);
    let optional = |value: Option<f64>| value.map(|value| value.to_string()).unwrap_or_default();
    let mut out = Vec::new();
    match inspected(document, selection) {
        Inspected::Copies(copies) => {
            if let [only] = copies.as_slice() {
                out.push(fact("copy", say("Copy", "Stück"), only.clone())?);
                match document.placements.iter().find(|row| crate::scene::key_id(&row.placement_key()) == *only) {
                    Some(row) => {
                        out.push(fact("container", say("Container", "Behälter"), format!("{} #{}", row.container_id, row.container_copy + 1))?);
                        out.push(fact("position", say("Position (mm)", "Position (mm)"), format!("{:.1}, {:.1}, {:.1}", row.pose.x, row.pose.y, row.pose.z))?);
                        out.push(fact("state", say("State", "Zustand"), if row.pinned { say("pinned [P]", "fixiert [P]") } else { say("free", "frei") }.to_string())?);
                    }
                    None => out.push(fact("state", say("State", "Zustand"), say("waiting for a place", "wartet auf einen Platz").to_string())?),
                }
            } else {
                out.push(fact("copies", say("Selected copies", "Gewählte Stücke"), copies.len().to_string())?);
            }
            for (action, en, de) in [("pin", "Pin", "Fixieren"), ("unpin", "Unpin", "Lösen"), ("rotate-left", "Rotate 90° left", "90° nach links drehen"), ("rotate-right", "Rotate 90° right", "90° nach rechts drehen"), ("rotate-tip", "Tip 90°", "Um 90° kippen"), ("mirror", "Mirror arrangement", "Anordnung spiegeln"), ("duplicate", "Duplicate", "Duplizieren"), ("unplace", "Unplace", "Herausnehmen"), ("compact", "Compact", "Verdichten"), ("toggle-hold", "Hold or release", "Halten oder loslassen")] {
                out.push(button(say(en, de), action)?);
            }
        }
        Inspected::Part(id) => {
            if let Some(part) = document.part(&id) {
                for (name, en, de, kind, value) in [
                    ("label", "Label", "Bezeichnung", Text, part.label.clone().unwrap_or_default()),
                    ("quantity", "Quantity", "Anzahl", Number, part.quantity.to_string()),
                    ("mass", "Mass (kg)", "Masse (kg)", Number, part.mass.to_string()),
                    ("priority", "Priority", "Priorität", Number, part.priority.to_string()),
                    ("value", "Value", "Wert", Number, part.value.to_string()),
                    ("orientation", "Orientation (fixed, upright, quarter, free)", "Ausrichtung (fixed, upright, quarter, free)", Text, crate::scene::words::orientation_token(&part.orientation).to_string()),
                    ("stackable", "Stackable (true/false)", "Stapelbar (true/false)", Text, part.stackable.to_string()),
                    ("fragile", "Fragile (true/false)", "Zerbrechlich (true/false)", Text, part.fragile.to_string()),
                    ("maxLoad", "Max load (kg)", "Höchstlast (kg)", Text, optional(part.max_load)),
                    ("group", "Group", "Gruppe", Text, part.group.clone().unwrap_or_default()),
                    ("unloadOrder", "Unload order", "Entladefolge", Text, part.unload_order.map(|order| order.to_string()).unwrap_or_default()),
                    ("clearance", "Clearance (mm)", "Abstand (mm)", Text, optional(part.clearance)),
                    ("allowedContainers", "Allowed containers (blank: all)", "Erlaubte Behälter (leer: alle)", Text, part.allowed_container_ids.join(",")),
                ] {
                    out.push(field(name, say(en, de), kind, &value, "change-part", &[("id", &part.id), ("field", name)])?);
                }
                out.push(button(say("Delete part", "Teil löschen"), "delete-part")?);
            }
        }
        Inspected::Container(id) => {
            if let Some(container) = document.container(&id) {
                for (name, en, de, kind, value) in [
                    ("label", "Label", "Bezeichnung", Text, container.label.clone().unwrap_or_default()),
                    ("quantity", "Quantity", "Anzahl", Number, container.quantity.to_string()),
                    ("cost", "Cost", "Kosten", Number, container.cost.to_string()),
                    ("maxMass", "Max mass (kg)", "Höchstmasse (kg)", Text, optional(container.max_mass)),
                    ("wallClearance", "Wall clearance (mm)", "Wandabstand (mm)", Number, container.wall_clearance.to_string()),
                ] {
                    out.push(field(name, say(en, de), kind, &value, "change-container", &[("id", &container.id), ("field", name)])?);
                }
                out.push(button(say("Delete container", "Behälter löschen"), "delete-container")?);
            }
        }
        Inspected::Rules => {
            let rules = &document.rules;
            for (name, en, de, kind, value) in [
                ("clearance", "Clearance (mm)", "Abstand (mm)", Number, rules.clearance.to_string()),
                ("objective", "Objective (minimiseExtent, minimiseCount, minimiseCost, maximiseValue)", "Ziel (minimiseExtent, minimiseCount, minimiseCost, maximiseValue)", Text, crate::scene::words::objective_token(rules.objective).to_string()),
                ("minSupportRatio", "Smallest support (0 to 1)", "Kleinste Auflage (0 bis 1)", Number, rules.min_support_ratio.to_string()),
                ("gravity", "Gravity (true/false)", "Schwerkraft (true/false)", Text, rules.gravity.to_string()),
                ("balanceX", "Largest offset x (mm)", "Größter Versatz x (mm)", Text, optional(rules.balance.map(|balance| balance.max_offset_x))),
                ("balanceY", "Largest offset y (mm)", "Größter Versatz y (mm)", Text, optional(rules.balance.map(|balance| balance.max_offset_y))),
                ("lifoUnload", "Unload order binds (true/false)", "Entladefolge gilt (true/false)", Text, rules.lifo_unload.to_string()),
                ("noInterlocking", "No interlocking (true/false)", "Kein Verhaken (true/false)", Text, rules.no_interlocking.to_string()),
                ("cavityNesting", "Parts in cavities (true/false)", "Teile in Hohlräumen (true/false)", Text, rules.cavity_nesting.to_string()),
                ("seed", "Seed", "Startwert", Number, rules.seed.to_string()),
            ] {
                out.push(field(name, say(en, de), kind, &value, "change-rules", &[("field", name)])?);
            }
            out.push(field("loadStep", say("Loading step (0: all)", "Ladeschritt (0: alle)"), Number, "0", "set-load-step", &[])?);
        }
    }
    Ok(out)
}

/// 🖼️ The inspection tree.
pub fn render(document: &Nest3dSnapshot, selection: &[String], view: &ViewModel) -> UiAssemblyResult<BuiltNode> {
    let rows = semio_plugin::ui_node_list(rows(document, selection, view.locale)?.into_iter().map(Ok))?;
    let title = label(semio_plugin::surface_name(view.locale, "Selection", "Auswahl"))?;
    PanelTreeBuilder::new(ROOT)?.section("nest-nest3d-inspector.rows", Some(title), true, rows)?.interaction_domain(CONTROLLER_ID, DOMAIN)?.build()
}

