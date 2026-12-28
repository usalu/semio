//! 🧰️ Exact pane operands with independent authored geometry in the same scene.

use super::*;
use semio_framework_value::retirement::arc_custody::ArcLease;
use semio_s_artifact_cad_cad_model::geometry::{CadEdge, CadEdgeCurve, CadObjectName, CadVertex, CadWire};
use semio_s_artifact_stdio_semio_brep::schema::snapshot::body::snapshot_from_body;
use std::sync::Arc;

#[test]
fn an_owned_operand_does_not_import_unrelated_authored_geometry() {
    let row = include_str!("🔣️.csv").lines().nth(1).unwrap();
    let [width, depth, height, volume]: [f64; 4] = row.split(',').map(|value| value.parse().unwrap()).collect::<Vec<_>>().try_into().unwrap();
    let mut source = Brep::new();
    source.box_prim_sync(width, depth, height).unwrap();
    let mut geometry = CadGeometry::default();
    geometry.owned_breps.insert("owned".into(), ArcLease::new(Arc::new(snapshot_from_body(source.tessellation_body()))));
    let object = CadObject {
        id: "element".into(),
        label: CadObjectName::literal("Owned"),
        typology: "spatial.shape.primitive.box".into(),
        visible: true,
        locked: false,
        origin: [0.0; 3],
        orientation: None,
        scale: None,
        mesh_url: None,
        extent: Some([1.0; 3]),
        solid_handle: Some("owned".into()),
        primitives: Vec::new(),
        styling: Default::default(),
    };
    let inspect = |geometry: &CadGeometry| {
        let mut kernel = Brep::new();
        let solids = pane_world_solids(&mut kernel, std::slice::from_ref(&object), Some(geometry));
        assert_eq!(solids.len(), 1);
        assert!((kernel.volume(&solids[0]).unwrap() - volume).abs() < 1e-8);
        kernel.live_handles()
    };
    let isolated = inspect(&geometry);
    geometry.vertices = vec![
        CadVertex { id: "first".into(), position: [10.0, 0.0, 0.0] },
        CadVertex { id: "last".into(), position: [11.0, 0.0, 0.0] },
    ];
    geometry.edges.push(CadEdge { id: "edge".into(), vertex_ids: vec!["first".into(), "last".into()], curve: CadEdgeCurve { kind: "line".into(), ..Default::default() } });
    geometry.wires.push(CadWire { id: "wire".into(), edge_ids: vec!["edge".into()] });
    assert!(import_geometry_handles(&mut Brep::new(), &geometry).contains_key("wire"));
    assert_eq!(inspect(&geometry), isolated);
}
