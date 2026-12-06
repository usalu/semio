mod tests {
    use super::*;
    use crate::linked_edit::transfer_primitives;
    use crate::notice::{cad_unlink_notice, CAD_NOTICE_EVENT_KIND};
    use semio_framework_value::DslValue;
    use semio_s_artifact_cad_cad_model::geometry::parse_geometry;
    use semio_s_artifact_stdio_semio_brep::schema::snapshot::{BrepEdge, BrepFace, BrepLoop, BrepLoopEdge, BrepShell, BrepShellFace, BrepSolid, BrepSolidShell, BrepVertex, STDIO_SEMIOBREP_DOCUMENT_SCHEMA};

    fn fixture() -> DslValue {
        semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::parse(include_str!("../../../../🧪️tests/🧫️fixtures/🔗️linked-editing/🔣️.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("fixture"))
    }

    fn triple(value: &DslValue) -> [f64; 3] {
        let parts = value.as_array().expect("vec3");
        [0, 1, 2].map(|index| parts[index].as_f64().expect("number"))
    }

    fn strings(value: Option<&DslValue>) -> Vec<String> {
        value.and_then(DslValue::as_array).map(|rows| rows.iter().filter_map(|row| row.as_str().map(str::to_string)).collect()).unwrap_or_default()
    }

    fn brep_of(geometry: &CadGeometry) -> SemioBrepSnapshot {
        let position = |id: &str| geometry.vertices.iter().find(|vertex| vertex.id == id).expect("vertex").position;
        SemioBrepSnapshot {
            schema: STDIO_SEMIOBREP_DOCUMENT_SCHEMA.into(),
            vertices: geometry.vertices.iter().map(|vertex| BrepVertex { id: vertex.id.clone(), point: point(vertex.position), tol: 0.0 }).collect(),
            edges: geometry
                .edges
                .iter()
                .map(|edge| {
                    let (start, end) = (position(&edge.vertex_ids[0]), position(&edge.vertex_ids[1]));
                    BrepEdge { id: edge.id.clone(), start_vertex: edge.vertex_ids[0].clone(), end_vertex: edge.vertex_ids[1].clone(), curve: BrepCurve::Line { origin: point(start), direction: point([end[0] - start[0], end[1] - start[1], end[2] - start[2]]) }, tol: 0.0 }
                })
                .collect(),
            loops: geometry.wires.iter().map(|wire| BrepLoop { id: wire.id.clone(), edges: wire.edge_ids.iter().map(|edge| BrepLoopEdge { edge: edge.clone(), orientation: true }).collect() }).collect(),
            faces: geometry.faces.iter().map(|face| BrepFace { id: face.id.clone(), outer_loop: face.wire_ids[0].clone(), inner_loops: Vec::new(), surface: BrepSurface::Plane { origin: point(face.surface.origin), normal: point(face.surface.normal) }, orientation: true, tol: 0.0 }).collect(),
            shells: geometry.shells.iter().map(|shell| BrepShell { id: shell.id.clone(), faces: shell.face_ids.iter().map(|face| BrepShellFace { face: face.clone(), orientation: true }).collect() }).collect(),
            solids: geometry.solids.iter().map(|solid| BrepSolid { id: solid.id.clone(), shells: solid.shell_ids.iter().map(|shell| BrepSolidShell { shell: shell.clone(), is_void: false }).collect() }).collect(),
            coedges: Vec::new(),
            next_label: 0,
        }
    }

    fn children_for(fixture: &DslValue, case: &DslValue) -> Vec<(String, SemioBrepSnapshot)> {
        let shape = parse_geometry(fixture.get("shape"));
        let transfer = fixture.get("transfer").expect("transfer");
        let prefix = transfer.get("idPrefix").and_then(DslValue::as_str).expect("prefix");
        let faces: Vec<String> = transfer.get("objects").and_then(DslValue::as_array).expect("objects").iter().filter_map(|object| object.get("face").and_then(DslValue::as_str).map(str::to_string)).collect();
        let mut energy = transfer_primitives(&shape, &faces, prefix);
        if let Some(extra) = case.get("extras").and_then(|extras| extras.get("energy")) {
            let extra = parse_geometry(Some(extra));
            energy.vertices.extend(extra.vertices);
            energy.edges.extend(extra.edges);
            energy.wires.extend(extra.wires);
            energy.faces.extend(extra.faces);
        }
        vec![("shape".to_string(), brep_of(&shape)), ("energy".to_string(), brep_of(&energy))]
    }

    #[test]
    fn the_geometry_view_of_a_brep_keeps_every_hash_of_its_source() {
        let fixture = fixture();
        let shape = parse_geometry(fixture.get("shape"));
        let view = cad_geometry_of_brep(&brep_of(&shape));
        assert_eq!(crate::primitive_hash::primitive_hashes(&view), crate::primitive_hash::primitive_hashes(&shape));
    }

    #[test]
    fn every_fixture_case_persists_the_expected_brep_leaves_and_notices() {
        let fixture = fixture();
        for case in fixture.get("cases").and_then(DslValue::as_array).expect("cases") {
            let name = case.get("id").and_then(DslValue::as_str).expect("id");
            let breps = children_for(&fixture, case);
            let moves: Vec<CadPrimitiveMove> = case.get("edit").and_then(|edit| edit.get("moves")).and_then(DslValue::as_array).expect("moves").iter().map(|entry| CadPrimitiveMove { primitive_id: entry.get("primitiveId").and_then(DslValue::as_str).expect("primitive").to_string(), delta: triple(entry.get("delta").expect("delta")) }).collect();
            let moved = linked_brep_move(&breps, &moves).expect(name);
            let expect = case.get("expect").expect("expect");
            let leaves = expect.get("leaves").and_then(DslValue::as_object).expect("leaves");
            assert_eq!(moved.children.len(), leaves.len(), "{name}: children that change");
            for (child_id, wanted) in leaves {
                let child = moved.children.iter().find(|child| &child.child_id == child_id).unwrap_or_else(|| panic!("{name}: child {child_id} changes"));
                let mut vertices: Vec<(String, [f64; 3])> = Vec::new();
                let (mut curves, mut surfaces): (Vec<String>, Vec<String>) = (Vec::new(), Vec::new());
                for leaf in &child.leaves {
                    match leaf {
                        SemioBrepMutation::MoveVertex(leaf) => vertices.push((leaf.vertex_id.clone(), array(&leaf.new_point))),
                        SemioBrepMutation::ReplaceCurve(leaf) => curves.push(leaf.edge_id.clone()),
                        SemioBrepMutation::ReplaceSurface(leaf) => surfaces.push(leaf.face_id.clone()),
                        other => panic!("{name}: unexpected leaf {other:?}"),
                    }
                }
                for (vertex_id, position) in wanted.get("moveVertex").and_then(DslValue::as_object).expect("moveVertex") {
                    let actual = vertices.iter().find(|(id, _)| id == vertex_id).unwrap_or_else(|| panic!("{name}: {child_id} moves {vertex_id}")).1;
                    let wanted = triple(position);
                    (0..3).for_each(|axis| assert!((actual[axis] - wanted[axis]).abs() < 1e-9, "{name}: {vertex_id}"));
                }
                assert_eq!(vertices.len(), wanted.get("moveVertex").and_then(DslValue::as_object).expect("moveVertex").len(), "{name}: {child_id} moved vertices");
                curves.sort();
                surfaces.sort();
                assert_eq!(curves, strings(wanted.get("replaceCurve")), "{name}: {child_id} replaced curves");
                assert_eq!(surfaces, strings(wanted.get("replaceSurface")), "{name}: {child_id} replaced surfaces");
                assert!(matches!(child.leaves.first(), Some(SemioBrepMutation::MoveVertex(_))), "{name}: moves lead");
            }
            let wanted = expect.get("notices").and_then(DslValue::as_array).expect("notices");
            assert_eq!(moved.outcome.warnings.len(), wanted.len(), "{name}: notices");
            for (warning, wanted) in moved.outcome.warnings.iter().zip(wanted) {
                let payload = cad_unlink_notice(warning).payload();
                let field = |value: &DslValue, path: &[&str]| path.iter().try_fold(value, |node, key| node.get(key)).and_then(DslValue::as_str).map(str::to_string);
                for path in [&["code"][..], &["severity"], &["params", "origin"], &["params", "model"]] {
                    assert_eq!(field(&payload, path), field(wanted, path), "{name}: notice {path:?}");
                }
            }
        }
    }

    #[test]
    fn a_move_of_an_unknown_primitive_is_refused_and_a_notice_names_the_event() {
        let fixture = fixture();
        let case = &fixture.get("cases").and_then(DslValue::as_array).expect("cases")[0];
        let refused = linked_brep_move(&children_for(&fixture, case), &[CadPrimitiveMove { primitive_id: "nope".into(), delta: [1.0, 0.0, 0.0] }]);
        assert_eq!(refused, Err(CadLinkedEditError::UnknownPrimitive("nope".into())));
        assert_eq!(CAD_NOTICE_EVENT_KIND, "cad.notice");
    }

    fn round_brep() -> SemioBrepSnapshot {
        SemioBrepSnapshot {
            schema: STDIO_SEMIOBREP_DOCUMENT_SCHEMA.into(),
            vertices: vec![BrepVertex { id: "v1".into(), point: point([1.0, 0.0, 0.0]), tol: 0.0 }, BrepVertex { id: "v2".into(), point: point([-1.0, 0.0, 0.0]), tol: 0.0 }],
            edges: vec![BrepEdge { id: "e1".into(), start_vertex: "v1".into(), end_vertex: "v2".into(), curve: BrepCurve::Circle { center: point([0.0, 0.0, 0.0]), axis: point([0.0, 0.0, 1.0]), radius: 1.0 }, tol: 0.0 }],
            loops: vec![BrepLoop { id: "l1".into(), edges: vec![BrepLoopEdge { edge: "e1".into(), orientation: true }] }],
            faces: vec![BrepFace { id: "f1".into(), outer_loop: "l1".into(), inner_loops: Vec::new(), surface: BrepSurface::Cylinder { origin: point([0.0, 0.0, 0.0]), axis: point([0.0, 0.0, 1.0]), radius: 1.0 }, orientation: true, tol: 0.0 }],
            shells: Vec::new(),
            solids: Vec::new(),
            coedges: Vec::new(),
            next_label: 0,
        }
    }

    fn moved(brep: &SemioBrepSnapshot, offsets: &[(&str, [f64; 3])]) -> CadGeometry {
        let mut geometry = cad_geometry_of_brep(brep);
        for vertex in geometry.vertices.iter_mut() {
            if let Some((_, offset)) = offsets.iter().find(|(id, _)| *id == vertex.id) {
                vertex.position = [vertex.position[0] + offset[0], vertex.position[1] + offset[1], vertex.position[2] + offset[2]];
            }
        }
        geometry
    }

    /// 🔵️ A rigid translation of every vertex a circle and a cylinder are bounded by carries their center and origin.
    #[test]
    fn a_rigid_translation_carries_circles_and_cylinders() {
        let brep = round_brep();
        let leaves = brep_leaves_of_edit(&brep, &moved(&brep, &[("v1", [2.0, 0.0, 0.0]), ("v2", [2.0, 0.0, 0.0])])).expect("representable");
        assert!(leaves.contains(&SemioBrepMutation::ReplaceCurve(ReplaceCurve { edge_id: "e1".into(), new_curve: BrepCurve::Circle { center: point([2.0, 0.0, 0.0]), axis: point([0.0, 0.0, 1.0]), radius: 1.0 } })));
        assert!(leaves.contains(&SemioBrepMutation::ReplaceSurface(ReplaceSurface { face_id: "f1".into(), new_surface: BrepSurface::Cylinder { origin: point([2.0, 0.0, 0.0]), axis: point([0.0, 0.0, 1.0]), radius: 1.0 } })));
        assert_eq!(leaves.len(), 4);
    }

    /// 🚫️ Moving one end of an arc would deform it into no circle: the edit is refused naming the edge.
    #[test]
    fn a_deforming_move_of_a_circle_is_refused() {
        let brep = round_brep();
        assert_eq!(brep_leaves_of_edit(&brep, &moved(&brep, &[("v2", [0.0, 1.0, 0.0])])), Err(CadLinkedEditError::Unrepresentable("e1".into())));
    }

    /// ⏸️ An edit that touches none of their vertices leaves curved geometry without leaves.
    #[test]
    fn an_untouched_round_brep_has_no_leaves() {
        let brep = round_brep();
        assert_eq!(brep_leaves_of_edit(&brep, &cad_geometry_of_brep(&brep)), Ok(Vec::new()));
    }

    /// 🌱️ A geometry born as a topology child reads back as the same primitives under the same ids with the same hashes.
    #[test]
    fn a_geometry_born_as_topology_reads_back_unchanged() {
        let fixture = fixture();
        let shape = parse_geometry(fixture.get("shape"));
        let born = brep_of_geometry(&shape);
        let back = cad_geometry_of_brep(&born);
        assert_eq!(back.vertices, shape.vertices);
        assert_eq!(back.wires, shape.wires);
        assert_eq!(back.shells, shape.shells);
        assert_eq!(back.solids, shape.solids);
        assert_eq!(back.edges.iter().map(|edge| (&edge.id, &edge.vertex_ids)).collect::<Vec<_>>(), shape.edges.iter().map(|edge| (&edge.id, &edge.vertex_ids)).collect::<Vec<_>>());
        assert_eq!(back.faces.iter().map(|face| (&face.id, face.surface.origin, face.surface.normal)).collect::<Vec<_>>(), shape.faces.iter().map(|face| (&face.id, face.surface.origin, face.surface.normal)).collect::<Vec<_>>());
        let (hashes_back, hashes_shape) = (crate::primitive_hash::primitive_hashes(&back), crate::primitive_hash::primitive_hashes(&shape));
        for face in &shape.faces {
            assert_eq!(hashes_back.lookup(&face.id), hashes_shape.lookup(&face.id), "{}", face.id);
        }
    }

    /// 🪟️ What a topology child holds after a move is what its pane geometry shows.
    #[test]
    fn the_overlay_shows_a_moved_topology_in_its_geometry() {
        let fixture = fixture();
        let shape = parse_geometry(fixture.get("shape"));
        let mut brep = brep_of_geometry(&shape);
        let target = brep.vertices[0].id.clone();
        brep.vertices[0].point = point([9.0, 8.0, 7.0]);
        let mut shown = shape.clone();
        overlay_brep_on_geometry(&mut shown, &brep);
        assert_eq!(shown.vertices.iter().find(|vertex| vertex.id == target).map(|vertex| vertex.position), Some([9.0, 8.0, 7.0]));
        assert_eq!(shown.vertices.len(), shape.vertices.len());
        let mut untouched = shape.clone();
        overlay_brep_on_geometry(&mut untouched, &brep_of_geometry(&shape));
        assert_eq!(untouched, shape);
    }
}
