//! 📤️ BIM model -> the semio `model`, `mesh`, `brep` and `table` hubs. Geometry comes from the `element-solids` inference (tessellated, so curved faces arrive faceted); elements without a solid keep
//! their place in the hierarchy but have no geometry.

use super::{checkpoint, loss, packed, refused, BREP, MESH, MODEL, SOURCE_SET, TABLE};
use semio_framework::io_schema::{IoError, IoFidelity, IoPayload, IoResult};
use semio_framework_artifact_reference::Dialect;
use semio_framework_diagnostic::Diagnostic;
use semio_os_kernel::io::io_mechanism::{ArchiveChildren, IoRunControl, Serializer};
use semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::{instance, kinds};
use semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::ModelInference;
use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::{Axis, FamilyCategory, OpeningKind, Point2, PropertyValue, SpaceBoundary};
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
use semio_s_artifact_stdio_semio_base::schema::geometry::{SemioPoint3, SemioQuaternion, SemioRgba, SemioTransform};
use semio_s_artifact_stdio_semio_brep_snapshot::schema::snapshot::{BrepCurve, BrepEdge, BrepFace, BrepLoop, BrepLoopEdge, BrepShell, BrepShellFace, BrepSolid, BrepSolidShell, BrepSurface, BrepVertex, SemioBrepSnapshot};
use semio_s_artifact_stdio_semio_mesh_snapshot::schema::snapshot::{SemioMaterial, SemioMesh, SemioMeshSnapshot, SemioPrimitive, SemioTopology};
use semio_s_artifact_stdio_semio_model_snapshot::schema::snapshot::{ElementClass, GeometryRef, ModelRelation, Property, PropertySet, PsetValue, RelationKind, SemioModelElement, SemioModelSnapshot, SpatialKind, SpatialNode};
use semio_s_artifact_stdio_semio_table_model::schema::snapshot::{SemioTableCellKind, SemioTableColumn, SemioTableRow, SemioTableSnapshot};
use semio_s_artifact_stdio_semio_value_model::schema::snapshot::SemioValue;
use std::collections::{BTreeMap, BTreeSet};

type Solids = semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::ModelInference;

fn inferred<R>(model: &ModelSnapshot, leaf: &str, read: impl FnOnce(&Solids) -> R) -> Result<R, IoError> {
    instance::probe::<{ kinds::SOLIDS | kinds::LEVELS }, _>(None, model, read).map_err(|error| refused(format!("{leaf}: {error}")))
}

//#region 🔖️Elements
/// 🧱️ One building element of the model: identity, class and its reference frame in the building's coordinates relative to its storey (`x`, `y`, `z` metres, heading `yaw` radians).
struct Element {
    id: String,
    class: ElementClass,
    storey: String,
    name: String,
    local: [f64; 3],
    yaw: f64,
}

fn named_class(name: &str) -> ElementClass {
    match name {
        "Wall" => ElementClass::Wall,
        "Slab" => ElementClass::Slab,
        "Column" => ElementClass::Column,
        "Beam" => ElementClass::Beam,
        "Door" => ElementClass::Door,
        "Window" => ElementClass::Window,
        "Roof" => ElementClass::Roof,
        "Stair" => ElementClass::Stair,
        "Furniture" => ElementClass::Furniture,
        other => ElementClass::Other { name: other.to_string() },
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

fn source_class(model: &ModelSnapshot, id: &str) -> Option<ElementClass> {
    match model.properties.get(id)?.get(SOURCE_SET)?.get("Class")? {
        PropertyValue::Text { value } => Some(named_class(value)),
        _ => None,
    }
}

fn axis_frame(axis: &Axis) -> ([f64; 2], f64) {
    let (Axis::Line { start, end } | Axis::Arc { start, end, .. }) = axis;
    ([start.x, start.y], (end.y - start.y).atan2(end.x - start.x))
}

fn elements(model: &ModelSnapshot) -> Vec<Element> {
    let mut found = Vec::new();
    let mut push = |id: &str, class: ElementClass, storey: &str, name: &str, local: [f64; 3], yaw: f64| {
        let class = source_class(model, id).unwrap_or(class);
        found.push(Element { id: id.to_string(), class, storey: storey.to_string(), name: name.to_string(), local, yaw });
    };
    for (id, row) in model.walls.iter() {
        let (at, yaw) = axis_frame(&row.axis);
        push(id, ElementClass::Wall, &row.storey, &row.name, [at[0], at[1], row.base_offset], yaw);
    }
    for (id, row) in model.curtain_walls.iter() {
        let (at, yaw) = axis_frame(&row.axis);
        push(id, named_class("CurtainWall"), &row.storey, &row.name, [at[0], at[1], row.base_offset], yaw);
    }
    for (id, row) in model.openings.iter() {
        let class = match row.kind {
            OpeningKind::Window { .. } => ElementClass::Window,
            OpeningKind::Door { .. } => ElementClass::Door,
            OpeningKind::Void { .. } => named_class("Opening"),
        };
        let host = model.walls.get(&row.host);
        let storey = host.map(|wall| wall.storey.clone()).or_else(|| model.slabs.get(&row.host).map(|slab| slab.storey.clone())).or_else(|| model.roofs.get(&row.host).map(|roof| roof.storey.clone())).unwrap_or_default();
        let (at, yaw) = host.map_or(([0.0, 0.0], 0.0), |wall| axis_frame(&wall.axis));
        push(id, class, &storey, &row.name, [at[0] + row.offset * yaw.cos(), at[1] + row.offset * yaw.sin(), row.sill_override.unwrap_or(0.0)], yaw);
    }
    for (id, row) in model.columns.iter() {
        push(id, ElementClass::Column, &row.storey, &row.name, [row.position.x, row.position.y, row.base_offset], row.rotation);
    }
    for (id, row) in model.beams.iter() {
        let (at, yaw) = axis_frame(&row.axis);
        push(id, ElementClass::Beam, &row.storey, &row.name, [at[0], at[1], row.top_offset], yaw);
    }
    for (id, row) in model.slabs.iter() {
        push(id, ElementClass::Slab, &row.storey, &row.name, [0.0, 0.0, row.offset], 0.0);
    }
    for (id, row) in model.roofs.iter() {
        push(id, ElementClass::Roof, &row.storey, &row.name, [0.0, 0.0, row.base_offset], 0.0);
    }
    for (id, row) in model.stairs.iter() {
        push(id, ElementClass::Stair, &row.storey, &row.name, [0.0; 3], row.direction);
    }
    for (id, row) in model.ramps.iter() {
        push(id, named_class("Ramp"), &row.storey, &row.name, [0.0, 0.0, row.base_offset], 0.0);
    }
    for (id, row) in model.railings.iter() {
        push(id, named_class("Railing"), &row.storey, &row.name, [0.0, 0.0, row.base_offset], 0.0);
    }
    for (id, row) in model.ceilings.iter() {
        push(id, named_class("Ceiling"), &row.storey, &row.name, [0.0, 0.0, row.offset], 0.0);
    }
    for (id, row) in model.wall_sweeps.iter() {
        let storey = model.walls.get(&row.host).map(|wall| wall.storey.clone()).unwrap_or_default();
        push(id, named_class("WallSweep"), &storey, &row.name, [0.0; 3], 0.0);
    }
    for (id, row) in model.components.iter() {
        let class = match model.families.get(&row.family) {
            Some(family) if family.category == FamilyCategory::Furniture => ElementClass::Furniture,
            Some(family) => named_class(&family.name),
            None => named_class("Component"),
        };
        push(id, class, &row.storey, &row.name, [row.position.x, row.position.y, row.elevation], row.rotation);
    }
    for (id, row) in model.mep_elements.iter() {
        push(id, named_class("Mep"), &row.storey, &row.name, [0.0; 3], 0.0);
    }
    found.sort_by(|a, b| a.id.cmp(&b.id));
    found
}
//#endregion 🔖️Elements

//#region 🔖️Frames
/// 🧭️ The world frame of a storey: origin and heading of its building, datum at the storey's absolute elevation.
struct Frame {
    origin: [f64; 3],
    yaw: f64,
}

impl Frame {
    fn of(model: &ModelSnapshot, inferred: &ModelInference, storey: &str) -> Self {
        let building = model.storeys.get(storey).and_then(|row| model.buildings.get(&row.building));
        let z = inferred.storey_levels.get(storey).map_or(0.0, |level| level.absolute_elevation);
        building.map_or(Self { origin: [0.0, 0.0, z], yaw: 0.0 }, |row| Self { origin: [row.origin.x, row.origin.y, z], yaw: row.rotation })
    }

    fn place(&self, local: [f64; 3]) -> [f64; 3] {
        let (sin, cos) = self.yaw.sin_cos();
        [self.origin[0] + local[0] * cos - local[1] * sin, self.origin[1] + local[0] * sin + local[1] * cos, self.origin[2] + local[2]]
    }
}

fn transform(translation: [f64; 3], yaw: f64) -> SemioTransform {
    let (sin, cos) = (yaw * 0.5).sin_cos();
    SemioTransform { translation: point(translation), rotation: SemioQuaternion { x: 0.0, y: 0.0, z: sin, w: cos }, scale: SemioPoint3 { x: 1.0, y: 1.0, z: 1.0 } }
}

fn point([x, y, z]: [f64; 3]) -> SemioPoint3 {
    SemioPoint3 { x, y, z }
}
//#endregion 🔖️Frames

//#region 🔖️Losses
/// 🕳️ One warning per collection of the model that no hub carries.
fn dropped(model: &ModelSnapshot, target: &str) -> Vec<Diagnostic> {
    let rows: [(&str, usize); 17] = [
        ("materials", model.materials.len()),
        ("wall, slab, roof, column, beam, window, door, curtain-wall and ceiling types", model.wall_types.len() + model.slab_types.len() + model.roof_types.len() + model.column_types.len() + model.beam_types.len() + model.window_types.len() + model.door_types.len() + model.curtain_wall_types.len() + model.ceiling_types.len()),
        ("grid lines", model.grids.len()),
        ("zones and area schemes", model.zones.len() + model.area_schemes.len()),
        ("space conditions", model.space_conditions.len()),
        ("views, sheets and viewports", model.views.len() + model.sheets.len() + model.viewports.len()),
        ("annotations", model.dimensions.len() + model.tags.len() + model.text_notes.len() + model.leaders.len()),
        ("schedules", model.schedules.len()),
        ("clash sets and rules", model.clash_sets.len() + model.rules.len()),
        ("issues", model.issues.len()),
        ("families and their parameters", model.families.len()),
        ("component overrides", model.component_overrides.len()),
        ("property templates", model.property_templates.len()),
        ("classifications", model.classifications.len()),
        ("design options and worksets", model.option_groups.len() + model.design_options.len() + model.worksets.len()),
        ("element groups", model.groups.len()),
        ("structural supports, load cases and loads", model.supports.len() + model.load_cases.len() + model.loads.len()),
    ];
    rows.into_iter().filter(|(_, count)| *count > 0).map(|(what, count)| loss("bim.hub.export.dropped", format!("{count} {what} have no place in the semio {target} hub"))).collect()
}

fn parametric(target: &str) -> Diagnostic {
    loss("bim.hub.export.parametric", format!("parametric constraints (axes, types, joins, hosting, formulas) are not expressed in the semio {target} hub"))
}
//#endregion 🔖️Losses

//#region 🔖️Model
fn pset_value(value: &PropertyValue, kinds: &mut BTreeSet<&'static str>) -> PsetValue {
    match value {
        PropertyValue::Text { value } => PsetValue::Text { value: value.clone() },
        PropertyValue::Boolean { value } => PsetValue::Boolean { value: *value },
        PropertyValue::Integer { value } => {
            kinds.insert("integer");
            PsetValue::Number { value: f64::from(*value) }
        }
        PropertyValue::Real { value } => PsetValue::Number { value: *value },
        PropertyValue::Length { value } => {
            kinds.insert("length");
            PsetValue::Number { value: *value }
        }
        PropertyValue::Area { value } => {
            kinds.insert("area");
            PsetValue::Number { value: *value }
        }
        PropertyValue::Volume { value } => {
            kinds.insert("volume");
            PsetValue::Number { value: *value }
        }
        PropertyValue::Angle { value } => {
            kinds.insert("angle");
            PsetValue::Number { value: *value }
        }
    }
}

fn psets(model: &ModelSnapshot, element: &Element, kinds: &mut BTreeSet<&'static str>) -> Vec<PropertySet> {
    let mut sets: Vec<PropertySet> = model
        .properties
        .get(&element.id)
        .into_iter()
        .flat_map(|sets| sets.iter())
        .filter(|(name, _)| name.as_str() != SOURCE_SET)
        .map(|(name, rows)| PropertySet { name: name.clone(), properties: rows.iter().map(|(key, value)| Property { key: key.clone(), value: pset_value(value, kinds) }).collect() })
        .collect();
    if !element.name.is_empty() {
        sets.push(PropertySet { name: SOURCE_SET.to_string(), properties: vec![Property { key: "Name".to_string(), value: PsetValue::Text { value: element.name.clone() } }] });
    }
    sets
}

/// 🏛️ The semio `model` of `model`: site, building, storey and space nodes and one element per building element, with placement and property sets.
pub fn to_model(model: &ModelSnapshot, control: &mut IoRunControl<'_, '_>) -> Result<(SemioModelSnapshot, Vec<Diagnostic>), IoError> {
    inferred(model, "ModelIntoSemioModel", |inferred| {
        let mut spatial = Vec::new();
        for (id, site) in model.sites.iter() {
            spatial.push(SpatialNode { id: id.clone(), kind: SpatialKind::Site, name: site.name.clone(), parent_id: None, placement: transform([0.0, 0.0, site.elevation], 0.0) });
        }
        for (id, building) in model.buildings.iter() {
            let elevation = building.elevation + model.sites.get(&building.site).map_or(0.0, |site| site.elevation);
            spatial.push(SpatialNode { id: id.clone(), kind: SpatialKind::Building, name: building.name.clone(), parent_id: Some(building.site.clone()), placement: transform([building.origin.x, building.origin.y, elevation], building.rotation) });
        }
        for (id, storey) in model.storeys.iter() {
            let frame = Frame::of(model, inferred, id);
            spatial.push(SpatialNode { id: id.clone(), kind: SpatialKind::Storey, name: storey.name.clone(), parent_id: Some(storey.building.clone()), placement: transform(frame.origin, frame.yaw) });
        }
        for (id, space) in model.spaces.iter() {
            let seed = match &space.boundary {
                SpaceBoundary::Bounded { seed } => *seed,
                SpaceBoundary::Explicit { outline } => outline.first().map_or(Point2 { x: 0.0, y: 0.0 }, |vertex| vertex.point),
            };
            let frame = Frame::of(model, inferred, &space.storey);
            spatial.push(SpatialNode { id: id.clone(), kind: SpatialKind::Space, name: space.name.clone(), parent_id: Some(space.storey.clone()), placement: transform(frame.place([seed.x, seed.y, 0.0]), frame.yaw) });
        }
        let mut kinds_lost = BTreeSet::new();
        let mut rows = Vec::new();
        let mut relations = Vec::new();
        for element in elements(model) {
            checkpoint(control)?;
            let frame = Frame::of(model, inferred, &element.storey);
            let geometry = match inferred.element_solids.get(&element.id) {
                Some(solid) if !solid.is_empty() => GeometryRef::Mesh { mesh_id: element.id.clone() },
                _ => GeometryRef::None,
            };
            if let Some(opening) = model.openings.get(&element.id) {
                relations.push(ModelRelation { id: format!("void-{}", element.id), kind: RelationKind::VoidsElement, from: opening.host.clone(), to: element.id.clone() });
            }
            rows.push(SemioModelElement {
                psets: psets(model, &element, &mut kinds_lost),
                placement: transform(frame.place(element.local), frame.yaw + element.yaw),
                geometry,
                spatial_id: model.storeys.get(&element.storey).map(|_| element.storey.clone()),
                class: element.class,
                id: element.id,
            });
        }
        let mut diagnostics = dropped(model, "model");
        diagnostics.push(parametric("model"));
        if !model.storeys.is_empty() {
            diagnostics.push(loss("bim.hub.export.storey-levels", "storey levels, heights and cut heights are kept only as the elevation of the storey node"));
        }
        if !kinds_lost.is_empty() {
            diagnostics.push(loss("bim.hub.export.property-kind", format!("the property kinds {} became plain numbers", kinds_lost.into_iter().collect::<Vec<_>>().join(", "))));
        }
        let snapshot = SemioModelSnapshot { spatial, elements: rows, relations, ..SemioModelSnapshot::default() };
        Ok((snapshot, diagnostics))
    })?
}
//#endregion 🔖️Model

//#region 🔖️Mesh
/// 🔺️ The world triangles of one element solid: positions, normals and the triangle groups (material id per group).
struct Body {
    id: String,
    positions: Vec<[f64; 3]>,
    normals: Vec<[f64; 3]>,
    triangles: Vec<([u32; 3], usize)>,
    materials: Vec<String>,
}

fn bodies(model: &ModelSnapshot, inferred: &ModelInference, control: &mut IoRunControl<'_, '_>) -> Result<(Vec<Body>, Vec<Diagnostic>), IoError> {
    let mut found = Vec::new();
    let mut without = Vec::new();
    for element in elements(model) {
        checkpoint(control)?;
        let Some(solid) = inferred.element_solids.get(&element.id).filter(|solid| !solid.is_empty()) else {
            without.push(element.id);
            continue;
        };
        let (sin, cos) = solid.placement.rotation.sin_cos();
        let turn = |x: f64, y: f64| [x * cos - y * sin, x * sin + y * cos];
        let positions = solid.positions.chunks_exact(3).map(|p| {
            let [x, y] = turn(p[0], p[1]);
            [x + solid.placement.x, y + solid.placement.y, p[2] + solid.placement.z]
        });
        let normals = solid.normals.chunks_exact(3).map(|n| {
            let [x, y] = turn(n[0], n[1]);
            [x, y, n[2]]
        });
        let triangles = solid.indices.chunks_exact(3).enumerate().map(|(triangle, c)| ([c[0], c[1], c[2]], solid.face_groups.get(triangle).map_or(0, |group| *group as usize))).collect();
        found.push(Body { id: element.id, positions: positions.collect(), normals: normals.collect(), triangles, materials: solid.groups.iter().map(|group| group.material.clone()).collect() });
    }
    let diagnostics = (!without.is_empty()).then(|| loss("bim.hub.export.no-geometry", format!("{} elements have no solid: {}", without.len(), without.join(", ")))).into_iter().collect();
    Ok((found, diagnostics))
}

/// 🥽️ The semio `mesh` of `model`: one mesh per element (id = element id), one primitive per material, world coordinates.
pub fn to_mesh(model: &ModelSnapshot, control: &mut IoRunControl<'_, '_>) -> Result<(SemioMeshSnapshot, Vec<Diagnostic>), IoError> {
    let (bodies, mut diagnostics) = inferred(model, "ModelIntoSemioMesh", |inferred| bodies(model, inferred, control))??;
    let mut used = BTreeSet::new();
    let meshes = bodies
        .into_iter()
        .map(|body| {
            let mut primitives: BTreeMap<String, (SemioPrimitive, BTreeMap<u32, u32>)> = BTreeMap::new();
            for (corners, group) in &body.triangles {
                let material = body.materials.get(*group).filter(|id| model.materials.contains_key(id.as_str())).cloned().unwrap_or_default();
                let (primitive, numbers) = primitives.entry(material.clone()).or_insert_with(|| {
                    let material_id = (!material.is_empty()).then(|| material.clone());
                    (SemioPrimitive { id: format!("{}/{material}", body.id), topology: SemioTopology::Triangles, positions: Vec::new(), normals: Vec::new(), uvs: Vec::new(), colors: Vec::new(), indices: Vec::new(), material_id }, BTreeMap::new())
                });
                for corner in corners {
                    let number = *numbers.entry(*corner).or_insert_with(|| {
                        primitive.positions.push(point(body.positions[*corner as usize]));
                        primitive.normals.push(point(body.normals[*corner as usize]));
                        (primitive.positions.len() - 1) as u32
                    });
                    primitive.indices.push(number);
                }
            }
            used.extend(primitives.keys().filter(|id| !id.is_empty()).cloned());
            SemioMesh { id: body.id, primitives: primitives.into_values().map(|(primitive, _)| primitive).collect() }
        })
        .collect();
    let materials = used
        .iter()
        .filter_map(|id| model.materials.get(id).map(|material| SemioMaterial { id: id.clone(), base_color: SemioRgba { r: material.color.r as f32, g: material.color.g as f32, b: material.color.b as f32, a: 1.0 }, metallic: 0.0, roughness: 1.0, base_color_texture: None, metallic_roughness_texture: None, normal_texture: None, occlusion_texture: None, emissive_texture: None }))
        .collect();
    diagnostics.extend(dropped(model, "mesh"));
    diagnostics.push(parametric("mesh"));
    diagnostics.push(loss("bim.hub.export.semantics", "the spatial hierarchy, element classes, names and properties are not expressed in a mesh; curved faces are tessellated"));
    Ok((SemioMeshSnapshot { meshes, materials, ..SemioMeshSnapshot::default() }, diagnostics))
}
//#endregion 🔖️Mesh

//#region 🔖️Brep
const WELD: f64 = 1e-6;

/// 🧷️ Welds the corners of `triangles` by position and drops the triangles that collapse.
fn weld(body: &Body, triangles: &[[u32; 3]]) -> (Vec<[f64; 3]>, Vec<[usize; 3]>) {
    let mut numbers: BTreeMap<[i64; 3], usize> = BTreeMap::new();
    let mut points = Vec::new();
    let faces = triangles
        .iter()
        .filter_map(|corners| {
            let face = corners.map(|corner| {
                let at = body.positions[corner as usize];
                *numbers.entry(at.map(|value| (value / WELD).round() as i64)).or_insert_with(|| {
                    points.push(at);
                    points.len() - 1
                })
            });
            (face[0] != face[1] && face[1] != face[2] && face[2] != face[0]).then_some(face)
        })
        .collect();
    (points, faces)
}

/// 🔒️ A triangle set is a closed oriented surface when every directed edge occurs once and its reverse occurs once.
fn closed(faces: &[[usize; 3]]) -> bool {
    let mut edges = BTreeSet::new();
    !faces.is_empty() && faces.iter().all(|[a, b, c]| [(*a, *b), (*b, *c), (*c, *a)].into_iter().all(|edge| edges.insert(edge))) && edges.iter().all(|(a, b)| edges.contains(&(*b, *a)))
}

struct Builder {
    brep: SemioBrepSnapshot,
    label: u64,
}

impl Builder {
    fn next(&mut self) -> String {
        self.label += 1;
        self.label.to_string()
    }

    fn shell(&mut self, points: &[[f64; 3]], faces: &[[usize; 3]], solid: bool) {
        let vertices: Vec<String> = points
            .iter()
            .map(|at| {
                let id = self.next();
                self.brep.vertices.push(BrepVertex { id: id.clone(), point: point(*at), tol: WELD });
                id
            })
            .collect();
        let mut edges: BTreeMap<(usize, usize), String> = BTreeMap::new();
        let mut shell = Vec::with_capacity(faces.len());
        for face in faces {
            let ring = [0, 1, 2]
                .map(|corner| {
                    let (a, b) = (face[corner], face[(corner + 1) % 3]);
                    let key = (a.min(b), a.max(b));
                    let id = match edges.get(&key) {
                        Some(id) => id.clone(),
                        None => {
                            let id = self.next();
                            let (from, to) = (points[key.0], points[key.1]);
                            self.brep.edges.push(BrepEdge { id: id.clone(), start_vertex: vertices[key.0].clone(), end_vertex: vertices[key.1].clone(), curve: BrepCurve::Line { origin: point(from), direction: point([to[0] - from[0], to[1] - from[1], to[2] - from[2]]) }, tol: WELD });
                            edges.insert(key, id.clone());
                            id
                        }
                    };
                    BrepLoopEdge { edge: id, orientation: a < b }
                })
                .to_vec();
            let (ring_id, face_id) = (self.next(), self.next());
            let [a, b, c] = face.map(|corner| points[corner]);
            let (u, v) = ([b[0] - a[0], b[1] - a[1], b[2] - a[2]], [c[0] - a[0], c[1] - a[1], c[2] - a[2]]);
            let normal = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
            let length = normal.iter().map(|value| value * value).sum::<f64>().sqrt().max(f64::MIN_POSITIVE);
            self.brep.loops.push(BrepLoop { id: ring_id.clone(), edges: ring });
            self.brep.faces.push(BrepFace { id: face_id.clone(), outer_loop: ring_id, inner_loops: Vec::new(), surface: BrepSurface::Plane { origin: point(a), normal: point(normal.map(|value| value / length)) }, orientation: true, tol: WELD });
            shell.push(BrepShellFace { face: face_id, orientation: true });
        }
        let shell_id = self.next();
        self.brep.shells.push(BrepShell { id: shell_id.clone(), faces: shell });
        if solid {
            let id = self.next();
            self.brep.solids.push(BrepSolid { id, shells: vec![BrepSolidShell { shell: shell_id, is_void: false }] });
        }
    }
}

/// 🧊️ The faceted semio `brep` of `model`: planar triangle faces with shared vertices and edges, one solid per closed element (or per closed material group of it), an open shell otherwise.
pub fn to_brep(model: &ModelSnapshot, control: &mut IoRunControl<'_, '_>) -> Result<(SemioBrepSnapshot, Vec<Diagnostic>), IoError> {
    let (bodies, mut diagnostics) = inferred(model, "ModelIntoSemioBrep", |inferred| bodies(model, inferred, control))??;
    let mut builder = Builder { brep: SemioBrepSnapshot::default(), label: 0 };
    let mut open = Vec::new();
    for body in &bodies {
        checkpoint(control)?;
        let all: Vec<[u32; 3]> = body.triangles.iter().map(|(corners, _)| *corners).collect();
        let (points, faces) = weld(body, &all);
        if closed(&faces) {
            builder.shell(&points, &faces, true);
            continue;
        }
        let mut groups: BTreeMap<usize, Vec<[u32; 3]>> = BTreeMap::new();
        body.triangles.iter().for_each(|(corners, group)| groups.entry(*group).or_default().push(*corners));
        let parts: Vec<_> = groups.values().map(|corners| weld(body, corners)).collect();
        if parts.iter().all(|(_, faces)| closed(faces)) {
            parts.iter().for_each(|(points, faces)| builder.shell(points, faces, true));
        } else {
            open.push(body.id.clone());
            builder.shell(&points, &faces, false);
        }
    }
    builder.brep.next_label = builder.label + 1;
    if !open.is_empty() {
        diagnostics.push(loss("bim.hub.export.open-shell", format!("{} elements are not closed surfaces and became open shells: {}", open.len(), open.join(", "))));
    }
    diagnostics.extend(dropped(model, "brep"));
    diagnostics.push(parametric("brep"));
    diagnostics.push(loss("bim.hub.export.semantics", "element ids, classes, names, properties, materials and the spatial hierarchy are not expressed in a brep; curved faces are faceted"));
    Ok((builder.brep, diagnostics))
}
//#endregion 🔖️Brep

//#region 🔖️Table
fn float(value: f64) -> SemioValue {
    SemioValue::Float { lexeme: format!("{value}") }
}

fn text(value: &str) -> SemioValue {
    SemioValue::Str { value: value.to_string() }
}

fn kind_of(value: &SemioValue) -> Option<SemioTableCellKind> {
    match value {
        SemioValue::Null => None,
        SemioValue::Bool { .. } => Some(SemioTableCellKind::Bool),
        SemioValue::Float { .. } => Some(SemioTableCellKind::Float),
        _ => Some(SemioTableCellKind::Str),
    }
}

/// 📊️ The element schedule of `model`: id, class, name, storey, building, world position, volume, surface area and one column per property (`set.name`).
pub fn to_table(model: &ModelSnapshot, control: &mut IoRunControl<'_, '_>) -> Result<(SemioTableSnapshot, Vec<Diagnostic>), IoError> {
    let rows = inferred(model, "ModelIntoSemioTable", |inferred| {
        let mut rows = Vec::new();
        for element in elements(model) {
            checkpoint(control)?;
            let at = Frame::of(model, inferred, &element.storey).place(element.local);
            let solid = inferred.element_solids.get(&element.id).filter(|solid| !solid.is_empty());
            let storey = model.storeys.get(&element.storey);
            let building = storey.and_then(|row| model.buildings.get(&row.building));
            let fixed = vec![
                text(&element.id),
                text(class_name(&element.class)),
                text(&element.name),
                text(storey.map_or("", |row| &row.name)),
                text(building.map_or("", |row| &row.name)),
                float(at[0]),
                float(at[1]),
                float(at[2]),
                solid.map_or(SemioValue::Null, |solid| float(solid.volume)),
                solid.map_or(SemioValue::Null, |solid| float(solid.area)),
            ];
            let properties: BTreeMap<String, SemioValue> = model
                .properties
                .get(&element.id)
                .into_iter()
                .flat_map(|sets| sets.iter())
                .filter(|(set, _)| set.as_str() != SOURCE_SET)
                .flat_map(|(set, rows)| rows.iter().map(move |(name, value)| (format!("{set}.{name}"), value)))
                .map(|(key, value)| {
                    let cell = match pset_value(value, &mut BTreeSet::new()) {
                        PsetValue::Text { value } => SemioValue::Str { value },
                        PsetValue::Number { value } => float(value),
                        PsetValue::Boolean { value } => SemioValue::Bool { value },
                    };
                    (key, cell)
                })
                .collect();
            rows.push((fixed, properties));
        }
        Ok::<_, IoError>(rows)
    })??;
    let fixed = [("id", SemioTableCellKind::Str), ("class", SemioTableCellKind::Str), ("name", SemioTableCellKind::Str), ("storey", SemioTableCellKind::Str), ("building", SemioTableCellKind::Str), ("x", SemioTableCellKind::Float), ("y", SemioTableCellKind::Float), ("z", SemioTableCellKind::Float), ("volume", SemioTableCellKind::Float), ("area", SemioTableCellKind::Float)];
    let keys: BTreeSet<String> = rows.iter().flat_map(|(_, properties)| properties.keys().cloned()).collect();
    let mut columns: Vec<SemioTableColumn> = fixed.into_iter().map(|(name, kind)| SemioTableColumn { name: name.to_string(), kind }).collect();
    columns.extend(keys.iter().map(|key| {
        let kinds: Vec<SemioTableCellKind> = rows.iter().filter_map(|(_, properties)| properties.get(key).and_then(kind_of)).collect();
        let kind = kinds.first().copied().filter(|first| kinds.iter().all(|kind| kind == first)).unwrap_or(SemioTableCellKind::Str);
        SemioTableColumn { name: key.clone(), kind }
    }));
    let rows = rows.into_iter().map(|(mut cells, properties)| {
        cells.extend(keys.iter().map(|key| properties.get(key).cloned().unwrap_or(SemioValue::Null)));
        SemioTableRow { cells }
    });
    let mut diagnostics = dropped(model, "table");
    diagnostics.push(parametric("table"));
    diagnostics.push(loss("bim.hub.export.geometry", "a table keeps the position, volume and area of an element but neither its geometry nor property units"));
    Ok((SemioTableSnapshot { columns, rows: rows.collect(), ..SemioTableSnapshot::default() }, diagnostics))
}
//#endregion 🔖️Table

//#region 🔖️Serializers
macro_rules! serializer {
    ($(#[$doc:meta])* $name:ident, $into:expr, $convert:ident) => {
        $(#[$doc])*
        pub struct $name;

        impl Serializer<ModelSnapshot> for $name {
            const INTO: Dialect = $into;
            const FIDELITY: IoFidelity = IoFidelity::Lossy;
            async fn serialize(from: &ModelSnapshot, _: &ArchiveChildren, control: &mut IoRunControl<'_, '_>) -> IoResult<IoPayload> {
                let (snapshot, diagnostics) = $convert(from, control)?;
                packed(&snapshot, diagnostics)
            }
        }
    };
}

serializer!(/// 🏛️ BIM -> semio `model`.
    ModelIntoSemioModel, MODEL, to_model);
serializer!(/// 🥽️ BIM -> semio `mesh`.
    ModelIntoSemioMesh, MESH, to_mesh);
serializer!(/// 🧊️ BIM -> semio `brep`.
    ModelIntoSemioBrep, BREP, to_brep);
serializer!(/// 📊️ BIM -> semio `table`.
    ModelIntoSemioTable, TABLE, to_table);
//#endregion 🔖️Serializers
