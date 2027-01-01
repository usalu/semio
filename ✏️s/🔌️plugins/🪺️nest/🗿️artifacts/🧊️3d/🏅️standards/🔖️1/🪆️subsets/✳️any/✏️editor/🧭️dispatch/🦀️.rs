//! 🧭️ The pure command reducer: one command over the document, the pane settings, the held copies and the selection.

use super::*;
use super::operations::target_dimension;
use crate::schema::mutations::{change_rules::ChangeRules, set_container_quantity::SetContainerQuantity, set_part_quantity::SetPartQuantity};
use crate::schema::snapshot::Placement3d;

/// 🧾️ What a command reads besides itself.
#[derive(Clone, Copy)]
pub struct Session<'a> {
    pub document: &'a Nest3dSnapshot,
    pub children: Option<&'a semio_plugin::ChildContentView>,
    pub config: &'a Nest3dConfig,
    pub transient: &'a Nest3dTransient,
    pub selection: &'a [String],
    pub window_id: Option<&'a str>,
    pub locale: Option<Locale>,
    pub preview_placed: Option<u64>,
    pub preview_rows: Option<&'a [Placement3d]>,
    pub preview_run: Option<&'a tools::nest::Nest3dRunView>,
    pub nest_run: Option<tools::nest::RunKind>,
}

/// 📬️ What a command publishes: one history entry and the client's ephemeral changes.
#[derive(Default)]
pub struct Outcome {
    pub emit: Emit<Nest3dMutation, Nest3dConfigMutation>,
    pub transient: Vec<Nest3dTransientMutation>,
    pub presence: Vec<Nest3dPresenceMutation>,
}

impl Outcome {
    fn document(mutations: Vec<Nest3dMutation>) -> Self {
        Self { emit: if mutations.is_empty() { Emit::default() } else { Emit::mutations(mutations) }, ..Self::default() }
    }

    fn effect(effect: semio_plugin::Effect) -> Self {
        Self { emit: Emit::effect(effect), ..Self::default() }
    }

    fn config(mutation: Nest3dConfigMutation) -> Self {
        Self { emit: Emit::config(vec![mutation]), ..Self::default() }
    }
}

/// ⚠️ A user-reachable refusal under its notice code.
pub fn refusal(code: &'static str, message: impl Into<String>) -> Fault {
    Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new(code), message.into())
}

fn invalid(message: impl Into<String>) -> Fault {
    refusal("nest3d.value.invalid", message)
}

fn step_copy(document: &Nest3dSnapshot, selection: &[String], forward: bool) -> Option<String> {
    use std::collections::{BTreeMap, BTreeSet};
    use crate::scene::{key_id, parse_key};
    use crate::schema::snapshot::{Part3d, PlacementKey};
    let mut selected = BTreeMap::<String, u32>::new();
    for key in selection.iter().filter_map(|id| parse_key(id)) {
        selected.entry(key.part_id).and_modify(|copy| *copy = (*copy).min(key.copy)).or_insert(key.copy);
    }
    let kinds: BTreeSet<_> = selection.iter().filter_map(|id| id.strip_prefix("part:")).collect();
    let mut budget = semio_s_plugin_nest_spatial::problem::INSTANCE_LIMIT;
    let mut stock = document.parts.iter().filter_map(|part| {
        let count = u64::from(part.quantity).min(budget);
        budget -= count;
        (count > 0).then_some((part, count as u32))
    }).peekable();
    let key = |part: &Part3d, copy| key_id(&PlacementKey { part_id: part.id.clone(), copy });
    let first = stock.peek().copied()?;
    let mut earlier = None;
    let mut part_anchor = None;
    while let Some((part, count)) = stock.next() {
        if let Some(copy) = selected.get(&part.id).copied().filter(|copy| *copy < count) {
            if forward {
                let (next, offset) = if copy + 1 < count { (part, copy + 1) } else { (stock.next().unwrap_or(first).0, 0) };
                return Some(key(next, offset));
            }
            if copy > 0 { return Some(key(part, copy - 1)); }
            let (last, count) = earlier.unwrap_or_else(|| stock.last().unwrap_or((part, count)));
            return Some(key(last, count - 1));
        }
        if part_anchor.is_none() && kinds.contains(part.id.as_str()) {
            part_anchor = Some((part, earlier));
        }
        earlier = Some((part, count));
    }
    if let Some((part, previous)) = part_anchor {
        if forward { return Some(key(part, 0)); }
        let (part, count) = previous.or(earlier)?;
        return Some(key(part, count - 1));
    }
    let (part, copy) = if forward { (first.0, 0) } else { earlier.map(|(part, count)| (part, count - 1))? };
    Some(key(part, copy))
}

fn named(keys: &[String], selection: &[String]) -> Vec<String> {
    if keys.is_empty() { selection.to_vec() } else { keys.to_vec() }
}

fn chosen(id: &str, selection: &[String], prefix: &str) -> Option<String> {
    if id.is_empty() { selection.iter().find_map(|id| id.strip_prefix(prefix)).map(str::to_string) } else { Some(id.to_string()) }
}

fn part_id(document: &Nest3dSnapshot, id: &str, selection: &[String]) -> Result<String, Fault> {
    let selected = if id.is_empty() {
        selection.iter().find_map(|selected| {
            if let Some(part) = selected.strip_prefix("part:") {
                return document.part(part).map(|part| part.id.clone());
            }
            let key = crate::scene::parse_key(selected)?;
            document.part(&key.part_id).filter(|part| key.copy < part.quantity).map(|part| part.id.clone())
        })
    } else {
        document.part(id).map(|part| part.id.clone())
    };
    selected.ok_or_else(|| refusal("nest3d.part.unknown", "no such part"))
}

fn container_id(document: &Nest3dSnapshot, id: &str, selection: &[String]) -> Result<String, Fault> {
    chosen(id, selection, "container:").filter(|id| document.container(id).is_some()).ok_or_else(|| refusal("nest3d.container.unknown", "no such container"))
}

fn obstacle_container_id(document: &Nest3dSnapshot, id: &str, selection: &[String]) -> Result<String, Fault> {
    if id.is_empty() {
        if let Some((container, _)) = selection.iter().find_map(|selected| crate::scene::parse_obstacle_key(selected)) {
            return container_id(document, container, selection);
        }
    }
    container_id(document, id, selection)
}

fn fresh_id(requested: &str, prefix: &str, taken: impl Fn(&str) -> bool) -> Result<String, Fault> {
    if requested.is_empty() {
        return (1..=u32::MAX).map(|n| format!("{prefix}-{n}")).find(|id| !taken(id)).ok_or_else(|| refusal("nest3d.id.taken", "no free id"));
    }
    if taken(requested) {
        return Err(refusal("nest3d.id.taken", "the id is already in use"));
    }
    Ok(requested.to_string())
}

fn integral_text(value: &str) -> Option<String> {
    let value = value.trim();
    let (mantissa, exponent) = match value.find(['e', 'E']) {
        Some(index) => (&value[..index], value[index + 1..].parse::<i32>().ok()?),
        None => (value, 0),
    };
    let (sign, mantissa) = match mantissa.strip_prefix('-') {
        Some(rest) => ("-", rest),
        None => ("", mantissa.strip_prefix('+').unwrap_or(mantissa)),
    };
    let mut parts = mantissa.split('.');
    let whole = parts.next()?;
    let fraction = parts.next().unwrap_or("");
    if parts.next().is_some() || (whole.is_empty() && fraction.is_empty()) || !whole.bytes().chain(fraction.bytes()).all(|byte| byte.is_ascii_digit()) { return None; }
    let digits = format!("{whole}{fraction}");
    if digits.bytes().all(|byte| byte == b'0') { return Some(format!("{sign}0")); }
    let shift = i64::from(exponent) - i64::try_from(fraction.len()).ok()?;
    let integer = if shift >= 0 {
        if shift > 40 { return None; }
        format!("{digits}{}", "0".repeat(shift as usize))
    } else {
        let removed = usize::try_from(-shift).ok()?;
        if removed > digits.len() || !digits[digits.len() - removed..].bytes().all(|byte| byte == b'0') { return None; }
        digits[..digits.len() - removed].to_string()
    };
    Some(format!("{sign}{}", if integer.is_empty() { "0" } else { &integer }))
}

fn number<T: std::str::FromStr>(value: &str) -> Result<T, Fault> {
    value.trim().parse().or_else(|_| integral_text(value).ok_or(()).and_then(|integer| integer.parse().map_err(|_| ()))).map_err(|_| invalid(format!("'{value}' is not a valid value")))
}

fn finite(value: &str) -> Result<f64, Fault> {
    number::<f64>(value).and_then(|value| if value.is_finite() { Ok(value) } else { Err(invalid("the number is not finite")) })
}

fn optional<T>(value: &str, parse: impl Fn(&str) -> Result<T, Fault>) -> Result<Option<T>, Fault> {
    if value.trim().is_empty() { Ok(None) } else { parse(value).map(Some) }
}

fn optional_text(value: &str) -> Option<String> {
    Some(value.to_string()).filter(|value| !value.is_empty())
}

fn quantity_stale(locale: Option<Locale>) -> Fault {
    let (en, de) = ("The quantity changed while you were editing.", "Die Anzahl wurde während der Bearbeitung geändert.");
    let message = locale.map_or_else(|| format!("{en} / {de}"), |locale| semio_plugin::surface_name(locale, en, de).to_string());
    refusal("nest3d.quantity.stale", message)
}

fn quantity_pinned(locale: Option<Locale>, en: &str, de: &str) -> Fault {
    let message = locale.map_or_else(|| format!("{en} / {de}"), |locale| semio_plugin::surface_name(locale, en, de).to_string());
    refusal("nest3d.quantity.pinned", message)
}

fn count(value: u64) -> u32 {
    u32::try_from(value).unwrap_or(u32::MAX)
}

fn part_quantity_edit(document: &Nest3dSnapshot, id: String, expected: u32, quantity: u32) -> SetPartQuantity {
    let expected_pruned = (quantity < expected).then(|| document.placements.iter().filter(|row| row.part_id == id && row.copy >= quantity).cloned().collect());
    let expected_pruned_reservations = (quantity < expected).then(|| document.waiting_reservations.iter().filter(|key| key.part_id == id && key.copy >= quantity).cloned().collect());
    SetPartQuantity { id, expected, quantity, restore: Vec::new(), expected_pruned, restore_reservations: Vec::new(), expected_pruned_reservations }
}

fn container_quantity_edit(document: &Nest3dSnapshot, id: String, expected: u32, quantity: u32) -> SetContainerQuantity {
    let expected_pruned = (quantity < expected).then(|| document.placements.iter().filter(|row| row.container_id == id && row.container_copy >= quantity).cloned().collect());
    SetContainerQuantity { id, expected, quantity, restore: Vec::new(), expected_pruned }
}

fn changed_part_metadata(mut metadata: crate::schema::snapshot::PartMetadata3d, field: &str, value: &str) -> Result<crate::schema::snapshot::PartMetadata3d, Fault> {
    match field {
        "label" => metadata.label = optional_text(value),
        "priority" => metadata.priority = number(value)?,
        "value" => metadata.value = finite(value)?,
        "mass" => metadata.mass = finite(value)?,
        "orientation" => {
            metadata.orientation = match value.trim() {
                "fixed" => Orientation3d::Fixed,
                "upright" => Orientation3d::Upright,
                "quarter" => Orientation3d::Quarter,
                "free" => Orientation3d::Free,
                "list" => match metadata.orientation { Orientation3d::List { .. } => metadata.orientation, _ => Orientation3d::List { quaternions: vec![vec![0.0, 0.0, 0.0, 1.0]] } },
                _ => return Err(invalid("the orientation is fixed, upright, quarter, list or free")),
            }
        }
        "orientationSet" => {
            let Orientation3d::List { quaternions } = &mut metadata.orientation else { return Err(invalid("select custom rotations first")) };
            let mut fields = value.split(';');
            let mut next = || fields.next().ok_or_else(|| invalid("enter index; x; y; z; w"));
            let index = number::<usize>(next()?)?.checked_sub(1).ok_or_else(|| invalid("rotation index starts at 1"))?;
            let mut row = [finite(next()?)?, finite(next()?)?, finite(next()?)?, finite(next()?)?];
            if fields.next().is_some() { return Err(invalid("enter index; x; y; z; w")); }
            let scale = row.iter().fold(0.0_f64, |max, value| max.max(value.abs()));
            if scale == 0.0 { return Err(invalid("a rotation cannot be zero")); }
            let norm = (row[3] * row[3] + row[0] * row[0] + row[1] * row[1] + row[2] * row[2]).sqrt();
            if !norm.is_finite() || norm < 1e-12 {
                row.iter_mut().for_each(|value| *value /= scale);
                let norm = row.iter().map(|value| value * value).sum::<f64>().sqrt();
                row.iter_mut().for_each(|value| *value /= norm);
            }
            let row = row.to_vec();
            if index == quaternions.len() { quaternions.push(row); }
            else if let Some(existing) = quaternions.get_mut(index) { *existing = row; }
            else { return Err(invalid("rotation index is out of range")); }
        }
        "orientationRemove" => {
            let Orientation3d::List { quaternions } = &mut metadata.orientation else { return Err(invalid("select custom rotations first")) };
            let index = number::<usize>(value)?.checked_sub(1).ok_or_else(|| invalid("rotation index starts at 1"))?;
            if index >= quaternions.len() || quaternions.len() == 1 { return Err(invalid("keep at least one rotation and use a valid index")); }
            quaternions.remove(index);
        }
        "stackable" => metadata.stackable = number(value)?,
        "fragile" => metadata.fragile = number(value)?,
        "maxLoad" => metadata.max_load = optional(value, finite)?,
        "group" => metadata.group = optional_text(value),
        "unloadOrder" => metadata.unload_order = optional(value, number)?,
        "clearance" => metadata.clearance = optional(value, finite)?,
        "material" => metadata.material = optional_text(value),
        "allowedContainers" => metadata.allowed_container_ids = value.split(',').map(str::trim).filter(|id| !id.is_empty()).map(str::to_string).collect(),
        _ => return Err(invalid(format!("a part has no field '{field}'"))),
    }
    metadata.validate().map_err(|message| refusal("nest3d.document.invalid", message))?;
    Ok(metadata)
}

fn changed_part(mut part: Part3d, field: &str, value: &str) -> Result<Part3d, Fault> {
    match field {
        "width" | "depth" | "height" => {
            let size = finite(value)?;
            let Shape3d::Box { width, depth, height } = &mut part.shape else { return Err(invalid("only a box has a size")) };
            *match field {
                "width" => width,
                "depth" => depth,
                _ => height,
            } = size;
        }
        _ => return Err(invalid(format!("a part has no field '{field}'"))),
    }
    part.validate().map_err(|message| refusal("nest3d.document.invalid", message))?;
    Ok(part)
}

fn changed_container_metadata(mut metadata: crate::schema::snapshot::ContainerMetadata3d, field: &str, value: &str) -> Result<crate::schema::snapshot::ContainerMetadata3d, Fault> {
    match field {
        "label" => metadata.label = optional_text(value),
        "cost" => metadata.cost = finite(value)?,
        "maxMass" => metadata.max_mass = optional(value, finite)?,
        "wallClearance" => metadata.wall_clearance = finite(value)?,
        "material" => metadata.material = optional_text(value),
        "loadingSide" => {
            metadata.loading_side = match value.trim() {
                "Top" => LoadingSide::Top,
                "PlusX" => LoadingSide::PlusX,
                "MinusX" => LoadingSide::MinusX,
                "PlusY" => LoadingSide::PlusY,
                "MinusY" => LoadingSide::MinusY,
                _ => return Err(invalid("the loading side is Top, PlusX, MinusX, PlusY or MinusY")),
            }
        }
        _ => return Err(invalid(format!("a container has no field '{field}'"))),
    }
    metadata.validate().map_err(|message| refusal("nest3d.document.invalid", message))?;
    Ok(metadata)
}

fn obstacle_edit(document: &Nest3dSnapshot, container: &str, obstacle_id: &str, field: &str, value: &str, action: &str) -> Result<Option<Nest3dMutation>, Fault> {
    use crate::schema::{mutations::change_obstacle::ChangeObstacle, snapshot::Obstacle};
    let target = document.container(container).ok_or_else(|| refusal("nest3d.container.unknown", "no such container"))?;
    if obstacle_id.is_empty() { return Err(invalid("an obstacle needs an id")); }
    let expected = target.obstacles.iter().find(|obstacle| obstacle.id == obstacle_id).cloned();
    let replacement = match (action, &expected) {
        ("add", None) => Some(Obstacle { id: obstacle_id.into(), x: 0.0, y: 0.0, z: 0.0, width: 1.0, depth: 1.0, height: 1.0 }),
        ("add", Some(_)) => return Err(invalid("obstacle id is already in use")),
        ("change", Some(old)) => {
            let mut next = old.clone();
            let number = finite(value)?;
            *match field { "x" => &mut next.x, "y" => &mut next.y, "z" => &mut next.z, "width" => &mut next.width, "depth" => &mut next.depth, "height" => &mut next.height, _ => return Err(invalid("unknown obstacle field")) } = number;
            if [next.width, next.depth, next.height].iter().any(|value| *value <= 0.0) { return Err(invalid("obstacle dimensions must be positive")); }
            Some(next)
        }
        ("delete", Some(_)) => None,
        ("change" | "delete", None) => return Err(invalid("no such obstacle")),
        _ => return Err(invalid("unknown obstacle action")),
    };
    if expected == replacement { return Ok(None); }
    Ok(Some(Nest3dMutation::ChangeObstacle(ChangeObstacle { container_id: container.to_string(), obstacle_id: obstacle_id.to_string(), expected, replacement, before: None })))
}

fn change_primitive_target_kind(container: &Container3d, value: &str) -> Result<Option<ChangeContainer>, Fault> {
    use ContainerShape3d::{Box, Cylinder};
    let shape = match (&container.shape, value.trim()) {
        (Box { width, depth, height }, "cylinder") => Cylinder { radius: width.min(*depth) / 2.0, height: *height },
        (Cylinder { radius, height }, "box") => Box { width: radius * 2.0, depth: radius * 2.0, height: *height },
        (Box { .. }, "box") | (Cylinder { .. }, "cylinder") => return Ok(None),
        _ => return Err(invalid("choose box or cylinder for a primitive target")),
    };
    container.validate_with_shape(&shape).map_err(|message| refusal("nest3d.document.invalid", message))?;
    Ok(Some(ChangeContainer { id: container.id.clone(), expected: container.shape.clone(), shape }))
}

fn target_dimension_stale(locale: Option<Locale>) -> Fault {
    let (en, de) = ("The target dimension changed while you were editing.", "Das Behältermaß wurde während der Bearbeitung geändert.");
    let message = locale.map_or_else(|| format!("{en} / {de}"), |locale| semio_plugin::surface_name(locale, en, de).to_string());
    refusal("nest3d.dimension.stale", message)
}

fn resize_primitive_target(container: &Container3d, field: &str, value: &str) -> Result<Option<Nest3dMutation>, Fault> {
    use crate::schema::mutations::resize_container::ResizeContainer;
    let size = finite(value)?;
    if size <= 0.0 { return Err(invalid("target dimensions must be positive")); }
    let shape = match (&container.shape, field) {
        (ContainerShape3d::Box { depth, height, .. }, "width") => ContainerShape3d::Box { width: size, depth: *depth, height: *height },
        (ContainerShape3d::Box { width, height, .. }, "depth") => ContainerShape3d::Box { width: *width, depth: size, height: *height },
        (ContainerShape3d::Box { width, depth, .. }, "height") => ContainerShape3d::Box { width: *width, depth: *depth, height: size },
        (ContainerShape3d::Cylinder { height, .. }, "radius") => ContainerShape3d::Cylinder { radius: size, height: *height },
        (ContainerShape3d::Cylinder { radius, .. }, "height") => ContainerShape3d::Cylinder { radius: *radius, height: size },
        _ => return Err(invalid(format!("this container has no {field}"))),
    };
    container.validate_with_shape(&shape).map_err(|message| refusal("nest3d.document.invalid", message))?;
    if shape == container.shape { return Ok(None); }
    Ok(Some(Nest3dMutation::ResizeContainer(ResizeContainer { id: container.id.clone(), expected: container.shape.clone(), shape })))
}

fn scale_mesh_target(container: &Container3d, axis: usize, value: &str, children: Option<&semio_plugin::ChildContentView>) -> Result<Option<Nest3dMutation>, Fault> {
    use crate::schema::{mutations::scale_mesh_container::ScaleMeshContainer, snapshot::valid_mesh_geometry};
    let (source_id, scale) = container.shape.mesh_scale_source().ok_or_else(|| invalid("mesh scale requires a mesh target"))?;
    let mut next = scale;
    next[axis] = finite(value)?;
    if next == scale { return Ok(None); }
    let valid = match &container.shape {
        ContainerShape3d::MeshChild { child, .. } => {
            let mesh = children.and_then(|children| crate::viewer::nest3d::children::viewer_mesh(children, "containers", child)).ok_or_else(|| invalid("linked target geometry is unavailable"))?;
            valid_mesh_geometry(&mesh.positions, &mesh.indices, next)
        }
        _ => container.accepts_mesh_scale(&source_id, scale, next),
    };
    if !valid { return Err(invalid("mesh scale must keep a finite closed volume")); }
    Ok(Some(Nest3dMutation::ScaleMeshContainer(ScaleMeshContainer {
        id: container.id.clone(), expected_source_id: source_id, expected_scale: scale, scale: next,
    })))
}

fn subset_default_volume(document: &Nest3dSnapshot) -> f64 {
    let positive = |volume: f64| (volume.is_finite() && volume > 0.0).then_some(volume);
    document.containers.iter().filter(|container| container.quantity > 0).find_map(|container| match &container.shape {
        ContainerShape3d::Box { width, depth, height } => positive(width * depth * height),
        ContainerShape3d::Cylinder { radius, height } => positive(std::f64::consts::PI * radius * radius * height),
        _ => None,
    }).or_else(|| document.parts.iter().filter(|part| part.quantity > 0).find_map(|part| match &part.shape {
        Shape3d::Box { width, depth, height } => positive(width * depth * height),
        _ => None,
    })).unwrap_or(1.0)
}

#[cfg(test)]
#[test]
fn subset_objective_supplies_or_preserves_target() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("../🧪️tests/🧫️fixtures/subset-default-volume.json")).unwrap();
    for case in cases.as_array().unwrap() {
        let dimensions = case["dimensions"].as_array().unwrap();
        let n = |index: usize| dimensions[index].as_f64().unwrap();
        let quantity = case["quantity"].as_u64().unwrap() as u32;
        let mut document = Nest3dSnapshot::default();
        match case["kind"].as_str().unwrap() {
            "box" => document.containers.push(Container3d { quantity, shape: ContainerShape3d::Box { width: n(0), depth: n(1), height: n(2) }, ..Default::default() }),
            "cylinder" => document.containers.push(Container3d { quantity, shape: ContainerShape3d::Cylinder { radius: n(0), height: n(1) }, ..Default::default() }),
            "part" => document.parts.push(Part3d { quantity, shape: Shape3d::Box { width: n(0), depth: n(1), height: n(2) }, ..Default::default() }),
            _ => {}
        }
        document.rules.target_volume = case["existing"].as_f64();
        let rules = changed_rules(&document, document.rules.clone(), "objective", "subsetSum").unwrap();
        assert_eq!(rules.objective, Objective3d::SubsetSum);
        assert!((rules.target_volume.unwrap() - case["expected"].as_f64().unwrap()).abs() < 1e-10);
        let edit = crate::diff::Rules3dEdit::for_field(&document.rules, &rules, "objective").unwrap();
        let mut applied = document.rules.clone();
        assert!(edit.apply(&mut applied));
        assert_eq!(applied, rules);
        assert!(applied.validate().is_ok());
        assert!(edit.inverse().apply(&mut applied));
        assert_eq!(applied, document.rules);
    }
}

fn guard_search_budget(rules: &Rules3d, field: &str, expected: Option<&str>, locale: Option<Locale>) -> Result<(), Fault> {
    let Some(expected) = expected else { return Ok(()) };
    let unchanged = match field {
        "workLimit" => rules.work_limit == optional(expected, number)?,
        "stallRounds" => rules.stall_rounds.map(u64::from) == optional(expected, number)?,
        "searchLanes" => rules.search_lanes.map(u64::from) == optional(expected, number)?,
        "seed" => Some(rules.seed) == optional(expected, number)?,
        "targetVolume" => rules.target_volume == optional(expected, number)?,
        _ => return Err(invalid("an expected value is only valid for a retained search setting")),
    };
    if !unchanged {
        let (en, de) = ("The search setting changed while you were editing.", "Die Sucheinstellung wurde während der Bearbeitung geändert.");
        let message = locale.map_or_else(|| format!("{en} / {de}"), |locale| semio_plugin::surface_name(locale, en, de).to_string());
        return Err(refusal("nest3d.rule.stale", message));
    }
    Ok(())
}

fn changed_rules(document: &Nest3dSnapshot, mut rules: Rules3d, field: &str, value: &str) -> Result<Rules3d, Fault> {
    match field {
        "clearance" => rules.clearance = finite(value)?,
        "objective" => {
            rules.objective = [Objective3d::MinimiseExtent, Objective3d::MinimiseCount, Objective3d::MinimiseCost, Objective3d::MaximiseValue, Objective3d::SubsetSum].into_iter().find(|objective| crate::scene::words::objective_token(*objective) == value.trim()).ok_or_else(|| invalid("unknown objective"))?;
            if rules.objective == Objective3d::SubsetSum && rules.target_volume.is_none() { rules.target_volume = Some(subset_default_volume(document)); }
        }
        "minSupportRatio" => rules.min_support_ratio = finite(value)?,
        "gravity" => rules.gravity = number(value)?,
        "balanceX" | "balanceY" => {
            rules.balance = match optional(value, finite)? {
                None => None,
                Some(offset) => {
                    let mut balance = rules.balance.unwrap_or(Balance { max_offset_x: offset, max_offset_y: offset });
                    *if field == "balanceX" { &mut balance.max_offset_x } else { &mut balance.max_offset_y } = offset;
                    Some(balance)
                }
            }
        }
        "lifoUnload" => rules.lifo_unload = number(value)?,
        "noInterlocking" => rules.no_interlocking = number(value)?,
        "cavityNesting" => rules.cavity_nesting = number(value)?,
        "workLimit" => rules.work_limit = optional(value, number)?,
        "targetVolume" => rules.target_volume = optional(value, number)?,
        "searchLanes" => rules.search_lanes = optional(value, number)?,
        "stallRounds" => rules.stall_rounds = optional(value, number)?,
        "seed" => rules.seed = number(value)?,
        _ => return Err(invalid(format!("there is no rule '{field}'"))),
    }
    rules.validate().map_err(|message| refusal("nest3d.document.invalid", message))?;
    Ok(rules)
}

/// 🕹️ Writes `ids` into the one selection through the framework's interaction verb.
pub fn select_effect(ids: &[String], merge: &str) -> semio_plugin::Effect {
    let text = |value: &str| semio_framework_pack_json::Value::String(value.into());
    let targets: Vec<semio_framework_pack_json::Value> = ids.iter().map(|id| semio_framework_pack_json::object([("granularity".into(), text(crate::scene::selection_granularity(id))), ("id".into(), text(id))])).collect();
    let args = semio_framework_pack_json::object([("domainId".into(), text(DOMAIN)), ("targets".into(), text(&semio_framework_pack_json::to_string(&semio_framework_pack_json::array(targets)))), ("merge".into(), text(merge)), ("method".into(), text("pick"))]);
    semio_plugin::Effect::DispatchAction { req: semio_plugin::RequestId(0), action: semio_plugin::INTERACTION_SELECT_ACTION_ID.into(), args: Some(semio_framework_pack_json::to_dsl_value(&args)), delay_ms: 0 }
}

fn held(keys: Vec<String>, transient: &Nest3dTransient) -> (Vec<Nest3dTransientMutation>, Vec<Nest3dPresenceMutation>) {
    (vec![Nest3dTransientMutation::SetGesture(SetGesture { held: keys.clone(), measure: transient.measure.clone() })], vec![Nest3dPresenceMutation::SetHeld { keys }])
}

fn measured(measure: Vec<f64>, transient: &Nest3dTransient) -> Vec<Nest3dTransientMutation> {
    vec![Nest3dTransientMutation::SetGesture(SetGesture { held: transient.held.clone(), measure })]
}

/// 🖱️ A finished gizmo gesture releases what the keyboard held.
fn released(mutations: Vec<Nest3dMutation>, transient: &Nest3dTransient) -> Outcome {
    let (next, presence) = held(Vec::new(), transient);
    Outcome { transient: next, presence, ..Outcome::document(mutations) }
}

fn axis_of(axis: &str) -> Result<usize, Fault> {
    ["x", "y", "z"].iter().position(|name| *name == axis).ok_or_else(|| invalid("the axis is x, y or z"))
}

fn settings(config: &Nest3dConfig, edit: impl FnOnce(&mut ChangeSettings)) -> Nest3dConfigMutation {
    let mut next = ChangeSettings { pin_on_drop: config.pin_on_drop, snapping: config.snapping, show_labels: config.show_labels, active_tool: config.active_tool.clone() };
    edit(&mut next);
    Nest3dConfigMutation::ChangeSettings(next)
}

/// 🎥️ The pose of the pane's camera, framed from the document while none is set.
pub fn orbit_of(document: &Nest3dSnapshot, rows: &[Placement3d], config: &Nest3dConfig, children: Option<&crate::scene::ViewerChildMeshes>) -> Orbit {
    orbit_for_extent(config, || crate::scene::paint::extent(document, rows, children))
}

fn orbit_is_positioned(config: &Nest3dConfig) -> bool {
    config.orbit_distance.is_finite() && config.orbit_distance > 0.0
}

/// 🎞️ The camera pose defaults to bounds already computed by the caller.
pub(crate) fn orbit_for_extent(config: &Nest3dConfig, extent: impl FnOnce() -> (crate::scene::V3, crate::scene::V3)) -> Orbit {
    if orbit_is_positioned(config) {
        return Orbit { target: [config.orbit_target_x, config.orbit_target_y, config.orbit_target_z], yaw: config.orbit_yaw, pitch: config.orbit_pitch, distance: config.orbit_distance };
    }
    orbit_at_extent(extent())
}

fn orbit_at_extent((min, max): ([f64; 3], [f64; 3])) -> Orbit {
    let span = (0..3).map(|i| max[i] - min[i]).fold(1000.0, f64::max);
    Orbit { target: [0, 1, 2].map(|i| min[i] / 2.0 + max[i] / 2.0), yaw: 0.6, pitch: 0.6, distance: span * 2.2 }
}

fn camera(orbit: Orbit) -> Outcome {
    Outcome::config(Nest3dConfigMutation::ChangeCamera(ChangeCamera { orbit_target_x: orbit.target[0], orbit_target_y: orbit.target[1], orbit_target_z: orbit.target[2], orbit_yaw: orbit.yaw, orbit_pitch: orbit.pitch, orbit_distance: orbit.distance }))
}

fn view(config: &Nest3dConfig, edit: impl FnOnce(&mut ChangeView)) -> Outcome {
    let mut next = ChangeView { section_axis: config.section_axis.clone(), section_fraction: config.section_fraction, load_step: config.load_step };
    edit(&mut next);
    Outcome::config(Nest3dConfigMutation::ChangeView(next))
}

/// 🛠️ The settings under the tool the shell has armed: the tool bar is view state of the host, so it outranks the stored tool; a tool without a canvas gesture of its own keeps moving and rotating.
pub fn armed(config: &Nest3dConfig, tool: Option<&str>) -> Nest3dConfig {
    let active_tool = match tool {
        Some("measure") => tools::measure::TOOL_ID,
        Some(_) => tools::transform::TOOL_ID,
        None => return config.clone(),
    };
    Nest3dConfig { active_tool: active_tool.into(), ..config.clone() }
}

/// 🎯️ The candidate geometry a canvas transform or pin acts on.
pub(crate) fn preview_for_document(document: &Nest3dSnapshot, run: Option<semio_plugin::OriginalToolRunView<'_>>, revision: Option<[u8; 32]>) -> Option<tools::nest::Nest3dRunView> {
    let mut preview = tools::nest::run_view(run, revision)?;
    if revision.is_none() { preview.held_reservations_in_targets.clear(); }
    preview.retain_current_stock(document);
    Some(preview)
}

pub(crate) fn adopts_solver_pin(command: &Nest3dEditorCommand) -> bool {
    matches!(command, Nest3dEditorCommand::Pin { .. } | Nest3dEditorCommand::PinAll)
}

pub(crate) fn preview_for_action(document: &Nest3dSnapshot, command: &Nest3dEditorCommand, config: &Nest3dConfig, run: Option<semio_plugin::OriginalToolRunView<'_>>, revision: Option<[u8; 32]>, locale: Option<Locale>) -> Result<Option<tools::nest::Nest3dRunView>, Fault> {
    use Nest3dEditorCommand as C;
    if matches!(command, C::FillRemaining) {
        return Ok(revision.and_then(|revision| preview_for_document(document, run, Some(revision))));
    }
    let adopts_pin = adopts_solver_pin(command);
    let active_payload = adopts_pin && tools::nest::active_kind(run.as_ref()).is_some() && run.as_ref().is_some_and(|run| run.payload.is_some());
    let reads_preview = match command {
        C::Orbit { step } => step == "frame" || !orbit_is_positioned(config),
        _ => matches!(command, C::PlaceWaiting { .. } | C::MovePlacements { .. } | C::TranslateSelection { .. } | C::RotateSelection { .. } | C::Nudge { .. } | C::RotatePlacements { .. } | C::RotateQuarter { .. } | C::Pin { .. } | C::PinAll | C::MeasureSelection | C::Duplicate { .. } | C::SetWaitingPage { .. }),
    };
    let preview = if reads_preview && (!adopts_pin || revision.is_some()) {
        preview_for_document(document, run, revision)
    } else {
        None
    };
    if active_payload && (revision.is_none() || preview.is_none()) {
        let message = locale.map_or(
            "The solver preview changed. Try pinning again. / Die Solver-Vorschau hat sich geändert. Bitte erneut fixieren.",
            |locale| semio_plugin::surface_name(locale, "The solver preview changed. Try pinning again.", "Die Solver-Vorschau hat sich geändert. Bitte erneut fixieren."),
        );
        return Err(refusal("nest3d.pin.preview-stale", message));
    }
    Ok(preview)
}

/// ✏️ Runs one command.
pub fn dispatch(command: &Nest3dEditorCommand, session: &Session<'_>) -> Result<Outcome, Fault> {
    use Nest3dEditorCommand as C;
    let document = session.document;
    let selection = session.selection;
    let config = session.config;
    let transient = session.transient;
    let view_rows = if matches!(command, C::MeasureSelection | C::Orbit { .. } | C::SetWaitingPage { .. }) {
        session.preview_run.and_then(tools::nest::Nest3dRunView::display_preview)
    } else { None };
    let rows = view_rows.or(session.preview_rows).unwrap_or(&document.placements);
    let projected_selection = match command {
        C::TranslateSelection { ids, .. } | C::RotateSelection { ids, .. } => Some(named(ids, selection)),
        C::RotatePlacements { keys, .. } | C::Duplicate { keys } => Some(named(keys, selection)),
        C::RotateQuarter { .. } => Some(selection.to_vec()),
        _ => None,
    };
    if projected_selection.as_ref().is_some_and(|ids| operations::waiting_selection_exceeds_limit(document, rows, ids)) {
        return Err(invalid("Select at most 200 waiting copies for one transform / Wähle höchstens 200 wartende Exemplare für eine Transformation"));
    }
    if matches!(command, C::Nudge { .. } | C::RotateQuarter { .. }) && operations::linked_selection(document, selection) {
        let children = session.children.ok_or_else(|| invalid("linked geometry is unavailable"))?;
        let changes = match command {
            C::Nudge { direction, far } => {
                let step = operations::NUDGE_MM[usize::from(*far)];
                let delta = match direction.as_str() { "left" => [-step, 0.0, 0.0], "right" => [step, 0.0, 0.0], "front" => [0.0, -step, 0.0], "back" => [0.0, step, 0.0], "up" => [0.0, 0.0, step], "down" => [0.0, 0.0, -step], _ => return Err(invalid("unknown direction")) };
                operations::shift_rows(rows, selection, delta)
            }
            C::RotateQuarter { turn } => {
                let (axis, degrees) = match turn.as_str() { "left" => ([0.0, 0.0, 1.0], 90.0_f64), "right" => ([0.0, 0.0, 1.0], -90.0), "tip" => ([1.0, 0.0, 0.0], 90.0), _ => return Err(invalid("unknown turn")) };
                let by = axis_angle(axis, degrees.to_radians()).ok_or_else(|| invalid("unknown turn"))?;
                let geometry = crate::viewer::nest3d::children::capture(document, children);
                operations::turn_with_children(document, rows, selection, by, false, &geometry)
            }
            _ => unreachable!(),
        };
        return Ok(Outcome::document(operations::verified_linked_changes(document, rows, selection, children, changes).map_err(invalid)?));
    }
    let transform_keys = match command {
        C::MovePlacements { keys, .. } | C::RotatePlacements { keys, .. } | C::Mirror { keys, .. } | C::Compact { keys } | C::Duplicate { keys } | C::Unplace { keys } => Some(named(keys, selection)),
        C::TranslateSelection { ids, .. } | C::RotateSelection { ids, .. } => Some(named(ids, selection)),
        C::Nudge { .. } | C::RotateQuarter { .. } | C::Align { .. } | C::Distribute { .. } => Some(selection.to_vec()),
        _ => None,
    };
    if transform_keys.as_ref().is_some_and(|keys| operations::linked_selection(document, keys)) { return Err(invalid("linked geometry is read-only in the editor")); }
    let mut outcome = match command {
        C::SetWaitingPage { value } => {
            let page = value.saturating_sub(1).min(u64::from(crate::scene::waiting_page_count(document, rows).saturating_sub(1))) as u32;
            if transient.held.is_empty() && page != transient.waiting_page {
                Outcome { transient: vec![Nest3dTransientMutation::SetWaitingPage(SetWaitingPage { waiting_page: page })], ..Outcome::default() }
            } else { Outcome::default() }
        }
        C::AddPart { id, label, width, depth, height, quantity, mass } => {
            let id = fresh_id(id, "part", |candidate| document.part(candidate).is_some())?;
            let part = Part3d { id, label: label.clone().filter(|label| !label.is_empty()), shape: Shape3d::Box { width: *width, depth: *depth, height: *height }, quantity: count(*quantity), mass: *mass, stackable: true, ..Part3d::default() };
            part.validate().map_err(|message| refusal("nest3d.document.invalid", message))?;
            Outcome::document(vec![Nest3dMutation::CreatePart(CreatePart { part, placements: Vec::new(), counterpart_sources: Vec::new(), reservations: Vec::new() })])
        }
        C::DeletePart { id } => {
            let id = part_id(document, id, selection)?;
            let deletion = DeletePart::from_snapshot(document, &id).ok_or_else(|| refusal("nest3d.part.unknown", "no such part"))?;
            Outcome::document(vec![Nest3dMutation::DeletePart(deletion)])
        }
        C::ChangePart { id, field, value, expected_value } => {
            if expected_value.is_some() && id.is_empty() { return Err(invalid("a witnessed edit requires its exact part")); }
            if field != "quantity" && expected_value.is_some() { return Err(invalid("an expected value is only valid for a quantity edit")); }
            let id = part_id(document, id, selection)?;
            let Some(before) = document.part(&id) else { return Ok(Outcome::default()) };
            if field == "quantity" {
                let quantity = number(value)?;
                let expected = expected_value.as_deref().map(number::<u32>).transpose()?.unwrap_or(before.quantity);
                if expected != before.quantity { return Err(quantity_stale(session.locale)); }
                if quantity < expected && (document.placements.iter().any(|row| row.part_id == id && row.copy >= quantity && row.pinned) || document.waiting_reservations.iter().any(|key| key.part_id == id && key.copy >= quantity)) {
                    return Err(quantity_pinned(session.locale, "Unpin the affected copies before reducing the stock quantity.", "Lösen Sie die Fixierung der betroffenen Exemplare, bevor Sie die Anzahl verringern."));
                }
                return Ok(Outcome::document((quantity != expected).then(|| Nest3dMutation::SetPartQuantity(part_quantity_edit(document, id, expected, quantity))).into_iter().collect()));
            }
            if !matches!(field.as_str(), "width" | "depth" | "height") {
                let expected = before.metadata();
                let metadata = changed_part_metadata(expected.clone(), field, value)?;
                return Ok(Outcome::document(if metadata == expected { Vec::new() } else { vec![Nest3dMutation::SetPartMetadata(crate::schema::mutations::set_part_metadata::SetPartMetadata { id, expected, metadata })] }));
            }
            let part = changed_part(before.clone(), field, value)?;
            Outcome::document(if part == *before { Vec::new() } else { vec![Nest3dMutation::ChangePart(ChangePart { id, expected: before.shape.clone(), shape: part.shape })] })
        }
        C::AddContainer { id, label, width, depth, height, quantity, cost } => {
            let id = fresh_id(id, "container", |candidate| document.container(candidate).is_some())?;
            let container = Container3d { id, label: label.clone().filter(|label| !label.is_empty()), shape: ContainerShape3d::Box { width: *width, depth: *depth, height: *height }, quantity: count(*quantity), cost: *cost, ..Container3d::default() };
            container.validate().map_err(|message| refusal("nest3d.document.invalid", message))?;
            Outcome::document(vec![Nest3dMutation::CreateContainer(CreateContainer { container, placements: Vec::new(), counterpart_sources: Vec::new() })])
        }
        C::DeleteContainer { id } => {
            let id = container_id(document, id, selection)?;
            let deletion = DeleteContainer::from_snapshot(document, &id).ok_or_else(|| refusal("nest3d.container.unknown", "no such container"))?;
            Outcome::document(vec![Nest3dMutation::DeleteContainer(deletion)])
        }
        C::ChangeContainer { id, field, value, expected_value, expected_shape } => {
            if (expected_value.is_some() || expected_shape.is_some()) && id.is_empty() { return Err(invalid("a witnessed edit requires its exact container")); }
            let dimension = matches!(field.as_str(), "width" | "depth" | "height" | "radius" | "scaleX" | "scaleY" | "scaleZ");
            if !dimension && expected_shape.is_some() || !dimension && field != "quantity" && expected_value.is_some() { return Err(invalid("an expected value is only valid for the edited quantity or dimension")); }
            if dimension && expected_value.is_some() != expected_shape.is_some() { return Err(invalid("a dimension witness needs its value and shape")); }
            let id = container_id(document, id, selection)?;
            let Some(before) = document.container(&id) else { return Ok(Outcome::default()) };
            if let (Some(expected), Some(shape)) = (expected_value.as_deref().filter(|_| dimension), expected_shape.as_deref()) {
                if shape != before.shape.dimension_source_witness() || target_dimension(&before.shape, field) != Some(finite(expected)?) { return Err(target_dimension_stale(session.locale)); }
            }
            if field == "quantity" {
                let quantity = number(value)?;
                let expected = expected_value.as_deref().map(number::<u32>).transpose()?.unwrap_or(before.quantity);
                if expected != before.quantity { return Err(quantity_stale(session.locale)); }
                if quantity < expected && document.placements.iter().any(|row| row.container_id == id && row.container_copy >= quantity && row.pinned) {
                    return Err(quantity_pinned(session.locale, "Unpin placements on removed targets before reducing the target quantity.", "Lösen Sie die Fixierung der Platzierungen auf entfernten Zielen, bevor Sie die Zielanzahl verringern."));
                }
                return Ok(Outcome::document((quantity != expected).then(|| Nest3dMutation::SetContainerQuantity(container_quantity_edit(document, id, expected, quantity))).into_iter().collect()));
            }
            if matches!(field.as_str(), "width" | "depth" | "height" | "radius") {
                return Ok(Outcome::document(resize_primitive_target(before, field, value)?.into_iter().collect()));
            }
            if let Some(axis) = ["scaleX", "scaleY", "scaleZ"].iter().position(|name| field == *name) {
                return Ok(Outcome::document(scale_mesh_target(before, axis, value, session.children)?.into_iter().collect()));
            }
            if field != "shapeKind" {
                let expected = before.metadata();
                let metadata = changed_container_metadata(expected.clone(), field, value)?;
                return Ok(Outcome::document(if metadata == expected { Vec::new() } else { vec![Nest3dMutation::SetContainerMetadata(crate::schema::mutations::set_container_metadata::SetContainerMetadata { id, expected, metadata })] }));
            }
            Outcome::document(change_primitive_target_kind(before, value)?.into_iter().map(Nest3dMutation::ChangeContainer).collect())
        }
        C::AddObstacle { id, value } | C::DeleteObstacle { id, value } => {
            let id = obstacle_container_id(document, id, selection)?;
            let action = if matches!(command, C::AddObstacle { .. }) { "add" } else { "delete" };
            Outcome::document(obstacle_edit(document, &id, value, "", "", action)?.into_iter().collect())
        }
        C::ChangeObstacle { id, obstacle, field, value } => {
            let id = obstacle_container_id(document, id, selection)?;
            Outcome::document(obstacle_edit(document, &id, obstacle, field, value, "change")?.into_iter().collect())
        }
        C::ChangeRules { field, value, expected_value } => {
            guard_search_budget(&document.rules, field, expected_value.as_deref(), session.locale)?;
            let rules = changed_rules(document, document.rules.clone(), field, value)?;
            let edit = crate::diff::Rules3dEdit::for_field(&document.rules, &rules, field);
            Outcome::document(edit.map(|edit| Nest3dMutation::ChangeRules(ChangeRules { edit })).into_iter().collect())
        }
        C::PlaceWaiting { key, value } => {
            if config.load_step != 0 || selection.len() != 1 || selection[0].as_str() != key.as_str() { return Err(invalid("select one visible waiting copy")); }
            Outcome::document(vec![operations::place_waiting_with_content(document, rows, key, value, config.pin_on_drop, config.snapping, session.children).map_err(invalid)?])
        }
        C::MovePlacements { keys, dx, dy, dz } => Outcome::document(operations::shift_rows(rows, &named(keys, selection), [*dx, *dy, *dz])),
        C::TranslateSelection { ids, dx, dy, dz, .. } => released(operations::drop_by(document, rows, &named(ids, selection), [*dx, *dy, *dz].map(|d| d / UNIT), config.pin_on_drop, config.snapping, transient.waiting_page), transient),
        C::RotateSelection { ids, ax, ay, az, angle, .. } => {
            let by = axis_angle([*ax, *ay, *az], *angle).ok_or_else(|| invalid("the rotation has no axis"))?;
            released(operations::turn(document, rows, &named(ids, selection), by, true), transient)
        }
        C::Nudge { direction, far } => {
            let step = operations::NUDGE_MM[usize::from(*far)];
            let delta = match direction.as_str() {
                "left" => [-step, 0.0, 0.0],
                "right" => [step, 0.0, 0.0],
                "front" => [0.0, -step, 0.0],
                "back" => [0.0, step, 0.0],
                "up" => [0.0, 0.0, step],
                "down" => [0.0, 0.0, -step],
                _ => return Err(invalid("unknown direction")),
            };
            Outcome::document(operations::shift_rows(rows, selection, delta))
        }
        C::RotatePlacements { keys, degrees, axis } => {
            let mut about = [0.0; 3];
            about[axis_of(axis)?] = 1.0;
            let by = axis_angle(about, degrees.to_radians()).ok_or_else(|| invalid("the angle is not finite"))?;
            Outcome::document(if degrees.rem_euclid(360.0) == 0.0 { Vec::new() } else { operations::turn(document, rows, &named(keys, selection), by, false) })
        }
        C::RotateQuarter { turn } => {
            let (axis, degrees) = match turn.as_str() {
                "left" => ([0.0, 0.0, 1.0], 90.0_f64),
                "right" => ([0.0, 0.0, 1.0], -90.0),
                "tip" => ([1.0, 0.0, 0.0], 90.0),
                _ => return Err(invalid("unknown turn")),
            };
            let by = axis_angle(axis, degrees.to_radians()).ok_or_else(|| invalid("unknown turn"))?;
            Outcome::document(operations::turn(document, rows, selection, by, false))
        }
        C::Mirror { keys, axis } => Outcome::document(operations::mirror(document, &named(keys, selection), axis_of(axis)?)),
        C::Align { edge } => {
            let (axis, side) = match edge.as_str() {
                "left" => (0, -1),
                "right" => (0, 1),
                "front" => (1, -1),
                "back" => (1, 1),
                "bottom" => (2, -1),
                "top" => (2, 1),
                "centre-x" => (0, 0),
                "centre-y" => (1, 0),
                _ => return Err(invalid("unknown edge")),
            };
            Outcome::document(operations::align(document, selection, axis, side))
        }
        C::Distribute { axis } => Outcome::document(operations::distribute(document, selection, axis_of(axis)?)),
        C::Compact { keys } => Outcome::document(operations::compact(document, &named(keys, selection)).map_err(|error| refusal("nest3d.fill.refused", error.id()))?),
        C::FillRemaining => {
            if session.nest_run == Some(tools::nest::RunKind::Fill) { Outcome::default() }
            else if let Some(window) = session.window_id.filter(|_| session.nest_run.is_none()) { Outcome::effect(tools::nest::start_fill(window)) }
            else {
                let suggestions = session.preview_run.map_or(&[][..], |run| run.best.as_slice());
                Outcome::document(operations::fill_remaining(document, suggestions, session.children).map_err(|message| refusal("nest3d.fill.refused", message))?)
            }
        }
        C::Duplicate { keys } => Outcome::document(operations::duplicate(document, rows, &named(keys, selection), transient.waiting_page).map_err(invalid)?),
        C::Unplace { keys } => Outcome::document(operations::unplace(document, &named(keys, selection))),
        C::Pin { keys } => Outcome::document(operations::verified_pin_copies(document, rows, &named(keys, selection), session.children).map_err(invalid)?),
        C::Unpin { keys } => Outcome::document(operations::pin_copies(document, rows, &named(keys, selection), false)),
        C::PinAll => Outcome::document(operations::verified_pin_copies(document, rows, &rows.iter().map(|row| crate::scene::key_id(&row.placement_key())).collect::<Vec<_>>(), session.children).map_err(invalid)?),
        C::UnpinAll => Outcome::document(operations::set_all_pinned(document, false)),
        C::ClearUnpinned => Outcome::document(operations::clear_unpinned(document)),
        C::SelectStep { forward } => {
            let Some(id) = step_copy(document, selection, *forward) else { return Ok(Outcome::default()) };
            let effect = select_effect(std::slice::from_ref(&id), "replace");
            Outcome { presence: vec![Nest3dPresenceMutation::SetSelection { keys: vec![id] }], ..Outcome::effect(effect) }
        }
        C::ToggleSetting { setting } => match setting.as_str() {
            "pin-on-drop" => Outcome::config(settings(config, |next| next.pin_on_drop = !next.pin_on_drop)),
            "snapping" => Outcome::config(settings(config, |next| next.snapping = !next.snapping)),
            "labels" => Outcome::config(settings(config, |next| next.show_labels = !next.show_labels)),
            _ => return Err(invalid("unknown setting")),
        },
        C::SetTool { tool } => {
            let mut outcome = Outcome { transient: measured(Vec::new(), transient), ..Outcome::config(settings(config, |next| next.active_tool = tool.clone())) };
            outcome.emit.effects.push(semio_plugin::Effect::SetActiveTool { tool_id: tool.clone() });
            outcome
        }
        C::ToggleHold => {
            let keys = if transient.held.is_empty() { selection.to_vec() } else { Vec::new() };
            let (next, presence) = held(keys, transient);
            Outcome { transient: next, presence, ..Outcome::default() }
        }
        C::Measure { ax, ay, az, bx, by, bz } => {
            let points = [*ax, *ay, *az, *bx, *by, *bz];
            if points.iter().any(|coordinate| !coordinate.is_finite()) { return Err(invalid("measure points must be finite")); }
            Outcome { transient: measured(points.to_vec(), transient), ..Outcome::default() }
        }
        C::MeasureSelection => {
            let needs_copies = || invalid("select two visible copies to measure between");
            if selection.iter().filter(|id| crate::scene::parse_key(id).is_some()).take(2).count() < 2 { return Err(needs_copies()); }
            let geometry = session.children.map(|children| crate::viewer::nest3d::children::capture(document, children));
            let mut marks = super::marks(config, transient, selection, &[], session.preview_run);
            marks.has_preview |= session.preview_rows.is_some();
            let centres = crate::scene::paint::layout_measurement(document, rows, &marks, geometry.as_ref()).ok_or_else(needs_copies)?;
            Outcome { transient: measured(centres.into_iter().flatten().collect(), transient), ..Outcome::default() }
        }
        C::CancelGesture => {
            let (_, presence) = held(Vec::new(), transient);
            Outcome { transient: vec![Nest3dTransientMutation::SetGesture(SetGesture { held: Vec::new(), measure: Vec::new() })], presence, ..Outcome::default() }
        }
        C::SetCamera { position, target } => {
            let ([px, py, pz], [tx, ty, tz]) = (position.as_slice(), target.as_slice()) else { return Err(invalid("a camera has a position and a target")) };
            let arm = [px - tx, py - ty, pz - tz];
            let distance = arm.iter().map(|c| c * c).sum::<f64>().sqrt();
            if !(distance.is_finite() && distance > 0.0) {
                return Ok(Outcome::default());
            }
            camera(Orbit { target: [*tx, *ty, *tz].map(|c| c / UNIT), yaw: arm[0].atan2(-arm[1]), pitch: (arm[2] / distance).clamp(-1.0, 1.0).asin(), distance: distance / UNIT })
        }
        C::Orbit { step } => {
            let frame = step == "frame";
            let frame_waiting = frame && config.load_step == 0;
            let geometry = if frame || !orbit_is_positioned(config) {
                session.children.map(|children| crate::viewer::nest3d::children::capture_for(document, children, frame_waiting, true))
            } else { None };
            if frame {
                let marks = super::marks(config, transient, selection, &[], session.preview_run);
                return Ok(camera(orbit_at_extent(crate::scene::paint::frame_extent(document, rows, &marks, geometry.as_ref()))));
            }
            let mut orbit = orbit_of(document, rows, config, geometry.as_ref());
            match step.as_str() {
                "left" => orbit.yaw -= 0.2,
                "right" => orbit.yaw += 0.2,
                "up" => orbit.pitch = (orbit.pitch + 0.2).min(1.5),
                "down" => orbit.pitch = (orbit.pitch - 0.2).max(-1.5),
                "in" => orbit.distance /= 1.25,
                "out" => orbit.distance *= 1.25,
                _ => return Err(invalid("unknown camera step")),
            }
            camera(orbit)
        }
        C::Section { step } => view(config, |next| match step.as_str() {
            "forward" => next.section_fraction = (next.section_fraction + 0.05).min(1.0),
            "back" => next.section_fraction = (next.section_fraction - 0.05).max(0.0),
            "off" => next.section_axis = "none".into(),
            axis => next.section_axis = if next.section_axis == axis { "none".into() } else { axis.into() },
        }),
        C::LoadStep { step, value } => {
            let total = session.preview_placed.unwrap_or(document.placements.len() as u64);
            let current = if config.load_step == 0 { total } else { config.load_step.min(total) };
            view(config, |next| {
                next.load_step = match step.as_str() {
                    "next" => (current + 1).min(total),
                    "previous" => current.saturating_sub(1).max(1).min(total),
                    "set" => (*value).min(total),
                    _ => 0,
                }
            })
        }
        C::ImportDocument { format, content, id, quantity, scale } => Outcome::document(exchange::import(document, format, content, id, *quantity, *scale, session.locale)?),
        C::ImportTarget { format, content, id, quantity, scale } => Outcome::document(exchange::import_target(document, format, content, id, *quantity, *scale, session.locale)?),
        C::ExportDocument { format, language } => {
            let (filename, mime, data, encoding) = exchange::export_document(document, session.children, format, language, session.locale)?;
            Outcome::effect(semio_plugin::Effect::DownloadMediaExport { filename, mime_type: mime.into(), data, encoding })
        }
        C::SetActiveExample { example_id } => {
            use crate::examples::{additive_build_volume, linked_mesh, loaded_container, mixed_carton_pallet};
            if example_id == linked_mesh::ID {
                use pack::snapshot::ArtifactPack;
                let pack = linked_mesh::linked_mesh_example().encode_pack();
                let spr = semio_framework_async::poll::resolve_ready(store::os_store::text_format::empty_document_spr("nest3d", crate::NEST3D_DOCUMENT_SCHEMA));
                return Ok(Outcome::effect(semio_plugin::Effect::LoadDocument { pack, spr }));
            }
            let next = match example_id.as_str() {
                mixed_carton_pallet::ID => mixed_carton_pallet::snapshot(),
                loaded_container::ID => loaded_container::snapshot(),
                additive_build_volume::ID => additive_build_volume::snapshot(),
                _ => return Err(refusal("nest3d.example.unknown", "no such example")),
            };
            Outcome::document(exchange::replace(document, next))
        }
        C::NestStart => match session.window_id {
            Some(window) => Outcome::effect(tools::nest::start_effect(window)),
            None => return Err(refusal("nest3d.window.missing", "a run starts from a window")),
        },
    };
    if matches!(command, C::MovePlacements { .. } | C::TranslateSelection { .. } | C::RotateSelection { .. } | C::Nudge { .. } | C::RotatePlacements { .. } | C::RotateQuarter { .. }) {
        outcome.emit.artifact_mutations = operations::guard_changes(document, std::mem::take(&mut outcome.emit.artifact_mutations), &[]);
    }
    Ok(outcome)
}

#[cfg(test)]
mod mesh_scale_input_tests {
    use super::*;

    #[test]
    fn numeric_mesh_scale_edits_only_one_axis() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../🔨️modules/🧮️problem/🧪️tests/🧫️fixtures/mesh-scale.json")).unwrap();
        let positions: Vec<f64> = serde_json::from_value(fixture["positions"].clone()).unwrap();
        let indices: Vec<u32> = serde_json::from_value(fixture["indices"].clone()).unwrap();
        let expected: [f64; 3] = serde_json::from_value(fixture["scale"].clone()).unwrap();
        let source_id = crate::schema::snapshot::mesh_source_id(&positions, &indices);
        let shape = ContainerShape3d::Mesh { positions, indices, source_id, scale: expected };
        let container = Container3d { id: "target".into(), shape, ..Container3d::default() };
        let Nest3dMutation::ScaleMeshContainer(change) = scale_mesh_target(&container, 1, "1.5", None).unwrap().unwrap() else { panic!("expected one mesh scale") };
        assert_eq!(change.expected_scale, expected);
        assert_eq!(change.scale, [expected[0], 1.5, expected[2]]);
        assert!(scale_mesh_target(&container, 1, &expected[1].to_string(), None).unwrap().is_none());
        assert!(scale_mesh_target(&container, 1, "0", None).is_err());
        assert!(scale_mesh_target(&Container3d::default(), 1, "1.5", None).is_err());
    }
}

#[cfg(test)]
mod stock_preview_tests {
    use super::*;
    use semio_os_kernel::ColdMutation;

    #[test]
    fn quantity_drafts_compare_the_authored_source_without_stopping_the_run() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧪️tests/🧫️fixtures/quantity-draft-witness.json")).unwrap();
        let config = Nest3dConfig::default();
        let transient = Nest3dTransient::default();
        for case in fixture["cases"].as_array().unwrap() {
            let current = case["current"].as_u64().unwrap() as u32;
            let expected = case["expected"].as_u64().unwrap().to_string();
            let desired = case["desired"].as_u64().unwrap().to_string();
            let document = Nest3dSnapshot { parts: vec![Part3d { id: "part".into(), quantity: current, ..Default::default() }], containers: vec![Container3d { id: "target".into(), quantity: current, ..Default::default() }], ..Default::default() };
            let session = Session { document: &document, children: None, config: &config, transient: &transient, selection: &[], window_id: None, locale: None, preview_placed: None, preview_rows: None, preview_run: None, nest_run: Some(tools::nest::RunKind::Nest) };
            for command in [Nest3dEditorCommand::ChangePart { id: "part".into(), field: "quantity".into(), value: desired.clone(), expected_value: Some(expected.clone()) }, Nest3dEditorCommand::ChangeContainer { id: "target".into(), field: "quantity".into(), value: desired.clone(), expected_value: Some(expected.clone()), expected_shape: None }] {
                let result = dispatch(&command, &session);
                assert_eq!(result.is_ok(), case["accepted"].as_bool().unwrap(), "{}", case["name"]);
                if let Ok(outcome) = result { assert!(outcome.emit.effects.is_empty()); }
            }
            let unrelated = Nest3dEditorCommand::ChangePart { id: "part".into(), field: "mass".into(), value: "1".into(), expected_value: Some(expected) };
            assert!(dispatch(&unrelated, &session).is_err());
        }
    }

    #[test]
    fn quantity_witness_survives_the_gap_between_dispatch_and_store_admission() {
        let document = Nest3dSnapshot { parts: vec![Part3d { id: "part".into(), quantity: 5, ..Default::default() }], containers: vec![Container3d { id: "target".into(), quantity: 5, ..Default::default() }], ..Default::default() };
        let config = Nest3dConfig::default();
        let transient = Nest3dTransient::default();
        let session = Session { document: &document, children: None, config: &config, transient: &transient, selection: &[], window_id: None, locale: None, preview_placed: None, preview_rows: None, preview_run: None, nest_run: Some(tools::nest::RunKind::Nest) };
        for part in [true, false] {
            let command = if part { Nest3dEditorCommand::ChangePart { id: "part".into(), field: "quantity".into(), value: "4".into(), expected_value: Some("5".into()) } } else { Nest3dEditorCommand::ChangeContainer { id: "target".into(), field: "quantity".into(), value: "4".into(), expected_value: Some("5".into()), expected_shape: None } };
            let op = dispatch(&command, &session).unwrap().emit.artifact_mutations.pop().unwrap();
            let mut unrelated = document.clone();
            if part { unrelated.parts[0].label = Some("peer".into()); } else { unrelated.containers[0].label = Some("peer".into()); }
            assert!(matches!(op.diff(&unrelated).admit(), protocol::MutationAdmission::Admitted(_)));
            let mut changed = unrelated;
            if part { changed.parts[0].quantity = 8; } else { changed.containers[0].quantity = 8; }
            assert!(!matches!(op.diff(&changed).admit(), protocol::MutationAdmission::Admitted(_)));
        }
    }

    #[test]
    fn quantity_inspector_rejects_new_placements_and_reservations() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧪️tests/🧫️fixtures/quantity-conflicts.json")).unwrap();
        let document = Nest3dSnapshot {
            parts: vec![Part3d { id: "part".into(), quantity: 3, ..Default::default() }],
            containers: vec![Container3d { id: "target".into(), quantity: 2, ..Default::default() }],
            ..Default::default()
        };
        let config = Nest3dConfig::default(); let transient = Nest3dTransient::default();
        let session = Session { document: &document, children: None, config: &config, transient: &transient, selection: &[], window_id: None, locale: None, preview_placed: None, preview_rows: None, preview_run: None, nest_run: None };
        for case in fixture.as_array().unwrap() {
            let part = case["kind"] == "part";
            let command = if part { Nest3dEditorCommand::ChangePart { id: "part".into(), field: "quantity".into(), value: "1".into(), expected_value: None } } else { Nest3dEditorCommand::ChangeContainer { id: "target".into(), field: "quantity".into(), value: "1".into(), expected_value: None, expected_shape: None } };
            let op = dispatch(&command, &session).unwrap().emit.artifact_mutations.pop().unwrap();
            assert!(matches!(op.diff(&document).admit(), protocol::MutationAdmission::Admitted(_)));
            let mut peer = document.clone();
            if case["peer"] == "reservation" {
                peer.waiting_reservations.push(crate::schema::snapshot::PlacementKey { part_id: "part".into(), copy: 1 });
            } else {
                peer.placements.push(Placement3d { part_id: "part".into(), copy: if part { 1 } else { 0 }, container_id: "target".into(), container_copy: if part { 0 } else { 1 }, ..Default::default() });
            }
            assert!(!matches!(op.diff(&peer).admit(), protocol::MutationAdmission::Admitted(_)));
        }
    }

    #[test]
    fn reserved_copies_appear_only_in_a_held_live_candidate() {
        let row = Placement3d { part_id: "part".into(), container_id: "target".into(), ..Default::default() };
        let key = row.placement_key();
        let document = Nest3dSnapshot {
            parts: vec![Part3d { id: row.part_id.clone(), quantity: 1, ..Default::default() }],
            containers: vec![Container3d { id: row.container_id.clone(), quantity: 1, ..Default::default() }],
            waiting_reservations: vec![key.clone()],
            ..Default::default()
        };
        let mut stale = tools::nest::Nest3dRunView { live: vec![row.clone()], best: vec![row.clone()], ..Default::default() };
        let mut held = stale.clone();
        held.held_reservations_in_targets.push(key);
        stale.retain_current_stock(&document);
        held.retain_current_stock(&document);
        assert!(stale.live.is_empty() && stale.best.is_empty());
        assert_eq!(held.live, vec![row]);
        assert!(held.best.is_empty());
    }

    #[test]
    fn obstacle_editor_commands_are_guarded_and_field_scoped() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧪️tests/🧫️fixtures/obstacle-editor.json")).unwrap();
        let id = fixture["obstacle"].as_str().unwrap();
        let mut document = Nest3dSnapshot { containers: vec![Container3d { id: "target".into(), ..Default::default() }], ..Default::default() };
        let Nest3dMutation::ChangeObstacle(add) = obstacle_edit(&document, "target", id, "", "", "add").unwrap().unwrap() else { panic!("add") };
        assert!(add.expected.is_none());
        let obstacle = add.replacement.unwrap();
        assert_eq!((obstacle.width, obstacle.depth, obstacle.height), (1.0, 1.0, 1.0));
        document.containers[0].obstacles.push(obstacle.clone());
        let selection = vec![crate::scene::obstacle_key("target", id)];
        assert_eq!(obstacle_container_id(&document, "", &selection).unwrap(), "target");
        assert!(obstacle_edit(&document, "target", id, "", "", "add").is_err());
        assert!(obstacle_edit(&document, "target", id, "width", "1", "change").unwrap().is_none());
        for case in fixture["edits"].as_array().unwrap() {
            let field = case["field"].as_str().unwrap();
            let Nest3dMutation::ChangeObstacle(edit) = obstacle_edit(&document, "target", id, field, case["value"].as_str().unwrap(), "change").unwrap().unwrap() else { panic!("edit") };
            assert_eq!(edit.expected.as_ref(), Some(&obstacle));
            assert_eq!(edit.before, None);
            let next = edit.replacement.unwrap();
            let actual = match field { "x" => next.x, "y" => next.y, "z" => next.z, "width" => next.width, "depth" => next.depth, "height" => next.height, _ => unreachable!() };
            assert_eq!(actual, case["expected"].as_f64().unwrap());
            let mut restored = next.clone();
            *match field { "x" => &mut restored.x, "y" => &mut restored.y, "z" => &mut restored.z, "width" => &mut restored.width, "depth" => &mut restored.depth, "height" => &mut restored.height, _ => unreachable!() } = match field { "x" => obstacle.x, "y" => obstacle.y, "z" => obstacle.z, "width" => obstacle.width, "depth" => obstacle.depth, "height" => obstacle.height, _ => unreachable!() };
            assert_eq!(restored, obstacle);
        }
        for case in fixture["invalid"].as_array().unwrap() {
            assert!(obstacle_edit(&document, "target", id, case["field"].as_str().unwrap(), case["value"].as_str().unwrap(), "change").is_err());
        }
        let Nest3dMutation::ChangeObstacle(delete) = obstacle_edit(&document, "target", id, "", "", "delete").unwrap().unwrap() else { panic!("delete") };
        assert_eq!(delete.expected, Some(obstacle));
        assert!(delete.replacement.is_none());
    }

    #[test]
    fn lagging_preview_drops_stock_and_target_copies_removed_by_the_head() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧪️tests/🧫️fixtures/spatial-stock-preview.json")).unwrap();
        let counts = |field: &str| serde_json::from_value::<std::collections::BTreeMap<String, u32>>(fixture[field].clone()).unwrap();
        let parts = counts("parts").into_iter().map(|(id, quantity)| Part3d { id, quantity, ..Default::default() }).collect();
        let containers = counts("targets").into_iter().map(|(id, quantity)| Container3d { id, quantity, ..Default::default() }).collect();
        let document = Nest3dSnapshot { parts, containers, ..Default::default() };
        let rows: Vec<_> = fixture["preview"].as_array().unwrap().iter().map(|row| Placement3d {
            part_id: row["part"].as_str().unwrap().into(), copy: row["copy"].as_u64().unwrap() as u32,
            container_id: row["target"].as_str().unwrap().into(), container_copy: row["targetCopy"].as_u64().unwrap() as u32,
            pose: Default::default(), pinned: false,
        }).collect();
        let visible: Vec<String> = serde_json::from_value(fixture["visible"].clone()).unwrap();
        let measurements = fixture["measured"].as_array().unwrap().iter().map(|id| tools::nest::Nest3dHeldBoxVolume {
            instance: crate::scene::parse_key(id.as_str().unwrap()).unwrap(),
            measurement: tools::nest::Nest3dVolumeMeasurement::Exact { volume: 0.5 },
            total: 1.0,
        }).collect();
        let mut preview = tools::nest::Nest3dRunView { live: rows.clone(), best: rows, held_box_volumes: measurements, ..Default::default() };
        preview.retain_current_stock(&document);
        assert_eq!(preview.best, preview.live);
        assert_eq!(preview.held_box_volumes.iter().map(|volume| crate::scene::key_id(&volume.instance)).collect::<Vec<_>>(), visible);
        assert_eq!(preview.live.iter().map(|row| crate::scene::key_id(&row.placement_key())).collect::<Vec<_>>(), visible);
    }
}

#[cfg(test)]
mod primitive_dimension_tests {
    use super::*;
    use semio_os_kernel::ColdMutation;

    #[test]
    fn visible_delete_target_does_not_follow_a_later_selection() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧪️tests/🧫️fixtures/kind-delete-identity.json")).unwrap();
        let document = Nest3dSnapshot { parts: vec![Part3d { id: "a".into(), ..Default::default() }, Part3d { id: "a#ü".into(), ..Default::default() }, Part3d { id: "b".into(), ..Default::default() }], containers: vec![Container3d { id: "a".into(), ..Default::default() }, Container3d { id: "b".into(), ..Default::default() }], ..Default::default() };
        let config = Nest3dConfig::default(); let transient = Nest3dTransient::default();
        for case in fixture["cases"].as_array().unwrap() {
            let kind = case["kind"].as_str().unwrap();
            let visible = case["visible"].as_str().unwrap();
            let selection = [format!("{kind}:{}", case["selected"].as_str().unwrap())];
            let session = Session { document: &document, children: None, config: &config, transient: &transient, selection: &selection, window_id: Some("window"), locale: None, preview_placed: None, preview_rows: None, preview_run: None, nest_run: Some(tools::nest::RunKind::Nest) };
            let command = if kind == "part" { Nest3dEditorCommand::DeletePart { id: visible.into() } } else { Nest3dEditorCommand::DeleteContainer { id: visible.into() } };
            let mut outcome = dispatch(&command, &session).unwrap();
            assert!(outcome.emit.effects.is_empty());
            match outcome.emit.artifact_mutations.pop().unwrap() {
                Nest3dMutation::DeletePart(edit) => assert_eq!(edit.id, visible),
                Nest3dMutation::DeleteContainer(edit) => assert_eq!(edit.id, visible),
                _ => panic!("expected kind deletion"),
            }
            let mut missing = document.clone();
            if kind == "part" { missing.parts.retain(|row| row.id != visible); } else { missing.containers.retain(|row| row.id != visible); }
            assert!(dispatch(&command, &Session { document: &missing, ..session }).is_err());
        }
    }

    #[test]
    fn retained_search_budget_uses_its_edit_start_value() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧪️tests/🧫️fixtures/search-budget-witness.json")).unwrap();
        let config = Nest3dConfig::default(); let transient = Nest3dTransient::default();
        for case in fixture["cases"].as_array().unwrap() {
            let mut document = Nest3dSnapshot::default();
            document.rules.seed = 123;
            let current = case["current"].as_u64();
            match case["field"].as_str().unwrap() {
                "workLimit" => document.rules.work_limit = current,
                "stallRounds" => document.rules.stall_rounds = current.map(|n| n as u32),
                "searchLanes" => document.rules.search_lanes = current.map(|n| n as u32),
                _ => panic!("unknown budget field"),
            }
            let session = Session { document: &document, children: None, config: &config, transient: &transient, selection: &[], window_id: Some("window"), locale: Some(Locale::En), preview_placed: None, preview_rows: None, preview_run: None, nest_run: Some(tools::nest::RunKind::Nest) };
            let command = Nest3dEditorCommand::ChangeRules { field: case["field"].as_str().unwrap().into(), value: case["value"].as_str().unwrap().into(), expected_value: Some(case["expected"].as_str().unwrap().into()) };
            let result = dispatch(&command, &session);
            assert_eq!(result.is_ok(), case["accepted"].as_bool().unwrap(), "{case}");
            if let Ok(mut outcome) = result {
                assert!(outcome.emit.effects.is_empty());
                let mutation = outcome.emit.artifact_mutations.pop().unwrap();
                let mut peer = document.clone();
                peer.rules.seed = 456;
                let protocol::MutationAdmission::Admitted(change) = mutation.diff(&peer).admit() else { panic!("budget edit must apply") };
                let updated = semio_os_kernel::apply_diff_cold(change.diff(), &peer).unwrap();
                let changed = match case["field"].as_str().unwrap() {
                    "workLimit" => updated.rules.work_limit,
                    "stallRounds" => updated.rules.stall_rounds.map(u64::from),
                    "searchLanes" => updated.rules.search_lanes.map(u64::from),
                    _ => unreachable!(),
                };
                assert_eq!(changed, (!case["value"].as_str().unwrap().is_empty()).then(|| case["value"].as_str().unwrap().parse::<u64>().unwrap()));
                assert_eq!(updated.rules.seed, 456);
            }
        }
        let document = Nest3dSnapshot::default();
        let session = Session { document: &document, children: None, config: &config, transient: &transient, selection: &[], window_id: Some("window"), locale: None, preview_placed: None, preview_rows: None, preview_run: None, nest_run: Some(tools::nest::RunKind::Nest) };
        let unexpected = Nest3dEditorCommand::ChangeRules { field: "gravity".into(), value: "false".into(), expected_value: Some("true".into()) };
        assert!(dispatch(&unexpected, &session).is_err());
    }

    #[test]
    fn target_dimension_witness_keeps_the_target_and_other_axes() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧪️tests/🧫️fixtures/target-dimension-witness.json")).unwrap();
        let config = Nest3dConfig::default();
        let transient = Nest3dTransient::default();
        let selection = ["container:other".to_string()];
        for case in fixture["cases"].as_array().unwrap() {
            let shape = if case["kind"] == "box" {
                ContainerShape3d::Box { width: case["width"].as_f64().unwrap(), depth: case["depth"].as_f64().unwrap(), height: case["height"].as_f64().unwrap() }
            } else {
                ContainerShape3d::Cylinder { radius: case["radius"].as_f64().unwrap(), height: case["height"].as_f64().unwrap() }
            };
            let document = Nest3dSnapshot { containers: vec![Container3d { id: "target".into(), shape: shape.clone(), ..Default::default() }, Container3d { id: "other".into(), shape: shape.clone(), ..Default::default() }], ..Default::default() };
            let session = Session { document: &document, children: None, config: &config, transient: &transient, selection: &selection, window_id: None, locale: None, preview_placed: None, preview_rows: None, preview_run: None, nest_run: Some(tools::nest::RunKind::Nest) };
            let command = Nest3dEditorCommand::ChangeContainer { id: "target".into(), field: case["field"].as_str().unwrap().into(), value: case["desired"].to_string(), expected_value: Some(case["expected"].to_string()), expected_shape: Some(case["shape"].as_str().unwrap().into()) };
            let result = dispatch(&command, &session);
            assert_eq!(result.is_ok(), case["accepted"].as_bool().unwrap(), "{}", case["name"]);
            if let Ok(mut outcome) = result {
                assert!(outcome.emit.effects.is_empty());
                let op = outcome.emit.artifact_mutations.pop().unwrap();
                let protocol::MutationAdmission::Admitted(change) = op.diff(&document).admit() else { panic!("guarded dimension must apply") };
                let updated = semio_os_kernel::apply_diff_cold(change.diff(), &document).unwrap();
                assert_eq!(updated.containers[1].shape, shape);
                assert_eq!(target_dimension(&updated.containers[0].shape, case["field"].as_str().unwrap()), case["desired"].as_f64());
                if case["kind"] == "box" { assert_eq!(target_dimension(&updated.containers[0].shape, "depth"), case["depth"].as_f64()); }
                else { assert_eq!(target_dimension(&updated.containers[0].shape, "radius"), case["radius"].as_f64()); }
            }
            let missing_id = Nest3dEditorCommand::ChangeContainer { id: String::new(), field: case["field"].as_str().unwrap().into(), value: case["desired"].to_string(), expected_value: Some(case["expected"].to_string()), expected_shape: Some(case["shape"].as_str().unwrap().into()) };
            assert!(dispatch(&missing_id, &session).is_err());
        }
        let shape = ContainerShape3d::Mesh { positions: vec![], indices: vec![], source_id: "new".into(), scale: [1.0; 3] };
        let document = Nest3dSnapshot { containers: vec![Container3d { id: "target".into(), shape, ..Default::default() }], ..Default::default() };
        let session = Session { document: &document, children: None, config: &config, transient: &transient, selection: &[], window_id: None, locale: None, preview_placed: None, preview_rows: None, preview_run: None, nest_run: None };
        let old_source = Nest3dEditorCommand::ChangeContainer { id: "target".into(), field: "scaleX".into(), value: "2".into(), expected_value: Some("1".into()), expected_shape: Some("mesh:old".into()) };
        assert!(dispatch(&old_source, &session).is_err());
    }

    #[test]
    fn a_late_other_axis_change_is_preserved_through_edit_and_undo() {
        let shape = ContainerShape3d::Box { width: 5.0, depth: 6.0, height: 7.0 };
        let document = Nest3dSnapshot { containers: vec![Container3d { id: "target".into(), shape, ..Default::default() }], ..Default::default() };
        let config = Nest3dConfig::default(); let transient = Nest3dTransient::default();
        let session = Session { document: &document, children: None, config: &config, transient: &transient, selection: &[], window_id: None, locale: None, preview_placed: None, preview_rows: None, preview_run: None, nest_run: None };
        let command = Nest3dEditorCommand::ChangeContainer { id: "target".into(), field: "width".into(), value: "4".into(), expected_value: Some("5".into()), expected_shape: Some("box".into()) };
        let op = dispatch(&command, &session).unwrap().emit.artifact_mutations.pop().unwrap();
        let mut peer = document.clone();
        peer.containers[0].shape = ContainerShape3d::Box { width: 5.0, depth: 9.0, height: 7.0 };
        let protocol::MutationAdmission::Admitted(change) = op.diff(&peer).admit() else { panic!("different axis must merge") };
        let updated = semio_os_kernel::apply_diff_cold(change.diff(), &peer).unwrap();
        assert_eq!(target_dimension(&updated.containers[0].shape, "width"), Some(4.0));
        assert_eq!(target_dimension(&updated.containers[0].shape, "depth"), Some(9.0));
        let inverse = crate::schema::mutations::inverse_nest3d_mutation(&peer, &op).unwrap();
        let restored = inverse.iter().rev().fold(updated, |state, mutation| semio_os_kernel::apply_diff_cold(mutation.diff(&state).diff(), &state).unwrap());
        assert_eq!(restored, peer);
    }

    #[test]
    fn target_kind_changes_validate_the_replacement_and_keep_other_fields() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧪️tests/🧫️fixtures/primitive-target-kind.json")).unwrap();
        for case in fixture.as_array().unwrap() {
            let dimension = |name: &str| case[name].as_f64().unwrap();
            let shape = match case["before"].as_str().unwrap() {
                "box" => ContainerShape3d::Box { width: dimension("width"), depth: dimension("depth"), height: dimension("height") },
                "cylinder" => ContainerShape3d::Cylinder { radius: dimension("radius"), height: dimension("height") },
                _ => ContainerShape3d::Mesh { positions: vec![], indices: vec![], source_id: String::new(), scale: [1.0; 3] },
            };
            let target = Container3d { id: "target".into(), quantity: 1, shape: shape.clone(), ..Default::default() };
            let change = change_primitive_target_kind(&target, case["selected"].as_str().unwrap());
            match case["state"].as_str().unwrap() {
                "same" => assert!(change.unwrap().is_none()),
                "refused" => assert!(change.is_err()),
                _ => {
                    let change = change.unwrap().unwrap();
                    assert_eq!(change.expected, shape);
                    let actual = match change.shape {
                        ContainerShape3d::Box { width, depth, height } => vec![width, depth, height],
                        ContainerShape3d::Cylinder { radius, height } => vec![radius, height],
                        _ => panic!("a primitive target replacement was expected"),
                    };
                    assert_eq!(actual, serde_json::from_value::<Vec<f64>>(case["dimensions"].clone()).unwrap());
                }
            }
        }
    }

    #[test]
    fn inspector_dimensions_are_shape_guarded_and_preserve_peer_metadata() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧪️tests/🧫️fixtures/primitive-target-dimensions.json")).unwrap();
        for case in fixture["cases"].as_array().unwrap() {
            let shape = if case["kind"] == "box" { ContainerShape3d::Box { width: 10.0, depth: 20.0, height: 30.0 } } else { ContainerShape3d::Cylinder { radius: 5.0, height: 30.0 } };
            let container = Container3d { id: "target".into(), quantity: 1, shape: shape.clone(), ..Default::default() };
            let base = Nest3dSnapshot { containers: vec![container.clone()], ..Default::default() };
            let op = resize_primitive_target(&container, case["field"].as_str().unwrap(), &case["value"].to_string()).unwrap().unwrap();
            let Nest3dMutation::ResizeContainer(change) = &op else { panic!("expected a guarded resize") };
            assert_eq!(change.expected, shape);
            let actual = match &change.shape { ContainerShape3d::Box { width, depth, height } => vec![*width, *depth, *height], ContainerShape3d::Cylinder { radius, height } => vec![*radius, *height], _ => panic!("unexpected shape") };
            assert_eq!(actual, serde_json::from_value::<Vec<f64>>(case["expected"].clone()).unwrap());
            let config = Nest3dConfig::default(); let transient = Nest3dTransient::default();
            let session = Session { document: &base, children: None, config: &config, transient: &transient, selection: &[], window_id: None, locale: None, preview_placed: None, preview_rows: None, preview_run: None, nest_run: None };
            let command = Nest3dEditorCommand::ChangeContainer { id: "target".into(), field: case["field"].as_str().unwrap().into(), value: case["value"].to_string(), expected_value: None, expected_shape: None };
            assert_eq!(dispatch(&command, &session).unwrap().emit.artifact_mutations, vec![op.clone()]);
            let mut peer = base.clone(); peer.containers[0].label = Some("peer".into()); peer.containers[0].cost = 7.0;
            let protocol::MutationAdmission::Admitted(outcome) = op.diff(&peer).admit() else { panic!("metadata edit must coexist") };
            let changed = semio_os_kernel::apply_diff_cold(outcome.diff(), &peer).unwrap();
            assert_eq!(changed.containers[0].label.as_deref(), Some("peer")); assert_eq!(changed.containers[0].cost, 7.0);
            let inverse = op.inverse(&peer).unwrap(); assert_eq!(inverse.len(), 1);
            let protocol::MutationAdmission::Admitted(undo) = inverse[0].diff(&changed).admit() else { panic!("inverse must apply") };
            assert_eq!(semio_os_kernel::apply_diff_cold(undo.diff(), &changed).unwrap(), peer);
            let mut conflict = base.clone(); conflict.containers[0].shape = change.shape.clone();
            assert!(!matches!(op.diff(&conflict).admit(), protocol::MutationAdmission::Admitted(_)));
        }
        let box_target = Container3d { id: "target".into(), shape: ContainerShape3d::Box { width: 10.0, depth: 20.0, height: 30.0 }, ..Default::default() };
        assert!(resize_primitive_target(&box_target, "width", "0").is_err());
        assert!(resize_primitive_target(&box_target, "width", "NaN").is_err());
        assert!(resize_primitive_target(&box_target, "width", "10").unwrap().is_none());
        assert!(resize_primitive_target(&box_target, "radius", "2").is_err());
    }
}

#[cfg(test)]
mod integral_wire_tests {
    use super::*;
    #[test]
    fn integer_fields_accept_exact_decimal_wire_values() {
        for (text, expected) in [("3.0", 3u32), ("3e0", 3), ("0.3e1", 3), ("0.000e-100", 0), ("4294967295.0", u32::MAX)] {
            assert_eq!(number::<u32>(text).unwrap(), expected);
        }
        for text in ["3.1", "3e-1", "-1.0", "4294967296.0", "NaN", "1e100"] {
            assert!(number::<u32>(text).is_err(), "{text}");
        }
    }
}
