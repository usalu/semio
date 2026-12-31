use super::*;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::default_remodeling_scene;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::FrameRef;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::MediaKind;
use protocol::os_spr::protocol_laws::{assert_diff_algebra_inverse_law, assert_mutation_diff_absorb_law};
use protocol::ColdMutationDiff;

fn stream(id: &str) -> MediaStream {
    MediaStream { id: id.into(), name: id.into(), kind: MediaKind::ImageSequence, camera_id: None, sync_offset_ms: 0.0, fps_hint: 30.0, frames: vec![FrameRef { index: 1, timestamp_ms: 33.0, asset_id: "a1".into() }], source: None }
}

fn scene_with_streams(ids: &[&str]) -> RemodelingSnapshot {
    RemodelingSnapshot { streams: ids.iter().map(|id| stream(id)).collect(), ..default_remodeling_scene() }
}

fn sync(id: &str, offset: f64) -> RemodelingDiff {
    RemodelingDiff::stream_rows(vec![RemodelingRow::Patch { key: id.into(), patch: MediaStreamPatch { sync_offset_ms: Some(offset), ..Default::default() } }])
}

fn frames(id: &str, removed: Vec<FrameRef>, added: Vec<FrameRef>) -> RemodelingDiff {
    RemodelingDiff::stream_rows(vec![RemodelingRow::Patch { key: id.into(), patch: MediaStreamPatch { frames: Some(RemodelingMembers { removed, added }), ..Default::default() } }])
}

fn frame(index: u32) -> FrameRef {
    FrameRef { index, timestamp_ms: f64::from(index) * 33.0, asset_id: "a1".into() }
}

#[test]
fn durable_content_neutral_cases_match_cold_reference() {
    use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingDurableArtifact;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️durable-content/🔣️.json")).unwrap();
    let before = fixture["assignedId"]["before"].as_str().unwrap();
    let after = fixture["assignedId"]["after"].as_str().unwrap();
    let stream_before = fixture["streamOffset"]["before"].as_f64().unwrap();
    let stream_after = fixture["streamOffset"]["after"].as_f64().unwrap();
    let chunks = |value: &serde_json::Value| value.as_array().unwrap().iter().map(|chunk| ByteBuffer::from_u8_slice(chunk.as_str().unwrap().as_bytes())).collect::<Vec<_>>();
    for case in fixture["cases"].as_array().unwrap() {
        let mut base = RemodelingDurableArtifactStore::new();
        let initial = chunks(&case["initial"]);
        if !initial.is_empty() || case["present"] == true { base.cold_insert("asset".into(), RemodelingDurableArtifact { kind: "mesh".into(), mime: None, width: 0, height: 0, chunks: initial }); }
        let rows = case["rows"].as_array().unwrap().iter().map(|row| match row["operation"].as_str().unwrap() {
            "create" => RemodelingContentRow::Append { id: "asset".into(), header: Some(RemodelingContentHeader { kind: "mesh".into(), mime: None, width: 0, height: 0 }), chunks: chunks(&row["chunks"]) },
            "append" => RemodelingContentRow::Append { id: "asset".into(), header: None, chunks: chunks(&row["chunks"]) },
            "truncate" => RemodelingContentRow::Truncate { id: "asset".into(), from: row["from"].as_u64().unwrap() },
            _ => panic!("unknown content operation"),
        }).collect();
        let original = base.clone();
        let streams = vec![MediaStream { sync_offset_ms: stream_before, ..stream("video") }];
        let gcps = vec![GroundControlPoint { id: "survey".into(), ..Default::default() }];
        let mut post = RemodelingSnapshot { durable_artifacts: base, id: before.into(), streams, gcps, ..default_remodeling_scene() };
        let untouched_gcps = post.gcps.as_ptr();
        let diff = RemodelingDiff { durable_artifacts: Some(RemodelingContentDelta { rows }), id: Some(after.into()), ..sync("video", stream_after) };
        let actual = protocol::apply_diff_cold_into(&diff, &mut post);
        assert_eq!(post.gcps.as_ptr(), untouched_gcps, "{} preserves untouched collection ownership", case["id"]);
        if case["refused"] == true {
            assert!(actual.is_err(), "{}", case["id"]);
            assert_eq!(post.durable_artifacts, original, "{} restores every prior row", case["id"]);
            assert_eq!(post.id, before, "{} leaves assignments untouched", case["id"]);
            assert_eq!(post.streams[0].sync_offset_ms, stream_before, "{} leaves other keyed collections untouched", case["id"]);
            continue;
        }
        actual.unwrap();
        assert_eq!(post.id, after, "{}", case["id"]);
        assert_eq!(post.streams[0].sync_offset_ms, stream_after, "{}", case["id"]);
        let expected = chunks(&case["expected"]);
        assert_eq!(post.durable_artifacts.get("asset").map(|artifact| artifact.chunks.as_slice()).unwrap_or_default(), expected.as_slice(), "{}", case["id"]);
    }
}

#[test]
fn thumbnail_rows_apply_and_restore_neutral_cases() {
    use protocol::ColdDiffAlgebra;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️thumbnail-rows/🔣️.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let binding = ThumbnailBinding { source_content_id: "source-a".into(), recipe: "rgba-box-png-v1".into(), blob: None, failure: Some("failed".into()) };
        let mut scene = default_remodeling_scene();
        for key in case["initial"].as_array().unwrap() { scene.thumbnail_bindings.cold_insert(key.as_str().unwrap().into(), binding.clone()); }
        let original = scene.clone();
        let key = case["key"].as_str().unwrap().to_string();
        let row = if case["operation"] == "insert" { RemodelingRow::Insert { entity: RemodelingThumbnailBindingEntry { key, binding } } } else { RemodelingRow::Remove { key } };
        let diff = RemodelingDiff { id: Some("updated".into()), thumbnail_bindings: Some(RemodelingRows { rows: vec![row] }), ..Default::default() };
        let inverse = diff.inverse(&scene);
        let result = protocol::apply_diff_cold_into(&diff, &mut scene);
        if case["refused"] == true { assert!(result.is_err(), "{}", case["id"]); assert_eq!(scene, original); continue; }
        result.unwrap();
        let actual: Vec<_> = scene.thumbnail_bindings.iter().map(|(key, _)| key.as_str()).collect();
        let expected: Vec<_> = case["expected"].as_array().unwrap().iter().map(|key| key.as_str().unwrap()).collect();
        assert_eq!(actual, expected, "{}", case["id"]);
        protocol::apply_diff_cold_into(&inverse, &mut scene).unwrap();
        assert_eq!(scene, original, "{}", case["id"]);
    }
}

#[test]
fn retained_preflight_refuses_each_nonempty_keyed_delta_before_staging() {
    use super::retained_test_support::{grant, receipt};
    use protocol::{RetainedDiffApply, RetainedDone, RetainedReply};
    use semio_framework_value::{RetirementDemand, ValueError, ValueRefusalKind};
    use semio_framework_value_clone_source_testing::{FixtureSource, drive::drive_reply};

    let close = |mut apply: RemodelingApply| -> Vec<RetirementDemand> {
        apply.begin_close();
        let mut demands = Vec::new();
        for _ in 0..4096 {
            if apply.terminal_is_empty() {
                return demands;
            }
            let demand = apply.close_demand(4096).unwrap();
            let work = apply.close_work_demand(4096).unwrap();
            let outcome = drive_reply(grant(demand), work, receipt, |effect, reply: RetainedReply<'_>, recover| -> Result<RetainedDone<'_>, ValueError> {
                apply.close_reply(None, 4096, effect, reply, recover)
            });
            assert!(outcome.result.unwrap().progress().fits(grant(demand)));
            demands.push(demand);
        }
        panic!("unstarted Remodel diff did not close");
    };
    let base = FixtureSource::from_owner(default_remodeling_scene());
    let post = FixtureSource::from_owner(default_remodeling_scene());
    let untouched_close = close(RemodelingApply::new());
    for diff in [
        RemodelingDiff::stream_rows(vec![RemodelingRow::Remove { key: "stream".into() }]),
        RemodelingDiff::asset_rows(vec![RemodelingRow::Remove { key: "asset".into() }]),
        RemodelingDiff { thumbnail_bindings: Some(RemodelingRows { rows: vec![RemodelingRow::Remove { key: "thumbnail".into() }] }), ..Default::default() },
        RemodelingDiff::content_rows(vec![RemodelingContentRow::Truncate { id: "content".into(), from: 0 }]),
        RemodelingDiff::camera_rows(vec![RemodelingRow::Remove { key: "camera".into() }]),
        RemodelingDiff::rig_rows(vec![RemodelingRow::Remove { key: "camera".into() }]),
        RemodelingDiff::gcp_rows(vec![RemodelingRow::Remove { key: "gcp".into() }]),
    ] {
        let diff = FixtureSource::from_owner(RemodelingDiff { id: Some("must not stage".into()), ..diff });
        let apply = RemodelingApply::new();
        let error = apply.preflight_demand(diff.borrow(), base.borrow(), post.borrow(), 4096, 4096).unwrap_err();
        assert_eq!(error.kind, ValueRefusalKind::UnsupportedOwner);
        assert_eq!(error.retained_progress(), Default::default());
        assert_eq!(close(apply), untouched_close);
    }
    let empty = FixtureSource::from_owner(RemodelingDiff {
        id: Some("supported assignment".into()),
        streams: Some(Default::default()),
        assets: Some(Default::default()),
        durable_artifacts: Some(Default::default()),
        calibration: Some(Default::default()),
        gcps: Some(Default::default()),
        ..Default::default()
    });
    let apply = RemodelingApply::new();
    assert!(apply.preflight_demand(empty.borrow(), base.borrow(), post.borrow(), 4096, 4096).is_ok());
    assert_eq!(close(apply), untouched_close);
}

#[semio_framework_async_macros::async_test]
async fn empty_diff_is_identity_and_absorb_is_fieldwise_last_writer() {
    let scene = default_remodeling_scene();
    assert_eq!(protocol::apply_diff_cold(&RemodelingDiff::default(), &scene).expect("valid identity diff"), scene);

    let mut diff = RemodelingDiff::default();
    diff.absorb(RemodelingDiff::gcp_rows(Vec::new()));
    assert!(diff.gcps.is_some());
    diff.absorb(RemodelingDiff::default());
    assert!(diff.gcps.is_some(), "absorbing empty never clobbers a real entry");
}

/// 🧩 Keyed rows apply in key order: an insert lands at the key's ordered position, a replace keeps it, a remove drops it, a patch writes the addressed member only.
#[semio_framework_async_macros::async_test]
async fn rows_apply_at_their_ordered_position() {
    let base = scene_with_streams(&["b", "d"]);
    let mut diff = RemodelingDiff::stream_rows(vec![RemodelingRow::Insert { entity: stream("c") }]);
    diff.absorb(RemodelingDiff::stream_rows(vec![RemodelingRow::Insert { entity: stream("a") }]));
    diff.absorb(sync("d", 5.0));
    let next = protocol::apply_diff_cold(&diff, &base).expect("diff applies");
    assert_eq!(next.streams.iter().map(|stream| stream.id.as_str()).collect::<Vec<_>>(), vec!["a", "b", "c", "d"]);
    assert_eq!(next.streams[3].sync_offset_ms, 5.0);
}

/// 🚫️ Malformed rows are rejected with a typed error.
#[semio_framework_async_macros::async_test]
async fn malformed_rows_are_rejected() {
    let base = scene_with_streams(&["b"]);
    for diff in [
        RemodelingDiff::stream_rows(vec![RemodelingRow::Insert { entity: stream("b") }]),
        RemodelingDiff::stream_rows(vec![RemodelingRow::Replace { entity: stream("x") }]),
        RemodelingDiff::stream_rows(vec![RemodelingRow::Remove { key: "x".into() }]),
        sync("x", 1.0),
        frames("b", vec![frame(9)], Vec::new()),
        RemodelingDiff::content_rows(vec![RemodelingContentRow::Truncate { id: "ghost".into(), from: 0 }]),
    ] {
        assert!(protocol::apply_diff_cold(&diff, &base).is_err(), "{diff:?} must be rejected");
    }
}

/// ➕️ Absorb coalesces same-key rows: insert∘patch folds into the insert, insert∘remove cancels, patch∘patch merges per slot, remove∘insert is a replace, patch∘remove is a remove, and member edits cancel.
#[semio_framework_async_macros::async_test]
async fn absorb_coalesces_rows_of_one_key() {
    let mut created = RemodelingDiff::stream_rows(vec![RemodelingRow::Insert { entity: stream("x") }]);
    created.absorb(sync("x", 7.0));
    assert_eq!(created.streams.as_ref().expect("streams delta").rows, vec![RemodelingRow::Insert { entity: MediaStream { sync_offset_ms: 7.0, ..stream("x") } }], "insert∘patch folds into the insert");
    created.absorb(RemodelingDiff::stream_rows(vec![RemodelingRow::Remove { key: "x".into() }]));
    assert_eq!(created.streams, Some(RemodelingRows::default()), "insert∘remove cancels");

    let mut patched = sync("a", 1.0);
    patched.absorb(sync("a", 2.0));
    patched.absorb(frames("a", Vec::new(), vec![frame(2)]));
    patched.absorb(frames("a", vec![frame(2)], vec![frame(3)]));
    let rows = patched.streams.expect("streams delta").rows;
    assert_eq!(rows.len(), 1, "patch∘patch of one member is one row");
    assert_eq!(rows[0], RemodelingRow::Patch { key: "a".into(), patch: MediaStreamPatch { sync_offset_ms: Some(2.0), frames: Some(RemodelingMembers { removed: Vec::new(), added: vec![frame(3)] }), ..Default::default() } }, "the member edits cancel and merge");

    let mut replaced = RemodelingDiff::stream_rows(vec![RemodelingRow::Remove { key: "a".into() }]);
    replaced.absorb(RemodelingDiff::stream_rows(vec![RemodelingRow::Insert { entity: stream("a") }]));
    assert!(matches!(replaced.streams.expect("streams delta").rows.as_slice(), [RemodelingRow::Replace { .. }]), "remove∘insert is a replace");

    let mut removed = sync("a", 1.0);
    removed.absorb(RemodelingDiff::stream_rows(vec![RemodelingRow::Remove { key: "a".into() }]));
    assert!(matches!(removed.streams.expect("streams delta").rows.as_slice(), [RemodelingRow::Remove { .. }]), "patch∘remove is a remove");

    let mut content = RemodelingDiff::content_rows(vec![RemodelingContentRow::Append { id: "c".into(), header: None, chunks: Vec::new() }]);
    content.absorb(RemodelingDiff::content_rows(vec![RemodelingContentRow::Append { id: "c".into(), header: None, chunks: vec![ByteBuffer::from_u8_slice(b"x")] }]));
    assert_eq!(content.durable_artifacts.expect("content delta").rows.len(), 1, "contiguous appends to one artifact merge");
}

/// ➕️ LAW: `absorb(d1, d2)` applies like `d1` then `d2` over the row kinds this vocabulary builds.
#[semio_framework_async_macros::async_test]
async fn absorb_equals_sequential_application() {
    let base = scene_with_streams(&["a", "b"]);
    let firsts = [sync("a", 1.0), RemodelingDiff::stream_rows(vec![RemodelingRow::Insert { entity: stream("c") }]), RemodelingDiff::stream_rows(vec![RemodelingRow::Remove { key: "a".into() }]), frames("a", vec![frame(1)], Vec::new())];
    let seconds = [
        sync("a", 2.0),
        sync("c", 3.0),
        frames("a", Vec::new(), vec![frame(4)]),
        frames("a", Vec::new(), vec![frame(1)]),
        RemodelingDiff::stream_rows(vec![RemodelingRow::Remove { key: "c".into() }]),
        RemodelingDiff::stream_rows(vec![RemodelingRow::Insert { entity: stream("a") }]),
    ];
    for d1 in &firsts {
        let mid = protocol::apply_diff_cold(d1, &base).expect("first diff applies");
        for d2 in &seconds {
            if protocol::apply_diff_cold(d2, &mid).is_ok() {
                assert_mutation_diff_absorb_law(&base, d1.clone(), d2.clone()).await;
            }
        }
    }
}

/// 🔁️ LAW: the negative delta applied after the diff restores the base — streams, member edits, params facets, result slots and content rows included.
#[semio_framework_async_macros::async_test]
async fn the_negative_delta_restores_the_base() {
    let mut base = scene_with_streams(&["a", "b"]);
    base.durable_artifacts.cold_insert("held".into(), RemodelingDurableArtifact { kind: "sparse".into(), mime: None, width: 0, height: 0, chunks: vec![ByteBuffer::from_u8_slice(b"1"), ByteBuffer::from_u8_slice(b"2")] });
    let mut diff = RemodelingDiff::stream_rows(vec![RemodelingRow::Remove { key: "a".into() }]);
    diff.absorb(RemodelingDiff::stream_rows(vec![RemodelingRow::Insert { entity: stream("z") }]));
    diff.absorb(frames("b", vec![frame(1)], vec![frame(5)]));
    diff.absorb(sync("b", 9.0));
    diff.absorb(RemodelingDiff::content_rows(vec![RemodelingContentRow::Truncate { id: "held".into(), from: 1 }, RemodelingContentRow::Append { id: "fresh".into(), header: Some(RemodelingContentHeader { kind: "sparse".into(), mime: None, width: 0, height: 0 }), chunks: vec![ByteBuffer::from_u8_slice(b"3")] }]));
    diff.absorb(RemodelingDiff { params: Some(RemodelingParamsDiff { sfm: Some(semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::SfmParams::default()), ..Default::default() }), results: Some(RemodelingResultsDiff { tracks: Some(Vec::new()), qc: Some(RemodelingAssigned::new(None)), ..Default::default() }), ..Default::default() });
    assert_diff_algebra_inverse_law::<RemodelingSnapshot, RemodelingDiff>(&base, &diff).await;
}


#[test]
fn single_content_append_keeps_untouched_backing_and_is_atomic() {
    use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingDurableArtifact;
    let artifact = |value: u8| RemodelingDurableArtifact { kind: "mesh".into(), mime: None, width: 0, height: 0, chunks: vec![ByteBuffer::from_u8_slice(&[value; 8])] };
    let mut scene = default_remodeling_scene();
    scene.durable_artifacts.cold_insert("target".into(), artifact(1));
    scene.durable_artifacts.cold_insert("unrelated".into(), artifact(2));
    let diff = RemodelingDiff::content_rows(vec![RemodelingContentRow::Append { id: "target".into(), header: None, chunks: vec![ByteBuffer::from_u8_slice(&[3, 4])] }]);
    let expected = diff.durable_artifacts.as_ref().unwrap().apply_rows(&scene.durable_artifacts).unwrap();
    let before = scene.durable_artifacts.get("unrelated").unwrap().chunks[0].0.as_ptr();
    protocol::apply_diff_cold_into(&diff, &mut scene).unwrap();
    assert_eq!(scene.durable_artifacts, expected);
    assert_eq!(scene.durable_artifacts.get("unrelated").unwrap().chunks[0].0.as_ptr(), before);
    let prior = scene.clone();
    let failing = RemodelingDiff { streams: Some(RemodelingRows { rows: vec![RemodelingRow::Remove { key: "missing".into() }] }), ..diff };
    assert!(protocol::apply_diff_cold_into(&failing, &mut scene).is_err());
    assert_eq!(scene, prior);
}

#[test]
fn component_assembly_assignment_preserves_shared_mesh_content_and_reverses() {
    use protocol::ColdDiffAlgebra;
    use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{remodeling_mesh_content_handle, RemodelingComponent, RemodelingComponentAssembly, REMODELING_COMPONENT_ASSEMBLY_SCHEMA};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️component-assembly/🔣️.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let id = case["content"].as_str().unwrap();
        let assembly = |items: &serde_json::Value| {
            let components = items.as_array().unwrap().iter().map(|name| RemodelingComponent { id: name.as_str().unwrap().into(), name: name.as_str().unwrap().into(), mesh: remodeling_mesh_content_handle(id, 1) }).collect::<Vec<_>>();
            (!components.is_empty()).then_some(RemodelingComponentAssembly { schema: REMODELING_COMPONENT_ASSEMBLY_SCHEMA.into(), components, instances: vec![] })
        };
        let mut scene = default_remodeling_scene();
        scene.durable_artifacts.cold_insert(id.into(), RemodelingDurableArtifact { kind: "mesh".into(), mime: None, width: 0, height: 0, chunks: vec![ByteBuffer::from_u8_slice(b"mesh")] });
        scene.component_assembly = assembly(&case["before"]);
        let original = scene.clone();
        let diff = RemodelingDiff { component_assembly: Some(RemodelingAssigned::new(assembly(&case["after"]))), ..Default::default() };
        let inverse = diff.inverse(&scene);
        protocol::apply_diff_cold_into(&diff, &mut scene).unwrap();
        assert_eq!(scene.component_assembly, assembly(&case["after"]), "{}", case["id"]);
        assert_eq!(scene.durable_artifacts, original.durable_artifacts, "{}", case["id"]);
        protocol::apply_diff_cold_into(&inverse, &mut scene).unwrap();
        assert_eq!(scene, original, "{}", case["id"]);
    }
}
