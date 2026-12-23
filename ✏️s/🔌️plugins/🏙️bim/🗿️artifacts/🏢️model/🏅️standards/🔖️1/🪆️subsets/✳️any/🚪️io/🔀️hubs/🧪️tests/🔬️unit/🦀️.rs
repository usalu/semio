//! 🧪️ The semio hub edges of the BIM model on an asymmetric building: rows, world geometry against the `gltf` crate, spatial hierarchy, placement and property survival, and the mesh and brep imports.

use super::*;
use semio_framework::io_schema::{IoFidelity, IoOutcome};
use semio_framework_pack_json::{from_json_str, JsonMemberPolicy};
use semio_framework_test_fixtures::fixture_text;
use semio_framework_test_original_snapshot_owners::{original_grant, with_decoding, with_encoding};
use semio_s_artifact_stdio_semio_brep_snapshot::schema::snapshot::SemioBrepSnapshot;
use semio_s_artifact_stdio_semio_mesh_snapshot::schema::snapshot::SemioMeshSnapshot;
use semio_s_artifact_stdio_semio_model_snapshot::schema::snapshot::{ElementClass, GeometryRef, PsetValue, SemioModelSnapshot};
use semio_s_artifact_stdio_semio_table_model::schema::snapshot::SemioTableSnapshot;

const NATIVE: Dialect = Dialect { artifact_kind: "s.bim.model", standard: StandardId("1"), subset: SubsetId::ANY };

fn fixture() -> serde_json::Value {
    serde_json::from_str(fixture_text!("../../🧫️fixtures/🔣️.json")).expect("fixture parses")
}

fn model() -> ModelSnapshot {
    let mut value: serde_json::Value = serde_json::from_str(&semio_framework_pack_json::to_json_string(&ModelSnapshot::default())).expect("json");
    for (key, collection) in fixture()["model"].as_object().unwrap() {
        value[key] = collection.clone();
    }
    from_json_str::<ModelSnapshot>(&value.to_string(), JsonMemberPolicy::Reject).expect("the fixture model decodes")
}

fn export<S: ArtifactPack>(model: &ModelSnapshot, into: Dialect) -> (S, Vec<Diagnostic>) {
    let row = entries(NATIVE).into_iter().find(|row| row.into == into).expect("an export row");
    let payload = IoPayload::Binary(model.encode_pack());
    let IoOutcome { value, diagnostics } = with_decoding(|owner| (row.run)(&payload, &mut IoRunControl::decoding(owner.native(), original_grant()))).expect("exports");
    let IoPayload::Binary(bytes) = value else { panic!("a binary pack") };
    (S::decode_pack(&bytes).expect("a hub pack"), diagnostics)
}

fn import<S: ArtifactPack>(source: &S, from: Dialect) -> (ModelSnapshot, Vec<Diagnostic>) {
    let row = entries(NATIVE).into_iter().find(|row| row.from == from).expect("an import row");
    let payload = IoPayload::Binary(source.encode_pack());
    let IoOutcome { value, diagnostics } = with_encoding(|owner| (row.run)(&payload, &mut IoRunControl::encoding(owner.native(), original_grant()))).expect("imports");
    let IoPayload::Binary(bytes) = value else { panic!("a binary pack") };
    (ModelSnapshot::decode_pack(&bytes).expect("a model pack"), diagnostics)
}

fn codes(diagnostics: &[Diagnostic]) -> Vec<String> {
    diagnostics.iter().map(|diagnostic| format!("{:?}", diagnostic.code)).collect()
}

fn near(a: [f64; 3], b: &serde_json::Value) {
    for axis in 0..3 {
        assert!((a[axis] - b[axis].as_f64().unwrap()).abs() < 1e-5, "{a:?} != {b}");
    }
}

fn bounds(mesh: &SemioMeshSnapshot, id: &str) -> [[f64; 3]; 2] {
    mesh.meshes.iter().find(|mesh| mesh.id == id).expect("a mesh of the element").primitives.iter().flat_map(|primitive| &primitive.positions).fold([[f64::INFINITY; 3], [f64::NEG_INFINITY; 3]], |[low, high], p| {
        [[low[0].min(p.x), low[1].min(p.y), low[2].min(p.z)], [high[0].max(p.x), high[1].max(p.y), high[2].max(p.z)]]
    })
}

fn mesh_volume(mesh: &SemioMeshSnapshot, id: &str) -> f64 {
    mesh.meshes.iter().find(|mesh| mesh.id == id).unwrap().primitives.iter().flat_map(|primitive| {
        primitive.indices.chunks_exact(3).map(move |c| {
            let [a, b, c] = [c[0], c[1], c[2]].map(|i| primitive.positions[i as usize]);
            (a.x * (b.y * c.z - b.z * c.y) - a.y * (b.x * c.z - b.z * c.x) + a.z * (b.x * c.y - b.y * c.x)) / 6.0
        })
    })
    .sum()
}

/// 🔮️ World bounds (z up) of every named mesh node of the GLB export, read by the `gltf` crate.
fn gltf_bounds(model: &ModelSnapshot, name: &str) -> [[f64; 3]; 2] {
    let (bytes, _) = semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::io::export::gltf::export_glb(model).expect("glb");
    let (document, buffers, _) = gltf::import_slice(&bytes).expect("the gltf crate reads it");
    fn walk(node: gltf::Node, parent: [[f32; 4]; 4], name: &str, buffers: &[gltf::buffer::Data], out: &mut [[f64; 3]; 2]) {
        let own = node.transform().matrix();
        let mut world = [[0.0f32; 4]; 4];
        for column in 0..4 {
            for row in 0..4 {
                world[column][row] = (0..4).map(|k| parent[k][row] * own[column][k]).sum();
            }
        }
        if let Some(mesh) = node.mesh().filter(|_| node.name() == Some(name)) {
            for primitive in mesh.primitives() {
                let reader = primitive.reader(|buffer| Some(&buffers[buffer.index()]));
                for p in reader.read_positions().expect("positions") {
                    let at: [f32; 3] = std::array::from_fn(|row| world[0][row] * p[0] + world[1][row] * p[1] + world[2][row] * p[2] + world[3][row]);
                    let z_up = [f64::from(at[0]), f64::from(-at[2]), f64::from(at[1])];
                    for axis in 0..3 {
                        out[0][axis] = out[0][axis].min(z_up[axis]);
                        out[1][axis] = out[1][axis].max(z_up[axis]);
                    }
                }
            }
        }
        for child in node.children() {
            walk(child, world, name, buffers, out);
        }
    }
    let mut identity = [[0.0f32; 4]; 4];
    (0..4).for_each(|i| identity[i][i] = 1.0);
    let mut out = [[f64::INFINITY; 3], [f64::NEG_INFINITY; 3]];
    for node in document.default_scene().expect("a scene").nodes() {
        walk(node, identity, name, &buffers, &mut out);
    }
    out
}

#[test]
fn the_seven_rows_are_lossy_and_point_between_the_model_and_the_hubs() {
    let rows = entries(NATIVE);
    assert!(rows.iter().all(|row| row.fidelity == IoFidelity::Lossy));
    let exports: Vec<_> = rows.iter().filter(|row| row.from == NATIVE).map(|row| row.into).collect();
    let imports: Vec<_> = rows.iter().filter(|row| row.into == NATIVE).map(|row| row.from).collect();
    assert_eq!(exports, [MODEL, MESH, BREP, TABLE]);
    assert_eq!(imports, [MODEL, MESH, BREP]);
}

#[test]
fn the_model_hub_keeps_the_spatial_hierarchy_placement_and_properties() {
    let (semio, diagnostics) = export::<SemioModelSnapshot>(&model(), MODEL);
    let expected = fixture();
    assert_eq!(semio.spatial.len(), 4);
    for node in &semio.spatial {
        let row = &expected["spatial"][&node.id];
        assert_eq!(node.parent_id.as_deref(), row["parent"].as_str(), "{}", node.id);
        near([node.placement.translation.x, node.placement.translation.y, node.placement.translation.z], &row["translation"]);
    }
    for element in &semio.elements {
        let row = &expected["elements"][&element.id];
        assert_eq!(element.spatial_id.as_deref(), row["storey"].as_str());
        assert_eq!(element.class, if row["class"] == "Wall" { ElementClass::Wall } else { ElementClass::Column });
        assert_eq!(element.geometry, GeometryRef::Mesh { mesh_id: element.id.clone() });
        near([element.placement.translation.x, element.placement.translation.y, element.placement.translation.z], &row["translation"]);
    }
    let wall = semio.elements.iter().find(|element| element.id == "w-1").unwrap();
    let psets = wall.psets.iter().find(|set| set.name == "Pset_WallCommon").expect("the property set survives");
    assert_eq!(psets.properties.iter().find(|row| row.key == "FireRating").unwrap().value, PsetValue::Text { value: "REI60".into() });
    assert_eq!(psets.properties.iter().find(|row| row.key == "ThermalTransmittance").unwrap().value, PsetValue::Number { value: 0.18 });
    assert!(!diagnostics.is_empty());

    let (back, diagnostics) = import(&semio, MODEL);
    assert_eq!(back.sites["site-1"].elevation, 1.0);
    assert!((back.buildings["bldg-1"].rotation - std::f64::consts::FRAC_PI_2).abs() < 1e-9);
    assert_eq!((back.storeys["st-0"].level, back.storeys["st-1"].level, back.storeys["st-0"].height), (0, 1, 3.0));
    assert!(codes(&diagnostics).iter().any(|code| code.contains("bim.hub.import.unclassified")));
    let (again, _) = export::<SemioModelSnapshot>(&back, MODEL);
    for (element, source) in again.elements.iter().zip(&semio.elements) {
        assert_eq!((&element.id, &element.class, &element.spatial_id, &element.psets), (&source.id, &source.class, &source.spatial_id, &source.psets));
        for (a, b) in [(element.placement.translation.x, source.placement.translation.x), (element.placement.translation.y, source.placement.translation.y), (element.placement.translation.z, source.placement.translation.z), (element.placement.rotation.z, source.placement.rotation.z)] {
            assert!((a - b).abs() < 1e-9);
        }
    }
    assert_eq!(again.spatial.iter().map(|node| (&node.id, &node.parent_id, &node.kind)).collect::<Vec<_>>(), semio.spatial.iter().map(|node| (&node.id, &node.parent_id, &node.kind)).collect::<Vec<_>>());
}

#[test]
fn the_mesh_hub_places_every_element_in_the_world_as_the_gltf_crate_reads_the_glb() {
    let model = model();
    let (mesh, diagnostics) = export::<SemioMeshSnapshot>(&model, MESH);
    let expected = fixture();
    for (id, name) in [("w-1", "North wall"), ("c-1", "Post A")] {
        let [low, high] = bounds(&mesh, id);
        near(low, &expected["elements"][id]["bounds"][0]);
        near(high, &expected["elements"][id]["bounds"][1]);
        let [other_low, other_high] = gltf_bounds(&model, name);
        for axis in 0..3 {
            assert!((low[axis] - other_low[axis]).abs() < 1e-4 && (high[axis] - other_high[axis]).abs() < 1e-4, "{id}: {low:?} {high:?} vs {other_low:?} {other_high:?}");
        }
    }
    assert!((mesh_volume(&mesh, "w-1") - 0.2 * 4.0 * 2.5).abs() < 1e-6);
    assert!(mesh.materials.iter().any(|material| material.id == "m-brick" && material.base_color.r == 0.5));
    assert!(codes(&diagnostics).iter().any(|code| code.contains("bim.hub.export.semantics")));
}

#[test]
fn the_mesh_hub_round_trips_as_unclassified_elements_with_the_same_geometry() {
    let (mesh, _) = export::<SemioMeshSnapshot>(&model(), MESH);
    let (imported, diagnostics) = import(&mesh, MESH);
    assert_eq!(imported.components.len(), 2);
    assert!(codes(&diagnostics).iter().any(|code| code.contains("bim.hub.import.unclassified")));
    assert!(codes(&diagnostics).iter().any(|code| code.contains("bim.hub.import.hierarchy-synthesized")));
    let (again, _) = export::<SemioMeshSnapshot>(&imported, MESH);
    for (number, id) in ["c-1", "w-1"].into_iter().enumerate() {
        let element = format!("element-{number}");
        let ([low, high], [source_low, source_high]) = (bounds(&again, &element), bounds(&mesh, id));
        for axis in 0..3 {
            assert!((low[axis] - source_low[axis]).abs() < 1e-9 && (high[axis] - source_high[axis]).abs() < 1e-9);
        }
        assert!((mesh_volume(&again, &element) - mesh_volume(&mesh, id)).abs() < 1e-9);
    }
}

#[test]
fn the_brep_hub_holds_one_closed_solid_per_element_and_reads_back_with_its_volume() {
    let (brep, diagnostics) = export::<SemioBrepSnapshot>(&model(), BREP);
    assert_eq!(brep.solids.len(), 2);
    assert!(!codes(&diagnostics).iter().any(|code| code.contains("bim.hub.export.open-shell")));
    let (imported, diagnostics) = import(&brep, BREP);
    assert_eq!(imported.components.len(), 2);
    assert!(codes(&diagnostics).iter().any(|code| code.contains("bim.hub.import.tessellated")));
    let (again, _) = export::<SemioMeshSnapshot>(&imported, MESH);
    let mut volumes: Vec<f64> = again.meshes.iter().map(|mesh| mesh_volume(&again, &mesh.id)).collect();
    volumes.sort_by(f64::total_cmp);
    assert!((volumes[0] - 0.2 * 0.2 * 3.0).abs() < 1e-4 && (volumes[1] - 0.2 * 4.0 * 2.5).abs() < 1e-4, "{volumes:?}");
}

#[test]
fn the_table_hub_lists_every_element_with_its_properties() {
    let (table, diagnostics) = export::<SemioTableSnapshot>(&model(), TABLE);
    let names: Vec<&str> = table.columns.iter().map(|column| column.name.as_str()).collect();
    assert_eq!(names, ["id", "class", "name", "storey", "building", "x", "y", "z", "volume", "area", "Pset_WallCommon.FireRating", "Pset_WallCommon.IsExternal", "Pset_WallCommon.ThermalTransmittance"]);
    assert_eq!(table.rows.len(), 2);
    assert!(table.rows.iter().all(|row| row.cells.len() == names.len()));
    assert!(!diagnostics.is_empty());
}
