/// 📤️ Geometry export: the headless `geometry:obj` bytes of a bundled example, measured by an oracle that shares no code with the exporter.

//#region 🔖️GeometryExport
/// 📖️ Reads the vertices and fan-triangulated faces of Wavefront OBJ text; relative (negative) indices and every statement but `v`/`f` are refused or skipped, so a writer that emits anything else fails loudly.
fn obj_triangles(text: &str) -> (Vec<f32>, Vec<u32>) {
    let (mut positions, mut indices) = (Vec::new(), Vec::new());
    for line in text.lines() {
        let mut words = line.split_whitespace();
        match words.next() {
            Some("v") => positions.extend(words.take(3).map(|word| word.parse::<f32>().expect("obj vertex coordinate"))),
            Some("f") => {
                let corners: Vec<u32> = words.map(|word| {
                    let index: i64 = word.split('/').next().and_then(|head| head.parse().ok()).expect("obj face corner");
                    assert!(index > 0, "relative obj indices are not written by the exporter");
                    (index - 1) as u32
                }).collect();
                for pair in corners.windows(2).skip(1) {
                    indices.extend([corners[0], pair[0], pair[1]]);
                }
            }
            _ => {}
        }
    }
    (positions, indices)
}

/// 📤️ `rectangle-extrude-volume` evaluated headless and exported as OBJ (the bytes behind the `geometry:obj` port) is the analytic box: `parry3d` re-measures volume and bounds from the re-parsed text against the committed fixture, and the document encoding is plain text.
#[test]
fn rectangle_extrude_volume_exports_obj_that_the_oracle_measures_as_the_analytic_box() {
    let _guard = exclusive();
    operators_installed();
    let fixture: ExampleGeometryFixture = serde_json::from_str(include_str!("../../../../../🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/📦️rectangle-extrude-volume/🧪️tests/🧫️fixtures/🧩️example/🔣️.json")).expect("expected-stats fixture parses");
    let Generation3dSnapshot { host_snapshot: graph, generation } = parse_dsl(include_str!("../../../../../🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/📦️rectangle-extrude-volume/🖼️assets/📦️rectangle-extrude-volume/🗣️.dsl.semio")).expect("example dsl parses");
    generation.retire_cold();
    let cfg = semio_s_artifact_procedural_3d_editor_config::Generation3dConfig::default();
    let mut host = FlowHost::from_host_snapshot(graph).with_history_store_factory(::semio_framework_artifact_flow_flow::FLOW_HISTORY_STORE_FACTORY).with_geometry_port(geometry_session().port());
    host.set_neuron_kind_info_map(flow_neuron_kind_info_map());
    let eval_json = host.evaluate().expect("example evaluates");
    transfer_evaluation_geometry(&host, &eval_json);
    let mut session = semio_os_flow::FlowEvalSession::new().with_geometry_port(geometry_session().port());
    resolve_preview_geometry(&eval_json, &host.host_snapshot, &cfg.lod_mode, &mut session);
    let meshes = semio_s_artifact_procedural_3d_preview_eval::export_meshes_from_evaluation(&host.host_snapshot, &session, None).expect("the retained evaluation prepares its surfaces");
    let export = semio_s_artifact_procedural_3d_io::document_io::export_prepared_geometry(&meshes, "obj").expect("obj exports");
    retire_eval_session(session);
    retire_host(host);
    assert_eq!(export.encoding, None, "obj is a textual download");
    assert!(export.filename.ends_with(".obj"), "download filename {}", export.filename);
    let (positions, indices) = obj_triangles(&export.data);
    assert!(indices.len() / 3 >= fixture.expect.min_triangles, "{}: {} exported triangles, expected at least {}", fixture.example, indices.len() / 3, fixture.expect.min_triangles);
    let (volume, minimum, maximum) = parry_oracle(&positions, &indices);
    let expected = fixture.expect.volume.expect("this example states an analytic volume");
    assert!((volume - expected).abs() <= fixture.expect.volume_tolerance, "{}: exported obj volume {volume} vs expected {expected} beyond {}", fixture.example, fixture.expect.volume_tolerance);
    for axis in 0..3 {
        assert!((minimum[axis] - fixture.expect.bounding_box_min[axis]).abs() <= fixture.expect.bounding_box_tolerance, "{}: exported obj bbox min axis {axis} is {}", fixture.example, minimum[axis]);
        assert!((maximum[axis] - fixture.expect.bounding_box_max[axis]).abs() <= fixture.expect.bounding_box_tolerance, "{}: exported obj bbox max axis {axis} is {}", fixture.example, maximum[axis]);
    }
}
//#endregion 🔖️GeometryExport
