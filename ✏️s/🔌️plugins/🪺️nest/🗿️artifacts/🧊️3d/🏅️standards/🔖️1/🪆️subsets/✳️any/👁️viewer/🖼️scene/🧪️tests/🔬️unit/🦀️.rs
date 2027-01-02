//! 🧪️ The scene against the language-neutral fixture its Python oracle checks.

use super::*;

fn fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).expect("scene fixture")
}

fn decode<T: semio_framework_value::FromValue>(value: &serde_json::Value) -> T {
    semio_framework_pack_json::from_json_str(&value.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("fixture value decodes")
}

fn close(a: V3, b: V3) -> bool {
    (0..3).all(|i| (a[i] - b[i]).abs() < 1e-6)
}

#[test]
fn posed_bounds_match_the_fixture() {
    for case in fixture()["bounds"].as_array().unwrap() {
        let size: Vec<f64> = decode(&case["size"]);
        let (min, max) = posed_bounds(([0.0; 3], [size[0], size[1], size[2]]), &decode(&case["pose"]), [0.0; 3]);
        let (want_min, want_max): (Vec<f64>, Vec<f64>) = (decode(&case["min"]), decode(&case["max"]));
        assert!(close(min, [want_min[0], want_min[1], want_min[2]]) && close(max, [want_max[0], want_max[1], want_max[2]]), "{}: {min:?} {max:?}", case["id"]);
    }
}

#[test]
fn container_copies_stand_side_by_side_and_unplaced_copies_wait() {
    let fixture = fixture();
    let document: Nest3dSnapshot = decode(&fixture["document"]);
    let found: Vec<(String, u32, f64)> = bins(&document).into_iter().map(|bin| (bin.container_id, bin.copy, bin.min[0])).collect();
    let wanted: Vec<(String, u32, f64)> = fixture["bins"].as_array().unwrap().iter().map(|bin| (bin["containerId"].as_str().unwrap().into(), bin["copy"].as_u64().unwrap() as u32, bin["x"].as_f64().unwrap())).collect();
    assert_eq!(found, wanted);
    let waiting: Vec<String> = bodies(&document, &document.placements).into_iter().filter(|body| body.staged).map(|body| body.id).collect();
    assert_eq!(waiting, decode::<Vec<String>>(&fixture["unplaced"]));
    assert!(bodies(&document, &document.placements).iter().filter(|body| body.staged).all(|body| body.max[1] < 0.0), "the staging row lies in front of the containers");
}

#[test]
fn a_pinned_copy_is_marked_without_colour() {
    let document: Nest3dSnapshot = decode(&fixture()["document"]);
    let marks = paint::Marks::default();
    let annotations = paint::annotations(&paint::visible(&document, &marks), &marks, &Default::default());
    let semio_plugin::World3dAnnotation::Marker(pin) = &annotations[0] else { panic!("expected a marker") };
    assert!(pin.text.en.starts_with("[P] a#0") && pin.text.de.ends_with("fixiert"));
    assert_eq!(pin.shape, semio_plugin::World3dMarkerShape::Cross);
}

#[test]
fn cage_and_copy_hits_use_their_own_selection_granularity() {
    let document: Nest3dSnapshot = decode(&fixture()["document"]);
    let scene = paint::world(&document, &Default::default(), &Default::default(), "{}".into());
    let records: Vec<serde_json::Value> = serde_json::from_str(&scene.instances_json).unwrap();
    assert!(records.iter().any(|row| row["interactionId"].as_str().is_some_and(|id| id.starts_with("container:")) && row["interactionGranularityId"] == "container"));
    assert!(records.iter().any(|row| row["interactionId"] == "copy:a#0" && row["interactionGranularityId"] == "instance"));
}

#[test]
fn live_preview_uses_its_own_containers_staging_and_loading_order() {
    let fixture = fixture();
    let mut document: Nest3dSnapshot = decode(&fixture["document"]);
    let preview = &fixture["preview"];
    document.containers[0].quantity = preview["containerQuantity"].as_u64().unwrap() as u32;
    let placements: Vec<_> = decode(&preview["placements"]);
    let order: Vec<_> = decode(&preview["order"]);
    let mut marks = paint::Marks { has_preview: true, preview: &placements, preview_order: &order, ..Default::default() };
    let containers: Vec<u32> = bins_for(&document, marks.preview).into_iter().filter(|bin| bin.container_id == document.containers[0].id).map(|bin| bin.copy).collect();
    assert_eq!(containers, decode::<Vec<u32>>(&preview["containers"]));
    let staged: Vec<String> = paint::visible(&document, &marks).into_iter().filter(|body| body.staged).map(|body| body.id).collect();
    assert_eq!(staged, decode::<Vec<String>>(&preview["staged"]));

    marks.load_step = preview["loadStep"].as_u64().unwrap() as usize;
    let loaded: Vec<String> = paint::visible(&document, &marks).into_iter().map(|body| body.id).collect();
    assert_eq!(loaded, decode::<Vec<String>>(&preview["loaded"]));

    marks.preview_faulty = decode::<Vec<String>>(&preview["faulty"]).into_iter().collect();
    let scene = paint::world(&document, &Default::default(), &marks, "{}".into());
    let annotations = scene.annotations.expect("live faults are marked");
    let [semio_plugin::World3dAnnotation::Marker(marker)] = annotations.items.as_slice() else { panic!("expected exactly one fault marker") };
    assert_eq!(marker.id, "mark:copy:b#0");
    assert!(marker.text.en.starts_with("! b#0"));
}

#[test]
fn live_fault_annotations_have_priority_over_pins() {
    let document: Nest3dSnapshot = decode(&fixture()["document"]);
    let pin = bodies(&document, &document.placements).into_iter().find(|body| body.row.pinned).unwrap();
    let mut crowded = Vec::new();
    for index in 0..semio_plugin::WORLD3D_ANNOTATIONS_MAX {
        crowded.push(Body { id: format!("pin#{index}"), ..pin.clone() });
    }
    crowded.push(Body { id: "copy:fault#0".into(), ..pin });
    let annotations = paint::annotations(&crowded, &Default::default(), &["copy:fault#0".into()].into_iter().collect());
    assert_eq!(annotations.len(), semio_plugin::WORLD3D_ANNOTATIONS_MAX);
    let semio_plugin::World3dAnnotation::Marker(marker) = &annotations[0] else { panic!("expected a fault marker") };
    assert_eq!(marker.id, "mark:copy:fault#0");
}

#[test]
fn projection_uses_first_matching_bin_and_skips_missing_bins() {
    let data = fixture();
    let document: Nest3dSnapshot = decode(&data["document"]);
    let case = &data["binLookup"];
    let bins: Vec<Bin> = case["bins"].as_array().unwrap().iter().map(|bin| Bin { container_id: bin["containerId"].as_str().unwrap().into(), copy: bin["copy"].as_u64().unwrap() as u32, offset: [bin["x"].as_f64().unwrap(), 0.0, 0.0], min: [0.0; 3], max: [0.0; 3] }).collect();
    let rows: Vec<Placement3d> = case["copies"].as_array().unwrap().iter().map(|copy| Placement3d { container_copy: copy.as_u64().unwrap() as u32, ..document.placements[0].clone() }).collect();
    let offsets: Vec<f64> = bodies_in(&document, &rows, &bins, &[], 0).iter().filter(|body| !body.staged).map(|body| body.offset[0]).collect();
    assert_eq!(offsets, decode::<Vec<f64>>(&case["offsets"]));
}

#[test]
fn saved_subset_volume_appears_in_report_rows() {
    let mut document: Nest3dSnapshot = decode(&fixture()["document"]);
    document.placements.truncate(1);
    document.rules.objective = crate::schema::snapshot::Objective3d::SubsetSum;
    document.rules.target_volume = Some(7_000_000.0);
    let rows = tables::report_rows(&document, semio_ui_locale::Locale::En);
    assert!(rows.iter().any(|(id, cells)| id == "subset-volume" && cells[1] == "6000000.00 / 7000000.00 mm³"));
}

#[test]
fn selected_waiting_copies_keep_order_and_exceed_the_staging_limit() {
    let data = fixture();
    let case = &data["selection"];
    let mut document: Nest3dSnapshot = decode(&data["document"]);
    document.parts[0].quantity = case["quantity"].as_u64().unwrap() as u32;
    let ids: Vec<String> = decode(&case["ids"]);
    let bodies = bodies_selected(&document, &document.placements, &ids);
    let staged: Vec<String> = bodies.iter().filter(|body| body.staged).map(|body| body.id.clone()).collect();
    assert_eq!(staged.len(), STAGE_SHOWN + 2);
    assert_eq!(&staged[staged.len() - 3..], decode::<Vec<String>>(&case["stagedTail"]));
    let chosen: Vec<String> = bodies.iter().filter(|body| ids.contains(&body.id)).map(|body| body.id.clone()).collect();
    assert_eq!(chosen, decode::<Vec<String>>(&case["chosen"]));
}

#[test]
fn waiting_pages_include_the_final_partial_page_and_clamp_after_placements() {
    let data = fixture();
    let mut document: Nest3dSnapshot = decode(&data["document"]);
    let case = &data["waitingPages"];
    document.parts[0].quantity = case["quantity"].as_u64().unwrap() as u32;
    document.parts[1].quantity = 0;
    assert_eq!(waiting_page_count(&document, &document.placements), case["pageCount"].as_u64().unwrap() as u32);
    let page: Vec<String> = bodies_on_waiting_page(&document, &document.placements, &["copy:a#2".into()], 2).into_iter().filter(|body| body.staged).map(|body| body.id).collect();
    assert_eq!(page, decode::<Vec<String>>(&case["lastWithSelection"]));
    let mut rows = document.placements.clone();
    for copy in 2..=case["consumedThrough"].as_u64().unwrap() as u32 { rows.push(Placement3d { copy, ..rows[0].clone() }); }
    assert_eq!(waiting_page_count(&document, &rows), case["remainingPageCount"].as_u64().unwrap() as u32);
    let page: Vec<String> = bodies_on_waiting_page(&document, &rows, &[], 2).into_iter().filter(|body| body.staged).map(|body| body.id).collect();
    assert_eq!(page, decode::<Vec<String>>(&case["clamped"]));
    let page: Vec<String> = bodies_on_waiting_page(&document, &document.placements, &[], 1).into_iter().filter(|body| body.staged).map(|body| body.id).collect();
    assert_eq!(page.first().unwrap(), case["pageOneFirst"].as_str().unwrap());
}

#[test]
fn oversized_staging_pages_stop_at_the_topology_prefix() {
    let mut document: Nest3dSnapshot = decode(&fixture()["document"]);
    document.parts[0].quantity = 20_001;
    document.parts[1].quantity = 1;
    assert_eq!(waiting_page_count(&document, &document.placements), 100);
    let staged: Vec<String> = bodies_on_waiting_page(&document, &document.placements, &["copy:a#20000".into()], u32::MAX).into_iter().filter(|body| body.staged).map(|body| body.id).collect();
    assert_eq!(staged.len(), 199);
    assert_eq!(&staged[staged.len() - 2..], ["copy:a#19999", "copy:a#20000"]);
}

#[test]
fn mesh_child_scene_uses_authored_vertices_and_hides_unresolved_geometry() {
    let value: serde_json::Value = serde_json::from_str(include_str!("../../../../🧬️schema/📸️snapshot/🧫️mesh-child.json")).unwrap();
    let snapshot: crate::schema::snapshot::SemioMeshSnapshot = decode(&value["snapshot"]);
    let mut shape: Shape3d = decode(&serde_json::json!({"kind":"meshChild","child":{"childId":"mesh","target":{"artifactId":"mesh","dialect":{"artifactKind":"s.stdio.semio","standard":"v1","subset":"mesh"}}}}));
    let mut document = Nest3dSnapshot::default();
    document.parts.push(Part3d { id: "mesh".into(), quantity: 1, shape: shape.clone(), ..Part3d::default() });
    assert!(bodies(&document, &[]).is_empty());
    if let Shape3d::MeshChild { child } = &mut shape { child.set_local_owner(std::sync::Arc::new(snapshot)); }
    let child = match &shape { Shape3d::MeshChild { child } => child.clone(), _ => unreachable!() };
    document.parts[0].shape = shape;
    document.containers.push(Container3d { id: "bin".into(), quantity: 1, shape: ContainerShape3d::MeshChild { child, scale: [1.0; 3] }, ..Container3d::default() });
    assert_eq!(part_bounds(&document.parts[0]), ([1.0, 2.0, 3.0], [3.0, 5.0, 7.0]));
    assert_eq!(container_bounds(&document.containers[0]), ([1.0, 2.0, 3.0], [3.0, 5.0, 7.0]));
    assert!(paint::meshes_json(&document).contains("part:mesh"));
    assert!(!bins(&document).is_empty());
    let half = std::f64::consts::FRAC_1_SQRT_2;
    document.placements.push(Placement3d { part_id: "mesh".into(), container_id: "bin".into(), pose: Pose3d { x: 10.0, qz: half, qw: half, ..Pose3d::default() }, ..Placement3d::default() });
    let body = &bodies(&document, &document.placements)[0];
    assert!(close(body.min, [4.0, 1.0, 3.0]));
    assert!(close(body.max, [7.0, 3.0, 7.0]));
}

#[test]
fn inline_target_mesh_bounds_use_anchored_scale() {
    let positions = vec![1.0, 2.0, 3.0, 3.0, 2.0, 3.0, 1.0, 5.0, 3.0, 1.0, 2.0, 7.0];
    let indices = vec![0, 2, 1, 0, 1, 3, 0, 3, 2, 1, 2, 3];
    let source_id = crate::schema::snapshot::mesh_source_id(&positions, &indices);
    let container = Container3d { id: "scaled".into(), shape: ContainerShape3d::Mesh { positions, indices, source_id, scale: [2.0, 3.0, 0.5] }, ..Container3d::default() };
    assert_eq!(container_bounds(&container), ([1.0, 2.0, 3.0], [5.0, 11.0, 5.0]));
}

#[test]
fn interactive_copy_keys_are_canonical_and_disjoint_from_targets() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/copy-key.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let key = PlacementKey { part_id: case["partId"].as_str().unwrap().into(), copy: case["copy"].as_u64().unwrap() as u32 };
        let encoded = case["key"].as_str().unwrap();
        assert_eq!(key_id(&key), encoded);
        assert_eq!(parse_key(encoded), Some(key));
        assert!(parse_key(case["targetKey"].as_str().unwrap()).is_none());
    }
    for invalid in fixture["invalid"].as_array().unwrap() { assert!(parse_key(invalid.as_str().unwrap()).is_none()); }
}

#[test]
fn child_projection_bounds_match_language_neutral_vectors() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/child-projection.json")).unwrap();
    let positions: Vec<f64> = decode(&fixture["positions"]);
    for case in fixture["cases"].as_array().unwrap() {
        let rotation: [f64; 4] = decode(&case["rotation"]);
        let expected = (decode::<[f64; 3]>(&case["min"]), decode::<[f64; 3]>(&case["max"]));
        assert_eq!(rotated_mesh_bounds(&positions, rotation), expected);
    }
}

#[test]
fn unresolved_geometry_preserves_authored_report_totals_and_marks_checks_unavailable() {
    use crate::schema::snapshot::Part3d;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/unresolved-report.json")).unwrap();
    let child = || semio_framework_pack_json::from_json_str(r#"{"childId":"mesh","target":{"artifactId":"mesh","dialect":{"artifactKind":"s.stdio.semio","standard":"v1","subset":"mesh"}}}"#, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let parts = fixture["parts"].as_array().unwrap().iter().map(|p| Part3d { id: p["id"].as_str().unwrap().into(), quantity: p["quantity"].as_u64().unwrap() as u32, mass: p["mass"].as_f64().unwrap(), shape: Shape3d::MeshChild { child: child() }, ..Default::default() }).collect();
    let placements = fixture["placements"].as_array().unwrap().iter().map(|p| Placement3d { part_id: p["part"].as_str().unwrap().into(), copy: p["copy"].as_u64().unwrap() as u32, container_id: p["target"].as_str().unwrap().into(), container_copy: p["targetCopy"].as_u64().unwrap() as u32, ..Default::default() }).collect();
    let containers = vec![crate::schema::snapshot::Container3d { id: "c".into(), quantity: 2, shape: ContainerShape3d::Box { width: 100.0, depth: 100.0, height: 100.0 }, ..Default::default() }];
    let document = Nest3dSnapshot { parts, containers, placements, ..Default::default() };
    let found = figures(&document); let expected = &fixture["expected"];
    assert_eq!(found.placed as u64, expected["placed"].as_u64().unwrap());
    assert_eq!(found.unplaced, expected["unplaced"].as_u64().unwrap());
    assert_eq!(found.used_containers as u64, expected["usedContainers"].as_u64().unwrap());
    assert_eq!(found.mass, expected["mass"].as_f64().unwrap());
    assert!(!found.report_available);
    for locale in [semio_ui_locale::Locale::En, semio_ui_locale::Locale::De] {
        let rows = tables::report_rows(&document, locale);
        assert!(rows.iter().any(|(id, _)| id == "geometry-check"));
        assert!(!rows.iter().any(|(id, _)| id.starts_with("violation:")));
    }
}

#[test]
fn saved_viewer_report_uses_captured_parts_and_targets() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/linked-mesh-report.json")).unwrap();
    let child = || semio_framework_pack_json::from_json_str(r#"{"childId":"mesh","target":{"artifactId":"mesh","dialect":{"artifactKind":"s.stdio.semio","standard":"v1","subset":"mesh"}}}"#, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let [x, y, z] = decode(&fixture["translation"]);
    let mut document = Nest3dSnapshot {
        parts: vec![Part3d { id: "part".into(), quantity: 1, mass: decode(&fixture["mass"]), shape: Shape3d::MeshChild { child: child() }, ..Default::default() }],
        containers: vec![Container3d { id: "target".into(), quantity: 1, shape: ContainerShape3d::MeshChild { child: child(), scale: [1.0; 3] }, ..Default::default() }],
        placements: vec![Placement3d { part_id: "part".into(), container_id: "target".into(), pose: Pose3d { x, y, z, ..Default::default() }, ..Default::default() }],
        ..Default::default()
    };
    document.rules.objective = Objective3d::SubsetSum;
    document.rules.gravity = false;
    document.rules.target_volume = Some(decode(&fixture["targetVolume"]));
    let mesh = |scale: f64| ViewerChildMesh {
        revision: [1; 32],
        positions: decode::<Vec<f64>>(&fixture["positions"]).into_iter().map(|value| scale * value).collect(),
        indices: decode(&fixture["indices"]),
    };
    let mut children = ViewerChildMeshes::default();
    children.parts.insert("part".into(), mesh(1.0));
    assert!(figures_with_children(&document, &children).1.is_none());
    children.containers.insert("target".into(), mesh(decode(&fixture["containerScale"])));
    let (figures, violations) = figures_with_children(&document, &children);
    assert!(violations.unwrap().is_empty());
    assert!(figures.report_available);
    let [cargo] = figures.cargo.as_slice() else { panic!("expected one cargo row") };
    assert_eq!(cargo.mass, decode::<f64>(&fixture["mass"]));
    assert_eq!(cargo.items, 1);
    assert!((cargo.height - decode::<f64>(&fixture["expectedHeight"])).abs() < 1e-8);
    assert!((cargo.fill - decode::<f64>(&fixture["expectedFill"])).abs() < 1e-8);
    assert!(close(cargo.centre_of_mass.unwrap(), decode(&fixture["expectedCentre"])));
    assert!((figures.subset_volume.unwrap().0 - decode::<f64>(&fixture["expectedVolume"])).abs() < 1e-8);
    let rows = tables::report_rows_with_children(&document, semio_ui_locale::Locale::En, Some(&children));
    assert!(rows.iter().any(|(id, _)| id == "subset-volume"));
    assert!(!rows.iter().any(|(id, _)| id == "geometry-check"));
    let mut inline = document.clone();
    let part = &children.parts["part"];
    inline.parts[0].shape = Shape3d::Mesh { positions: part.positions.clone(), indices: part.indices.clone() };
    let target = &children.containers["target"];
    inline.containers[0].shape = ContainerShape3d::Mesh {
        positions: target.positions.clone(), indices: target.indices.clone(), scale: [1.0; 3],
        source_id: crate::schema::snapshot::mesh_source_id(&target.positions, &target.indices),
    };
    assert_eq!(tables::report_rows(&inline, semio_ui_locale::Locale::En), rows);
    let inline_bounds = bodies(&inline, &inline.placements);
    let linked_bounds = bodies_on_waiting_page_with_children(&document, &document.placements, &[], 0, &children);
    assert_eq!(inline_bounds, linked_bounds);
    document.placements[0].pose.x = decode(&fixture["outsideX"]);
    let (outside, violations) = figures_with_children(&document, &children);
    assert!(outside.subset_volume.is_none());
    assert!(!violations.unwrap().is_empty());
}

#[test]
fn saved_loading_order_uses_linked_target_and_delivery_stops() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/linked-load-order.json")).unwrap();
    let child = semio_framework_pack_json::from_json_str(r#"{"childId":"mesh","target":{"artifactId":"mesh","dialect":{"artifactKind":"s.stdio.semio","standard":"v1","subset":"mesh"}}}"#, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let mut document = Nest3dSnapshot {
        containers: vec![Container3d { id: "target".into(), quantity: 1, shape: ContainerShape3d::MeshChild { child, scale: [1.0; 3] }, ..Default::default() }],
        ..Default::default()
    };
    document.rules.gravity = false;
    let size = decode(&fixture["partSize"]);
    for row in fixture["placements"].as_array().unwrap() {
        let id: String = decode(&row["partId"]);
        let [x, y, z] = decode(&row["position"]);
        document.parts.push(Part3d { id: id.clone(), quantity: 1, unload_order: Some(decode(&row["stop"])), shape: Shape3d::Box { width: size, depth: size, height: size }, ..Default::default() });
        document.placements.push(Placement3d { part_id: id, container_id: "target".into(), pose: Pose3d { x, y, z, ..Default::default() }, ..Default::default() });
    }
    let mut children = ViewerChildMeshes::default();
    let order = |children: &ViewerChildMeshes| sequence(&document, Some(children)).into_iter().map(|key| key.part_id).collect::<Vec<_>>();
    assert_eq!(order(&children), decode::<Vec<String>>(&fixture["authoredOrder"]));
    children.containers.insert("target".into(), ViewerChildMesh { revision: [4; 32], positions: decode(&fixture["positions"]), indices: decode(&fixture["indices"]) });
    assert_eq!(order(&children), decode::<Vec<String>>(&fixture["loadingOrder"]));
}

#[test]
fn table_counts_match_fixture_for_repeated_and_unused_copies() {
    use crate::schema::snapshot::{Part3d, Container3d};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/table-counts.json")).unwrap();
    let parts = fixture["parts"].as_array().unwrap().iter().map(|p| Part3d { id: p["id"].as_str().unwrap().into(), quantity: p["quantity"].as_u64().unwrap() as u32, ..Default::default() }).collect();
    let containers = fixture["containers"].as_array().unwrap().iter().map(|p| Container3d { id: p["id"].as_str().unwrap().into(), quantity: p["quantity"].as_u64().unwrap() as u32, ..Default::default() }).collect();
    let placements = fixture["placements"].as_array().unwrap().iter().map(|p| Placement3d { part_id: p["part"].as_str().unwrap().into(), copy: p["copy"].as_u64().unwrap() as u32, container_id: p["target"].as_str().unwrap().into(), container_copy: p["targetCopy"].as_u64().unwrap() as u32, ..Default::default() }).collect();
    let document = Nest3dSnapshot { parts, containers, placements, ..Default::default() };
    let part_counts: Vec<_> = tables::part_rows_for(&document, &document.placements, semio_ui_locale::Locale::En).into_iter().map(|(_, row)| row[2].clone()).collect();
    let container_counts: Vec<_> = tables::container_rows(&document, semio_ui_locale::Locale::En).into_iter().map(|(_, row)| row[2].clone()).collect();
    assert_eq!(part_counts, decode::<Vec<String>>(&fixture["partCounts"]));
    assert_eq!(container_counts, decode::<Vec<String>>(&fixture["containerCounts"]));
}

#[test]
fn linked_target_scale_is_guarded_undoable_and_used_in_scene_and_solver() {
    use crate::schema::mutations::scale_mesh_container::ScaleMeshContainer;
    use crate::schema::snapshot::{Container3d, ContainerShape3d, Nest3dSnapshot};
    use crate::Nest3dMutation;
    use semio_os_kernel::ColdMutation;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/linked-target-scale.json")).unwrap();
    let child = decode(&fixture["child"]);
    let before = decode(&fixture["before"]);
    let after = decode(&fixture["after"]);
    let target = Container3d { id: "linked".into(), quantity: 1, shape: ContainerShape3d::MeshChild { child, scale: before }, ..Default::default() };
    let (source, _) = target.shape.mesh_scale_source().unwrap();
    let edit = Nest3dMutation::ScaleMeshContainer(ScaleMeshContainer { id: target.id.clone(), expected_source_id: source.clone(), expected_scale: before, scale: after });
    let document = Nest3dSnapshot { containers: vec![target], ..Default::default() };
    let undo = edit.inverse(&document).unwrap();
    let (next, _) = protocol::apply_mutation(&document, &edit).unwrap();
    assert_eq!(next.containers[0].shape.mesh_scale_source(), Some((source, after)));
    assert!(edit.inverse(&next).unwrap().is_empty());
    assert_eq!(protocol::apply_mutation(&next, &undo[0]).unwrap().0, document);

    let positions: Vec<f64> = decode(&fixture["positions"]);
    let indices: Vec<u32> = decode(&fixture["indices"]);
    let mut children = ViewerChildMeshes::default();
    children.containers.insert("linked".into(), ViewerChildMesh { revision: [2; 32], positions: positions.clone(), indices: indices.clone() });
    let bins = bins_for_with(&next, &[], Some(&children));
    let min: [f64; 3] = decode(&fixture["minimum"]);
    let max: [f64; 3] = decode(&fixture["maximum"]);
    assert_eq!(bins[0].min, [0.0, min[1], min[2]]);
    assert_eq!(bins[0].max, [max[0] - min[0], max[1], max[2]]);
    let bounds = (bins[0].min, bins[0].max);
    assert_eq!(paint::extent(&next, &[], Some(&children)), bounds);
    assert_eq!(paint::frame_extent(&next, &[], &paint::Marks { load_step: 1, ..Default::default() }, Some(&children)), bounds);
    assert_ne!(paint::extent(&next, &[], None), bounds);
    let rows = tables::container_rows_with_children(&next, &[], semio_ui_locale::Locale::En, Some(&children));
    assert_eq!(rows[0].1[1], format!("{} × {} × {}", max[0] - min[0], max[1] - min[1], max[2] - min[2]));
    assert_eq!(tables::container_rows_with_children(&next, &[], semio_ui_locale::Locale::En, Some(&ViewerChildMeshes::default()))[0].1[1], "Unavailable");
    let problem = crate::problem::Nest3dProblem::with_linked_meshes(&next, |slot, _| (slot == crate::problem::LinkedMeshSlot::Container).then_some((positions.as_slice(), indices.as_slice()))).unwrap();
    let semio_s_plugin_nest_spatial::ContainerShape::Mesh { vertices, triangles } = &problem.problem().containers[0].shape else { panic!("expected mesh geometry"); };
    let mesh = crate::io::mesh_formats::Mesh { positions: vertices.iter().flatten().copied().collect(), indices: triangles.iter().flatten().copied().collect() };
    assert_eq!(export::bounds(&mesh.positions), (min, max));
    assert!((export::volume_and_centroid(&mesh).0 - decode::<f64>(&fixture["volume"])).abs() < 1e-10);
}

#[test]
fn large_waiting_selection_has_a_bounded_projection_and_retains_individual_access() {
    let mut document: Nest3dSnapshot = decode(&fixture()["document"]);
    document.parts.truncate(1);
    let case: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/waiting-selection-cap.json")).unwrap();
    document.parts[0].quantity = case["quantity"].as_u64().unwrap() as u32;
    document.placements.clear();
    let ids: Vec<_> = (case["selectedStart"].as_u64().unwrap() as u32..case["selectedEnd"].as_u64().unwrap() as u32).map(|copy| key_id(&PlacementKey { part_id: document.parts[0].id.clone(), copy })).collect();
    let shown = bodies_on_waiting_page(&document, &[], &ids, 0);
    assert_eq!(shown.iter().filter(|body| body.staged).count(), case["expectedShown"].as_u64().unwrap() as usize);
    assert_eq!(ids.len(), 900);
    let last = ids.last().unwrap().clone();
    assert!(bodies_on_waiting_page(&document, &[], &[last.clone()], 0).iter().any(|body| body.id == last));
    assert!(bodies_on_waiting_page(&document, &[], &ids, case["lastPage"].as_u64().unwrap() as u32).iter().any(|body| body.id == last));
}

#[test]
fn waiting_pages_cross_part_kind_boundaries() {
    let case: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/waiting-kinds.json")).unwrap();
    let mut document: Nest3dSnapshot = decode(&fixture()["document"]);
    for (part, row) in document.parts.iter_mut().zip(case["parts"].as_array().unwrap()) { part.id = row["id"].as_str().unwrap().into(); part.quantity = row["quantity"].as_u64().unwrap() as u32; }
    document.placements.truncate(1);
    document.placements[0].part_id = case["placed"][0]["partId"].as_str().unwrap().into();
    document.placements[0].copy = case["placed"][0]["copy"].as_u64().unwrap() as u32;
    assert_eq!(waiting_page_count(&document, &document.placements), case["pageCount"].as_u64().unwrap() as u32);
    for page in 0..2 {
        let staged: Vec<String> = bodies_on_waiting_page(&document, &document.placements, &[], page).into_iter().filter(|body| body.staged).map(|body| body.id).collect();
        assert_eq!(staged.first().unwrap(), case["pageStarts"][page as usize].as_str().unwrap());
        if page == 1 { assert_eq!(staged, decode::<Vec<String>>(&case["lastPage"])); }
    }
}


#[test]
fn one_requested_target_copy_keeps_the_base_projection_stable() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/target-reveal.json")).unwrap();
    let id = fixture["container"].as_str().unwrap();
    let document = Nest3dSnapshot { containers: vec![Container3d { id: id.into(), quantity: fixture["quantity"].as_u64().unwrap() as u32, ..Default::default() }], ..Default::default() };
    let rows = fixture["used"].as_array().unwrap().iter().map(|copy| Placement3d { container_id: id.into(), container_copy: copy.as_u64().unwrap() as u32, ..Default::default() }).collect::<Vec<_>>();
    let base = bins_for_with(&document, &rows, None);
    for case in fixture["cases"].as_array().unwrap() {
        let reveal = case["reveal"].as_u64().map(|copy| target_copy_id(id, copy as u32));
        let bins = bins_for_reveal(&document, &rows, None, reveal.as_deref());
        let expected = case["copies"].as_array().unwrap().iter().map(|copy| copy.as_u64().unwrap() as u32).collect::<Vec<_>>();
        assert_eq!(bins.iter().map(|bin| bin.copy).collect::<Vec<_>>(), expected);
        assert_eq!(&bins[..base.len()], base.as_slice());
        if bins.len() > base.len() {
            let extra = bins.last().unwrap();
            assert!(base.iter().all(|bin| extra.min[1] > bin.max[1]));
            assert!(base.iter().any(|bin| bin.min[0] == extra.min[0] && bin.max[0] == extra.max[0]));
            assert_eq!(bin_at(&bins, [(extra.min[0] + extra.max[0]) / 2.0, (extra.min[1] + extra.max[1]) / 2.0, 0.0]).unwrap().copy, extra.copy);
        }
    }
    assert_eq!(parse_target_copy(&target_copy_id(id, 4)), Some((id, 4)));
    assert_eq!(parse_target_copy("target-copy:a#01"), None);
}
