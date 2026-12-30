//! 🧩️ Typed document edits behind the editor's patch, create, delete, duplicate and paste verbs.

use semio_s_artifact_block_5d_model::{color_hex, Block5dGripKind, Block5dGripTemplate, Block5dSnapshot};
use semio_s_artifact_block_5d_mutations::Block5dMutation;
use semio_s_artifact_block_5d_schema::next_id;
use semio_s_plugin_block::{BlockAttribute, BlockAuthor, BlockCamera3d, BlockCompatibilityRule, BlockRepresentation};
use std::collections::HashSet;

/// 🚫️ A grip-kind target of the grip selection domain.
pub const GRIP_KIND_TARGET: &str = "gripKind:";
/// 🔘️ A grip target of the grip selection domain.
pub const GRIP_TARGET: &str = "grip:";
/// 🧊️ A representation target of the grip selection domain.
pub const REPRESENTATION_TARGET: &str = "representation:";

pub const REFUSAL_UNKNOWN_FIELD: &str = "block5d.patch.unknown-field";
pub const REFUSAL_INVALID_VALUE: &str = "block5d.patch.invalid-value";
pub const REFUSAL_MISSING_TARGET: &str = "block5d.target.missing";
pub const REFUSAL_INVALID_JSON: &str = "block5d.edit.invalid-json";
pub const REFUSAL_UNKNOWN_EXAMPLE: &str = "block5d.example.unknown";
pub const REFUSAL_TOO_LARGE: &str = "block5d.document.too-large";
pub const REFUSAL_EMPTY_SELECTION: &str = "block5d.selection.empty";

/// 🎯️ The mutations of one field edit, or the stable code of why it is refused.
pub type Patch = Result<Vec<Block5dMutation>, &'static str>;

/// 🪡️ The grips, grip kinds and representations named by interaction target ids.
#[derive(Default)]
pub struct Selection {
    pub grips: HashSet<String>,
    pub kinds: HashSet<String>,
    pub representations: HashSet<String>,
}

/// 🎯️ Splits `grip:{id}`, `gripKind:{id}` and `representation:{id}` targets.
pub fn selection(ids: &[String]) -> Selection {
    let mut selected = Selection::default();
    for id in ids {
        if let Some(id) = id.strip_prefix(GRIP_KIND_TARGET) {
            selected.kinds.insert(id.to_string());
        } else if let Some(id) = id.strip_prefix(GRIP_TARGET) {
            selected.grips.insert(id.to_string());
        } else if let Some(id) = id.strip_prefix(REPRESENTATION_TARGET) {
            selected.representations.insert(id.to_string());
        }
    }
    selected
}

/// 🪝️ The grips a transform acts on: those named directly and those of a named grip kind, in document order.
pub fn targeted_grips<'a>(snapshot: &'a Block5dSnapshot, ids: &[String]) -> Vec<&'a Block5dGripTemplate> {
    let selected = selection(ids);
    snapshot.grips.iter().filter(|grip| selected.grips.contains(&grip.id) || selected.kinds.contains(&grip.grip_kind)).collect()
}

fn tidy(value: f64) -> f64 {
    (value * 1e9).round() / 1e9
}

fn length(vector: [f64; 3]) -> f64 {
    vector.iter().map(|axis| axis * axis).sum::<f64>().sqrt()
}

fn mean<const N: usize>(points: &[[f64; N]]) -> [f64; N] {
    std::array::from_fn(|axis| points.iter().map(|point| point[axis]).sum::<f64>() / points.len().max(1) as f64)
}

fn turned(vector: [f64; 3], axis: [f64; 3], angle: f64) -> [f64; 3] {
    let (sine, cosine) = angle.sin_cos();
    let cross = [axis[1] * vector[2] - axis[2] * vector[1], axis[2] * vector[0] - axis[0] * vector[2], axis[0] * vector[1] - axis[1] * vector[0]];
    let along = (0..3).map(|at| axis[at] * vector[at]).sum::<f64>() * (1.0 - cosine);
    std::array::from_fn(|at| vector[at] * cosine + cross[at] * sine + axis[at] * along)
}

fn plan_point(grip: &Block5dGripTemplate) -> [f64; 2] {
    let (sine, cosine) = grip.angle.sin_cos();
    [grip.radius_2d * cosine, grip.radius_2d * sine]
}

fn placed_in_plan(grip: &Block5dGripTemplate, [x, y]: [f64; 2]) -> Block5dMutation {
    let radius = x.hypot(y);
    let angle = if radius > 1e-9 { y.atan2(x) } else { grip.angle };
    semio_s_artifact_block_5d_mut_grips::move_grip_2d::move_grip_2d(grip.id.clone(), tidy(angle), tidy(radius))
}

fn placed_in_world(grip: &Block5dGripTemplate, position: [f64; 3], direction: [f64; 3]) -> Block5dMutation {
    semio_s_artifact_block_5d_mut_grips::move_grip_3d::move_grip_3d(grip.id.clone(), position.map(tidy), direction.map(tidy))
}

/// 🚚️ One edit for a dragged selection: the plan (no selection `mode`) moves the planar poses, the world moves the spatial poses.
pub fn translate(snapshot: &Block5dSnapshot, mode: &str, ids: &[String], delta: [f64; 3]) -> Patch {
    if delta.iter().any(|axis| !axis.is_finite()) {
        return Err(REFUSAL_INVALID_VALUE);
    }
    let grips = targeted_grips(snapshot, ids);
    if grips.is_empty() {
        return Err(REFUSAL_EMPTY_SELECTION);
    }
    if delta == [0.0; 3] {
        return Ok(Vec::new());
    }
    Ok(grips
        .into_iter()
        .map(|grip| {
            if mode.is_empty() {
                let [x, y] = plan_point(grip);
                placed_in_plan(grip, [x + delta[0], y + delta[1]])
            } else {
                placed_in_world(grip, std::array::from_fn(|axis| grip.position[axis] + delta[axis]), grip.direction)
            }
        })
        .collect())
}

/// 🔄️ One edit turning the selection about its own centre: in the plan about the view axis, in the world about `axis`.
pub fn rotate(snapshot: &Block5dSnapshot, mode: &str, ids: &[String], axis: [f64; 3], angle: f64) -> Patch {
    if !angle.is_finite() || axis.iter().any(|part| !part.is_finite()) {
        return Err(REFUSAL_INVALID_VALUE);
    }
    let grips = targeted_grips(snapshot, ids);
    if grips.is_empty() {
        return Err(REFUSAL_EMPTY_SELECTION);
    }
    if angle == 0.0 {
        return Ok(Vec::new());
    }
    if mode.is_empty() {
        let centre = mean(&grips.iter().map(|grip| plan_point(grip)).collect::<Vec<_>>());
        let (sine, cosine) = (if axis[2] < 0.0 { -angle } else { angle }).sin_cos();
        return Ok(grips
            .into_iter()
            .map(|grip| {
                let [x, y] = plan_point(grip);
                let (x, y) = (x - centre[0], y - centre[1]);
                placed_in_plan(grip, [centre[0] + x * cosine - y * sine, centre[1] + x * sine + y * cosine])
            })
            .collect());
    }
    let size = length(axis);
    if size <= 1e-9 {
        return Err(REFUSAL_INVALID_VALUE);
    }
    let axis = axis.map(|part| part / size);
    let centre = mean(&grips.iter().map(|grip| grip.position).collect::<Vec<_>>());
    Ok(grips
        .into_iter()
        .map(|grip| {
            let arm = turned(std::array::from_fn(|at| grip.position[at] - centre[at]), axis, angle);
            placed_in_world(grip, std::array::from_fn(|at| centre[at] + arm[at]), turned(grip.direction, axis, angle))
        })
        .collect())
}

/// 🎯️ `current` moved to frame the targeted grips, or every grip when none is targeted, from the same direction.
pub fn focus_camera(snapshot: &Block5dSnapshot, ids: &[String], current: &BlockCamera3d) -> Option<BlockCamera3d> {
    let mut grips = targeted_grips(snapshot, ids);
    if grips.is_empty() {
        grips = snapshot.grips.iter().collect();
    }
    if grips.is_empty() {
        return None;
    }
    let target = mean(&grips.iter().map(|grip| grip.position).collect::<Vec<_>>());
    let extent = grips.iter().map(|grip| length(std::array::from_fn(|axis| grip.position[axis] - target[axis])) + grip.radius_3d).fold(0.0, f64::max);
    let mut direction: [f64; 3] = std::array::from_fn(|axis| current.position[axis] - current.target[axis]);
    if length(direction) <= 1e-9 {
        direction = [4.0, -4.0, 3.0];
    }
    let size = length(direction);
    let distance = extent * 3.0 + 0.5;
    Some(BlockCamera3d { position: std::array::from_fn(|axis| target[axis] + direction[axis] / size * distance), target, zoom: current.zoom })
}

fn fresh(taken: &mut HashSet<String>, prefix: &str) -> String {
    let id = next_id(taken.iter().map(String::as_str), prefix);
    taken.insert(id.clone());
    id
}

fn number(text: &str) -> Result<f64, &'static str> {
    text.trim().parse::<f64>().ok().filter(|value| value.is_finite()).ok_or(REFUSAL_INVALID_VALUE)
}

fn positive(text: &str) -> Result<f64, &'static str> {
    number(text).and_then(|value| if value > 0.0 { Ok(value) } else { Err(REFUSAL_INVALID_VALUE) })
}

fn optional(text: &str) -> Option<String> {
    (!text.is_empty()).then(|| text.to_string())
}

fn optional_positive(text: &str) -> Result<Option<f64>, &'static str> {
    if text.trim().is_empty() { Ok(None) } else { positive(text).map(Some) }
}

/// 📐️ Parses `x, y, z` separated by commas or blanks.
pub fn vector(text: &str) -> Result<[f64; 3], &'static str> {
    let parts = text.split(|c: char| c == ',' || c == ';' || c.is_whitespace()).filter(|part| !part.is_empty()).map(number).collect::<Result<Vec<_>, _>>()?;
    <[f64; 3]>::try_from(parts).map_err(|_| REFUSAL_INVALID_VALUE)
}

fn color(text: &str) -> Result<String, &'static str> {
    color_hex(text).map(|_| text.to_string()).ok_or(REFUSAL_INVALID_VALUE)
}

fn patch_grip(snapshot: &Block5dSnapshot, id: &str, field: &str, value: &str) -> Patch {
    use semio_s_artifact_block_5d_mut_grips as grips;
    let grip = snapshot.grips.iter().find(|grip| grip.id == id).ok_or(REFUSAL_MISSING_TARGET)?;
    let id = grip.id.clone();
    let mutation = match field {
        "gripKind" if snapshot.grip_kinds.iter().any(|kind| kind.id == value) => grips::change_grip_grip_kind::change_grip_grip_kind(id, value.to_string()),
        "gripKind" => return Err(REFUSAL_INVALID_VALUE),
        "angle" => grips::move_grip_2d::move_grip_2d(id, number(value)?.to_radians(), grip.radius_2d),
        "radius2d" => grips::move_grip_2d::move_grip_2d(id, grip.angle, positive(value)?),
        "position" => grips::move_grip_3d::move_grip_3d(id, vector(value)?, grip.direction),
        "direction" => {
            let direction = vector(value)?;
            if direction == [0.0; 3] { return Err(REFUSAL_INVALID_VALUE); }
            grips::move_grip_3d::move_grip_3d(id, grip.position, direction)
        }
        "radius3d" => grips::resize_grip_3d::resize_grip_3d(id, positive(value)?),
        _ => return Err(REFUSAL_UNKNOWN_FIELD),
    };
    Ok(vec![mutation])
}

fn patch_grip_kind(snapshot: &Block5dSnapshot, id: &str, field: &str, value: &str) -> Patch {
    use semio_s_artifact_block_5d_mut_grip_kinds as kinds;
    let id = snapshot.grip_kinds.iter().find(|kind| kind.id == id).ok_or(REFUSAL_MISSING_TARGET)?.id.clone();
    let mutation = match field {
        "name" => kinds::rename_grip_kind::rename_grip_kind(id, value.to_string()),
        "label" => kinds::change_grip_kind_label::change_grip_kind_label(id, value.to_string()),
        "color" => kinds::change_grip_kind_color::change_grip_kind_color(id, color(value)?),
        "defaultRopeKind" => kinds::change_grip_kind_default_rope_kind::change_grip_kind_default_rope_kind(id, value.to_string()),
        _ => return Err(REFUSAL_UNKNOWN_FIELD),
    };
    Ok(vec![mutation])
}

fn patch_representation(snapshot: &Block5dSnapshot, id: &str, field: &str, value: &str) -> Patch {
    use semio_s_artifact_block_5d_mut_representations as representations;
    use semio_s_artifact_block_5d_mut_representations_2 as details;
    let representation = snapshot.representations.iter().find(|row| row.id == id).ok_or(REFUSAL_MISSING_TARGET)?;
    let id = representation.id.clone();
    let mutation = match field {
        "name" => details::rename_representation::rename_representation(id, value.to_string()),
        "meshUrl" => representations::change_representation_mesh_url::change_representation_mesh_url(id, optional(value)),
        "lod" => details::change_representation_lod::change_representation_lod(id, optional(value)),
        "description" => details::change_representation_description::change_representation_description(id, value.to_string()),
        "addTag" if !value.is_empty() && !representation.tags.iter().any(|tag| tag == value) => details::add_representation_tag::add_representation_tag(id, value.to_string()),
        "removeTag" if representation.tags.iter().any(|tag| tag == value) => details::remove_representation_tag::remove_representation_tag(id, value.to_string()),
        "addTag" | "removeTag" => return Err(REFUSAL_INVALID_VALUE),
        _ => return Err(REFUSAL_UNKNOWN_FIELD),
    };
    Ok(vec![mutation])
}

fn patch_part(snapshot: &Block5dSnapshot, field: &str, value: &str) -> Patch {
    use semio_s_artifact_block_5d_mut_part_kind::{update_part_2d::update_part_2d, update_part_3d::update_part_3d};
    if field == "metaDescription" {
        return Ok(vec![semio_s_artifact_block_5d_mut_meta::change_meta_description::change_meta_description(value.to_string())]);
    }
    if field == "scale" {
        let scale = if value.trim().is_empty() { None } else { Some(vector(value)?) };
        if scale.is_some_and(|scale| scale.iter().any(|axis| *axis <= 0.0)) { return Err(REFUSAL_INVALID_VALUE); }
        return Ok(vec![update_part_3d(snapshot.part_3d.orientation, scale)]);
    }
    let mut part = snapshot.part_2d.clone();
    match field {
        "shape" if matches!(value, "" | "circle" | "rectangle") => part.shape = optional(value),
        "shape" => return Err(REFUSAL_INVALID_VALUE),
        "radius2d" => part.radius = optional_positive(value)?,
        "width" => part.width = optional_positive(value)?,
        "height" => part.height = optional_positive(value)?,
        "color2d" => part.color = if value.is_empty() { None } else { Some(color(value)?) },
        _ => return Err(REFUSAL_UNKNOWN_FIELD),
    }
    Ok(vec![update_part_2d(part.shape, part.radius, part.width, part.height, part.color, part.icon_kind)])
}

fn patch_rule(snapshot: &Block5dSnapshot, id: &str, field: &str, value: &str) -> Patch {
    use semio_s_artifact_block_5d_mut_meta as meta;
    let index = snapshot.compatibility.iter().position(|rule| rule.id == id).ok_or(REFUSAL_MISSING_TARGET)?;
    let before = &snapshot.compatibility[index];
    let mut rule = before.clone();
    match field {
        "source" => rule.source = value.to_string(),
        "target" => rule.target = value.to_string(),
        "bidirectional" if matches!(value, "true" | "false") => rule.bidirectional = value == "true",
        "bidirectional" => return Err(REFUSAL_INVALID_VALUE),
        _ => return Err(REFUSAL_UNKNOWN_FIELD),
    }
    if rule == *before {
        return Ok(Vec::new());
    }
    Ok(vec![meta::remove_compatibility_rule::remove_compatibility_rule(id.to_string()), meta::add_compatibility_rule::add_compatibility_rule_at(rule, index as u32)])
}

fn patch_attribute(snapshot: &Block5dSnapshot, key: &str, field: &str, value: &str) -> Patch {
    use semio_s_artifact_block_5d_mut_meta as meta;
    let index = snapshot.attributes.iter().position(|row| row.key == key).ok_or(REFUSAL_MISSING_TARGET)?;
    let before = &snapshot.attributes[index];
    let mut attribute = before.clone();
    match field {
        "key" if !value.is_empty() && (value == key || !snapshot.attributes.iter().any(|row| row.key == value)) => attribute.key = value.to_string(),
        "key" => return Err(REFUSAL_INVALID_VALUE),
        "value" => attribute.value = value.to_string(),
        "definition" => attribute.definition = optional(value),
        _ => return Err(REFUSAL_UNKNOWN_FIELD),
    }
    if attribute == *before {
        return Ok(Vec::new());
    }
    Ok(vec![meta::remove_attribute::remove_attribute(key.to_string()), meta::add_attribute::add_attribute_at(attribute, index as u32)])
}

fn patch_author(snapshot: &Block5dSnapshot, id: &str, field: &str, value: &str) -> Patch {
    use semio_s_artifact_block_5d_mut_meta as meta;
    let index = snapshot.authors.iter().position(|row| row.id == id).ok_or(REFUSAL_MISSING_TARGET)?;
    let before = &snapshot.authors[index];
    let mut author = before.clone();
    match field {
        "name" => author.name = value.to_string(),
        "email" => author.email = optional(value),
        _ => return Err(REFUSAL_UNKNOWN_FIELD),
    }
    if author == *before {
        return Ok(Vec::new());
    }
    Ok(vec![meta::remove_author::remove_author(id.to_string()), meta::add_author::add_author_at(author, index as u32)])
}

/// ✏️ One field edit of any document entity; `id` is the attribute key for attributes and unused for the part.
pub fn patch(snapshot: &Block5dSnapshot, entity: &str, id: &str, field: &str, value: &str) -> Patch {
    match entity {
        "grip" => patch_grip(snapshot, id, field, value),
        "gripKind" => patch_grip_kind(snapshot, id, field, value),
        "representation" => patch_representation(snapshot, id, field, value),
        "part" => patch_part(snapshot, field, value),
        "rule" => patch_rule(snapshot, id, field, value),
        "attribute" => patch_attribute(snapshot, id, field, value),
        "author" => patch_author(snapshot, id, field, value),
        _ => Err(REFUSAL_UNKNOWN_FIELD),
    }
}

/// ✏️ [`patch`] of one entry, or of every targeted grip as one edit when targets are named.
pub fn patch_targets(snapshot: &Block5dSnapshot, entity: &str, id: &str, ids: &[String], field: &str, value: &str) -> Patch {
    if ids.is_empty() {
        return patch(snapshot, entity, id, field, value);
    }
    if entity != "grip" {
        return Err(REFUSAL_UNKNOWN_FIELD);
    }
    let grips = targeted_grips(snapshot, ids);
    if grips.is_empty() {
        return Err(REFUSAL_EMPTY_SELECTION);
    }
    grips.into_iter().try_fold(Vec::new(), |mut mutations, grip| {
        mutations.extend(patch(snapshot, entity, &grip.id, field, value)?);
        Ok(mutations)
    })
}

/// 🗑️ Removes the targeted representations, grips and grip kinds, taking the grips of a removed kind with it.
pub fn delete_selection(snapshot: &Block5dSnapshot, ids: &[String]) -> Vec<Block5dMutation> {
    let selected = selection(ids);
    let mut mutations = Vec::new();
    for grip in &snapshot.grips {
        if selected.grips.contains(&grip.id) || selected.kinds.contains(&grip.grip_kind) {
            mutations.push(semio_s_artifact_block_5d_mut_grips::delete_grip::delete_grip(grip.id.clone()));
        }
    }
    for kind in &snapshot.grip_kinds {
        if selected.kinds.contains(&kind.id) {
            mutations.push(semio_s_artifact_block_5d_mut_grip_kinds::delete_grip_kind::delete_grip_kind(kind.id.clone()));
        }
    }
    for representation in &snapshot.representations {
        if selected.representations.contains(&representation.id) {
            mutations.push(semio_s_artifact_block_5d_mut_representations::delete_representation::delete_representation(representation.id.clone()));
        }
    }
    mutations
}

/// 🗑️ Removes one entity by its id, or its key for an attribute.
pub fn remove(snapshot: &Block5dSnapshot, entity: &str, id: &str) -> Patch {
    let mutations = match entity {
        "grip" => delete_selection(snapshot, &[format!("{GRIP_TARGET}{id}")]),
        "gripKind" => delete_selection(snapshot, &[format!("{GRIP_KIND_TARGET}{id}")]),
        "representation" if snapshot.representations.iter().any(|row| row.id == id) => vec![semio_s_artifact_block_5d_mut_representations::delete_representation::delete_representation(id.to_string())],
        "rule" if snapshot.compatibility.iter().any(|row| row.id == id) => vec![semio_s_artifact_block_5d_mut_meta::remove_compatibility_rule::remove_compatibility_rule(id.to_string())],
        "attribute" if snapshot.attributes.iter().any(|row| row.key == id) => vec![semio_s_artifact_block_5d_mut_meta::remove_attribute::remove_attribute(id.to_string())],
        "author" if snapshot.authors.iter().any(|row| row.id == id) => vec![semio_s_artifact_block_5d_mut_meta::remove_author::remove_author(id.to_string())],
        _ => Vec::new(),
    };
    if mutations.is_empty() { Err(REFUSAL_MISSING_TARGET) } else { Ok(mutations) }
}

/// ✨️ What a create, duplicate or paste added: the edits and the grips and kinds to select afterwards.
#[derive(Default)]
pub struct Created {
    pub mutations: Vec<Block5dMutation>,
    pub grips: Vec<String>,
    pub kinds: Vec<String>,
    pub representations: Vec<String>,
}

impl Created {
    fn push_kind(&mut self, kind: Block5dGripKind) {
        self.kinds.push(format!("{GRIP_KIND_TARGET}{}", kind.id));
        self.mutations.push(semio_s_artifact_block_5d_mut_grip_kinds::create_grip_kind::create_grip_kind(kind));
    }

    fn push_grip(&mut self, grip: Block5dGripTemplate) {
        self.grips.push(format!("{GRIP_TARGET}{}", grip.id));
        self.mutations.push(semio_s_artifact_block_5d_mut_grips::create_grip::create_grip(grip));
    }

    fn push_representation(&mut self, representation: BlockRepresentation) {
        self.representations.push(format!("{REPRESENTATION_TARGET}{}", representation.id));
        self.mutations.push(semio_s_artifact_block_5d_mut_representations::create_representation::create_representation(representation));
    }
}

fn representation_ids(snapshot: &Block5dSnapshot) -> HashSet<String> {
    snapshot.representations.iter().map(|row| row.id.clone()).collect()
}

fn grip_ids(snapshot: &Block5dSnapshot) -> HashSet<String> {
    snapshot.grips.iter().map(|grip| grip.id.clone()).collect()
}

fn kind_ids(snapshot: &Block5dSnapshot) -> HashSet<String> {
    snapshot.grip_kinds.iter().map(|kind| kind.id.clone()).collect()
}

fn new_grip_kind(id: String) -> Block5dGripKind {
    Block5dGripKind { id: id.clone(), name: id.clone(), label: id, color: "#888888".into(), default_rope_kind: "rope.link".into() }
}

/// 🌱️ A new grip kind with default colour and rope kind.
pub fn create_grip_kind(snapshot: &Block5dSnapshot) -> Created {
    let mut created = Created::default();
    created.push_kind(new_grip_kind(fresh(&mut kind_ids(snapshot), "grip-kind-")));
    created
}

/// 🌱️ A new grip on the rim of the part, one eighth turn after the last, creating a first grip kind if there is none.
pub fn create_grip(snapshot: &Block5dSnapshot) -> Created {
    let mut created = Created::default();
    let kind = match snapshot.grip_kinds.first() {
        Some(kind) => kind.id.clone(),
        None => {
            let kind = new_grip_kind(fresh(&mut kind_ids(snapshot), "grip-kind-"));
            let id = kind.id.clone();
            created.push_kind(kind);
            id
        }
    };
    let angle = (snapshot.grips.len() % 8) as f64 * std::f64::consts::FRAC_PI_4;
    let (sin, cos) = angle.sin_cos();
    let radius = snapshot.part_2d.radius.filter(|radius| radius.is_finite() && *radius > 0.0).unwrap_or(20.0);
    created.push_grip(Block5dGripTemplate { id: fresh(&mut grip_ids(snapshot), "grip-"), grip_kind: kind, angle, radius_2d: radius, position: [cos, sin, 0.0], direction: [cos, sin, 0.0], radius_3d: 0.36 });
    created
}

/// 🧊️ A new empty representation.
pub fn create_representation(snapshot: &Block5dSnapshot) -> Vec<Block5dMutation> {
    let id = fresh(&mut snapshot.representations.iter().map(|row| row.id.clone()).collect(), "representation-");
    let representation = BlockRepresentation { id: id.clone(), name: id, mesh_url: None, tags: Vec::new(), lod: None, description: String::new(), attributes: Vec::new() };
    vec![semio_s_artifact_block_5d_mut_representations::create_representation::create_representation(representation)]
}

/// 🔗️ A new two-way rule of the first grip kind with itself.
pub fn create_rule(snapshot: &Block5dSnapshot) -> Vec<Block5dMutation> {
    let kind = snapshot.grip_kinds.first().map(|kind| kind.id.clone()).unwrap_or_default();
    let id = fresh(&mut snapshot.compatibility.iter().map(|row| row.id.clone()).collect(), "rule-");
    vec![semio_s_artifact_block_5d_mut_meta::add_compatibility_rule::add_compatibility_rule(BlockCompatibilityRule { id, source: kind.clone(), target: kind, bidirectional: true })]
}

/// 🏷️ A new attribute with an unused key.
pub fn create_attribute(snapshot: &Block5dSnapshot) -> Vec<Block5dMutation> {
    let key = fresh(&mut snapshot.attributes.iter().map(|row| row.key.clone()).collect(), "attribute-");
    vec![semio_s_artifact_block_5d_mut_meta::add_attribute::add_attribute(BlockAttribute { key, value: String::new(), definition: None })]
}

/// 👤️ A new author row.
pub fn create_author(snapshot: &Block5dSnapshot) -> Vec<Block5dMutation> {
    let id = fresh(&mut snapshot.authors.iter().map(|row| row.id.clone()).collect(), "author-");
    vec![semio_s_artifact_block_5d_mut_meta::add_author::add_author(BlockAuthor { id: id.clone(), name: id, email: None })]
}

/// 👯️ Copies the targeted representations, kinds and grips; a copied grip turns by 15 degrees and moves aside by its diameter.
pub fn duplicate_selection(snapshot: &Block5dSnapshot, ids: &[String]) -> Created {
    let selected = selection(ids);
    let mut created = Created::default();
    let mut kinds = kind_ids(snapshot);
    for kind in snapshot.grip_kinds.iter().filter(|kind| selected.kinds.contains(&kind.id)) {
        let mut copy = kind.clone();
        copy.id = fresh(&mut kinds, "grip-kind-");
        copy.name = copy.id.clone();
        created.push_kind(copy);
    }
    let mut grips = grip_ids(snapshot);
    for grip in snapshot.grips.iter().filter(|grip| selected.grips.contains(&grip.id)) {
        let mut copy = grip.clone();
        copy.id = fresh(&mut grips, "grip-");
        copy.angle += std::f64::consts::PI / 12.0;
        copy.position[0] += if copy.radius_3d > 0.0 { 2.0 * copy.radius_3d } else { 0.5 };
        created.push_grip(copy);
    }
    let mut representations = representation_ids(snapshot);
    for row in snapshot.representations.iter().filter(|row| selected.representations.contains(&row.id)) {
        let mut copy = row.clone();
        copy.id = fresh(&mut representations, "representation-");
        created.push_representation(copy);
    }
    created
}

/// 👯️ Copies one grip, grip kind, representation or rule under a fresh id.
pub fn duplicate(snapshot: &Block5dSnapshot, entity: &str, id: &str) -> Patch {
    match entity {
        "grip" | "gripKind" => {
            let mutations = duplicate_selection(snapshot, &[format!("{entity}:{id}")]).mutations;
            if mutations.is_empty() { Err(REFUSAL_MISSING_TARGET) } else { Ok(mutations) }
        }
        "representation" => {
            let mut copy = snapshot.representations.iter().find(|row| row.id == id).ok_or(REFUSAL_MISSING_TARGET)?.clone();
            copy.id = fresh(&mut snapshot.representations.iter().map(|row| row.id.clone()).collect(), "representation-");
            Ok(vec![semio_s_artifact_block_5d_mut_representations::create_representation::create_representation(copy)])
        }
        "rule" => {
            let mut copy = snapshot.compatibility.iter().find(|row| row.id == id).ok_or(REFUSAL_MISSING_TARGET)?.clone();
            copy.id = fresh(&mut snapshot.compatibility.iter().map(|row| row.id.clone()).collect(), "rule-");
            Ok(vec![semio_s_artifact_block_5d_mut_meta::add_compatibility_rule::add_compatibility_rule(copy)])
        }
        _ => Err(REFUSAL_UNKNOWN_FIELD),
    }
}

/// 📋️ The targeted representations, grips and kinds, plus the kinds those grips use, as a document fragment.
pub fn fragment(snapshot: &Block5dSnapshot, ids: &[String]) -> Option<Block5dSnapshot> {
    let selected = selection(ids);
    let grips: Vec<_> = snapshot.grips.iter().filter(|grip| selected.grips.contains(&grip.id)).cloned().collect();
    let used: HashSet<&str> = grips.iter().map(|grip| grip.grip_kind.as_str()).collect();
    let grip_kinds: Vec<_> = snapshot.grip_kinds.iter().filter(|kind| selected.kinds.contains(&kind.id) || used.contains(kind.id.as_str())).cloned().collect();
    let representations: Vec<_> = snapshot.representations.iter().filter(|row| selected.representations.contains(&row.id)).cloned().collect();
    (!grips.is_empty() || !grip_kinds.is_empty() || !representations.is_empty()).then(|| Block5dSnapshot { grips, grip_kinds, representations, ..Block5dSnapshot::default() })
}

/// 📥️ Adds a fragment: an identical kind is reused, a taken id is renumbered and a grip on an occupied spot moves aside.
pub fn paste(snapshot: &Block5dSnapshot, fragment: &Block5dSnapshot) -> Created {
    let mut created = Created::default();
    let mut kinds = kind_ids(snapshot);
    let mut renamed = std::collections::HashMap::new();
    for kind in &fragment.grip_kinds {
        if snapshot.grip_kinds.iter().any(|existing| existing == kind) {
            continue;
        }
        let mut copy = kind.clone();
        if kinds.contains(&copy.id) {
            copy.id = fresh(&mut kinds, "grip-kind-");
            renamed.insert(kind.id.clone(), copy.id.clone());
        } else {
            kinds.insert(copy.id.clone());
        }
        created.push_kind(copy);
    }
    let mut grips = grip_ids(snapshot);
    for grip in &fragment.grips {
        let mut copy = grip.clone();
        if let Some(kind) = renamed.get(&copy.grip_kind) {
            copy.grip_kind = kind.clone();
        }
        if grips.contains(&copy.id) {
            copy.id = fresh(&mut grips, "grip-");
        } else {
            grips.insert(copy.id.clone());
        }
        if snapshot.grips.iter().any(|existing| existing.position == copy.position && existing.angle == copy.angle) {
            copy.angle += std::f64::consts::PI / 12.0;
            copy.position[0] += if copy.radius_3d > 0.0 { 2.0 * copy.radius_3d } else { 0.5 };
        }
        created.push_grip(copy);
    }
    let mut representations = representation_ids(snapshot);
    for row in &fragment.representations {
        let mut copy = row.clone();
        if representations.contains(&copy.id) {
            copy.id = fresh(&mut representations, "representation-");
        } else {
            representations.insert(copy.id.clone());
        }
        created.push_representation(copy);
    }
    created
}

/// 📤️ One emit of the created entities that also selects them.
pub fn created_emit(created: Created) -> semio_plugin::Emit<Block5dMutation, crate::config::Block5dConfigMutation> {
    let (granularity, ids) = if !created.grips.is_empty() {
        (crate::BLOCK5D_GRANULARITY_GRIP, created.grips)
    } else if !created.kinds.is_empty() {
        (crate::BLOCK5D_GRANULARITY_GRIP_KIND, created.kinds)
    } else {
        (crate::BLOCK5D_GRANULARITY_REPRESENTATION, created.representations)
    };
    let interaction_writes = if ids.is_empty() { Vec::new() } else { vec![semio_plugin::InteractionWrite::replace(crate::BLOCK5D_INTERACTION_GRIP, granularity, ids)] };
    semio_plugin::Emit { artifact_mutations: created.mutations, interaction_writes, ..Default::default() }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
