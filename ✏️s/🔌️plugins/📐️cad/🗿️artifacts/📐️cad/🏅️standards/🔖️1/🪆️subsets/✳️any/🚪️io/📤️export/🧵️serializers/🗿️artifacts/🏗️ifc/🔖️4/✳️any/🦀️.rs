//! 🏗️ Triangulated CAD model → IFC4: one building element proxy per solid as a tessellated face set in metres, with its layer and colour, written by stdio's Part 21 codec.

use semio_s_artifact_stdio_contract::part21::{write_part21, Part21Builder, Part21Decimal, Part21Header, Part21Value};
use semio_s_artifact_stdio_semio_mesh::schema::snapshot::SemioMeshSnapshot;
use std::collections::BTreeMap;
use Part21Value::{Derived, Enum, Int, List, Ref, Str, Unset};

fn real(value: f64) -> Part21Value {
    Part21Value::Real(Part21Decimal::from_f64(value))
}

/// 🆔️ A stable 22-character IFC GlobalId of `seed` (two FNV-1a 64 digests in the IFC base-64 alphabet).
fn global_id(seed: &str) -> Part21Value {
    const ALPHABET: &[u8; 64] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz_$";
    let digest = |basis: u64| seed.bytes().fold(basis, |hash, byte| (hash ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3));
    let value = (u128::from(digest(0xcbf2_9ce4_8422_2325)) << 64) | u128::from(digest(0x9e37_79b9_7f4a_7c15));
    Str((0..22).map(|at| char::from(ALPHABET[((value >> (126 - 6 * at)) & 63) as usize])).collect())
}

/// 📤️ The IFC4 file bytes of `mesh`; `layers` follows `mesh.meshes`, a shorter list leaves the rest without a layer.
pub fn serialize_mesh(mesh: &SemioMeshSnapshot, layers: &[Option<String>]) -> Option<Vec<u8>> {
    let mut file = Part21Builder::new();
    let unit = file.alloc("IFCSIUNIT", vec![Derived, Enum("LENGTHUNIT".into()), Unset, Enum("METRE".into())]);
    let units = file.alloc("IFCUNITASSIGNMENT", vec![List(vec![Ref(unit)])]);
    let origin = file.alloc("IFCCARTESIANPOINT", vec![List(vec![real(0.0), real(0.0), real(0.0)])]);
    let axes = file.alloc("IFCAXIS2PLACEMENT3D", vec![Ref(origin), Unset, Unset]);
    let context = file.alloc("IFCGEOMETRICREPRESENTATIONCONTEXT", vec![Unset, Str("Model".into()), Int(3), real(1.0e-5), Ref(axes), Unset]);
    let project = file.alloc("IFCPROJECT", vec![global_id("project"), Unset, Str("CAD".into()), Unset, Unset, Unset, Unset, List(vec![Ref(context)]), Ref(units)]);
    let placement = file.alloc("IFCLOCALPLACEMENT", vec![Unset, Ref(axes)]);
    let site = file.alloc("IFCSITE", vec![global_id("site"), Unset, Str("Site".into()), Unset, Unset, Ref(placement), Unset, Unset, Enum("ELEMENT".into()), Unset, Unset, Unset, Unset, Unset]);
    file.alloc("IFCRELAGGREGATES", vec![global_id("aggregates"), Unset, Unset, Unset, Ref(project), List(vec![Ref(site)])]);
    let mut elements = Vec::new();
    let mut layered = BTreeMap::<&str, Vec<Part21Value>>::new();
    for (at, part) in mesh.meshes.iter().enumerate() {
        let mut points = Vec::new();
        let mut triangles = Vec::new();
        for primitive in &part.primitives {
            let base = points.len();
            points.extend(primitive.positions.iter().map(|point| List(vec![real(point.x), real(point.y), real(point.z)])));
            let indices: Vec<usize> = if primitive.indices.is_empty() { (0..primitive.positions.len()).collect() } else { primitive.indices.iter().map(|index| *index as usize).collect() };
            triangles.extend(indices.chunks_exact(3).map(|corners| List(corners.iter().map(|index| Int((base + index + 1) as i64)).collect())));
        }
        let list = file.alloc("IFCCARTESIANPOINTLIST3D", vec![List(points)]);
        let faces = file.alloc("IFCTRIANGULATEDFACESET", vec![Ref(list), Unset, Unset, List(triangles), Unset]);
        let material = part.primitives.iter().find_map(|primitive| primitive.material_id.as_ref()).and_then(|id| mesh.materials.iter().find(|material| &material.id == id));
        if let Some(material) = material {
            let srgb = |linear: f32| {
                let linear = f64::from(linear);
                if linear <= 0.003_130_8 { linear * 12.92 } else { 1.055 * linear.powf(1.0 / 2.4) - 0.055 }
            };
            let colour = file.alloc("IFCCOLOURRGB", vec![Unset, real(srgb(material.base_color.r)), real(srgb(material.base_color.g)), real(srgb(material.base_color.b))]);
            let shading = file.alloc("IFCSURFACESTYLESHADING", vec![Ref(colour), real(0.0)]);
            let style = file.alloc("IFCSURFACESTYLE", vec![Str(material.id.clone()), Enum("BOTH".into()), List(vec![Ref(shading)])]);
            file.alloc("IFCSTYLEDITEM", vec![Ref(faces), List(vec![Ref(style)]), Unset]);
        }
        let representation = file.alloc("IFCSHAPEREPRESENTATION", vec![Ref(context), Str("Body".into()), Str("Tessellation".into()), List(vec![Ref(faces)])]);
        let shape = file.alloc("IFCPRODUCTDEFINITIONSHAPE", vec![Unset, Unset, List(vec![Ref(representation)])]);
        let element = file.alloc("IFCBUILDINGELEMENTPROXY", vec![global_id(&format!("element-{at}-{}", part.id)), Unset, Str(part.id.clone()), Unset, Unset, Ref(placement), Ref(shape), Unset, Unset]);
        elements.push(Ref(element));
        if let Some(Some(layer)) = layers.get(at) {
            layered.entry(layer.as_str()).or_default().push(Ref(representation));
        }
    }
    if elements.is_empty() {
        return None;
    }
    file.alloc("IFCRELCONTAINEDINSPATIALSTRUCTURE", vec![global_id("contains"), Unset, Unset, Unset, List(elements), Ref(site)]);
    for (layer, representations) in layered {
        file.alloc("IFCPRESENTATIONLAYERASSIGNMENT", vec![Str(layer.into()), Unset, List(representations), Unset]);
    }
    let text = |value: &str| Str(value.into());
    let header = Part21Header {
        file_description: vec![List(vec![text("ViewDefinition [ReferenceView_V1.2]")]), text("2;1")],
        file_name: vec![text("cad.ifc"), text("1970-01-01T00:00:00"), List(vec![text("")]), List(vec![text("")]), text("semio"), text("semio"), text("")],
        file_schema: vec![List(vec![text("IFC4")])],
    };
    Some(write_part21(&file.build(header)).into_bytes())
}
