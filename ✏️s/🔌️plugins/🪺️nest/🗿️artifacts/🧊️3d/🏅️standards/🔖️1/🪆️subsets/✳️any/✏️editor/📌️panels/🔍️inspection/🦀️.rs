//! 🔍️ The inspection panel: the selected copies with their verbs, one selected part or container with its fields, else the rules.

use super::artifact::{CONTROLLER_ID, DOMAIN};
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
    Obstacle(String, String),
}

/// 🔎️ Copies win over a part, a part over a container.
pub fn inspected(document: &Nest3dSnapshot, selection: &[String]) -> Inspected {
    for id in selection {
        if let Some((container, obstacle)) = crate::scene::parse_obstacle_key(id) {
            if document.container(container).is_some_and(|target| target.obstacles.iter().any(|row| row.id == obstacle)) {
                return Inspected::Obstacle(container.into(), obstacle.into());
            }
        }
    }
    let copies: Vec<String> = selection.iter().filter(|id| crate::scene::parse_key(id).is_some()).cloned().collect();
    if !copies.is_empty() {
        return Inspected::Copies(copies);
    }
    if let Some((id, _)) = selection.iter().filter_map(|value| crate::scene::parse_target_copy(value)).find(|(id, copy)| document.container(id).is_some_and(|container| *copy < container.quantity)) {
        return Inspected::Container(id.to_string());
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

fn action_row(id: &str, caption: &str, action: &str, entries: &[(&'static str, &str)]) -> UiAssemblyResult<BuiltNode> {
    let bound = ActionFactory::new(CONTROLLER_ID).action(action, Some(args(entries)?))?;
    tree_item_with_action(format!("{ROOT}.{id}"), label(caption)?, None, bound)
}

fn fact(id: &str, caption: &str, value: String) -> UiAssemblyResult<BuiltNode> {
    tree_item_desc(format!("{ROOT}.{id}"), label(caption)?, Some(value))
}

fn commit_target_dimension(kind: ui::InputKind, action: &str, entries: &[(&str, &str)]) -> bool {
    kind == ui::InputKind::Number && action == "change-container" && entries.iter().any(|&(key, value)| key == "field" && matches!(value, "width" | "depth" | "height" | "radius" | "scaleX" | "scaleY" | "scaleZ"))
}

fn commit_stock_quantity(kind: ui::InputKind, action: &str, entries: &[(&str, &str)]) -> bool {
    kind == ui::InputKind::Number && matches!(action, "change-part" | "change-container") && entries.iter().any(|&(key, value)| key == "field" && value == "quantity")
}

fn commit_search_budget(kind: ui::InputKind, action: &str, entries: &[(&str, &str)]) -> bool {
    kind == ui::InputKind::Text && action == "change-rules" && entries.iter().any(|(key, value)| *key == "field" && matches!(*value, "workLimit" | "stallRounds" | "searchLanes" | "seed" | "targetVolume"))
}

fn field(id: &str, caption: &str, kind: ui::InputKind, value: &str, action: &str, entries: &[(&'static str, &str)]) -> UiAssemblyResult<BuiltNode> {
    let id = format!("{ROOT}.{id}");
    let input = ui::input(kind).value(text_value(value)?);
    let expected = commit_stock_quantity(kind, action, entries) || commit_target_dimension(kind, action, entries) || commit_search_budget(kind, action, entries);
    let commit = kind != ui::InputKind::Number || expected || action == "set-target-copy";
    let (mut control, trigger): (BuiltNode, ui::Trigger) = if commit {
        let mode = if expected { ui::UI_EXPECTED_VALUE_COMMIT } else { "blur" };
        (input.commit(text_value(mode)?).into(), ui::Trigger::Commit)
    } else {
        (input.into(), ui::Trigger::Change)
    };
    control.key = text_value(format!("{id}.control"))?;
    control.accessibility.label = Some(label(caption)?);
    let (action, args) = ActionFactory::new(CONTROLLER_ID).action(action, Some(args(entries)?))?;
    control.bindings.try_push(ui::ActionBinding { trigger, action, args, capability: None }).map_err(refused)?;
    ui::tree_item(label(caption)?).try_id(id).map_err(refused)?.try_child(control).map_err(refused)?.try_build().map_err(refused)
}

fn select_field(id: &str, caption: &str, value: &str, choices: &[(&str, &str)], action: &str, entries: &[(&'static str, &str)]) -> UiAssemblyResult<BuiltNode> {
    let path = format!("{ROOT}.{id}");
    let mut select = ui::select(text_value(value)?);
    for &(token, title) in choices {
        select = select.try_item(text_value(token)?, label(title)?).map_err(refused)?;
    }
    let mut control: BuiltNode = select.try_build().map_err(refused)?;
    control.key = text_value(format!("{path}.control"))?;
    control.accessibility.label = Some(label(caption)?);
    let (action, args) = ActionFactory::new(CONTROLLER_ID).action(action, Some(args(entries)?))?;
    control.bindings.try_push(ui::ActionBinding { trigger: ui::Trigger::Change, action, args, capability: None }).map_err(refused)?;
    ui::tree_item(label(caption)?).try_id(path).map_err(refused)?.try_child(control).map_err(refused)?.try_build().map_err(refused)
}

fn objective_field(objective: crate::schema::snapshot::Objective3d, locale: Locale) -> UiAssemblyResult<BuiltNode> {
    use crate::schema::snapshot::Objective3d::*;
    let say = |en, de| semio_plugin::surface_name(locale, en, de);
    let token = crate::scene::words::objective_token;
    let choices = [
        (token(MinimiseExtent), say("Lowest height", "Geringste Höhe")),
        (token(MinimiseCount), say("Fewest containers", "Wenigste Behälter")),
        (token(MinimiseCost), say("Lowest cost", "Geringste Kosten")),
        (token(MaximiseValue), say("Greatest value", "Größter Wert")),
        (token(SubsetSum), say("Subset sum (volume)", "Teilmengensumme (Volumen)")),
    ];
    select_field("objective", say("Solver objective", "Solverziel"), token(objective), &choices, "change-rules", &[("field", "objective")])
}

/// 🧱️ The rows of what is inspected.
pub fn rows(document: &Nest3dSnapshot, selection: &[String], locale: Locale) -> UiAssemblyResult<Vec<BuiltNode>> {
    rows_with_placements(document, &document.placements, selection, locale, 0)
}

fn actionable_waiting(document: &Nest3dSnapshot, only: &str, load_step: u64) -> bool {
    load_step == 0 && crate::scene::parse_key(only).is_some_and(|key| document.part(&key.part_id).is_some_and(|part| key.copy < part.quantity) && !document.placements.iter().any(|row| row.placement_key() == key))
}

#[derive(Debug, PartialEq, Eq)]
enum MissingCopyState { Committed, Reserved, Waiting }

fn missing_copy_state(document: &Nest3dSnapshot, id: &str) -> MissingCopyState {
    let Some(key) = crate::scene::parse_key(id) else { return MissingCopyState::Waiting };
    if document.placements.iter().any(|row| row.placement_key() == key) { MissingCopyState::Committed }
    else if document.is_waiting_reserved(&key) { MissingCopyState::Reserved }
    else { MissingCopyState::Waiting }
}

/// 🔎️ The inspection rows against the currently displayed placements.
pub fn rows_with_placements(document: &Nest3dSnapshot, placements: &[crate::schema::snapshot::Placement3d], selection: &[String], locale: Locale, load_step: u64) -> UiAssemblyResult<Vec<BuiltNode>> {
    use ui::InputKind::{Number, Text};
    let say = |en: &'static str, de: &'static str| semio_plugin::surface_name(locale, en, de);
    let optional = |value: Option<f64>| value.map(|value| value.to_string()).unwrap_or_default();
    let mut out = Vec::new();
    match inspected(document, selection) {
        Inspected::Copies(copies) => {
            if let [only] = copies.as_slice() {
                out.push(fact("copy", say("Copy", "Stück"), crate::scene::parse_key(only).map(|key| crate::scene::copy_label(&key)).unwrap_or_default())?);
                match placements.iter().find(|row| crate::scene::key_id(&row.placement_key()) == *only) {
                    Some(row) => {
                        out.push(fact("container", say("Container", "Behälter"), format!("{} #{}", row.container_id, row.container_copy + 1))?);
                        out.push(fact("position", say("Position (mm)", "Position (mm)"), format!("{:.1}, {:.1}, {:.1}", row.pose.x, row.pose.y, row.pose.z))?);
                        out.push(fact("state", say("State", "Zustand"), if row.pinned { say("pinned [P]", "fixiert [P]") } else { say("free", "frei") }.to_string())?);
                    }
                    None => {
                        let state = match missing_copy_state(document, only) {
                            MissingCopyState::Committed => say("not in current proposal · committed placement retained", "nicht im aktuellen Vorschlag · gespeicherte Platzierung bleibt"),
                            MissingCopyState::Reserved => say("waiting · pinned", "wartend · fixiert"),
                            MissingCopyState::Waiting => say("waiting for a place", "wartet auf einen Platz"),
                        };
                        out.push(fact("state", say("State", "Zustand"), state.to_string())?);
                        if actionable_waiting(document, only, load_step) {
                            out.push(fact("placeHelp", say("Format", "Format"), say("Target ID#copy; X; Y; Z (mm), copy starts at 1", "Ziel-ID#Exemplar; X; Y; Z (mm), Exemplar beginnt bei 1").to_string())?);
                            out.push(field("placeWaiting", say("Place waiting copy", "Wartendes Stück platzieren"), Text, "", "place-waiting", &[("key", only)])?);
                        }
                    },
                }
            } else {
                out.push(fact("copies", say("Selected copies", "Gewählte Stücke"), copies.len().to_string())?);
            }
            for (action, en, de) in [("pin", "Pin", "Fixieren"), ("unpin", "Unpin", "Lösen"), ("nudge-left", "Move left 1 mm", "1 mm nach links"), ("nudge-right", "Move right 1 mm", "1 mm nach rechts"), ("nudge-front", "Move forward 1 mm", "1 mm nach vorne"), ("nudge-back", "Move back 1 mm", "1 mm nach hinten"), ("nudge-up", "Move up 1 mm", "1 mm nach oben"), ("nudge-down", "Move down 1 mm", "1 mm nach unten"), ("rotate-left", "Rotate 90° left", "90° nach links drehen"), ("rotate-right", "Rotate 90° right", "90° nach rechts drehen"), ("rotate-tip", "Tip 90°", "Um 90° kippen"), ("mirror", "Mirror arrangement", "Anordnung spiegeln"), ("duplicate", "Duplicate", "Duplizieren"), ("unplace", "Unplace", "Herausnehmen"), ("compact", "Compact", "Verdichten"), ("toggle-hold", "Hold or release", "Halten oder loslassen")] {
                out.push(button(say(en, de), action)?);
            }
        }
        Inspected::Part(id) => {
            if let Some(part) = document.part(&id) {
                for (name, en, de, kind, value) in [
                    ("label", "Label", "Bezeichnung", Text, part.label.clone().unwrap_or_default()),
                    ("material", "Material", "Material", Text, part.material.clone().unwrap_or_default()),
                    ("quantity", "Quantity", "Anzahl", Number, part.quantity.to_string()),
                    ("mass", "Mass (kg)", "Masse (kg)", Number, part.mass.to_string()),
                    ("priority", "Priority", "Priorität", Number, part.priority.to_string()),
                    ("value", "Value", "Wert", Number, part.value.to_string()),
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
                let choices = [("fixed", say("Fixed", "Fest")), ("upright", say("Upright", "Aufrecht")), ("quarter", say("Quarter turns", "Vierteldrehungen")), ("list", say("Custom rotations", "Eigene Drehungen")), ("free", say("Free", "Frei"))];
                out.push(select_field("orientation", say("Orientation", "Ausrichtung"), crate::scene::words::orientation_token(&part.orientation), &choices, "change-part", &[("id", &part.id), ("field", "orientation")])?);
                if let crate::schema::snapshot::Orientation3d::List { quaternions } = &part.orientation {
                    out.push(fact("orientationCount", say("Custom rotations", "Eigene Drehungen"), quaternions.len().to_string())?);
                    for (index, row) in quaternions.iter().take(3).enumerate() {
                        if let [x, y, z, w] = row.as_slice() {
                            out.push(fact(&format!("orientationRow{index}"), &format!("{} {}", say("Rotation", "Drehung"), index + 1), format!("x {x:e}; y {y:e}; z {z:e}; w {w:e}"))?);
                        }
                    }
                    out.push(field("orientationSet", say("Set or append: index; x; y; z; w", "Ändern oder hinzufügen: Index; x; y; z; w"), Text, "", "change-part", &[("id", &part.id), ("field", "orientationSet")])?);
                    out.push(field("orientationRemove", say("Remove rotation by index", "Drehung nach Index entfernen"), Text, "", "change-part", &[("id", &part.id), ("field", "orientationRemove")])?);
                }
                if let crate::schema::snapshot::Shape3d::Box { width, depth, height } = part.shape {
                    for (name, en, de, value) in [("width", "Width (mm)", "Breite (mm)", width), ("depth", "Depth (mm)", "Tiefe (mm)", depth), ("height", "Height (mm)", "Höhe (mm)", height)] {
                        out.push(field(name, say(en, de), Number, &value.to_string(), "change-part", &[("id", &part.id), ("field", name)])?);
                    }
                }
                out.push(action_row(&format!("delete-part.{}", crate::schema::snapshot::inventory_row_source(&part.id)), say("Delete part", "Teil löschen"), "delete-part", &[("id", &part.id)])?);
            }
        }
        Inspected::Container(id) => {
            if let Some(container) = document.container(&id) {
                for (name, en, de, kind, value) in [
                    ("label", "Label", "Bezeichnung", Text, container.label.clone().unwrap_or_default()),
                    ("material", "Material", "Material", Text, container.material.clone().unwrap_or_default()),
                    ("quantity", "Quantity", "Anzahl", Number, container.quantity.to_string()),
                    ("cost", "Cost", "Kosten", Number, container.cost.to_string()),
                    ("maxMass", "Max mass (kg)", "Höchstmasse (kg)", Text, optional(container.max_mass)),
                    ("wallClearance", "Wall clearance (mm)", "Wandabstand (mm)", Number, container.wall_clearance.to_string()),
                ] {
                    out.push(field(name, say(en, de), kind, &value, "change-container", &[("id", &container.id), ("field", name)])?);
                }
                use crate::schema::snapshot::LoadingSide;
                let side = match container.loading_side {
                    LoadingSide::Top => "Top",
                    LoadingSide::PlusX => "PlusX",
                    LoadingSide::MinusX => "MinusX",
                    LoadingSide::PlusY => "PlusY",
                    LoadingSide::MinusY => "MinusY",
                };
                out.push(select_field("loadingSide", say("Loading side", "Beladeseite"), side, &[("Top", say("Top", "Oben")), ("PlusX", "+X"), ("MinusX", "−X"), ("PlusY", "+Y"), ("MinusY", "−Y")], "change-container", &[("id", &container.id), ("field", "loadingSide")])?);
                use crate::schema::snapshot::ContainerShape3d::{Box, Cylinder, Mesh, MeshChild};
                let primitive = match &container.shape {
                    Box { .. } => Some("box"),
                    Cylinder { .. } => Some("cylinder"),
                    _ => None,
                };
                out.push(fact("resizeHint", say("Resize", "Größe ändern"), say("Drag the corner arrows in the layout", "Eckpfeile in der Anordnung ziehen").into())?);
                if let Some(kind) = primitive {
                    out.push(select_field("shapeKind", say("Target geometry", "Zielgeometrie"), kind, &[("box", say("Box", "Quader")), ("cylinder", say("Cylinder", "Zylinder"))], "change-container", &[("id", &container.id), ("field", "shapeKind")])?);
                } else {
                    out.push(fact("shapeKind", say("Target geometry", "Zielgeometrie"), say("Mesh", "Netzmodell").into())?);
                }
                let dimensions = match &container.shape {
                    crate::schema::snapshot::ContainerShape3d::Box { width, depth, height } => vec![("width", "Width (mm)", "Breite (mm)", *width), ("depth", "Depth (mm)", "Tiefe (mm)", *depth), ("height", "Height (mm)", "Höhe (mm)", *height)],
                    crate::schema::snapshot::ContainerShape3d::Cylinder { radius, height } => vec![("radius", "Radius (mm)", "Radius (mm)", *radius), ("height", "Height (mm)", "Höhe (mm)", *height)],
                    Mesh { scale: [x, y, z], .. } | MeshChild { scale: [x, y, z], .. } => vec![("scaleX", "X scale", "X-Skalierung", *x), ("scaleY", "Y scale", "Y-Skalierung", *y), ("scaleZ", "Z scale", "Z-Skalierung", *z)],
                };
                let shape_witness = container.shape.dimension_source_witness();
                for (name, en, de, value) in dimensions {
                    out.push(field(name, say(en, de), Number, &value.to_string(), "change-container", &[("id", &container.id), ("field", name), ("expectedShape", &shape_witness)])?);
                }
                out.push(fact("obstacles", say("Obstacles", "Hindernisse"), container.obstacles.len().to_string())?);
                out.push(field("addObstacle", say("Add obstacle by ID (1 mm cube at origin)", "Hindernis per ID hinzufügen (1-mm-Quader am Ursprung)"), Text, "", "add-obstacle", &[("id", &container.id)])?);
                out.push(fact("obstacleHelp", say("Edit obstacles", "Hindernisse bearbeiten"), say("Select an obstacle in the document tree.", "Wähle ein Hindernis im Dokumentbaum.").into())?);
                out.push(action_row(&format!("delete-container.{}", crate::schema::snapshot::inventory_row_source(&container.id)), say("Delete container", "Behälter löschen"), "delete-container", &[("id", &container.id)])?);
            }
        }
        Inspected::Obstacle(container_id, obstacle_id) => {
            if let Some(obstacle) = document.container(&container_id).and_then(|container| container.obstacles.iter().find(|row| row.id == obstacle_id)) {
                out.push(fact("obstacleIdentity", say("Obstacle", "Hindernis"), obstacle.id.clone())?);
                out.push(fact("obstacleContainer", say("Container", "Behälter"), container_id.clone())?);
                for (name, en, de, value) in [
                    ("x", "X (mm)", "X (mm)", obstacle.x),
                    ("y", "Y (mm)", "Y (mm)", obstacle.y),
                    ("z", "Z (mm)", "Z (mm)", obstacle.z),
                    ("width", "Width (mm)", "Breite (mm)", obstacle.width),
                    ("depth", "Depth (mm)", "Tiefe (mm)", obstacle.depth),
                    ("height", "Height (mm)", "Höhe (mm)", obstacle.height),
                ] {
                    out.push(field(&format!("obstacle-{name}"), say(en, de), Number, &value.to_string(), "change-obstacle", &[("id", &container_id), ("obstacle", &obstacle_id), ("field", name)])?);
                }
                out.push(action_row("delete-obstacle", say("Delete obstacle", "Hindernis löschen"), "delete-obstacle", &[("id", &container_id), ("value", &obstacle_id)])?);
            }
        }
        Inspected::Rules => {
            let rules = &document.rules;
            for (name, en, de, kind, value) in [
                ("clearance", "Clearance (mm)", "Abstand (mm)", Number, rules.clearance.to_string()),
                ("minSupportRatio", "Smallest support (0 to 1)", "Kleinste Auflage (0 bis 1)", Number, rules.min_support_ratio.to_string()),
                ("balanceX", "Largest offset x (mm)", "Größter Versatz x (mm)", Text, optional(rules.balance.map(|balance| balance.max_offset_x))),
                ("balanceY", "Largest offset y (mm)", "Größter Versatz y (mm)", Text, optional(rules.balance.map(|balance| balance.max_offset_y))),
                ("targetVolume", "Subset-sum target (mm³)", "Teilmengenziel (mm³)", Text, optional(rules.target_volume)),
                ("searchLanes", "Search lanes (1–16)", "Suchspuren (1–16)", Text, rules.search_lanes.map(|n| n.to_string()).unwrap_or_default()),
                ("stallRounds", "Rounds without improvement", "Runden ohne Verbesserung", Text, rules.stall_rounds.map(|n| n.to_string()).unwrap_or_default()),
                ("workLimit", "Work limit", "Arbeitslimit", Text, rules.work_limit.map(|n| n.to_string()).unwrap_or_default()),
                ("seed", "Seed", "Startwert", Text, rules.seed.to_string()),
            ] {
                out.push(field(name, say(en, de), kind, &value, "change-rules", &[("field", name)])?);
            }
            out.push(objective_field(rules.objective, locale)?);
            let toggles = [("false", say("Off", "Aus")), ("true", say("On", "Ein"))];
            for (name, caption, enabled) in [
                ("gravity", say("Gravity", "Schwerkraft"), rules.gravity),
                ("lifoUnload", say("Enforce unload order", "Entladefolge einhalten"), rules.lifo_unload),
                ("noInterlocking", say("Prevent interlocking", "Verhaken verhindern"), rules.no_interlocking),
                ("cavityNesting", say("Parts in cavities", "Teile in Hohlräumen"), rules.cavity_nesting),
            ] {
                out.push(select_field(name, caption, if enabled { "true" } else { "false" }, &toggles, "change-rules", &[("field", name)])?);
            }
        }
    }
    Ok(out)
}

/// 🖼️ The inspection tree.
pub fn render(document: &Nest3dSnapshot, selection: &[String], view: &ViewModel) -> UiAssemblyResult<BuiltNode> {
    render_with_placements(document, &document.placements, selection, view)
}

/// 🖼️ The inspection tree for the displayed layout.
pub fn render_with_placements(document: &Nest3dSnapshot, placements: &[crate::schema::snapshot::Placement3d], selection: &[String], view: &ViewModel) -> UiAssemblyResult<BuiltNode> {
    render_with_page(document, placements, selection, view, 0, &crate::config::Nest3dConfig::default())
}

fn load_controls(load_step: u64, locale: Locale) -> UiAssemblyResult<Vec<BuiltNode>> {
    let say = |en, de| semio_plugin::surface_name(locale, en, de);
    Ok(vec![
        field("loadStep", say("Loading step (0: all)", "Ladeschritt (0: alle)"), ui::InputKind::Number, &load_step.to_string(), "set-load-step", &[])?,
        button(say("Previous loading step", "Vorheriger Ladeschritt"), "load-step-previous")?,
        button(say("Next loading step", "Nächster Ladeschritt"), "load-step-next")?,
        button(say("Show whole load", "Ganze Ladung zeigen"), "load-step-all")?,
    ])
}

fn section_status(axis: &str, fraction: f64, locale: Locale) -> String {
    match axis {
        "x" | "y" | "z" => format!("{} · {:.0}%", axis.to_uppercase(), fraction * 100.0),
        _ => semio_plugin::surface_name(locale, "Off", "Aus").to_string(),
    }
}

fn section_controls(axis: &str, fraction: f64, locale: Locale) -> UiAssemblyResult<Vec<BuiltNode>> {
    let say = |en, de| semio_plugin::surface_name(locale, en, de);
    let state = section_status(axis, fraction, locale);
    Ok(vec![
        fact("sectionState", say("Section", "Schnitt"), state)?,
        button(say("Section X", "Schnitt X"), "section-x")?,
        button(say("Section Y", "Schnitt Y"), "section-y")?,
        button(say("Section Z", "Schnitt Z"), "section-z")?,
        button(say("Move section forward", "Schnitt nach vorne"), "section-forward")?,
        button(say("Move section back", "Schnitt zurück"), "section-back")?,
        button(say("Turn section off", "Schnitt ausschalten"), "section-off")?,
    ])
}

/// 📄️ The inspection tree with local waiting-copy navigation.
pub fn render_with_page(document: &Nest3dSnapshot, placements: &[crate::schema::snapshot::Placement3d], selection: &[String], view: &ViewModel, waiting_page: u32, config: &crate::config::Nest3dConfig) -> UiAssemblyResult<BuiltNode> {
    let load_step = config.load_step;
    let say = |en, de| semio_plugin::surface_name(view.locale, en, de);
    let count = crate::scene::waiting_page_count(document, placements).max(1);
    let page = waiting_page.min(count - 1) + 1;
    let mut entries = load_controls(load_step, view.locale)?;
    entries.extend(section_controls(&config.section_axis, config.section_fraction, view.locale)?);
    if count > 1 {
        let caption = format!("{} (1–{count})", say("Waiting copies page", "Seite wartender Stücke"));
        entries.push(field("waitingPage", &caption, ui::InputKind::Number, &page.to_string(), "set-waiting-page", &[])?);
        if load_step == 0 {
            let navigation = |id, title, next: u32| {
                let action = ActionFactory::new(CONTROLLER_ID).action("set-waiting-page", Some(args(&[("value", &next.to_string())])?))?;
                tree_item_with_action(format!("{ROOT}.{id}"), label(title)?, None, action)
            };
            if page > 1 { entries.push(navigation("waitingPrevious", say("Previous waiting page", "Vorherige Warteseite"), page - 1)?); }
            if page < count { entries.push(navigation("waitingNext", say("Next waiting page", "Nächste Warteseite"), page + 1)?); }
        } else {
            entries.push(fact("waitingHidden", say("Waiting copies", "Wartende Stücke"), say("Set loading step to 0 to show waiting copies", "Ladeschritt 0 zeigt wartende Stücke an").into())?);
        }
    }
    if let Inspected::Container(id) = inspected(document, selection) {
        if let Some(container) = document.container(&id).filter(|container| container.quantity > 0) {
            let copy = crate::scene::parse_target_copy(&config.target_reveal).filter(|(target, copy)| *target == id.as_str() && *copy < container.quantity).map_or(1, |(_, copy)| u64::from(copy) + 1);
            let caption = format!("{} (1–{})", say("Show target copy", "Zielkopie anzeigen"), container.quantity);
            entries.push(field("targetCopy", &caption, ui::InputKind::Number, &copy.to_string(), "set-target-copy", &[("id", &id)])?);
            let action = ActionFactory::new(CONTROLLER_ID).action("set-target-copy", Some(args(&[("id", &id), ("value", "1")])?))?;
            entries.push(tree_item_with_action(format!("{ROOT}.showTargetCopy"), label(say("Show copy 1", "Kopie 1 anzeigen"))?, None, action)?);
            entries.push(fact("targetTypeScope", say("Target settings", "Zieleinstellungen"), say("Changes apply to every copy of this target type", "Änderungen gelten für alle Kopien dieses Zieltyps").into())?);
        }
    }
    entries.extend(rows_with_placements(document, placements, selection, view.locale, load_step)?);
    let rows = semio_plugin::ui_node_list(entries.into_iter().map(Ok))?;
    let title = label(semio_plugin::surface_name(view.locale, "Selection", "Auswahl"))?;
    PanelTreeBuilder::new(ROOT)?.section("nest-nest3d-inspector.rows", Some(title), true, rows)?.interaction_domain(CONTROLLER_ID, DOMAIN)?.build()
}


#[cfg(test)]
mod selection_tests {
    use super::*;

    #[test]
    fn waiting_action_obeys_loading_filter_and_stock() {
        let document = crate::examples::mixed_carton_pallet::snapshot();
        let key = "copy:carton-small#9999";
        let mut available = document.clone();
        available.parts.iter_mut().find(|part| part.id == "carton-small").unwrap().quantity = 10_000;
        assert!(actionable_waiting(&available, key, 0));
        assert!(!actionable_waiting(&available, key, 1));
        assert!(!actionable_waiting(&document, key, 0));
    }

    #[test]
    fn missing_copy_state_distinguishes_committed_and_waiting() {
        use crate::schema::snapshot::{Placement3d, PlacementKey};
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/missing-copy-state.json")).unwrap();
        for case in fixture["cases"].as_array().unwrap() {
            let key = PlacementKey { part_id: "part".into(), copy: 0 };
            let mut document = Nest3dSnapshot::default();
            if case["committed"].as_bool().unwrap() { document.placements.push(Placement3d { part_id: key.part_id.clone(), copy: key.copy, ..Default::default() }); }
            if case["reserved"].as_bool().unwrap() { document.waiting_reservations.push(key); }
            let expected = match case["state"].as_str().unwrap() { "committed" => MissingCopyState::Committed, "reserved" => MissingCopyState::Reserved, _ => MissingCopyState::Waiting };
            assert_eq!(missing_copy_state(&document, "copy:part#0"), expected);
        }
    }

    #[test]
    fn loading_step_control_displays_active_step() {
        let _ui_arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/loading-controls.json")).unwrap();
        for step in fixture["steps"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap()) {
            let rows = load_controls(step, Locale::En).unwrap();
            let control = rows.iter().flat_map(|row| row.children.iter()).find(|node| node.key.as_str() == "nest-nest3d-inspector.loadStep.control").unwrap();
            let ui::Component::Input(input) = &control.component else { panic!("loading step input") };
            assert_eq!(input.value.as_ref(), step.to_string());
            assert!(!control.bindings.is_empty());
            assert_eq!(rows.len(), 1 + fixture["actions"].as_array().unwrap().len());
        }
    }

    #[test]
    fn rule_toggles_preserve_translated_labels_and_canonical_values() {
        let _ui_arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/rule-toggle-controls.json")).unwrap();
        let mut document = Nest3dSnapshot::default();
        for invert in [false, true] {
            document.rules.gravity = !invert;
            document.rules.lifo_unload = invert;
            document.rules.no_interlocking = !invert;
            document.rules.cavity_nesting = invert;
            for (locale, lang) in [(Locale::En, "en"), (Locale::De, "de")] {
                let rows = rows_with_placements(&document, &[], &[], locale, 0).unwrap();
                for expected in fixture["controls"].as_array().unwrap() {
                    let key = format!("{ROOT}.{}.control", expected["field"].as_str().unwrap());
                    let control = rows.iter().flat_map(|row| row.children.iter()).find(|node| node.key.as_str() == key).unwrap();
                    let ui::Component::Select(select) = &control.component else { panic!("rule select") };
                    assert_eq!(select.value.as_str(), (expected["enabled"].as_bool().unwrap() ^ invert).to_string());
                    assert_eq!(control.accessibility.label, Some(label(expected[lang].as_str().unwrap()).unwrap()));
                    assert_eq!(select.items.len(), 2);
                    for (item, expected) in select.items.iter().zip(fixture["options"].as_array().unwrap()) {
                        assert_eq!(item.value.as_str(), expected["value"].as_str().unwrap());
                        assert_eq!(item.label, label(expected[lang].as_str().unwrap()).unwrap());
                    }
                    assert_eq!(control.bindings.len(), 1);
                    assert_eq!(control.bindings.iter().next().unwrap().trigger, ui::Trigger::Change);
                }
            }
        }
    }

    #[test]
    fn section_controls_show_current_state() {
        let _ui_arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/section-controls.json")).unwrap();
        for case in fixture["cases"].as_array().unwrap() {
            let axis = case["axis"].as_str().unwrap();
            let fraction = case["fraction"].as_f64().unwrap();
            assert_eq!(section_status(axis, fraction, Locale::En), case["state"].as_str().unwrap());
            for locale in [Locale::En, Locale::De] { assert_eq!(section_controls(axis, fraction, locale).unwrap().len(), 7); }
        }
    }

    #[test]
    fn loading_controls_remain_visible_for_each_selection() {
        fn has_control(node: &BuiltNode) -> bool {
            node.key.as_str() == "nest-nest3d-inspector.loadStep.control" || node.children.iter().any(has_control)
        }
        let _ui_arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
        let document = crate::examples::mixed_carton_pallet::snapshot();
        let view = ViewModel::new(Locale::En, semio_ui_locale::Terminology::Native);
        let selections = [Vec::new(), vec![format!("container:{}", document.containers[0].id)], vec!["copy:carton-small#0".into()]];
        for selection in selections {
            let config = crate::config::Nest3dConfig { load_step: 2, ..Default::default() };
            let tree = render_with_page(&document, &document.placements, &selection, &view, 0, &config).unwrap();
            assert!(has_control(&tree));
            semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::ComponentTree::new(tree)).unwrap();
        }
    }

    #[test]
    fn container_geometry_commits_numeric_drafts() {
        let _ui_arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../../🧪️tests/🧫️fixtures/geometry-commit.json")).unwrap();
        use crate::schema::snapshot::ContainerShape3d;
        let mut document = crate::examples::mixed_carton_pallet::snapshot();
        let selection = [format!("container:{}", document.containers[0].id)];
        let mut seen = std::collections::BTreeSet::new();
        for shape in [ContainerShape3d::Box { width: 120.0, depth: 80.0, height: 60.0 }, ContainerShape3d::Cylinder { radius: 60.0, height: 60.0 }, ContainerShape3d::Mesh { positions: vec![], indices: vec![], source_id: "mesh".into(), scale: [1.0; 3] }] {
            document.containers[0].shape = shape;
            for locale in [Locale::En, Locale::De] {
                let rows = rows_with_placements(&document, &document.placements, &selection, locale, 0).unwrap();
                for case in fixture["cases"].as_array().unwrap().iter().filter(|case| case["dimension"] == "3d") {
                    let name = case["field"].as_str().unwrap();
                    let key = format!("nest-nest3d-inspector.{name}.control");
                    let Some(control) = rows.iter().flat_map(|row| row.children.iter()).find(|node| node.key.as_str() == key) else { continue };
                    seen.insert(name.to_owned());
                    let ui::Component::Input(input) = &control.component else { panic!("geometry input") };
                    let commit = case["trigger"] == "commit";
                    assert_eq!(input.commit.as_ref().map(|value| value.as_str()), if commit { Some(ui::UI_EXPECTED_VALUE_COMMIT) } else { None });
                    assert_eq!(control.bindings.iter().next().unwrap().trigger, if commit { ui::Trigger::Commit } else { ui::Trigger::Change });
                }
            }
        }
        assert_eq!(seen.len(), fixture["cases"].as_array().unwrap().iter().filter(|case| case["dimension"] == "3d").count());
    }

    #[test]
    fn stock_quantity_input_commits_only_on_enter_or_blur() {
        let _ui_arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/stock-quantity-commit.json")).unwrap();
        let document = crate::examples::mixed_carton_pallet::snapshot();
        for (prefix, id, other) in [("part", &document.parts[0].id, "mass"), ("container", &document.containers[0].id, "cost")] {
            for locale in [Locale::En, Locale::De] {
                let selection = [format!("{prefix}:{id}")];
                let rows = rows_with_placements(&document, &document.placements, &selection, locale, 0).unwrap();
                let control = rows.iter().flat_map(|row| row.children.iter()).find(|node| node.key.as_str() == "nest-nest3d-inspector.quantity.control").unwrap();
                let ui::Component::Input(input) = &control.component else { panic!("quantity input") };
                assert_eq!(input.kind, ui::InputKind::Number);
                assert_eq!(input.commit.as_ref().map(|text| text.as_str()), Some(fixture["commit"].as_str().unwrap()));
                assert_eq!(control.bindings.iter().next().unwrap().trigger, ui::Trigger::Commit);
                let key = format!("nest-nest3d-inspector.{other}.control");
                let control = rows.iter().flat_map(|row| row.children.iter()).find(|node| node.key.as_str() == key).unwrap();
                assert_eq!(control.bindings.iter().next().unwrap().trigger, ui::Trigger::Change);
            }
        }
    }

    #[test]
    fn retained_search_budget_controls_carry_edit_start_witnesses() {
        let _ui_arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
        let document = Nest3dSnapshot::default();
        for locale in [Locale::En, Locale::De] {
            let rows = rows_with_placements(&document, &[], &[], locale, 0).unwrap();
            for field in ["workLimit", "stallRounds", "searchLanes"] {
                let key = format!("nest-nest3d-inspector.{field}.control");
                let control = rows.iter().flat_map(|row| row.children.iter()).find(|node| node.key.as_str() == key).unwrap();
                let ui::Component::Input(input) = &control.component else { panic!("budget input") };
                assert_eq!(input.kind, ui::InputKind::Text);
                assert_eq!(input.commit.as_ref().map(|text| text.as_str()), Some(ui::UI_EXPECTED_VALUE_COMMIT));
                let binding = control.bindings.iter().next().unwrap();
                assert_eq!(binding.trigger, ui::Trigger::Commit);
                let args = serde_json::to_value(binding.args.as_ref().unwrap()).unwrap();
                assert_eq!(args["field"], field);
            }
        }
    }

    #[test]
    fn delete_actions_bind_the_visible_kind() {
        use crate::schema::snapshot::{Container3d, Part3d};
        let _ui_arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/kind-delete-identity.json")).unwrap();
        let document = Nest3dSnapshot { parts: vec![Part3d { id: "a".into(), ..Default::default() }, Part3d { id: "a#ü".into(), ..Default::default() }, Part3d { id: "b".into(), ..Default::default() }], containers: vec![Container3d { id: "a".into(), ..Default::default() }, Container3d { id: "b".into(), ..Default::default() }], ..Default::default() };
        for case in fixture["cases"].as_array().unwrap() {
            for id in [case["visible"].as_str().unwrap(), case["selected"].as_str().unwrap()] {
                let selection = [format!("{}:{id}", case["kind"].as_str().unwrap())];
                let rows = rows_with_placements(&document, &[], &selection, Locale::En, 0).unwrap();
                let key = format!("{ROOT}.{}.{}", case["action"].as_str().unwrap(), crate::schema::snapshot::inventory_row_source(&id.to_string()));
                let row = rows.iter().find(|row| row.key.as_str() == key).unwrap();
                let ui::Component::TreeItem(item) = &row.component else { panic!("delete action") };
                let target = item.target.as_ref().unwrap();
                assert_eq!(target.activation.as_ref().unwrap().as_str(), case["action"].as_str().unwrap());
                let args = serde_json::to_value(target.args.as_ref().unwrap()).unwrap();
                assert_eq!(args["id"], id);
            }
        }
    }

    #[test]
    fn target_dimension_binding_keeps_target_and_shape_identity() {
        use crate::schema::snapshot::{Container3d, ContainerShape3d};
        let _ui_arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
        let shape = ContainerShape3d::Box { width: 5.0, depth: 6.0, height: 7.0 };
        let document = Nest3dSnapshot { containers: vec![Container3d { id: "a".into(), shape: shape.clone(), ..Default::default() }, Container3d { id: "b".into(), shape, ..Default::default() }], ..Default::default() };
        for id in ["a", "b"] {
            let rows = rows_with_placements(&document, &document.placements, &[format!("container:{id}")], Locale::En, 0).unwrap();
            let control = rows.iter().flat_map(|row| row.children.iter()).find(|node| node.key.as_str() == "nest-nest3d-inspector.width.control").unwrap();
            let ui::Component::Input(input) = &control.component else { panic!("dimension input") };
            assert_eq!(input.commit.as_ref().map(|text| text.as_str()), Some(ui::UI_EXPECTED_VALUE_COMMIT));
            let binding = control.bindings.iter().next().unwrap();
            assert_eq!(binding.trigger, ui::Trigger::Commit);
            let args = serde_json::to_value(binding.args.as_ref().unwrap()).unwrap();
            assert_eq!(args["id"], id);
            assert_eq!(args["field"], "width");
            assert_eq!(args["expectedShape"], "box");
        }
    }

    #[test]
    fn obstacle_selection_shows_all_dimensions() {
        use crate::schema::snapshot::{Container3d, Obstacle};
        let _ui_arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
        let container = "目标:1";
        let obstacle = "碍:角";
        let mut document = Nest3dSnapshot::default();
        document.containers.push(Container3d { id: container.into(), obstacles: vec![Obstacle { id: obstacle.into(), x: 1.0, y: 2.0, z: 3.0, width: 4.0, depth: 5.0, height: 6.0 }], ..Default::default() });
        let key = crate::scene::obstacle_key(container, obstacle);
        assert_eq!(crate::scene::parse_obstacle_key(&key), Some((container, obstacle)));
        assert_eq!(inspected(&document, std::slice::from_ref(&key)), Inspected::Obstacle(container.into(), obstacle.into()));
        for locale in [Locale::En, Locale::De] {
            let rows = rows_with_placements(&document, &[], std::slice::from_ref(&key), locale, 0).unwrap();
            for (name, value) in [("x", "1"), ("y", "2"), ("z", "3"), ("width", "4"), ("depth", "5"), ("height", "6")] {
                let expected = format!("nest-nest3d-inspector.obstacle-{name}.control");
                let control = rows.iter().flat_map(|row| row.children.iter()).find(|node| node.key.as_str() == expected).unwrap();
                let ui::Component::Input(input) = &control.component else { panic!("obstacle input") };
                assert_eq!(input.value.as_ref(), value);
                assert!(!control.bindings.is_empty());
            }
        }
    }

    #[test]
    fn target_key_with_copy_suffix_remains_a_target() {
        let mut document = Nest3dSnapshot::default();
        document.containers.push(crate::schema::snapshot::Container3d { id: "x#0".into(), ..Default::default() });
        assert_eq!(inspected(&document, &["container:x#0".into()]), Inspected::Container("x#0".into()));
        assert_eq!(inspected(&document, &["copy:container:x#0".into()]), Inspected::Copies(vec!["copy:container:x#0".into()]));
    }
}
