//! 🔬️ Every hub conversion on one asymmetric two-piece assembly; nalgebra is the placement oracle.
use super::*;
use nalgebra::{Point3, Quaternion, UnitQuaternion, Vector3};
use serde_json::Value;

fn fixture() -> Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🧩️assembly.json")).unwrap()
}

fn floats<const N: usize>(value: &Value) -> [f64; N] {
    std::array::from_fn(|index| value[index].as_f64().unwrap())
}

fn assembly() -> Assembly {
    let fixture = fixture();
    let pieces = fixture["pieces"].as_array().unwrap().iter().map(|piece| {
        let mesh = piece["triangle"].as_array().map_or_else(String::new, |triangle| {
            let mut snapshot = SemioMeshSnapshot::default();
            snapshot.meshes = vec![SemioMesh { id: "m".into(), primitives: vec![SemioPrimitive { id: "t".into(), positions: triangle.iter().map(|p| point3(floats(p))).collect(), indices: vec![0, 1, 2], ..SemioPrimitive::default() }] }];
            embed_mesh(&snapshot)
        });
        let ports = piece["ports"].as_array().unwrap().iter().map(|port| Port { id: port["id"].as_str().unwrap().into(), position: floats(&port["position"]), ..Port::default() }).collect();
        Piece { id: piece["id"].as_str().unwrap().into(), kind: piece["kind"].as_str().unwrap().into(), position: floats(&piece["position"]), rotation: floats(&piece["rotation"]), scale: floats(&piece["scale"]), at: floats(&piece["at"]), ports, mesh, ..Piece::default() }
    }).collect();
    let links = fixture["links"].as_array().unwrap().iter().map(|link| {
        let text = |key: &str| link[key].as_str().unwrap().to_string();
        Link { id: text("id"), kind: String::new(), from: text("from"), from_port: text("fromPort"), to: text("to"), to_port: text("toPort"), params: floats(&link["params"]) }
    }).collect();
    Assembly { kinds: Vec::new(), pieces, links }
}

fn close(a: [f64; 3], b: [f64; 3]) {
    assert!(a.iter().zip(&b).all(|(a, b)| (a - b).abs() < 1e-9), "{a:?} != {b:?}");
}

fn bounds(mesh: &SemioMeshSnapshot) -> [[f64; 3]; 2] {
    mesh.meshes.iter().flat_map(|mesh| &mesh.primitives).flat_map(|primitive| &primitive.positions).map(array3).fold([[f64::MAX; 3], [f64::MIN; 3]], |[lo, hi], p| [std::array::from_fn(|i| lo[i].min(p[i])), std::array::from_fn(|i| hi[i].max(p[i]))])
}

fn never() -> Result<(), ()> {
    Ok(())
}

#[test]
fn placement_agrees_with_nalgebra() {
    for piece in assembly().pieces {
        let [x, y, z, w] = piece.rotation;
        let rotation = UnitQuaternion::from_quaternion(Quaternion::new(w, x, y, z));
        for point in [[1.0, 0.0, 0.0], [0.0, 3.0, 5.0], [-2.0, 7.0, 0.5]] {
            let expected = rotation.transform_point(&Point3::new(point[0] * piece.scale[0], point[1] * piece.scale[1], point[2] * piece.scale[2])) + Vector3::from(piece.position);
            close(piece.place(point), [expected.x, expected.y, expected.z]);
        }
    }
}

#[test]
fn mesh_places_every_piece_and_round_trips_its_vertices() {
    let expected = fixture()["expected"].clone();
    let (mesh, diagnostics) = to_mesh(&assembly(), &mut never).unwrap();
    assert_eq!(mesh.meshes.len(), 2);
    assert_eq!(bounds(&mesh), [floats(&expected["boundingBox"][0]), floats(&expected["boundingBox"][1])].map(|p: [f64; 3]| p.map(|v| v)));
    for (index, vertex) in mesh.meshes[0].primitives[0].positions.iter().enumerate() {
        close(array3(vertex), floats(&expected["placedTriangle"][index]));
    }
    for (index, vertex) in mesh.meshes[1].primitives[0].positions.iter().enumerate() {
        close(array3(vertex), floats(&expected["placedPoints"][index]));
    }
    assert!(diagnostics.iter().any(|d| d.code.0 == "puzzle.mesh.geometry-not-embedded"));
    assert!(diagnostics.iter().any(|d| d.code.0 == "puzzle.mesh.connections-dropped"));
    let (imported, _) = from_mesh(&SemioMeshSnapshot::decode_pack(&mesh.encode_pack()).unwrap());
    assert_eq!(imported.pieces.len(), 2);
    let (again, _) = to_mesh(&imported, &mut never).unwrap();
    assert_eq!(again.meshes.iter().map(|mesh| mesh.primitives[0].positions.clone()).collect::<Vec<_>>(), mesh.meshes.iter().map(|mesh| mesh.primitives[0].positions.clone()).collect::<Vec<_>>());
}

#[test]
fn mirrored_pieces_keep_outward_faces() {
    let mut source = assembly();
    source.pieces.truncate(1);
    source.pieces[0].scale = [-1.0, 1.0, 1.0];
    let (mesh, _) = to_mesh(&source, &mut never).unwrap();
    assert_eq!(mesh.meshes[0].primitives[0].indices, vec![0, 2, 1]);
}

#[test]
fn mesh_export_stops_when_cancelled() {
    assert!(to_mesh(&assembly(), &mut || Err("cancelled")).is_err());
}

#[test]
fn kit_keeps_pieces_types_and_connections() {
    let source = assembly();
    let (kit, diagnostics) = to_kit(&source);
    assert_eq!(kit.types.iter().map(|kind| kind.id.as_str()).collect::<Vec<_>>(), ["wall", "roof"]);
    let (back, _) = from_kit(&SemioKitSnapshot::decode_pack(&kit.encode_pack()).unwrap());
    assert_eq!(back.pieces.len(), 2);
    for (piece, original) in back.pieces.iter().zip(&source.pieces) {
        assert_eq!((&piece.id, &piece.kind, piece.position, piece.rotation, piece.scale), (&original.id, &original.kind, original.position, original.rotation, original.scale));
    }
    assert_eq!((back.links[0].from_port.as_str(), back.links[0].to_port.as_str()), ("a:q", "b:p"));
    assert_eq!(diagnostics.len(), 2);
}

#[test]
fn graph_round_trips_pieces_and_connections() {
    let source = assembly();
    let graph = SemioGraphSnapshot::decode_pack(&to_graph(&source).encode_pack()).unwrap();
    let (back, diagnostics) = from_graph(&graph);
    assert_eq!(back.pieces, source.pieces);
    assert_eq!(back.links, source.links);
    assert!(diagnostics.is_empty());
}

#[test]
fn table_lists_every_piece_and_names_the_loss() {
    let (table, diagnostics) = to_table(&assembly());
    let table = SemioTableSnapshot::decode_pack(&table.encode_pack()).unwrap();
    assert_eq!((table.rows.len(), table.columns.len()), (2, 16));
    assert!(table.rows.iter().all(|row| row.cells.len() == table.columns.len()));
    assert_eq!(table.rows[0].cells[3], number(10.0));
    assert_eq!(diagnostics[0].code.0, "puzzle.table.connections-dropped");
}

#[test]
fn drawing_outlines_become_pieces_at_their_centres() {
    use semio_s_artifact_stdio_semio_drawing::io::{diagram_drawing, SemioDiagram, SemioDiagramLink, SemioDiagramNode, SemioDiagramShape};
    let node = |id: &str, x: f64, y: f64, shape| SemioDiagramNode { id: id.into(), x, y, shape, label: Some(id.into()) };
    let drawing = diagram_drawing(&SemioDiagram { nodes: vec![node("a", 30.0, 40.0, SemioDiagramShape::Circle { radius: 10.0 }), node("b", 130.0, 60.0, SemioDiagramShape::Rectangle { width: 40.0, height: 20.0 })], links: vec![SemioDiagramLink { from: "a".into(), to: "b".into(), label: None }], frames: Vec::new() });
    let (back, diagnostics) = from_drawing(&SemioDrawingSnapshot::decode_pack(&drawing.encode_pack()).unwrap(), &mut never).unwrap();
    assert_eq!(back.pieces.iter().map(|piece| (piece.width, piece.height, piece.round)).collect::<Vec<_>>(), [(20.0, 20.0, true), (40.0, 20.0, false)]);
    assert_eq!((back.pieces[1].at[0] - back.pieces[0].at[0], back.pieces[1].at[1] - back.pieces[0].at[1]), (100.0, 20.0));
    assert!(diagnostics.iter().any(|d| d.message.contains("text runs")));
    assert!(diagnostics.iter().any(|d| d.message.contains("open or degenerate paths")));
}

#[test]
fn endpoints_resolve_to_their_piece() {
    let source = assembly();
    assert_eq!([source.owner("a"), source.owner("b:p"), source.owner("a:q"), source.owner("x")], ["a", "b", "a", "x"]);
}
