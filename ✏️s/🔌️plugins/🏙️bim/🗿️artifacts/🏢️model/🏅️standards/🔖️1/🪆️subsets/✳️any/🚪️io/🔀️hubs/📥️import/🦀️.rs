//! 📥️ The semio `model`, `mesh` and `brep` hubs -> BIM model. Nothing parametric is derived: every imported element is a component of a generic family (unclassified), carrying its triangles as a
//! literal mesh solid where the source has geometry. A missing site, building or storey is created, and named in a warning.

use super::{checkpoint, loss, unpacked, BREP, MESH, MODEL, SOURCE_SET};
use semio_framework::io_schema::{IoError, IoFidelity, IoOutcome, IoPayload, IoResult};
use semio_framework_artifact_reference::Dialect;
use semio_framework_diagnostic::Diagnostic;
use semio_framework_value::retained_clone::ordered_map::RetainedOrderedMap;
use semio_os_kernel::io::io_mechanism::{Deserializer, IoRunControl};
use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::{ExprPoint3, FamilyCategory, Point2, Point3, PropertyValue, SolidShape, SpaceBoundary};
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::{Building, Component, Family, FamilySolid, ModelSnapshot, Phase, PropertySet, Site, Space, Storey};
use semio_s_artifact_stdio_semio_base::schema::geometry::{SemioPoint3, SemioTransform};
use semio_s_artifact_stdio_semio_brep_schema::schema::snapshot::body::body_from_snapshot;
use semio_s_artifact_stdio_semio_brep_snapshot::schema::snapshot::SemioBrepSnapshot;
use semio_s_artifact_stdio_semio_mesh_snapshot::schema::snapshot::{SemioMeshSnapshot, SemioTopology};
use semio_s_artifact_stdio_semio_model_snapshot::schema::snapshot::{ElementClass, GeometryRef, PsetValue, SemioModelSnapshot, SpatialKind};
use std::collections::{BTreeMap, BTreeSet};

/// 📏️ The chord tolerance of a tessellated brep in metres.
const DEFLECTION: f64 = 0.001;
/// 📏️ The height of a storey that no source states.
const STOREY_HEIGHT: f64 = 3.0;

//#region 🔖️Geometry
/// 🔺️ One body of literal triangles in world metres.
struct Triangles {
    name: String,
    points: Vec<[f64; 3]>,
    indices: Vec<u32>,
}

/// 🧩️ The component of `body` in `storey`: a generic family whose one solid is the mesh, anchored at the lower corner of its bounds.
fn mesh_component(model: &mut ModelSnapshot, id: &str, storey: &str, datum: f64, body: &Triangles) {
    let low = body.points.iter().fold([f64::INFINITY; 3], |low, p| [low[0].min(p[0]), low[1].min(p[1]), low[2].min(p[2])]);
    let low = low.map(|value| if value.is_finite() { value } else { 0.0 });
    let family = format!("fam-{id}");
    model.families.cold_insert(family.clone(), Family { name: body.name.clone(), category: FamilyCategory::Generic });
    let points = body.points.iter().map(|p| Point3 { x: p[0] - low[0], y: p[1] - low[1], z: p[2] - low[2] }).collect();
    let zero = || "0 m".to_string();
    model.family_solids.cold_insert(format!("fs-{id}"), FamilySolid { family: family.clone(), name: "Body".into(), shape: SolidShape::Mesh { points, indices: body.indices.clone() }, material: "\"\"".into(), visible: "true".into(), offset: ExprPoint3 { x: zero(), y: zero(), z: zero() } });
    model.components.cold_insert(id.to_string(), Component { storey: storey.to_string(), family, position: Point2 { x: low[0], y: low[1] }, elevation: low[2] - datum, rotation: 0.0, mirrored: false, host: None, system: None, name: String::new() });
}

/// 🏗️ The smallest hierarchy that can hold an element: one site, one building and one storey at the world origin.
fn shell_hierarchy(model: &mut ModelSnapshot) -> Diagnostic {
    model.sites.cold_insert("site-import".into(), Site { name: "Import".into(), latitude: 0.0, longitude: 0.0, elevation: 0.0, true_north: 0.0, boundary: Vec::new() });
    model.buildings.cold_insert("building-import".into(), Building { site: "site-import".into(), name: "Import".into(), origin: Point2 { x: 0.0, y: 0.0 }, rotation: 0.0, elevation: 0.0 });
    model.storeys.cold_insert("storey-import".into(), Storey { building: "building-import".into(), name: "Import".into(), level: 0, height: STOREY_HEIGHT, cut_height: None });
    loss("bim.hub.import.hierarchy-synthesized", format!("the source states no site, building or storey: created one of each at the origin with a storey height of {STOREY_HEIGHT} m; latitude, longitude and true north are unknown"))
}

fn bodies_to_model(bodies: Vec<Triangles>, mut diagnostics: Vec<Diagnostic>, control: &mut IoRunControl<'_, '_>) -> Result<(ModelSnapshot, Vec<Diagnostic>), IoError> {
    let mut model = ModelSnapshot::default();
    if bodies.is_empty() {
        diagnostics.push(loss("bim.hub.import.empty", "the source holds no surfaces: the model is empty"));
        return Ok((model, diagnostics));
    }
    diagnostics.push(shell_hierarchy(&mut model));
    for (number, body) in bodies.iter().enumerate() {
        checkpoint(control)?;
        mesh_component(&mut model, &format!("element-{number}"), "storey-import", 0.0, body);
    }
    diagnostics.push(loss("bim.hub.import.unclassified", format!("{} bodies became unclassified components with a mesh solid: class, type, material, properties and parametric geometry are missing", bodies.len())));
    Ok((model, diagnostics))
}

/// 🔺️ The triangle corner triples of one primitive.
fn triangle_indices(topology: SemioTopology, indices: &[u32], count: usize) -> Option<Vec<u32>> {
    let order: Vec<u32> = if indices.is_empty() { (0..count as u32).collect() } else { indices.to_vec() };
    match topology {
        SemioTopology::Triangles => Some(order.chunks_exact(3).flatten().copied().collect()),
        SemioTopology::TriangleStrip => Some(order.windows(3).enumerate().flat_map(|(at, w)| if at % 2 == 0 { [w[0], w[1], w[2]] } else { [w[1], w[0], w[2]] }).collect()),
        SemioTopology::TriangleFan => Some(order.iter().skip(1).zip(order.iter().skip(2)).flat_map(|(b, c)| [order[0], *b, *c]).collect()),
        SemioTopology::Points | SemioTopology::Lines | SemioTopology::LineStrip => None,
    }
}

/// 📐️ Welds bit-equal points so faceted input keeps one point per corner.
#[derive(Default)]
struct Welder {
    numbers: BTreeMap<[u64; 3], u32>,
    points: Vec<[f64; 3]>,
}

impl Welder {
    fn number(&mut self, at: [f64; 3]) -> u32 {
        let points = &mut self.points;
        *self.numbers.entry(at.map(f64::to_bits)).or_insert_with(|| {
            points.push(at);
            (points.len() - 1) as u32
        })
    }
}

/// 🥽️ The BIM model of a semio `mesh`: one unclassified component per mesh.
pub fn from_mesh(mesh: &SemioMeshSnapshot, control: &mut IoRunControl<'_, '_>) -> Result<(ModelSnapshot, Vec<Diagnostic>), IoError> {
    let mut bodies = Vec::new();
    let (mut lines, mut attributes, mut invalid) = (0usize, false, 0usize);
    for one in &mesh.meshes {
        checkpoint(control)?;
        let mut welder = Welder::default();
        let mut indices = Vec::new();
        for primitive in &one.primitives {
            attributes |= !(primitive.uvs.is_empty() && primitive.colors.is_empty() && primitive.material_id.is_none());
            let Some(triples) = triangle_indices(primitive.topology, &primitive.indices, primitive.positions.len()) else {
                lines += 1;
                continue;
            };
            for triple in triples.chunks_exact(3) {
                let corners: Vec<[f64; 3]> = triple.iter().filter_map(|&index| primitive.positions.get(index as usize)).map(|p| [p.x, p.y, p.z]).filter(|p| p.iter().all(|value| value.is_finite())).collect();
                if corners.len() == 3 {
                    indices.extend(corners.into_iter().map(|corner| welder.number(corner)));
                } else {
                    invalid += 1;
                }
            }
        }
        if !indices.is_empty() {
            bodies.push(Triangles { name: one.id.clone(), points: welder.points, indices });
        }
    }
    let mut diagnostics = Vec::new();
    if lines > 0 {
        diagnostics.push(loss("bim.hub.import.non-surface", format!("{lines} point or line primitives have no surface and were left out")));
    }
    if invalid > 0 {
        diagnostics.push(loss("bim.hub.import.invalid-triangle", format!("{invalid} triangles index no finite point and were left out")));
    }
    if attributes || !mesh.materials.is_empty() || !mesh.textures.is_empty() {
        diagnostics.push(loss("bim.hub.import.appearance", "materials, textures, texture coordinates and vertex colours were left out: a BIM material needs physical values a mesh does not state"));
    }
    bodies_to_model(bodies, diagnostics, control)
}

/// 🧊️ The BIM model of a semio `brep`: one unclassified component per solid (or per face set where there is no solid), tessellated within one millimetre.
pub fn from_brep(brep: &SemioBrepSnapshot, control: &mut IoRunControl<'_, '_>) -> Result<(ModelSnapshot, Vec<Diagnostic>), IoError> {
    let body = body_from_snapshot(brep).map_err(|error| super::refused(format!("SemioBrepIntoModel: {error}")))?;
    let mut bodies = Vec::new();
    let mut failed = 0usize;
    let mut take = |name: String, meshes: Vec<semio_framework_3d_brep_representation::contract::MeshTransfer>| {
        let mut welder = Welder::default();
        let mut indices = Vec::new();
        for mesh in &meshes {
            for &index in &mesh.index {
                let at = index as usize * 3;
                indices.push(welder.number([0, 1, 2].map(|axis| f64::from(mesh.position[at + axis]))));
            }
        }
        if !indices.is_empty() {
            bodies.push(Triangles { name, points: welder.points, indices });
        }
    };
    if body.solids.ids().next().is_some() {
        for solid in body.solids.ids() {
            checkpoint(control)?;
            match semio_framework_3d_brep_tessellation::tessellate_solid(&body, solid, DEFLECTION) {
                Ok(mesh) => take(format!("solid-{}", label_of(&body, solid)), vec![mesh]),
                Err(_) => failed += 1,
            }
        }
    } else {
        let mut faces = Vec::new();
        for face in body.faces.ids() {
            checkpoint(control)?;
            match semio_framework_3d_brep_tessellation::tessellate_face(&body, face, DEFLECTION) {
                Ok(mesh) => faces.push(mesh),
                Err(_) => failed += 1,
            }
        }
        take("faces".to_string(), faces);
    }
    let mut diagnostics = vec![loss("bim.hub.import.tessellated", format!("exact surfaces and curves were tessellated within {DEFLECTION} m, with single precision positions"))];
    if failed > 0 {
        diagnostics.push(loss("bim.hub.import.tessellation-failed", format!("{failed} solids or faces could not be tessellated and were left out")));
    }
    bodies_to_model(bodies, diagnostics, control)
}

fn label_of(body: &semio_framework_3d_brep_representation::topology::Body, solid: semio_framework_3d_brep_representation::topology::SolidId) -> String {
    body.solids.get(solid).map_or_else(String::new, |row| row.label.0.to_string())
}
//#endregion 🔖️Geometry

//#region 🔖️Model
fn yaw_of(placement: &SemioTransform, tilted: &mut bool) -> f64 {
    let q = placement.rotation;
    *tilted |= q.x.abs() > 1e-9 || q.y.abs() > 1e-9;
    2.0 * q.z.atan2(q.w)
}

fn into_building(building: &Building, datum: f64, at: SemioPoint3) -> [f64; 3] {
    let (sin, cos) = building.rotation.sin_cos();
    let (dx, dy) = (at.x - building.origin.x, at.y - building.origin.y);
    [dx * cos + dy * sin, -dx * sin + dy * cos, at.z - datum]
}

fn property(value: &PsetValue) -> PropertyValue {
    match value {
        PsetValue::Text { value } => PropertyValue::Text { value: value.clone() },
        PsetValue::Number { value } => PropertyValue::Real { value: *value },
        PsetValue::Boolean { value } => PropertyValue::Boolean { value: *value },
    }
}

fn class_name(class: &ElementClass) -> &str {
    match class {
        ElementClass::Wall => "Wall",
        ElementClass::Slab => "Slab",
        ElementClass::Column => "Column",
        ElementClass::Beam => "Beam",
        ElementClass::Door => "Door",
        ElementClass::Window => "Window",
        ElementClass::Roof => "Roof",
        ElementClass::Stair => "Stair",
        ElementClass::Furniture => "Furniture",
        ElementClass::Other { name } => name,
    }
}

/// 🏛️ The BIM model of a semio `model`: sites, buildings, storeys and spaces from the spatial tree, one unclassified component per element with its placement, class and property sets.
pub fn from_model(source: &SemioModelSnapshot, control: &mut IoRunControl<'_, '_>) -> Result<(ModelSnapshot, Vec<Diagnostic>), IoError> {
    let mut model = ModelSnapshot::default();
    let mut diagnostics = Vec::new();
    let mut tilted = false;
    let nodes: BTreeMap<&str, _> = source.spatial.iter().map(|node| (node.id.as_str(), node)).collect();
    let of_kind = |kind: SpatialKind| source.spatial.iter().filter(move |node| node.kind == kind);
    for node in of_kind(SpatialKind::Site) {
        model.sites.cold_insert(node.id.clone(), Site { name: node.name.clone(), latitude: 0.0, longitude: 0.0, elevation: node.placement.translation.z, true_north: 0.0, boundary: Vec::new() });
    }
    if !model.sites.is_empty() {
        diagnostics.push(loss("bim.hub.import.georeference", "latitude, longitude, true north and site boundary are unknown"));
    }
    let mut synthesized = BTreeSet::new();
    let site_for = |model: &mut ModelSnapshot, parent: Option<&str>, synthesized: &mut BTreeSet<&'static str>| -> String {
        match parent.filter(|id| model.sites.get(*id).is_some()) {
            Some(id) => id.to_string(),
            None => {
                if model.sites.get("site-import").is_none() {
                    model.sites.cold_insert("site-import".into(), Site { name: "Import".into(), latitude: 0.0, longitude: 0.0, elevation: 0.0, true_north: 0.0, boundary: Vec::new() });
                    synthesized.insert("site");
                }
                "site-import".to_string()
            }
        }
    };
    for node in of_kind(SpatialKind::Building) {
        checkpoint(control)?;
        let site = site_for(&mut model, node.parent_id.as_deref(), &mut synthesized);
        let base = model.sites.get(&site).map_or(0.0, |row| row.elevation);
        let at = node.placement.translation;
        model.buildings.cold_insert(node.id.clone(), Building { site, name: node.name.clone(), origin: Point2 { x: at.x, y: at.y }, rotation: yaw_of(&node.placement, &mut tilted), elevation: at.z - base });
    }
    let building_for = |model: &mut ModelSnapshot, parent: Option<&str>, synthesized: &mut BTreeSet<&'static str>| -> String {
        match parent.filter(|id| model.buildings.get(*id).is_some()) {
            Some(id) => id.to_string(),
            None => {
                if model.buildings.get("building-import").is_none() {
                    let site = site_for(model, parent, synthesized);
                    model.buildings.cold_insert("building-import".into(), Building { site, name: "Import".into(), origin: Point2 { x: 0.0, y: 0.0 }, rotation: 0.0, elevation: 0.0 });
                    synthesized.insert("building");
                }
                "building-import".to_string()
            }
        }
    };
    let mut stacks: BTreeMap<String, Vec<(f64, &str, &str)>> = BTreeMap::new();
    for node in of_kind(SpatialKind::Storey) {
        checkpoint(control)?;
        let building = building_for(&mut model, node.parent_id.as_deref(), &mut synthesized);
        let datum = model.buildings.get(&building).map_or(0.0, |row| row.elevation + model.sites.get(&row.site).map_or(0.0, |site| site.elevation));
        stacks.entry(building).or_default().push((node.placement.translation.z - datum, &node.id, &node.name));
    }
    let mut elevations: BTreeMap<String, f64> = BTreeMap::new();
    let mut shifted = Vec::new();
    for (building, mut storeys) in stacks {
        storeys.sort_by(|a, b| a.0.total_cmp(&b.0));
        let ground = storeys.iter().position(|(z, _, _)| *z >= -1e-9).unwrap_or(storeys.len());
        let heights: Vec<f64> = (0..storeys.len()).map(|at| storeys.get(at + 1).map(|next| next.0 - storeys[at].0).filter(|height| *height > 1e-9).unwrap_or(STOREY_HEIGHT)).collect();
        for (at, (z, id, name)) in storeys.iter().enumerate() {
            let level = at as i32 - ground as i32;
            model.storeys.cold_insert((*id).to_string(), Storey { building: building.clone(), name: (*name).to_string(), level, height: heights[at], cut_height: None });
            let restored: f64 = if level >= 0 { heights[ground..at].iter().sum() } else { -heights[at..ground].iter().sum::<f64>() };
            if (restored - z).abs() > 1e-6 {
                shifted.push((*id).to_string());
            }
            let base = model.buildings.get(&building).map_or(0.0, |row| row.elevation + model.sites.get(&row.site).map_or(0.0, |site| site.elevation));
            elevations.insert((*id).to_string(), base + restored);
        }
        diagnostics.push(loss("bim.hub.import.storey-height", format!("storey heights follow the next storey above; the top storey of {building} is assumed {STOREY_HEIGHT} m")));
    }
    if !shifted.is_empty() {
        diagnostics.push(loss("bim.hub.import.storey-elevation", format!("storeys are stacked from the building datum, so these moved vertically: {}", shifted.join(", "))));
    }
    for node in of_kind(SpatialKind::Space) {
        let Some(storey) = node.parent_id.as_deref().and_then(|id| model.storeys.get(id).map(|row| (id.to_string(), row.building.clone()))) else {
            diagnostics.push(loss("bim.hub.import.space-without-storey", format!("space {} is not inside a storey and was left out", node.id)));
            continue;
        };
        let Some(building) = model.buildings.get(&storey.1) else { continue };
        let seed = into_building(building, 0.0, node.placement.translation);
        model.spaces.cold_insert(node.id.clone(), Space { storey: storey.0, number: String::new(), name: node.name.clone(), boundary: SpaceBoundary::Bounded { point: Point2 { x: seed[0], y: seed[1] } }, usage: String::new(), phase: Phase::New, zone: None, floor_finish: None, wall_finish: None, ceiling_finish: None });
    }
    let mut referenced = 0usize;
    for element in &source.elements {
        checkpoint(control)?;
        let mut storey = element.spatial_id.clone();
        if let Some(node) = storey.as_deref().and_then(|id| nodes.get(id)).filter(|node| node.kind == SpatialKind::Space) {
            storey = node.parent_id.clone();
        }
        let storey = match storey.filter(|id| model.storeys.get(id).is_some()) {
            Some(id) => id,
            None => {
                if model.storeys.get("storey-import").is_none() {
                    let building = building_for(&mut model, None, &mut synthesized);
                    model.storeys.cold_insert("storey-import".into(), Storey { building, name: "Import".into(), level: 0, height: STOREY_HEIGHT, cut_height: None });
                    synthesized.insert("storey");
                }
                "storey-import".to_string()
            }
        };
        let Some(building) = model.storeys.get(&storey).and_then(|row| model.buildings.get(&row.building)) else { continue };
        let datum = elevations.get(&storey).copied().unwrap_or(0.0);
        let at = into_building(building, datum, element.placement.translation);
        let rotation = yaw_of(&element.placement, &mut tilted) - building.rotation;
        referenced += usize::from(element.geometry != GeometryRef::None);
        let class = class_name(&element.class).to_string();
        let family = format!("fam-{class}");
        let category = if element.class == ElementClass::Furniture { FamilyCategory::Furniture } else { FamilyCategory::Generic };
        model.families.cold_insert(family.clone(), Family { name: class.clone(), category });
        let mut name = String::new();
        let mut sets = PropertySet::new();
        for set in &element.psets {
            let mut rows = RetainedOrderedMap::new();
            for row in &set.properties {
                match &row.value {
                    PsetValue::Text { value } if set.name == SOURCE_SET && row.key == "Name" => name = value.clone(),
                    value => {
                        rows.cold_insert(row.key.clone(), property(value));
                    }
                }
            }
            if !rows.is_empty() {
                sets.cold_insert(set.name.clone(), rows);
            }
        }
        let mut marker = sets.get(SOURCE_SET).cloned().unwrap_or_else(RetainedOrderedMap::new);
        marker.cold_insert("Class".to_string(), PropertyValue::Text { value: class });
        sets.cold_insert(SOURCE_SET.to_string(), marker);
        model.properties.cold_insert(element.id.clone(), sets);
        model.components.cold_insert(element.id.clone(), Component { storey, family, position: Point2 { x: at[0], y: at[1] }, elevation: at[2], rotation, mirrored: false, host: None, system: None, name });
    }
    if !synthesized.is_empty() {
        diagnostics.push(loss("bim.hub.import.hierarchy-synthesized", format!("created a missing {}", synthesized.into_iter().collect::<Vec<_>>().join(", "))));
    }
    if !source.elements.is_empty() {
        diagnostics.push(loss("bim.hub.import.unclassified", format!("{} elements became components: a semio element states no parametric wall, slab or other BIM construction", source.elements.len())));
    }
    if referenced > 0 {
        diagnostics.push(loss("bim.hub.import.geometry-reference", format!("{referenced} elements refer to geometry in another document, which a semio model does not contain")));
    }
    if !source.relations.is_empty() {
        diagnostics.push(loss("bim.hub.import.relations", format!("{} relations were left out", source.relations.len())));
    }
    if tilted {
        diagnostics.push(loss("bim.hub.import.tilt", "tilted placements keep only their rotation about the vertical axis"));
    }
    if source.spatial.iter().any(|node| node.placement.scale != SemioPoint3 { x: 1.0, y: 1.0, z: 1.0 }) || source.elements.iter().any(|element| element.placement.scale != SemioPoint3 { x: 1.0, y: 1.0, z: 1.0 }) {
        diagnostics.push(loss("bim.hub.import.scale", "placement scales were left out"));
    }
    Ok((model, diagnostics))
}
//#endregion 🔖️Model

//#region 🔖️Deserializers
macro_rules! deserializer {
    ($(#[$doc:meta])* $name:ident, $from:expr, $source:ty, $convert:ident) => {
        $(#[$doc])*
        pub struct $name;

        impl Deserializer<ModelSnapshot> for $name {
            const FROM: Dialect = $from;
            const FIDELITY: IoFidelity = IoFidelity::Lossy;
            async fn deserialize(payload: &IoPayload, control: &mut IoRunControl<'_, '_>) -> IoResult<ModelSnapshot> {
                let source: $source = unpacked(payload, stringify!($name))?;
                let (value, diagnostics) = $convert(&source, control)?;
                Ok(IoOutcome { value, diagnostics })
            }
        }
    };
}

deserializer!(/// 🏛️ semio `model` -> BIM.
    SemioModelIntoModel, MODEL, SemioModelSnapshot, from_model);
deserializer!(/// 🥽️ semio `mesh` -> BIM.
    SemioMeshIntoModel, MESH, SemioMeshSnapshot, from_mesh);
deserializer!(/// 🧊️ semio `brep` -> BIM.
    SemioBrepIntoModel, BREP, SemioBrepSnapshot, from_brep);
//#endregion 🔖️Deserializers
