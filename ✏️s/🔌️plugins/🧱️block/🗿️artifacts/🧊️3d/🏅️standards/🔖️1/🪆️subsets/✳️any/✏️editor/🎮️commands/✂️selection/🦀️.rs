//! ✂️ The selected connection points and representations: what delete, duplicate, move, patch and the clipboard do with them.

use semio_framework_value_derive::{FromValue, ToValue};
use semio_s_artifact_block_3d_model::{Block3dSnapshot, Block3dVortexTemplate};
use semio_s_artifact_block_3d_mutations::Block3dMutation;
use semio_s_plugin_block::{BlockCamera3d, BlockRepresentation};

/// 🕹️ The interaction domain and granularities the selected ids are written in.
pub const DOMAIN: &str = "vortex";
pub const VORTEX: &str = "vortex";
pub const SURFACE: &str = "surface";
/// 📋️ The schema of a copied block selection.
pub const CLIPBOARD_SCHEMA: &str = "block.3d.selection.v1";

pub fn vortex_target(id: &str) -> String {
    format!("vortex:{id}")
}

pub fn surface_target(id: &str) -> String {
    format!("surface:{id}")
}

/// 🎯️ The connection points `ids` name, in document order: `vortex:{id}`, or the viewport's `{representation}:{id}`.
pub fn selected_vortices<'a>(snapshot: &'a Block3dSnapshot, ids: &[String]) -> Vec<&'a Block3dVortexTemplate> {
    let names: std::collections::HashSet<&str> = ids.iter().filter(|id| !id.starts_with("surface:")).filter_map(|id| id.strip_prefix("vortex:").or_else(|| id.rsplit_once(':').map(|(_, name)| name))).collect();
    snapshot.vortices.iter().filter(|vortex| names.contains(vortex.id.as_str())).collect()
}

/// 🎯️ The representations `ids` name as `surface:{id}`, in document order.
pub fn selected_representations<'a>(snapshot: &'a Block3dSnapshot, ids: &[String]) -> Vec<&'a BlockRepresentation> {
    let names: std::collections::HashSet<&str> = ids.iter().filter_map(|id| id.strip_prefix("surface:")).collect();
    snapshot.representations.iter().filter(|representation| names.contains(representation.id.as_str())).collect()
}

/// 🕹️ The write that selects exactly `targets`; none keeps the selection as it is.
pub fn select(targets: Vec<(&'static str, String)>) -> Vec<semio_plugin::InteractionWrite> {
    targets
        .into_iter()
        .map(|(granularity, id)| semio_plugin::InteractionWrite::replace(DOMAIN, granularity, [id]))
        .reduce(|mut all, next| {
            all.targets.extend(next.targets);
            all
        })
        .into_iter()
        .collect()
}

pub fn delete_mutations(snapshot: &Block3dSnapshot, ids: &[String]) -> Vec<Block3dMutation> {
    let vortices = selected_vortices(snapshot, ids).into_iter().map(|vortex| semio_s_artifact_block_3d_mut_vortices::delete_vortex::delete_vortex(vortex.id.clone()));
    let representations = selected_representations(snapshot, ids).into_iter().map(|representation| semio_s_artifact_block_3d_mut_representations::delete_representation::delete_representation(representation.id.clone()));
    vortices.chain(representations).collect()
}

fn normalized(vector: [f64; 3]) -> Option<[f64; 3]> {
    let length = vector.iter().map(|axis| axis * axis).sum::<f64>().sqrt();
    (length.is_finite() && length > 1e-9).then(|| vector.map(|axis| axis / length))
}

/// ↔️ One step across the face a connection point sits on, two radii wide.
pub fn beside(position: [f64; 3], direction: [f64; 3], radius: f64) -> [f64; 3] {
    let tangent = normalized([-direction[1], direction[0], 0.0]).unwrap_or([1.0, 0.0, 0.0]);
    [0, 1, 2].map(|axis| position[axis] + tangent[axis] * radius * 2.0)
}

/// 📍️ The first unoccupied spot stepping beside `position`, which it then occupies; a radius too small to move it ends the search.
pub fn free_spot(occupied: &mut std::collections::HashSet<[u64; 3]>, mut position: [f64; 3], direction: [f64; 3], radius: f64) -> [f64; 3] {
    let key = |spot: [f64; 3]| spot.map(|axis| (axis + 0.0).to_bits());
    for _ in 0..occupied.len() {
        if !occupied.contains(&key(position)) {
            break;
        }
        let next = beside(position, direction, radius);
        if next == position || next.iter().any(|axis| !axis.is_finite()) {
            break;
        }
        position = next;
    }
    occupied.insert(key(position));
    position
}

/// 🔑️ The positions already taken, as exact bit patterns.
pub fn occupied_spots(vortices: &[Block3dVortexTemplate]) -> std::collections::HashSet<[u64; 3]> {
    vortices.iter().map(|vortex| vortex.position.map(|axis| (axis + 0.0).to_bits())).collect()
}

fn free_id(taken: &mut Vec<String>, prefix: &str) -> String {
    let id = semio_s_artifact_block_3d_schema::next_id(taken.iter().map(String::as_str), prefix);
    taken.push(id.clone());
    id
}

/// 📥️ The connection points and representations as new rows with free ids, and the targets to select.
pub fn insert(snapshot: &Block3dSnapshot, vortices: &[Block3dVortexTemplate], representations: &[BlockRepresentation]) -> (Vec<Block3dMutation>, Vec<(&'static str, String)>) {
    let kinds = semio_s_artifact_block_3d_model::vortex_kinds_of(snapshot);
    let mut vortex_ids: Vec<String> = snapshot.vortices.iter().map(|vortex| vortex.id.clone()).collect();
    let mut representation_ids: Vec<String> = snapshot.representations.iter().map(|representation| representation.id.clone()).collect();
    let mut occupied = occupied_spots(&snapshot.vortices);
    let mut mutations = Vec::new();
    let mut targets = Vec::new();
    for vortex in vortices {
        let mut copy = vortex.clone();
        if !kinds.iter().any(|kind| kind.id == copy.vortex_kind) {
            let Some(kind) = kinds.first() else { continue };
            copy.vortex_kind = kind.id.clone();
        }
        copy.position = free_spot(&mut occupied, copy.position, copy.direction, copy.radius);
        copy.id = free_id(&mut vortex_ids, "vortex-");
        targets.push((VORTEX, vortex_target(&copy.id)));
        mutations.push(semio_s_artifact_block_3d_mut_vortices::create_vortex::create_vortex(copy));
    }
    for representation in representations {
        let mut copy = representation.clone();
        copy.id = free_id(&mut representation_ids, "representation-");
        targets.push((SURFACE, surface_target(&copy.id)));
        mutations.push(semio_s_artifact_block_3d_mut_representations::create_representation::create_representation(copy));
    }
    (mutations, targets)
}

pub fn duplicate(snapshot: &Block3dSnapshot, ids: &[String]) -> (Vec<Block3dMutation>, Vec<(&'static str, String)>) {
    let vortices: Vec<_> = selected_vortices(snapshot, ids).into_iter().cloned().collect();
    let representations: Vec<_> = selected_representations(snapshot, ids).into_iter().cloned().collect();
    insert(snapshot, &vortices, &representations)
}

pub fn translate_mutations(snapshot: &Block3dSnapshot, ids: &[String], delta: [f64; 3]) -> Vec<Block3dMutation> {
    if delta.iter().any(|axis| !axis.is_finite()) || delta == [0.0; 3] {
        return Vec::new();
    }
    selected_vortices(snapshot, ids)
        .into_iter()
        .map(|vortex| semio_s_artifact_block_3d_mut_vortices::move_vortex::move_vortex(vortex.id.clone(), [0, 1, 2].map(|axis| vortex.position[axis] + delta[axis]), vortex.direction))
        .collect()
}

/// 📍️ The mean position of the selected connection points.
pub fn centroid(vortices: &[&Block3dVortexTemplate]) -> Option<[f64; 3]> {
    let count = vortices.len() as f64;
    (count > 0.0).then(|| [0, 1, 2].map(|axis| vortices.iter().map(|vortex| vortex.position[axis]).sum::<f64>() / count))
}

fn turned(vector: [f64; 3], axis: [f64; 3], angle: f64) -> [f64; 3] {
    let (sine, cosine) = angle.sin_cos();
    let cross = [axis[1] * vector[2] - axis[2] * vector[1], axis[2] * vector[0] - axis[0] * vector[2], axis[0] * vector[1] - axis[1] * vector[0]];
    let along = (0..3).map(|at| axis[at] * vector[at]).sum::<f64>() * (1.0 - cosine);
    [0, 1, 2].map(|at| vector[at] * cosine + cross[at] * sine + axis[at] * along)
}

/// 🔄️ Turns the selected connection points and their directions about their centroid.
pub fn rotate_mutations(snapshot: &Block3dSnapshot, ids: &[String], axis: [f64; 3], angle: f64) -> Vec<Block3dMutation> {
    let vortices = selected_vortices(snapshot, ids);
    let (Some(axis), Some(centre)) = (normalized(axis), centroid(&vortices)) else { return Vec::new() };
    if !angle.is_finite() || angle == 0.0 {
        return Vec::new();
    }
    vortices
        .into_iter()
        .map(|vortex| {
            let arm = turned([0, 1, 2].map(|at| vortex.position[at] - centre[at]), axis, angle);
            semio_s_artifact_block_3d_mut_vortices::move_vortex::move_vortex(vortex.id.clone(), [0, 1, 2].map(|at| centre[at] + arm[at]), turned(vortex.direction, axis, angle))
        })
        .collect()
}

/// 🧲️ Puts the one connection point `id` names at `position`, facing along `normal`; a normal without length keeps the direction.
pub fn drop_mutations(snapshot: &Block3dSnapshot, id: &str, position: [f64; 3], normal: [f64; 3]) -> Vec<Block3dMutation> {
    if position.iter().any(|axis| !axis.is_finite()) {
        return Vec::new();
    }
    selected_vortices(snapshot, &[id.to_string()])
        .into_iter()
        .filter_map(|vortex| {
            let direction = normalized(normal).unwrap_or(vortex.direction);
            (position != vortex.position || direction != vortex.direction).then(|| semio_s_artifact_block_3d_mut_vortices::move_vortex::move_vortex(vortex.id.clone(), position, direction))
        })
        .collect()
}

/// 📷️ The pose the world window shows: the window's own, else the block's, else (a pose looking from its own target) an isometric one.
pub fn viewing_camera(snapshot: &Block3dSnapshot, own: Option<&BlockCamera3d>) -> BlockCamera3d {
    let mut camera = own.unwrap_or(&snapshot.camera3d).clone();
    if camera.position == camera.target {
        camera.position = [0, 1, 2].map(|axis| camera.target[axis] + [4.0, -4.0, 3.0][axis]);
    }
    camera
}

/// 🎯️ `current` moved to frame the selected connection points from the same direction; `None` when none is selected.
pub fn focus_camera(snapshot: &Block3dSnapshot, ids: &[String], current: &BlockCamera3d) -> Option<BlockCamera3d> {
    let vortices = selected_vortices(snapshot, ids);
    let target = centroid(&vortices)?;
    let extent = vortices.iter().map(|vortex| (0..3).map(|axis| (vortex.position[axis] - target[axis]).powi(2)).sum::<f64>().sqrt() + vortex.radius).fold(0.0, f64::max);
    let direction = normalized([0, 1, 2].map(|axis| current.position[axis] - current.target[axis]))?;
    let distance = extent * 3.0 + 0.5;
    Some(BlockCamera3d { position: [0, 1, 2].map(|axis| target[axis] + direction[axis] * distance), target, zoom: current.zoom })
}

/// 🧭️ `current` looking at its target from a named side of the Z-up world; top and bottom lean a hair so the up axis stays defined.
pub fn standard_camera(current: &BlockCamera3d, view: &str) -> Option<BlockCamera3d> {
    let from = match view {
        "top" => [0.0, -0.001, 1.0],
        "bottom" => [0.0, -0.001, -1.0],
        "front" => [0.0, -1.0, 0.0],
        "back" => [0.0, 1.0, 0.0],
        "left" => [-1.0, 0.0, 0.0],
        "right" => [1.0, 0.0, 0.0],
        "isometric" => [4.0, -4.0, 3.0],
        _ => return None,
    };
    let from = normalized(from)?;
    let distance = (0..3).map(|axis| (current.position[axis] - current.target[axis]).powi(2)).sum::<f64>().sqrt();
    Some(BlockCamera3d { position: [0, 1, 2].map(|axis| current.target[axis] + from[axis] * distance), target: current.target, zoom: current.zoom })
}

/// 🚫️ Whether `value` can be the new content of the selected connection points' `field`; other fields take any text.
pub fn patch_value_is_readable(field: &str, value: &str) -> bool {
    match field {
        "radius" => number(value).is_some_and(|radius| radius > 0.0),
        "x" | "y" | "z" | "directionX" | "directionY" | "directionZ" => number(value).is_some(),
        _ => true,
    }
}

fn number(value: &str) -> Option<f64> {
    value.trim().replace(',', ".").parse::<f64>().ok().filter(|number| number.is_finite())
}

/// 🎨️ Sets one field of every kind the selected connection points use.
fn patch_kind_mutations(snapshot: &Block3dSnapshot, ids: &[String], field: &str, value: &str) -> Vec<Block3dMutation> {
    use semio_s_artifact_block_3d_mut_vortex_kinds::{change_vortex_kind_color::change_vortex_kind_color, change_vortex_kind_default_cable_kind::change_vortex_kind_default_cable_kind, change_vortex_kind_label::change_vortex_kind_label, rename_vortex_kind::rename_vortex_kind};
    let used: std::collections::HashSet<&str> = selected_vortices(snapshot, ids).into_iter().map(|vortex| vortex.vortex_kind.as_str()).collect();
    semio_s_artifact_block_3d_model::vortex_kinds_of(snapshot)
        .into_iter()
        .filter(|kind| used.contains(kind.id.as_str()) && !value.is_empty())
        .filter_map(|kind| match field {
            "kindName" => (kind.name != value).then(|| rename_vortex_kind(kind.id, value.to_string())),
            "kindLabel" => (kind.label != value).then(|| change_vortex_kind_label(kind.id, value.to_string())),
            "kindColor" => (kind.color != value).then(|| change_vortex_kind_color(kind.id, value.to_string())),
            "kindCableKind" => (kind.default_cable_kind != value).then(|| change_vortex_kind_default_cable_kind(kind.id, value.to_string())),
            _ => None,
        })
        .collect()
}

/// 🩺️ Sets `field` on every selected connection point; a value the field cannot take changes nothing.
pub fn patch_mutations(snapshot: &Block3dSnapshot, ids: &[String], field: &str, value: &str) -> Vec<Block3dMutation> {
    if field.starts_with("kind") {
        return patch_kind_mutations(snapshot, ids, field, value);
    }
    use semio_s_artifact_block_3d_mut_vortices::{change_vortex_label::change_vortex_label, change_vortex_vortex_kind::change_vortex_vortex_kind, move_vortex::move_vortex, resize_vortex::resize_vortex};
    let kinds = semio_s_artifact_block_3d_model::vortex_kinds_of(snapshot);
    let axis = |name: &str| ["x", "y", "z"].iter().position(|candidate| *candidate == name);
    selected_vortices(snapshot, ids)
        .into_iter()
        .filter_map(|vortex| {
            let id = vortex.id.clone();
            match field {
                "vortexKind" => (vortex.vortex_kind != value && kinds.iter().any(|kind| kind.id == value)).then(|| change_vortex_vortex_kind(id, value.to_string())),
                "label" => {
                    let label = (!value.is_empty()).then(|| value.to_string());
                    (vortex.label != label).then(|| change_vortex_label(id, label))
                }
                "radius" => number(value).filter(|radius| *radius > 0.0 && *radius != vortex.radius).map(|radius| resize_vortex(id, radius)),
                "flip" => Some(move_vortex(id, vortex.position, vortex.direction.map(|axis| -axis))),
                "x" | "y" | "z" => {
                    let mut position = vortex.position;
                    position[axis(field)?] = number(value)?;
                    (position != vortex.position).then(|| move_vortex(id, position, vortex.direction))
                }
                "directionX" | "directionY" | "directionZ" => {
                    let mut direction = vortex.direction;
                    direction[axis(&field["direction".len()..].to_ascii_lowercase())?] = number(value)?;
                    let direction = normalized(direction)?;
                    (direction != vortex.direction).then(|| move_vortex(id, vortex.position, direction))
                }
                _ => None,
            }
        })
        .collect()
}

#[derive(Clone, Debug, PartialEq, ToValue, FromValue)]
struct Fragment {
    vortices: Vec<Block3dVortexTemplate>,
    representations: Vec<BlockRepresentation>,
}

/// 📋️ The selection as clipboard text; `None` when nothing is selected.
pub fn fragment_text(snapshot: &Block3dSnapshot, ids: &[String]) -> Option<String> {
    let fragment = Fragment {
        vortices: selected_vortices(snapshot, ids).into_iter().cloned().collect(),
        representations: selected_representations(snapshot, ids).into_iter().cloned().collect(),
    };
    (!fragment.vortices.is_empty() || !fragment.representations.is_empty()).then(|| semio_framework_pack_json::to_json_string(&fragment))
}

/// 📋️ The rows clipboard text holds, inserted as new ones; `None` when the text is not a block selection.
pub fn paste(snapshot: &Block3dSnapshot, text: &str) -> Option<(Vec<Block3dMutation>, Vec<(&'static str, String)>)> {
    let fragment: Fragment = semio_framework_pack_json::from_json_str(text, semio_framework_pack_json::JsonMemberPolicy::Reject).ok()?;
    Some(insert(snapshot, &fragment.vortices, &fragment.representations))
}

#[cfg(test)]
mod tests {
    use super::*;
    use protocol::ColdMutation as _;

    #[test]
    fn operations_match_the_selection_fixture() {
        use semio_framework_pack_json::{parse, JsonMemberPolicy, Value};
        let fixture = parse(include_str!("🧪️tests/🔣️selection.json"), JsonMemberPolicy::Reject).unwrap();
        let text = |value: &Value, key: &str| value.get(key).and_then(Value::as_str).unwrap_or_default().to_string();
        let numbers = |value: &Value, key: &str| value.get(key).and_then(Value::as_array).unwrap().iter().map(|number| number.as_f64().unwrap()).collect::<Vec<_>>();
        let mut snapshot = Block3dSnapshot::default();
        snapshot.vortices = semio_framework_pack_json::from_json_str(&fixture.get("vortices").unwrap().to_string(), JsonMemberPolicy::Reject).unwrap();
        semio_s_artifact_block_3d_model::set_vortex_kinds(&mut snapshot, &[semio_s_artifact_block_3d_model::Block3dVortexKind { id: "a".into(), name: "a".into(), label: "A".into(), color: "#000000".into(), default_cable_kind: "cable.link".into() }]);
        let original = snapshot.vortices.clone();
        for case in fixture.get("cases").and_then(Value::as_array).unwrap() {
            snapshot.vortices = case.get("vortices").map_or_else(|| original.clone(), |rows| semio_framework_pack_json::from_json_str(&rows.to_string(), JsonMemberPolicy::Reject).unwrap());
            let name = text(case, "name");
            let ids: Vec<String> = case.get("ids").and_then(Value::as_array).unwrap().iter().map(|id| id.as_str().unwrap().to_string()).collect();
            let mutations = match text(case, "operation").as_str() {
                "translate" => {
                    let delta = numbers(case, "delta");
                    translate_mutations(&snapshot, &ids, [delta[0], delta[1], delta[2]])
                }
                "delete" => delete_mutations(&snapshot, &ids),
                "patch" => patch_mutations(&snapshot, &ids, &text(case, "field"), &text(case, "value")),
                _ => duplicate(&snapshot, &ids).0,
            };
            let result = mutations.iter().fold(snapshot.clone(), |base, mutation| protocol::apply_diff_cold(mutation.diff(&base).diff(), &base).unwrap());
            let expected = case.get("expected").and_then(Value::as_array).unwrap();
            assert_eq!(result.vortices.len(), expected.len(), "{name}");
            for (vortex, row) in result.vortices.iter().zip(expected) {
                assert_eq!(vortex.id, text(row, "id"), "{name}");
                let actual = [vortex.position.as_slice(), vortex.direction.as_slice(), &[vortex.radius]].concat();
                let wanted = [numbers(row, "position"), numbers(row, "direction"), vec![row.get("radius").and_then(Value::as_f64).unwrap()]].concat();
                assert!(actual.iter().zip(&wanted).all(|(left, right)| (left - right).abs() < 1e-12), "{name}: {actual:?} != {wanted:?}");
            }
        }
    }

    #[test]
    fn copied_text_pastes_as_new_rows() {
        let mut snapshot = Block3dSnapshot::default();
        snapshot.representations.push(BlockRepresentation { id: "r0".into(), name: "one".into(), mesh_url: None, tags: Vec::new(), lod: None, description: String::new(), attributes: Vec::new() });
        let text = fragment_text(&snapshot, &["surface:r0".into()]).unwrap();
        let (mutations, targets) = paste(&snapshot, &text).unwrap();
        assert_eq!(mutations.len(), 1);
        assert_eq!(targets, vec![(SURFACE, "surface:representation-1".to_string())]);
        assert!(paste(&snapshot, "{}").is_none());
        assert!(fragment_text(&snapshot, &[]).is_none());
    }
}
