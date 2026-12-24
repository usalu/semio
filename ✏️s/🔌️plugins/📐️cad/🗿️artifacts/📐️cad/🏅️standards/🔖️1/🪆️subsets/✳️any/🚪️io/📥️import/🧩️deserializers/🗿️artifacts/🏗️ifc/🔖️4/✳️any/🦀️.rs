//! 🏗️ IFC → CAD objects: stdio's Part 21 codec reads the file, stdio's IFC geometry projector resolves each product's representation, one object per product and representation, in metres.

use crate::import_objects::{describe, hex_color, is_placeholder, CAD_IMPORT_MAXIMUM_OBJECTS};
use crate::{CadImportedLayer, CadImportedObject};
use semio_s_artifact_stdio_contract::part21::{parse_part21, Part21Document, Part21Value};
use semio_s_artifact_stdio_ifc_geometry::graph::{GeometryConstituent, GeometryEntity, GeometryGraph, GeometryStandard};
use semio_s_artifact_stdio_ifc_geometry::units::{LengthUnitControl, LengthUnitLimits, LengthUnitResult, LengthUnitWork};
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint3;
use semio_s_artifact_stdio_semio_mesh::schema::snapshot::{SemioMesh, SemioMeshSnapshot, SemioPrimitive, SemioTopology, STDIO_SEMIOMESH_DOCUMENT_SCHEMA};
use std::collections::BTreeMap;

struct Graph<'a>(&'a Part21Document);

impl GeometryGraph for Graph<'_> {
    type Value = Part21Value;

    fn standard(&self) -> GeometryStandard {
        let schema = self.0.header.file_schema.first().and_then(Part21Value::as_list).and_then(|names| names.first()).and_then(Part21Value::as_str);
        if schema.is_some_and(|name| name.to_ascii_uppercase().starts_with("IFC2X3")) { GeometryStandard::Ifc2x3 } else { GeometryStandard::Ifc4 }
    }

    fn len(&self) -> usize {
        self.0.instances.len()
    }

    fn source_identity(&self) -> usize {
        std::ptr::from_ref(self.0) as usize
    }

    fn entity(&self, index: usize) -> Option<GeometryEntity<'_, Self::Value>> {
        let instance = self.0.instances.get(index)?;
        let (name, args) = instance.entities.first()?;
        Some(GeometryEntity { id: instance.id, name, args, constituent_count: instance.entities.len() })
    }

    fn constituent(&self, instance: usize, index: usize) -> Option<GeometryConstituent<'_, Self::Value>> {
        let (name, args) = self.0.instances.get(instance)?.entities.get(index)?;
        Some(GeometryConstituent { name, args })
    }
}

/// 📏️ Metres per source unit of the project; `None` when the file declares no readable length unit.
fn metres_per_unit(graph: &Graph<'_>) -> Option<f64> {
    let project = graph.0.instances.iter().find(|instance| instance.entity("IFCPROJECT").is_some())?.id;
    let mut work = LengthUnitWork::new(project, 0, LengthUnitLimits::default());
    loop {
        match work.advance(graph, 0, 4096, &mut |_| LengthUnitControl::Continue) {
            LengthUnitResult::Pending => {}
            LengthUnitResult::Resolved { metres_per_unit, .. } => return Some(metres_per_unit),
            _ => return None,
        }
    }
}

fn references(value: &Part21Value, into: &mut Vec<u64>) {
    match value {
        Part21Value::Ref(id) => into.push(*id),
        Part21Value::List(items) | Part21Value::Typed { items, .. } => items.iter().for_each(|item| references(item, into)),
        _ => {}
    }
}

/// 🎨️ The colour the style instance `id` leads to.
fn colour_of(instances: &BTreeMap<u64, &[(String, Vec<Part21Value>)]>, id: u64, depth: usize) -> Option<String> {
    let (name, args) = instances.get(&id)?.first()?;
    if name == "IFCCOLOURRGB" {
        let channel = |at: usize| args.get(at).and_then(Part21Value::as_real);
        return Some(hex_color([channel(1)?, channel(2)?, channel(3)?]));
    }
    if depth == 0 {
        return None;
    }
    let mut next = Vec::new();
    args.iter().for_each(|value| references(value, &mut next));
    next.into_iter().find_map(|id| colour_of(instances, id, depth - 1))
}

/// 🏷️ The styled colour of each representation item and the presentation layer of each representation or item.
fn presentation(document: &Part21Document) -> (BTreeMap<u64, String>, BTreeMap<u64, String>) {
    let instances: BTreeMap<u64, &[(String, Vec<Part21Value>)]> = document.instances.iter().map(|instance| (instance.id, instance.entities.as_slice())).collect();
    let (mut colors, mut layers) = (BTreeMap::new(), BTreeMap::new());
    for entities in instances.values() {
        let Some((name, args)) = entities.first() else { continue };
        if name == "IFCSTYLEDITEM" {
            let item = args.first().and_then(Part21Value::as_ref_id);
            let mut styles = Vec::new();
            args.iter().skip(1).for_each(|value| references(value, &mut styles));
            if let (Some(item), Some(color)) = (item, styles.into_iter().find_map(|style| colour_of(&instances, style, 8))) {
                colors.insert(item, color);
            }
        } else if name == "IFCPRESENTATIONLAYERASSIGNMENT" {
            if let Some(layer) = args.first().and_then(Part21Value::as_str) {
                let mut items = Vec::new();
                args.get(2).into_iter().for_each(|value| references(value, &mut items));
                layers.extend(items.into_iter().map(|item| (item, layer.to_string())));
            }
        }
    }
    (colors, layers)
}

/// 🧊️ Imports every product of the exchange that has geometry, with its name, layer and colour; `None` when none has any.
pub fn deserialize_objects(text: &str) -> Option<Vec<CadImportedObject>> {
    let document = parse_part21(text).ok()?;
    let graph = Graph(&document);
    let scene = semio_s_artifact_stdio_ifc_geometry::project(&graph);
    let scale = metres_per_unit(&graph);
    let factor = scale.unwrap_or(1.0);
    let (colors, layers) = presentation(&document);
    let items = |representation: u64| {
        let mut items = vec![representation];
        document.instance(representation).and_then(|instance| instance.entities.first()).and_then(|(_, args)| args.get(3)).into_iter().for_each(|value| references(value, &mut items));
        items
    };
    let mut objects = Vec::new();
    for mesh in scene.meshes.iter().filter(|mesh| !mesh.triangles.is_empty()).take(CAD_IMPORT_MAXIMUM_OBJECTS) {
        let positions = mesh.vertices.iter().map(|[x, y, z]| SemioPoint3 { x: x * factor, y: y * factor, z: z * factor }).collect();
        let primitive = SemioPrimitive { id: "mesh-0-prim-0".into(), topology: SemioTopology::Triangles, positions, normals: Vec::new(), uvs: Vec::new(), colors: Vec::new(), indices: mesh.triangles.iter().flatten().copied().collect(), material_id: None };
        let snapshot = SemioMeshSnapshot { schema: STDIO_SEMIOMESH_DOCUMENT_SCHEMA.into(), meshes: vec![SemioMesh { id: "mesh-0".into(), primitives: vec![primitive] }], materials: Vec::new(), textures: Vec::new() };
        let mut object = crate::mesh_object(snapshot, "object-ifc")?;
        let items = items(mesh.representation);
        let name = Some(mesh.label.as_str()).filter(|label| !label.starts_with("IFC") && !is_placeholder(label));
        describe(&mut object, name, objects.len() + 1, items.iter().find_map(|item| colors.get(item)).map(String::as_str));
        object.layer = items.iter().find_map(|item| layers.get(item)).map(|name| CadImportedLayer { name: name.clone(), color: None });
        objects.push(object);
    }
    let skipped = scene.issues.len() + scene.meshes.len().saturating_sub(CAD_IMPORT_MAXIMUM_OBJECTS);
    let first = objects.first_mut()?;
    first.skipped = skipped;
    first.assumed_unit = scale.is_none();
    Some(objects)
}
