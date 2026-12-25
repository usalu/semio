//! 🔷️ every solid's surface mesh, and one pickable instance per document entity — nodes and members
//! 🎬️ Fem3d — the `World3d` scene the editor's windows and the viewer draw: the `"box"`/`"cone"` primitives plus
//! as boxes, solids as their meshed surface, supports as cones under their node, loads as arrows —
//! every instance keyed by the RAW entity id it stands for and tagged with its `fem3d` granularity,
//! so a `World3dHost` raycast hit IS the framework `interactionSelect` the artifact tree and the
//! inspector already speak. Every builder takes the same optional displacement field the results
//! views deform with, so a load arrow rides its node into the deformed shape. Lives beside the
//! editor and the viewer (not inside either) because both surfaces draw it and a viewer may not
//! import through its sibling editor.

use semio_s_artifact_fem_3d_engine::fem3d_engine::mesh_preview;
use semio_s_fem_model::Dof;
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::element_id;
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::load_id;
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::FemAxis;
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::FemElement;
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::FemLoad;
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::FemSolid;
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::snapshot::Fem3dSnapshot;
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::structure::FemDof;
use semio_framework_pack_json::Value;
use std::collections::HashMap;

//#region 🔖️Granularities
/// 🕹️ The `fem3d` interaction domain's granularity ids — one per document entity kind; declared
/// here because every scene instance names the one it stands for.
pub const FEM3D_INTERACTION_DOMAIN: &str = "fem3d";
pub const FEM3D_GRANULARITY_NODE: &str = "node";
pub const FEM3D_GRANULARITY_ELEMENT: &str = "element";
pub const FEM3D_GRANULARITY_SOLID: &str = "solid";
pub const FEM3D_GRANULARITY_SUPPORT: &str = "support";
pub const FEM3D_GRANULARITY_LOAD: &str = "load";
pub const FEM3D_GRANULARITY_MATERIAL: &str = "material";
pub const FEM3D_GRANULARITY_SECTION: &str = "section";
pub const FEM3D_GRANULARITY_LOAD_CASE: &str = "loadCase";
pub const FEM3D_GRANULARITY_COMBINATION: &str = "combination";

/// 🪪️ The canonical interaction address of an entity in its semantic namespace.
pub fn fem3d_entity_target(kind: &str, id: &str) -> Result<String, protocol::wire::ScopedIdentityError> {
    protocol::wire::encode_scoped_identity(&[kind, id])
}

/// 🏋️ A load's interaction address includes the case owning its semantic ID.
pub fn fem3d_load_target(case_id: &str, load_id: &str) -> Result<String, protocol::wire::ScopedIdentityError> {
    protocol::wire::encode_scoped_identity(&[FEM3D_GRANULARITY_LOAD, case_id, load_id])
}
//#endregion 🔖️Granularities

//#region 🔖️Geometry
/// 📍️ A node's world position.
pub fn fem3d_node_point(doc: &Fem3dSnapshot, id: &str) -> Option<[f64; 3]> {
    doc.nodes.iter().find(|node| node.id.as_str() == id).map(|node| [node.x, node.y, node.z])
}

/// 🔩️ A member's two node ids.
pub fn fem3d_element_endpoints(element: &FemElement) -> (&str, &str) {
    match element {
        FemElement::Bar { start, end, .. } | FemElement::Frame { start, end, .. } => (start.as_str(), end.as_str()),
    }
}

/// 🧊️ A solid's world centroid — the mean of its outline vertices lifted to mid-extrusion, which is
/// where its gumball pivot sits and where `focusEntity` looks.
pub fn fem3d_solid_centroid(solid: &FemSolid) -> Option<[f64; 3]> {
    if solid.outline.is_empty() {
        return None;
    }
    let sum = solid.outline.iter().fold([0.0, 0.0], |sum, point| [sum[0] + point[0], sum[1] + point[1]]);
    let count = solid.outline.len() as f64;
    Some(solid.axis.to_world(sum[0] / count, sum[1] / count, solid.base_z + solid.height * 0.5))
}

/// 🧊️ The world point on a solid's upward-facing surface a surface load glyph anchors to: the
/// footprint centroid lifted to the solid's top along the world `+Z` — the extrusion end for a
/// `Z` solid, the upper extent of the footprint plane otherwise.
pub fn fem3d_solid_top_point(solid: &FemSolid) -> Option<[f64; 3]> {
    let centroid = fem3d_solid_centroid(solid)?;
    let top = match solid.axis {
        FemAxis::Z => solid.base_z + solid.height,
        _ => solid.outline.iter().map(|point| point[1]).fold(f64::NEG_INFINITY, f64::max),
    };
    Some([centroid[0], centroid[1], top])
}

/// 🔲️ The world centre of one face of a solid: `0` the base, `1` the top, `2 + i` the side wall over footprint edge `i` (outline, then holes).
pub fn fem3d_solid_face_point(solid: &FemSolid, face: usize) -> Option<[f64; 3]> {
    let [x, y, offset] = match face {
        0 | 1 => {
            let count = solid.outline.len() as f64;
            let sum = solid.outline.iter().fold([0.0, 0.0], |sum, point| [sum[0] + point[0], sum[1] + point[1]]);
            [sum[0] / count, sum[1] / count, solid.base_z + solid.height * face as f64]
        }
        _ => {
            let (a, b) = std::iter::once(&solid.outline).chain(solid.holes.iter()).flat_map(|ring| ring.iter().zip(ring.iter().cycle().skip(1))).nth(face - 2)?;
            [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5, solid.base_z + solid.height * 0.5]
        }
    };
    (!solid.outline.is_empty()).then(|| solid.axis.to_world(x, y, offset))
}
//#endregion 🔖️Geometry

//#region 🔖️Quaternions
/// 🧭️ Hamilton quaternion product `a * b`, both `[x,y,z,w]` — applying `b`'s rotation first, then `a`'s.
pub fn quat_mul(a: [f64; 4], b: [f64; 4]) -> [f64; 4] {
    let (ax, ay, az, aw) = (a[0], a[1], a[2], a[3]);
    let (bx, by, bz, bw) = (b[0], b[1], b[2], b[3]);
    [aw * bx + ax * bw + ay * bz - az * by, aw * by - ax * bz + ay * bw + az * bx, aw * bz + ax * by - ay * bx + az * bw, aw * bw - ax * bx - ay * by - az * bz]
}

/// 🧭️ Rotation of `roll` radians about the LOCAL +Z axis — applied before `quat_z_to` reorients +Z to
/// the member direction, so this spins the box prism about its own long axis (matches `Frame3`'s roll).
pub fn quat_roll_z(roll: f64) -> [f64; 4] {
    let h = roll / 2.0;
    [0.0, 0.0, h.sin(), h.cos()]
}

/// 🧭️ Shortest-arc rotation taking local `+Z` (the `"box"` mesh's long axis) onto unit direction `dir`
/// — the standard "rotate A onto B" quaternion (`axis = cross(from,to)`, `angle = acos(dot(from,to))`),
/// specialized for `from = (0,0,1)` so `cross` reduces to `(-dir.y, dir.x, 0)`. Handles the antiparallel
/// case (`dir ≈ (0,0,-1)`) with a fixed 180° flip about the X axis, since `cross` degenerates to zero there.
pub fn quat_z_to(dir: [f64; 3]) -> [f64; 4] {
    let dot = dir[2].clamp(-1.0, 1.0);
    if dot > 0.999_999 {
        return [0.0, 0.0, 0.0, 1.0];
    }
    if dot < -0.999_999 {
        return [1.0, 0.0, 0.0, 0.0];
    }
    let axis = [-dir[1], dir[0], 0.0];
    let axis_len = (axis[0] * axis[0] + axis[1] * axis[1]).sqrt();
    let axis_n = [axis[0] / axis_len, axis[1] / axis_len, 0.0];
    let half = dot.acos() / 2.0;
    let s = half.sin();
    [axis_n[0] * s, axis_n[1] * s, axis_n[2] * s, half.cos()]
}

/// 🧭️ Shortest-arc rotation taking local `+Y` (the `"cone"` mesh's axis, base at the origin and apex
/// at `+1`) onto unit direction `dir` — `quat_z_to`'s twin for the one built-in kind that is Y-up.
pub fn quat_y_to(dir: [f64; 3]) -> [f64; 4] {
    let dot = dir[1].clamp(-1.0, 1.0);
    if dot > 0.999_999 {
        return [0.0, 0.0, 0.0, 1.0];
    }
    if dot < -0.999_999 {
        return [0.0, 0.0, 1.0, 0.0];
    }
    let axis = [dir[2], 0.0, -dir[0]];
    let axis_len = (axis[0] * axis[0] + axis[2] * axis[2]).sqrt();
    let axis_n = [axis[0] / axis_len, 0.0, axis[2] / axis_len];
    let half = dot.acos() / 2.0;
    let s = half.sin();
    [axis_n[0] * s, axis_n[1] * s, axis_n[2] * s, half.cos()]
}
//#endregion 🔖️Quaternions

//#region 🔖️Sizes
/// 🧊️ Half-extent-ish scale of the small box instance drawn at each node.
pub const NODE_SIZE_3D: f64 = 0.05;
/// 🧊️ Cross-section (x/y) thickness of the oriented box prism drawn for each `Bar`/`Frame` member —
/// a fixed visual thickness, not the member's actual section dimensions.
pub const MEMBER_THICKNESS_3D: f64 = 0.05;
/// 🛡️ A support cone's height and base diameter.
pub const SUPPORT_SIZE_3D: f64 = 0.24;
/// 🏋️ A load arrow's overall length, head length and shaft thickness.
pub const LOAD_ARROW_LENGTH_3D: f64 = 0.6;
pub const LOAD_ARROW_HEAD_3D: f64 = 0.18;
pub const LOAD_ARROW_SHAFT_3D: f64 = 0.03;
/// 🏋️ How many arrows a member load is drawn with along its member.
pub const MEMBER_LOAD_ARROWS_3D: usize = 3;
//#endregion 🔖️Sizes

//#region 🔖️Instances
/// 🧊️ Node-position resolver shared by every 3D instance/mesh builder: `displacements` (node id -> 6-DOF
/// values), when present, offsets a node's position by its solved displacement scaled by `deform_scale`.
pub fn fem3d_deformed_position(pos: [f64; 3], node_id: &str, displacements: Option<&HashMap<String, [f64; 6]>>, deform_scale: f64) -> [f64; 3] {
    let mut p = pos;
    if let Some(map) = displacements {
        if let Some(d) = map.get(node_id) {
            p[0] += d[Dof::Tx.index()] * deform_scale;
            p[1] += d[Dof::Ty.index()] * deform_scale;
            p[2] += d[Dof::Tz.index()] * deform_scale;
        }
    }
    p
}

fn instance(id: &str, granularity: &str, mesh_id: &str, position: [f64; 3], rotation: [f64; 4], scale: [f64; 3], label: &str) -> Result<Value, protocol::wire::ScopedIdentityError> {
    let identity = fem3d_entity_target(granularity, id)?;
    Ok(semio_framework_pack_json::json!({
        "id": identity,
        "interactionGranularityId": granularity,
        "meshId": mesh_id,
        "position": position,
        "rotation": rotation,
        "scale": scale,
        "label": label,
    }))
}

/// 🏹️ One arrow glyph pointing along unit `direction` and ENDING at `tip`: a cone head whose apex is
/// the tip and a box shaft behind it. Both instances redirect their hit onto `interaction_id`.
fn arrow_instances(id_prefix: &str, interaction_id: &str, tip: [f64; 3], direction: [f64; 3], length: f64, label: &str, out: &mut Vec<Value>) -> Result<(), protocol::wire::ScopedIdentityError> {
    let head_base = [tip[0] - direction[0] * LOAD_ARROW_HEAD_3D, tip[1] - direction[1] * LOAD_ARROW_HEAD_3D, tip[2] - direction[2] * LOAD_ARROW_HEAD_3D];
    let shaft_length = (length - LOAD_ARROW_HEAD_3D).max(LOAD_ARROW_HEAD_3D);
    let shaft_centre = [head_base[0] - direction[0] * shaft_length * 0.5, head_base[1] - direction[1] * shaft_length * 0.5, head_base[2] - direction[2] * shaft_length * 0.5];
    let mut head = instance(&format!("{id_prefix}:head"), FEM3D_GRANULARITY_LOAD, "cone", head_base, quat_y_to(direction), [LOAD_ARROW_HEAD_3D * 0.6, LOAD_ARROW_HEAD_3D, LOAD_ARROW_HEAD_3D * 0.6], label)?;
    let mut shaft = instance(&format!("{id_prefix}:shaft"), FEM3D_GRANULARITY_LOAD, "box", shaft_centre, quat_z_to(direction), [LOAD_ARROW_SHAFT_3D, LOAD_ARROW_SHAFT_3D, shaft_length], label)?;
    for glyph in [&mut head, &mut shaft] {
        if let Some(object) = glyph.as_object_mut() {
            object.insert("interactionId", semio_framework_pack_json::json!(interaction_id));
        }
    }
    out.push(head);
    out.push(shaft);
    Ok(())
}

/// 🧭️ The unit vector of a force, `-Z` for a vanishing one so its glyph stays pickable.
fn unit_or_down(force: [f64; 3]) -> [f64; 3] {
    let magnitude = force.iter().map(|part| part * part).sum::<f64>().sqrt();
    if magnitude > 1e-12 { force.map(|part| part / magnitude) } else { [0.0, 0.0, -1.0] }
}

/// 🧭️ The unit world direction a signed load along `dof` points in, or `None` for a moment.
fn dof_direction(dof: FemDof, value: f64) -> Option<[f64; 3]> {
    let sign = if value < 0.0 { -1.0 } else { 1.0 };
    match dof {
        FemDof::Tx => Some([sign, 0.0, 0.0]),
        FemDof::Ty => Some([0.0, sign, 0.0]),
        FemDof::Tz => Some([0.0, 0.0, sign]),
        FemDof::Rx | FemDof::Ry | FemDof::Rz => None,
    }
}

/// 🧊️ One small box instance per node, plus one ORIENTED box prism per `Bar`/`Frame` member — position
/// at the (possibly deformed) midpoint, `scale=[t,t,length]` so the mesh's own long (local Z) axis
/// stretches along the member, `rotation` a quaternion aligning that axis to the member's direction
/// (composed with a `Frame`'s own `roll` about its own axis; `Bar`s have no roll).
pub fn fem3d_structural_instances(doc: &Fem3dSnapshot, displacements: Option<&HashMap<String, [f64; 6]>>, deform_scale: f64) -> Result<Vec<Value>, protocol::wire::ScopedIdentityError> {
    let node_pos = |node: &semio_s_fem_node::volumetric::FemNode| fem3d_deformed_position([node.x, node.y, node.z], &node.id, displacements, deform_scale);
    let mut instances: Vec<Value> = Vec::new();
    for node in doc.nodes.iter() {
        instances.push(instance(&node.id, FEM3D_GRANULARITY_NODE, "box", node_pos(node), [0.0, 0.0, 0.0, 1.0], [NODE_SIZE_3D, NODE_SIZE_3D, NODE_SIZE_3D], &node.id)?);
    }
    for element in &doc.elements {
        let (start, end) = fem3d_element_endpoints(element);
        let (Some(n1), Some(n2)) = (doc.nodes.iter().find(|n| n.id.as_str() == start), doc.nodes.iter().find(|n| n.id.as_str() == end)) else { continue };
        let p1 = node_pos(n1);
        let p2 = node_pos(n2);
        let d = [p2[0] - p1[0], p2[1] - p1[1], p2[2] - p1[2]];
        let length = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt().max(1e-9);
        let dir = [d[0] / length, d[1] / length, d[2] / length];
        let roll = match element {
            FemElement::Frame { roll, .. } => *roll,
            FemElement::Bar { .. } => 0.0,
        };
        let rotation = quat_mul(quat_z_to(dir), quat_roll_z(roll));
        let mid = [(p1[0] + p2[0]) / 2.0, (p1[1] + p2[1]) / 2.0, (p1[2] + p2[2]) / 2.0];
        let id = element_id(element);
        instances.push(instance(id, FEM3D_GRANULARITY_ELEMENT, "box", mid, rotation, [MEMBER_THICKNESS_3D, MEMBER_THICKNESS_3D, length], id)?);
    }
    Ok(instances)
}

/// 🛡️ One cone per support, apex at the supported node and base hanging below it.
pub fn fem3d_support_instances(doc: &Fem3dSnapshot, displacements: Option<&HashMap<String, [f64; 6]>>, deform_scale: f64) -> Result<Vec<Value>, protocol::wire::ScopedIdentityError> {
    let mut instances = Vec::new();
    for support in &doc.supports {
        let anchor = if support.face.is_none() {
            doc.nodes.iter().find(|node| node.id.as_str() == support.node_id.as_str()).map(|node| [node.x, node.y, node.z])
        } else {
            doc.solids.iter().find(|solid| solid.id == support.face.solid_id).and_then(|solid| fem3d_solid_face_point(solid, support.face.index))
        };
        let Some(anchor) = anchor else { continue };
        let apex = fem3d_deformed_position(anchor, &support.node_id, displacements, deform_scale);
        let base = [apex[0], apex[1], apex[2] - SUPPORT_SIZE_3D];
        instances.push(instance(&support.id, FEM3D_GRANULARITY_SUPPORT, "cone", base, quat_y_to([0.0, 0.0, 1.0]), [SUPPORT_SIZE_3D, SUPPORT_SIZE_3D, SUPPORT_SIZE_3D], &support.id)?);
    }
    Ok(instances)
}

/// 🏋️ Arrow glyphs for every load of every case: a nodal force as one arrow ending at its node
/// (a moment as a short arrow about its axis), a member load as [`MEMBER_LOAD_ARROWS_3D`] arrows
/// along the member, a surface pressure as one arrow ending on the solid's top.
pub fn fem3d_load_instances(doc: &Fem3dSnapshot, displacements: Option<&HashMap<String, [f64; 6]>>, deform_scale: f64) -> Result<Vec<Value>, protocol::wire::ScopedIdentityError> {
    let mut instances = Vec::new();
    let position = |id: &str| fem3d_node_point(doc, id).map(|point| fem3d_deformed_position(point, id, displacements, deform_scale));
    for case in &doc.load_cases {
        for load in &case.loads {
            let id = load_id(load);
            let identity = fem3d_load_target(&case.id, id)?;
            match load {
                FemLoad::Nodal { node_id, dof, value, .. } => {
                    let Some(tip) = position(node_id) else { continue };
                    let direction = dof_direction(*dof, *value).unwrap_or([0.0, 0.0, 1.0]);
                    arrow_instances(&identity, &identity, tip, direction, LOAD_ARROW_LENGTH_3D, id, &mut instances)?;
                }
                FemLoad::MemberUdl { element_id: target, wx, wy, wz, .. } => {
                    let Some(element) = doc.elements.iter().find(|element| element_id(element) == target) else { continue };
                    let (start, end) = fem3d_element_endpoints(element);
                    let (Some(a), Some(b)) = (position(start), position(end)) else { continue };
                    let magnitude = (wx * wx + wy * wy + wz * wz).sqrt();
                    let direction = if magnitude > 1e-12 { [wx / magnitude, wy / magnitude, wz / magnitude] } else { [0.0, 0.0, -1.0] };
                    for index in 0..MEMBER_LOAD_ARROWS_3D {
                        let t = (index as f64 + 0.5) / MEMBER_LOAD_ARROWS_3D as f64;
                        let tip = [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t];
                        arrow_instances(&format!("{identity}#{index}"), &identity, tip, direction, LOAD_ARROW_LENGTH_3D * 0.7, id, &mut instances)?;
                    }
                }
                FemLoad::Face { solid_id, face, fx, fy, fz, .. } => {
                    let Some(tip) = doc.solids.iter().find(|solid| &solid.id == solid_id).and_then(|solid| fem3d_solid_face_point(solid, *face)) else { continue };
                    arrow_instances(&identity, &identity, tip, unit_or_down([*fx, *fy, *fz]), LOAD_ARROW_LENGTH_3D, id, &mut instances)?;
                }
                FemLoad::Point { x, y, z, fx, fy, fz, .. } => {
                    arrow_instances(&identity, &identity, [*x, *y, *z], unit_or_down([*fx, *fy, *fz]), LOAD_ARROW_LENGTH_3D, id, &mut instances)?;
                }
                FemLoad::Thermal { solid_id, delta_t, .. } => {
                    let Some(tip) = doc.solids.iter().find(|solid| &solid.id == solid_id).and_then(fem3d_solid_top_point) else { continue };
                    arrow_instances(&identity, &identity, tip, [0.0, 0.0, if *delta_t < 0.0 { -1.0 } else { 1.0 }], LOAD_ARROW_LENGTH_3D * 0.7, id, &mut instances)?;
                }
                FemLoad::MemberThermal { element_id: target, delta_t, .. } => {
                    let Some(element) = doc.elements.iter().find(|element| element_id(element) == target) else { continue };
                    let (start, end) = fem3d_element_endpoints(element);
                    let (Some(a), Some(b)) = (position(start), position(end)) else { continue };
                    let tip = [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5, (a[2] + b[2]) * 0.5];
                    arrow_instances(&identity, &identity, tip, [0.0, 0.0, if *delta_t < 0.0 { -1.0 } else { 1.0 }], LOAD_ARROW_LENGTH_3D * 0.7, id, &mut instances)?;
                }
                FemLoad::Prescribed { node_id, dof, value, .. } => {
                    let Some(tip) = position(node_id) else { continue };
                    let direction = dof_direction(*dof, *value).unwrap_or([0.0, 0.0, 1.0]);
                    arrow_instances(&identity, &identity, tip, direction, LOAD_ARROW_LENGTH_3D * 0.7, id, &mut instances)?;
                }
                FemLoad::Area { solid_id, pressure, .. } => {
                    let Some(tip) = doc.solids.iter().find(|solid| &solid.id == solid_id).and_then(fem3d_solid_top_point) else { continue };
                    let direction = if *pressure < 0.0 { [0.0, 0.0, 1.0] } else { [0.0, 0.0, -1.0] };
                    arrow_instances(&identity, &identity, tip, direction, LOAD_ARROW_LENGTH_3D, id, &mut instances)?;
                }
            }
        }
    }
    Ok(instances)
}

/// 🚨️ The diagnostic a solid that cannot be meshed carries as its label, in the requested locale only, naming the solid
/// and the mesher's reason.
pub fn fem3d_unmeshable_solid_label(solid_id: &str, reason: &str, locale: semio_plugin::Locale) -> String {
    match locale {
        semio_plugin::Locale::En => format!("Solid {solid_id} cannot be meshed: {reason}"),
        semio_plugin::Locale::De => format!("Körper {solid_id} lässt sich nicht vernetzen: {reason}"),
    }
}

/// 🚨️ The marker mesh and label of a solid the mesher refused: its outline prism (base to top along its axis) in the error
/// tint, so it is still drawn, pickable and visibly wrong instead of silently missing.
fn fem3d_unmeshable_solid_marker(solid: &FemSolid, reason: &str, locale: semio_plugin::Locale) -> (Value, String) {
    let count = solid.outline.len() as u32;
    let mut positions: Vec<f64> = Vec::with_capacity(count as usize * 6);
    for height in [solid.base_z, solid.base_z + solid.height] {
        for point in &solid.outline {
            positions.extend_from_slice(&solid.axis.to_world(point[0], point[1], height));
        }
    }
    let mut indices: Vec<u32> = Vec::new();
    for index in 0..count {
        let next = (index + 1) % count;
        indices.extend_from_slice(&[index, next, next + count, index, next + count, index + count]);
        if index >= 1 && index + 1 < count {
            indices.extend_from_slice(&[0, index + 1, index, count, count + index, count + index + 1]);
        }
    }
    let normals: Vec<[f64; 3]> = indices.chunks(3).map(|face| {
        let [a, b, c] = [0, 1, 2].map(|corner| [positions[face[corner] as usize * 3], positions[face[corner] as usize * 3 + 1], positions[face[corner] as usize * 3 + 2]]);
        let (e0, e1) = ([b[0] - a[0], b[1] - a[1], b[2] - a[2]], [c[0] - a[0], c[1] - a[1], c[2] - a[2]]);
        let raw = [e0[1] * e1[2] - e0[2] * e1[1], e0[2] * e1[0] - e0[0] * e1[2], e0[0] * e1[1] - e0[1] * e1[0]];
        let length = (raw[0] * raw[0] + raw[1] * raw[1] + raw[2] * raw[2]).sqrt();
        if length > 0.0 { raw.map(|value| value / length) } else { [0.0, 0.0, 1.0] }
    }).collect();
    let colors: Vec<f64> = (0..count * 2).flat_map(|_| [0.86, 0.15, 0.15, 1.0]).collect();
    let mesh = semio_framework_pack_json::json!({ "id": format!("solid-{}", solid.id), "data": {
        "positions": positions,
        "indices": indices,
        "colors": colors,
        "attributes": { "normal": { "domain": "face", "semantic": "normal", "interpolation": "constant", "values": normals } }
    } });
    (mesh, fem3d_unmeshable_solid_label(&solid.id, reason, locale))
}

/// 🔢️ Significant decimal digits of the vertex positions a solid mesh entry emits: the renderer draws in single precision (about seven digits), so more digits only inflate the surface — full-precision deformed coordinates and contour colours made the House results meshes about three times larger and the surface faulted at `items 4098 > 4097`.
pub const FEM3D_MESH_SIGNIFICANT_DIGITS: usize = 6;

/// 🎨️ Significant digits of vertex colour channels and face normals: an 8-bit channel resolves 1/255 and a unit normal needs 1e-4.
pub const FEM3D_MESH_UNIT_SIGNIFICANT_DIGITS: usize = 4;

/// 🔢️ `value` rounded to `digits` significant digits; zero and non-finite values pass through.
pub fn fem3d_mesh_number_to(value: f64, digits: usize) -> f64 {
    if value == 0.0 || !value.is_finite() { return value; }
    format!("{:.*e}", digits.saturating_sub(1), value).parse().unwrap_or(value)
}

/// 🔢️ `value` rounded to [`FEM3D_MESH_SIGNIFICANT_DIGITS`] significant digits.
pub fn fem3d_mesh_number(value: f64) -> f64 {
    fem3d_mesh_number_to(value, FEM3D_MESH_SIGNIFICANT_DIGITS)
}

/// 🧱️ Every `FemSolid`'s boundary surface as a custom `meshes_json` entry with indexed vertices and
/// flat face normals, plus its identity-transform instance keyed by the
/// solid's own id — `nodal_stress`, when present, colors each vertex by
/// `semio_s_fem_app_surface::von_mises_color` (min/max taken across ALL solids' averaged values), driving
/// the react renderer's vertex-color contour (see `PaintTexturedMesh`). `displacements` deforms vertex
/// positions the same way `fem3d_structural_instances` deforms node/member instances.
pub fn fem3d_solid_mesh_entries(doc: &Fem3dSnapshot, displacements: Option<&HashMap<String, [f64; 6]>>, deform_scale: f64, nodal_stress: Option<&HashMap<String, f64>>, locale: semio_plugin::Locale) -> Result<(Vec<Value>, Vec<Value>), protocol::wire::ScopedIdentityError> {
    use semio_s_fem_app_surface::hex_to_rgb01;
    use semio_s_fem_app_surface::von_mises_color;

    let mut meshes = Vec::new();
    let mut instances = Vec::new();
    let (solid_meshes, failures) = mesh_preview::fem3d_mesh_preview_partial(doc);
    for (solid_id, reason) in &failures {
        let Some(solid) = doc.solids.iter().find(|solid| &solid.id == solid_id) else { continue };
        let (mesh, label) = fem3d_unmeshable_solid_marker(solid, reason, locale);
        meshes.push(mesh);
        instances.push(instance(solid_id, FEM3D_GRANULARITY_SOLID, &format!("solid-{solid_id}"), [0.0, 0.0, 0.0], [0.0, 0.0, 0.0, 1.0], [1.0, 1.0, 1.0], &label)?);
    }
    let (min, max) = match nodal_stress {
        Some(map) if !map.is_empty() => (map.values().cloned().fold(f64::INFINITY, f64::min), map.values().cloned().fold(f64::NEG_INFINITY, f64::max)),
        _ => (0.0, 1.0),
    };

    for mut solid in solid_meshes {
        solid.boundary_tris.sort_unstable();
        let mut positions: Vec<f64> = Vec::new();
        let mut normals = Vec::with_capacity(solid.boundary_tris.len());
        let mut colors: Vec<f64> = Vec::new();
        let mut indices: Vec<u32> = Vec::with_capacity(solid.boundary_tris.len() * 3);
        let mut boundary_index = vec![None; solid.points.len()];

        let vertex_pos = |idx: u32| -> [f64; 3] { fem3d_deformed_position(solid.points[idx as usize], &solid.node_ids[idx as usize], displacements, deform_scale) };
        let vertex_color = |idx: u32| -> (f64, f64, f64) {
            let Some(stress_map) = nodal_stress else { return (0.78, 0.78, 0.8) };
            let value = stress_map.get(&solid.node_ids[idx as usize]).copied().unwrap_or(min);
            hex_to_rgb01(von_mises_color(value, min, max))
        };

        for face in &solid.boundary_tris {
            let [pa, pb, pc] = face.map(|point| {
                let index = *boundary_index[point as usize].get_or_insert_with(|| {
                    let index = (positions.len() / 3) as u32;
                    positions.extend(vertex_pos(point).map(fem3d_mesh_number));
                    let (r, g, b) = vertex_color(point);
                    colors.extend_from_slice(&[r, g, b].map(|channel| fem3d_mesh_number_to(channel, FEM3D_MESH_UNIT_SIGNIFICANT_DIGITS)));
                    colors.push(1.0);
                    index
                });
                indices.push(index);
                let offset = index as usize * 3;
                [positions[offset], positions[offset + 1], positions[offset + 2]]
            });
            let e0 = [pb[0] - pa[0], pb[1] - pa[1], pb[2] - pa[2]];
            let e1 = [pc[0] - pa[0], pc[1] - pa[1], pc[2] - pa[2]];
            let raw = [e0[1] * e1[2] - e0[2] * e1[1], e0[2] * e1[0] - e0[0] * e1[2], e0[0] * e1[1] - e0[1] * e1[0]];
            let length = (raw[0] * raw[0] + raw[1] * raw[1] + raw[2] * raw[2]).sqrt();
            normals.push(if length > 0.0 { raw.map(|value| fem3d_mesh_number_to(value / length, FEM3D_MESH_UNIT_SIGNIFICANT_DIGITS)) } else { [0.0, 0.0, 1.0] });
        }

        let mesh_id = format!("solid-{}", solid.solid_id);
        meshes.push(semio_framework_pack_json::json!({ "id": mesh_id, "data": {
            "positions": positions,
            "indices": indices,
            "colors": colors,
            "attributes": { "normal": { "domain": "face", "semantic": "normal", "interpolation": "constant", "values": normals } }
        } }));
        instances.push(instance(&solid.solid_id, FEM3D_GRANULARITY_SOLID, &mesh_id, [0.0, 0.0, 0.0], [0.0, 0.0, 0.0, 1.0], [1.0, 1.0, 1.0], &solid.solid_id)?);
    }
    Ok((meshes, instances))
}

/// 🧊️ Builds the FULL `(meshes_json, instances_json)` pair for a 3D scene: the `"box"` and `"cone"`
/// primitive meshes plus every `FemSolid`'s custom surface mesh, and every node/member/solid/support/
/// load instance — shared by the model window and every results view (static/modal/buckling).
pub fn fem3d_scene_parts(doc: &Fem3dSnapshot, displacements: Option<&HashMap<String, [f64; 6]>>, deform_scale: f64, nodal_stress: Option<&HashMap<String, f64>>, locale: semio_plugin::Locale) -> Result<(String, String), protocol::wire::ScopedIdentityError> {
    let mut meshes = semio_framework_pack_json::parse(&semio_plugin::world3d_meshes_json_from_kinds(&["box".to_string(), "cone".to_string()]), semio_framework_pack_json::JsonMemberPolicy::Reject).ok().and_then(|value| value.as_array().cloned()).unwrap_or_default();
    let mut instances = fem3d_structural_instances(doc, displacements, deform_scale)?;
    let (solid_meshes, solid_instances) = fem3d_solid_mesh_entries(doc, displacements, deform_scale, nodal_stress, locale)?;
    meshes.extend(solid_meshes);
    instances.extend(solid_instances);
    instances.extend(fem3d_support_instances(doc, displacements, deform_scale)?);
    instances.extend(fem3d_load_instances(doc, displacements, deform_scale)?);
    Ok((semio_framework_pack_json::to_string(&Value::Array(meshes)), semio_framework_pack_json::to_string(&Value::Array(instances))))
}
//#endregion 🔖️Instances

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
