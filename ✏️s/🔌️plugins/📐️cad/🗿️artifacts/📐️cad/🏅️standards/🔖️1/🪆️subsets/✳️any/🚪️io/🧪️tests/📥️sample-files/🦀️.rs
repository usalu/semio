//! 📥️ Files written by third-party libraries import as the named, coloured, metre-sized objects the language-neutral sample table lists.

use super::*;
use semio_framework_3d_brep_engine::{Brep, BrepKernel};
use semio_s_artifact_cad_cad_model::geometry::CadStyling;

const SAMPLES: &str = include_str!("../../../🧪️tests/🧫️fixtures/📥️import-samples/🔣️.json");

fn sample(file: &str) -> &'static [u8] {
    match file {
        "🧱️two-parts.obj" => include_bytes!("../../../📚️examples/🖼️assets/📥️samples/🧱️two-parts.obj"),
        "🧱️two-parts.glb" => include_bytes!("../../../📚️examples/🖼️assets/📥️samples/🧱️two-parts.glb"),
        "🧱️wall.stl" => include_bytes!("../../../📚️examples/🖼️assets/📥️samples/🧱️wall.stl"),
        "🧱️wall.ply" => include_bytes!("../../../📚️examples/🖼️assets/📥️samples/🧱️wall.ply"),
        "🧱️opencascade-solid.step" => include_bytes!("../../../📚️examples/🖼️assets/📥️samples/🧱️opencascade-solid.step"),
        other => panic!("no sample {other}"),
    }
}

fn imported(name: &str, bytes: &[u8]) -> Vec<CadImportedObject> {
    import_cad_objects_by_extension(name, &DslValue::Bytes(bytes.to_vec())).unwrap_or_else(|| panic!("{name}: not read"))
}

fn text_property<'a>(object: &'a CadImportedObject, key: &str) -> Option<&'a str> {
    use semio_s_artifact_stdio_semio_model::schema::snapshot::PsetValue;
    object.element.psets.iter().flat_map(|set| &set.properties).find(|property| property.key == key).and_then(|property| match &property.value {
        PsetValue::Text { value } => Some(value.as_str()),
        _ => None,
    })
}

fn size(object: &CadImportedObject) -> [f64; 3] {
    let mut min = [f64::INFINITY; 3];
    let mut max = [f64::NEG_INFINITY; 3];
    for vertex in &object.geometry.vertices {
        for (axis, value) in [vertex.point.x, vertex.point.y, vertex.point.z].into_iter().enumerate() {
            min[axis] = min[axis].min(value);
            max[axis] = max[axis].max(value);
        }
    }
    [max[0] - min[0], max[1] - min[1], max[2] - min[2]]
}

fn assert_size(object: &CadImportedObject, expected: [f64; 3], label: &str) {
    for (axis, expected) in expected.into_iter().enumerate() {
        assert!((size(object)[axis] - expected).abs() < 1e-4, "{label}: extent {axis} is {}, expected {expected}", size(object)[axis]);
    }
}

#[test]
fn every_third_party_sample_imports_as_the_table_says() {
    let table: serde_json::Value = serde_json::from_str(SAMPLES).expect("sample table");
    for case in table["samples"].as_array().expect("samples") {
        let file = case["file"].as_str().expect("file");
        let objects = imported(file, sample(file));
        let expected = case["objects"].as_array().expect("objects");
        assert_eq!(objects.len(), expected.len(), "{file}");
        for (object, expected) in objects.iter().zip(expected) {
            assert_eq!(text_property(object, "label"), expected["name"].as_str(), "{file}");
            assert_eq!(text_property(object, "color"), expected["color"].as_str(), "{file}");
            assert_size(object, std::array::from_fn(|axis| expected["size"][axis].as_f64().expect("size")), file);
        }
    }
}

/// 🖋️ A DXF the `dxf` crate writes with two layers becomes one object per layer, on a layer of that name.
#[test]
fn a_dxf_from_the_dxf_crate_keeps_its_layers() {
    let mut drawing = dxf::Drawing::new();
    for (layer, depth) in [("Walls", 0.3), ("Slabs", 3.0)] {
        let corner = |x: u8, y: u8, z: u8| dxf::Point::new(4.0 * f64::from(x), depth * f64::from(y), 2.0 * f64::from(z));
        for face in [[[0, 0, 0], [0, 1, 0], [1, 1, 0], [1, 0, 0]], [[0, 0, 1], [1, 0, 1], [1, 1, 1], [0, 1, 1]], [[0, 0, 0], [1, 0, 0], [1, 0, 1], [0, 0, 1]], [[1, 0, 0], [1, 1, 0], [1, 1, 1], [1, 0, 1]], [[1, 1, 0], [0, 1, 0], [0, 1, 1], [1, 1, 1]], [[0, 1, 0], [0, 0, 0], [0, 0, 1], [0, 1, 1]]] {
            let [a, b, c, d] = face.map(|[x, y, z]| corner(x, y, z));
            let mut entity = dxf::entities::Entity::new(dxf::entities::EntityType::Face3D(dxf::entities::Face3D { first_corner: a, second_corner: b, third_corner: c, fourth_corner: d, ..Default::default() }));
            entity.common.layer = layer.to_string();
            drawing.add_entity(entity);
        }
    }
    let mut bytes = Vec::new();
    drawing.save(&mut bytes).expect("dxf crate writes");
    let objects = imported("layers.dxf", &bytes);
    let layers: Vec<&str> = objects.iter().map(|object| object.layer.as_ref().expect("layered").name.as_str()).collect();
    assert_eq!(layers, ["Walls", "Slabs"]);
    assert_size(&objects[0], [4.0, 0.3, 2.0], "Walls");
    assert_size(&objects[1], [4.0, 3.0, 2.0], "Slabs");
}

/// 📏️ STEP states metres, so a box of 2 × 3 × 4 model units reads as 2 × 3 × 4 m elsewhere, and comes back the same size.
#[test]
fn step_export_declares_metres() {
    let mut kernel = Brep::new();
    let solid = kernel.box_prim(2.0, 3.0, 4.0).expect("box");
    let export = export_solids_as(&mut kernel, std::slice::from_ref(&solid), "step", "box").expect("step");
    let DslValue::String(text) = export.data else { panic!("text") };
    let flat: String = text.chars().filter(|character| !character.is_whitespace()).collect();
    assert!(flat.contains("SI_UNIT($,.METRE.)") && !flat.contains("SI_UNIT(.MILLI.,.METRE.)"), "{text}");
    assert_size(&imported("box.step", text.as_bytes())[0], [2.0, 3.0, 4.0], "step");
}

/// 🎨️ A colour survives STEP and GLB: what is exported on a solid is what the import records on its object.
#[test]
fn a_colour_survives_step_and_glb() {
    for (format, name) in [("step", "box.step"), ("glb", "box.glb")] {
        let mut kernel = Brep::new();
        let solid = kernel.box_prim(1.0, 1.0, 1.0).expect("box");
        let styling = CadStyling { color: Some("#336699".into()), ..Default::default() };
        let export = export_styled_solids_as(&mut kernel, std::slice::from_ref(&solid), std::slice::from_ref(&styling), format, "box").expect(format);
        let DslValue::String(data) = export.data else { panic!("{format}") };
        let bytes = if export.encoding.is_some() { base64_codec::base64_standard_decode(&data).expect("base64") } else { data.into_bytes() };
        assert_eq!(text_property(&imported(name, &bytes)[0], "color"), Some("#336699"), "{format}");
    }
}

/// 📣️ Every fixture case says in English and German exactly what that import does not carry.
#[test]
fn import_losses_match_the_table_in_both_languages() {
    use crate::import_admission::{cad_import_losses, CadImportFormat};
    let table: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/📣️import-notices/🔣️.json")).expect("import notices");
    for case in table["cases"].as_array().expect("cases") {
        let format = CadImportFormat::ALL.into_iter().find(|format| Some(format.id()) == case["format"].as_str()).expect("format");
        let open = case["openMeshes"].as_u64().expect("openMeshes") as usize;
        let mut objects: Vec<_> = (0..open.max(1)).map(|_| imported("box.obj", sample("🧱️two-parts.obj")).remove(0)).collect();
        objects[0].skipped = case["skipped"].as_u64().expect("skipped") as usize;
        objects[0].assumed_unit = case["assumedUnit"].as_bool().expect("assumedUnit");
        objects.iter_mut().take(open).for_each(|object| object.open_mesh = true);
        let (en, de): (Vec<String>, Vec<String>) = cad_import_losses(format, &objects).into_iter().unzip();
        assert_eq!(serde_json::json!([en, de]), serde_json::json!([case["en"], case["de"]]), "{}", format.id());
    }
}

/// 🏗️ What the IFC export writes is read back with its size, colour, layer and unit.
#[test]
fn ifc_export_reads_back_in_metres_with_its_colour() {
    let mut kernel = Brep::new();
    let solid = kernel.box_prim(2.0, 3.0, 4.0).expect("box");
    let styling = CadStyling { color: Some("#336699".into()), layer: Some("Walls".into()), ..Default::default() };
    let export = export_styled_solids_as(&mut kernel, std::slice::from_ref(&solid), std::slice::from_ref(&styling), "ifc", "box").expect("ifc");
    let DslValue::String(text) = export.data else { panic!("text") };
    assert_eq!(crate::import_admission::CadImportFormat::sniff(text.as_bytes(), text.len()), Some(crate::import_admission::CadImportFormat::Ifc));
    let objects = imported("box.ifc", text.as_bytes());
    assert_eq!(objects.len(), 1);
    assert_size(&objects[0], [2.0, 3.0, 4.0], "ifc");
    assert_eq!(text_property(&objects[0], "color"), Some("#336699"));
    assert_eq!(objects[0].layer.as_ref().map(|layer| layer.name.as_str()), Some("Walls"));
    assert!(!objects[0].assumed_unit && objects[0].skipped == 0);
}

/// 🧾️ Writes the files the outside readers (IfcOpenShell, OpenCASCADE) check, into `SEMIO_CAD_EXPORT_CHECK_DIR` when it is set.
#[test]
fn writes_the_export_check_files() {
    let Some(directory) = std::env::var_os("SEMIO_CAD_EXPORT_CHECK_DIR").map(std::path::PathBuf::from) else { return };
    std::fs::create_dir_all(&directory).expect("check directory");
    for format in ["step", "ifc", "glb", "stl"] {
        let mut kernel = Brep::new();
        let solids = [kernel.box_prim(2.0, 3.0, 4.0).expect("box"), kernel.cylinder_prim(1.0, 2.0).expect("cylinder")];
        let stylings = [("#336699", "Walls"), ("#cc3333", "Posts")].map(|(color, layer)| CadStyling { color: Some(color.into()), layer: Some(layer.into()), ..Default::default() });
        let export = export_styled_solids_as(&mut kernel, &solids, &stylings, format, "check").expect(format);
        let DslValue::String(data) = export.data else { panic!("{format}") };
        let bytes = if export.encoding.is_some() { base64_codec::base64_standard_decode(&data).expect("base64") } else { data.into_bytes() };
        std::fs::write(directory.join(export.filename), bytes).expect("check file");
    }
}

/// 🐚️ Two solids that touch come back as two solids from the formats that write one merged triangle mesh.
#[test]
fn touching_solids_come_back_apart_from_stl_and_ply() {
    for format in ["stl", "ply"] {
        let mut kernel = Brep::new();
        let solids = [kernel.box_prim(1.0, 1.0, 1.0).expect("box"), kernel.box_prim(1.0, 1.0, 1.0).expect("box")];
        let export = export_solids_as(&mut kernel, &solids, format, "touching").expect(format);
        let DslValue::String(data) = export.data else { panic!("{format}") };
        let bytes = if export.encoding.is_some() { base64_codec::base64_standard_decode(&data).expect("base64") } else { data.into_bytes() };
        let objects = imported(&export.filename, &bytes);
        assert_eq!(objects.len(), 2, "{format}");
        for object in &objects {
            assert_size(object, [1.0, 1.0, 1.0], format);
        }
    }
}

/// 🧱️ The triangles of a box come back as its six faces, an open mesh comes in as a surface and the import says once how many
/// there are and what they cannot do, and a glTF export is known as glTF from its head, so it never takes the model-space route.
#[test]
fn meshes_import_as_faces_and_open_ones_say_so() {
    use crate::import_admission::{cad_import_losses, decode_cad_import_objects, CadImportFormat, CadImportRefusal};
    let written = |format: &str| {
        let mut kernel = Brep::new();
        let solid = kernel.box_prim(2.0, 3.0, 4.0).expect("box");
        let export = export_solids_as(&mut kernel, std::slice::from_ref(&solid), format, "box").expect(format);
        let DslValue::String(data) = export.data else { panic!("{format}") };
        let bytes = if export.encoding.is_some() { base64_codec::base64_standard_decode(&data).expect("base64") } else { data.into_bytes() };
        (export.filename, bytes)
    };
    for format in ["stl", "ply"] {
        let (name, bytes) = written(format);
        assert_eq!(imported(&name, &bytes)[0].geometry.faces.len(), 6, "{format}");
    }
    let open = DslValue::Bytes(b"solid open\nfacet normal 0 0 1\nouter loop\nvertex 0 0 0\nvertex 1 0 0\nvertex 0 1 0\nendloop\nendfacet\nendsolid open\n".to_vec());
    let surfaces = decode_cad_import_objects(CadImportFormat::Stl, &open).expect("an open mesh is imported");
    assert!(surfaces.len() == 1 && surfaces[0].open_mesh, "one surface");
    assert_eq!(surfaces[0].geometry.faces.len(), 1);
    let (en, de): (Vec<String>, Vec<String>) = cad_import_losses(CadImportFormat::Stl, &surfaces).into_iter().unzip();
    assert_eq!(en.iter().filter(|line| line.starts_with("STL: 1 object(s) have a mesh that is not closed")).count(), 1, "{en:?}");
    assert_eq!(de.iter().filter(|line| line.starts_with("STL: 1 Objekt(e) haben ein nicht geschlossenes Netz")).count(), 1, "{de:?}");
    let not_step = DslValue::String("this is not STEP".into());
    assert_eq!(decode_cad_import_objects(CadImportFormat::Step, &not_step).err().map(|refusal| refusal.code()), Some(CadImportRefusal::UNREADABLE_CODE));
    let (_, gltf) = written("gltf");
    assert_eq!(CadImportFormat::sniff(&gltf[..gltf.len().min(crate::import_admission::CAD_IMPORT_SNIFF_BYTES)], gltf.len()), Some(CadImportFormat::Gltf));
}
