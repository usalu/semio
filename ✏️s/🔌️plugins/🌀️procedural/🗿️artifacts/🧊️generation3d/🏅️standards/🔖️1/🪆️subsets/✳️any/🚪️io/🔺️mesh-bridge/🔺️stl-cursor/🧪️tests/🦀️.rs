//! 🧪️ Original mesh facets match the shared independent triangle witness.
use super::*;
use semio_framework_value::{effect_fixture::with_effect, RetainedCloneGrant};

#[test]
fn paid_basic_mesh_cursor_rejects_stale_sources_and_matches_fixture() {
    let fixture: semio_framework_value::serde_json::Value = semio_framework_value::serde_json::from_str(include_str!("../../../../../../../../../../../🗄️stdio/🗿️artifacts/🔺️stl/🧪️tests/🔣️incremental-export.json")).unwrap();
    let mut mesh = MeshData::default();
    mesh.positions = fixture["mesh"]["positions"].as_array().unwrap().iter().map(|value| value.as_f64().unwrap() as f32).collect();
    mesh.indices = fixture["mesh"]["indices"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u32).collect();
    let source = MeshSource { cache: 7, epoch: 11 };
    let mut cursor = BasicStlMeshCursor::new(&mesh, source).unwrap().unwrap();
    let mut facet = None;
    let mut turns = 0;
    while !cursor.ready() {
        let demand = cursor.demand();
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_depth: demand.depth, ..Default::default() };
        let before = (cursor.phase, cursor.position, cursor.face);
        let denied = with_effect(RetainedCloneGrant { maximum_items: 0, ..grant }, 1, &mut None, |effect| cursor.step(&mesh, source, &mut facet, effect).unwrap());
        assert_eq!(denied.copied_items, 0);
        assert_eq!((cursor.phase, cursor.position, cursor.face), before);
        let short = RetainedCloneGrant { maximum_copy_bytes: demand.copy_bytes - 1, ..grant };
        assert_eq!(with_effect(short, 1, &mut None, |effect| cursor.step(&mesh, source, &mut facet, effect).unwrap()).copied_items, 0);
        assert!(with_effect(grant, 1, &mut None, |effect| cursor.step(&mesh, MeshSource { epoch: 12, ..source }, &mut facet, effect)).is_err());
        assert_eq!((cursor.phase, cursor.position, cursor.face), before);
        assert_eq!(with_effect(grant, 1, &mut None, |effect| cursor.step(&mesh, source, &mut facet, effect).unwrap()).copied_items, 1);
        turns += 1;
        assert!(turns < 100);
    }
    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: cursor.demand().copy_bytes, maximum_depth: 1, ..Default::default() };
    assert_eq!(with_effect(grant, 1, &mut None, |effect| cursor.step(&mesh, source, &mut facet, effect).unwrap()).copied_items, 1);
    let got = facet.take().unwrap();
    assert_eq!(got.normal, [0.0, 0.0, 1.0]);
    assert_eq!(got.vertices, [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]]);
    use semio_plugin::ArtifactSerializer;
    let snapshot = crate::semio_mesh_from_meshes(std::slice::from_ref(&mesh)).unwrap();
    let canonical = semio_framework_async::poll::resolve_ready(semio_s_artifact_stdio_semio_mesh_export::serializers::artifacts::stl::v_ascii::any::SemioMeshToStl::serialize(&snapshot)).unwrap();
    assert_eq!(canonical.triangles, vec![got]);
    let denied = RetainedCloneGrant { maximum_items: 0, ..grant };
    assert_eq!(with_effect(denied, 1, &mut None, |effect| cursor.rewind(&mesh, source, effect).unwrap()).copied_items, 0);
    assert!(cursor.complete());
    assert_eq!(with_effect(grant, 1, &mut None, |effect| cursor.rewind(&mesh, source, effect).unwrap()).copied_items, 1);
    let mut second = None;
    while !cursor.complete() { with_effect(grant, 1, &mut None, |effect| cursor.step(&mesh, source, &mut second, effect).unwrap()); }
    assert_eq!(second, Some(got));
    let mut stale = BasicStlMeshCursor::new(&mesh, source).unwrap().unwrap();
    mesh.positions.push(0.0);
    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: stale.demand().copy_bytes, maximum_depth: 1, ..Default::default() };
    assert!(with_effect(grant, 1, &mut None, |effect| stale.step(&mesh, source, &mut None, effect)).is_err());
    mesh.positions.pop();
    mesh.uvs = vec![0.0; 6];
    assert!(BasicStlMeshCursor::new(&mesh, source).unwrap().is_none());
}

#[test]
fn paid_mesh_to_stl_stream_matches_independent_fixture_and_closes_at_each_cut() {
    use semio_framework_value::{effect_fixture::{with_effect, settled}, RetainedUtf8Buffer};
    use crate::{StlAsciiRecordMeasure, StlTriangle};
    let fixture: semio_framework_value::serde_json::Value = semio_framework_value::serde_json::from_str(include_str!("../../../../../../../../../../../🗄️stdio/🗿️artifacts/🔺️stl/🧪️tests/🔣️incremental-export.json")).unwrap();
    let mut mesh = MeshData::default();
    mesh.positions = fixture["mesh"]["positions"].as_array().unwrap().iter().map(|value| value.as_f64().unwrap() as f32).collect();
    mesh.indices = fixture["mesh"]["indices"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u32).collect();
    let expected = fixture["cases"].as_array().unwrap().iter().find(|row| row["format"] == "stl").unwrap()["sample"].as_str().unwrap().replace("fixture", "part-0-generation3d-preview");
    for cut in [Some(0), Some(1), Some(8), None] {
        let source = MeshSource { cache: 7, epoch: 11 };
        let mut cursor = BasicStlMeshCursor::new(&mesh, source).unwrap().unwrap();
        let mut measure = StlAsciiRecordMeasure::new("part-0-generation3d-preview", cursor.triangle_count()).unwrap();
        let mut facet: Option<StlTriangle> = None;
        while !cursor.complete() {
            let demand = cursor.demand();
            let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_depth: demand.depth, ..Default::default() };
            assert_eq!(with_effect(grant, 1, &mut None, |effect| cursor.step(&mesh, source, &mut facet, effect).unwrap()).copied_items, 1);
            if let Some(value) = facet.take() {
                let demand = measure.demand();
                let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_depth: demand.depth, ..Default::default() };
                assert_eq!(with_effect(grant, 1, &mut None, |effect| measure.step(&value, effect).unwrap()).copied_items, 1);
            }
        }
        assert_eq!(measure.output_bytes(), Some(expected.len()));
        let demand = cursor.demand();
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_depth: demand.depth, ..Default::default() };
        with_effect(grant, 1, &mut None, |effect| cursor.rewind(&mesh, source, effect).unwrap());
        let mut sink = RetainedUtf8Buffer::new(expected.len());
        let demand = sink.reserve_demand();
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes, maximum_depth: demand.depth, ..Default::default() };
        with_effect(grant, 1, &mut None, |effect| { assert!(effect.performed(1).unwrap()); let receipt = sink.reserve(effect.grant()).unwrap(); *effect.actual() = Some(receipt.retained_capacity_bytes); });
        let mut writer = measure.into_stream().unwrap(); let mut turns = 0;
        while !writer.ready() && cut.is_none_or(|limit| turns < limit) {
            if writer.needs_facet() {
                while facet.is_none() {
                    let demand = cursor.demand();
                    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_depth: demand.depth, ..Default::default() };
                    with_effect(grant, 1, &mut None, |effect| cursor.step(&mesh, source, &mut facet, effect).unwrap());
                }
                let demand = writer.offer_demand();
                let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_depth: demand.depth, ..Default::default() };
                assert_eq!(with_effect(RetainedCloneGrant { maximum_copy_bytes: demand.copy_bytes - 1, ..grant }, 1, &mut None, |effect| writer.offer(&mut facet, effect).unwrap()).copied_items, 0);
                assert!(facet.is_some());
                assert_eq!(with_effect(grant, 1, &mut None, |effect| writer.offer(&mut facet, effect).unwrap()).copied_items, 1);
            } else {
                let demand = writer.demand(&sink).unwrap();
                let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes + 16, maximum_depth: demand.depth, ..Default::default() };
                let before = sink.len();
                assert_eq!(with_effect(RetainedCloneGrant { maximum_copy_bytes: demand.copy_bytes - 1, ..grant }, 1, &mut None, |effect| writer.step(&mut sink, effect).unwrap()).copied_items, 0);
                assert_eq!(sink.len(), before);
                assert_eq!(with_effect(grant, 1, &mut None, |effect| writer.step(&mut sink, effect).unwrap()).copied_items, 1);
            }
            turns += 1; assert!(turns < 1024);
        }
        if cut.is_none() { assert!(writer.ready()); assert_eq!(sink.original(), Some(expected.as_str())); }
        else { let demand = writer.cancel_demand(); let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_depth: demand.depth, ..Default::default() }; assert_eq!(with_effect(grant, 1, &mut None, |effect| writer.cancel(effect).unwrap()).copied_items, 1); }
        sink.begin_close();
        while !sink.terminal_is_empty() {
            let demand = sink.close_demand(256).unwrap();
            let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes.max(256), maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth };
            settled(with_effect(grant, 1 << 20, &mut None, |effect| sink.close_step(effect))).result.unwrap();
        }
    }
}
