use crate::standards::v2_0::subsets::any::io::{CHUNK_TYPE_BIN, CHUNK_TYPE_JSON, GLB_MAGIC, GLB_VERSION};
use crate::standards::v2_0::subsets::any::schema::snapshot::{
    GltfBuffer, GltfCamera, GltfCameraProjection, GltfDocument, GltfJson, GltfMesh,
    GltfMorphTarget, GltfPerspective, GltfPrimitive,
};
use semio_framework_pack_json::{
    retained_alias, ArtifactCanonicalJsonTree, ArtifactCanonicalJsonTreeCursor,
};
use semio_framework_value::{
    NativeDecodeControl, RetainedCloneGrant, RetainedWorkPoll,
    retained_clone::{RetainedCloneSource, RetainedOwnedProjection},
};
use super::authorities::{Authorities, WORK};

#[path = "../../📤️export/🧵️glb-pages/🦀️.rs"]
mod glb_pages;

fn wide_grant() -> RetainedCloneGrant {
    RetainedCloneGrant {
        maximum_items: 1024,
        maximum_copy_bytes: 1 << 20,
        maximum_capacity_bytes: 1 << 20,
        maximum_release_bytes: 1 << 20,
        maximum_depth: 256,
    }
}

fn document() -> GltfDocument {
    GltfDocument {
        meshes: vec![GltfMesh {
            primitives: vec![GltfPrimitive {
                attributes: vec![("POSITION".into(), 1), ("NORMAL".into(), 3)],
                targets: vec![GltfMorphTarget(vec![("TANGENT".into(), 5)])],
                extras: Some(GltfJson::Null),
                ..GltfPrimitive::default()
            }],
            ..GltfMesh::default()
        }],
        buffers: vec![GltfBuffer { byte_length: 3, uri: None, name: None, extensions: None, extras: None }],
        cameras: vec![GltfCamera {
            projection: GltfCameraProjection::Perspective(GltfPerspective {
                aspect_ratio: None,
                yfov: 0.75,
                zfar: None,
                znear: 0.125,
                extensions: None,
                extras: None,
            }),
            name: Some("main".into()),
            extensions: None,
            extras: None,
        }],
        extensions: Some(GltfJson::Object(vec![("vendor".into(), GltfJson::Array(vec![
            GltfJson::Bool(true), GltfJson::Null,
        ]))])),
        extras: Some(GltfJson::Object(vec![("m".into(), GltfJson::String("雪".into()))])),
        ..GltfDocument::default()
    }
}

fn admit_document(
    document: GltfDocument,
    payer: &mut Authorities,
    control: &mut NativeDecodeControl<'_>,
) -> RetainedCloneSource<GltfDocument> {
    let mut admission = RetainedCloneSource::<GltfDocument>::admission_owned(document, ());
    let mut output = None;
    for _ in 0..64 {
        let turn = payer.effect(control, wide_grant(), WORK, |_, effect| match admission.phase() {
            "ready" => admission.take_output(&mut output, effect),
            "projectionStart" => admission.project_owned(effect),
            _ => admission.advance(effect),
        });
        assert!(turn.result.unwrap().progress().fits(wide_grant()));
        if admission.terminal_is_empty() { break; }
    }
    assert!(admission.terminal_is_empty());
    output.expect("document source admission")
}

fn cursor(
    source: &RetainedCloneSource<GltfDocument>,
    payer: &mut Authorities,
    control: &mut NativeDecodeControl<'_>,
) -> ArtifactCanonicalJsonTreeCursor {
    let borrowed = source.borrow().project(0, |value| value as &dyn ArtifactCanonicalJsonTree);
    let (owner, progress): (RetainedOwnedProjection<dyn ArtifactCanonicalJsonTree>, _) =
        payer.effect(control, wide_grant(), WORK, |_, effect| retained_alias(borrowed, effect))
            .unwrap().expect("paid document alias");
    assert!(progress.fits(wide_grant()));
    let (cursor, progress) = payer.effect(control, wide_grant(), WORK, |_, effect| {
        assert!(effect.performed(1).unwrap());
        ArtifactCanonicalJsonTreeCursor::admit(owner, effect.grant())
    }).unwrap_or_else(|(error, _)| panic!("tree cursor admission: {error}"));
    assert!(progress.fits(wide_grant()));
    cursor
}

fn next_page(
    cursor: &mut ArtifactCanonicalJsonTreeCursor,
    page: &mut [u8],
    payer: &mut Authorities,
    control: &mut NativeDecodeControl<'_>,
) -> usize {
    let (step, work) = payer.effect(control, wide_grant(), WORK, |_, effect| {
        let before = effect.performed_work();
        let step = cursor.advance(page, effect).unwrap();
        (step, effect.performed_work() - before)
    });
    assert!(step.ownership.progress().fits(wide_grant()));
    assert_eq!(u128::from(cursor.last_turn_work()), work);
    assert!(step.written_bytes <= page.len());
    step.written_bytes
}

fn close_source(
    source: &mut RetainedCloneSource<GltfDocument>,
    payer: &mut Authorities,
    control: &mut NativeDecodeControl<'_>,
) {
    for _ in 0..100_000 {
        if source.terminal_is_empty() { return; }
        let turn = payer.effect(control, wide_grant(), WORK, |_, effect| source.close_step(effect.grant().maximum_copy_bytes, effect));
        let RetainedWorkPoll::Complete(turn) = turn else { panic!("source close remained pending") };
        let progress = turn.result.unwrap().progress();
        assert!(progress.fits(wide_grant()));
    }
    panic!("document source did not close");
}

#[test]
fn paid_document_tree_streams_two_passes_into_glb_without_json_owner() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("📦️paid-glb.json")).unwrap();
    let expected_json = fixture["json"].as_str().unwrap();
    let expected_glb = fixture["glb"].as_array().unwrap().iter()
        .map(|value| value.as_u64().unwrap() as u8).collect::<Vec<_>>();
    let original = document();
    let mut payer = Authorities::new();
    let mut observe = |_| true;
    let mut control = NativeDecodeControl::new(1 << 24, &mut observe);
    let mut source = admit_document(original, &mut payer, &mut control);

    let mut measure = cursor(&source, &mut payer, &mut control);
    let mut measured = 0usize;
    for _ in 0..100_000 {
        if measure.is_complete() { break; }
        let mut page = [0; 7];
        measured += next_page(&mut measure, &mut page, &mut payer, &mut control);
    }
    assert!(measure.is_complete());
    assert_eq!(measured, expected_json.len());
    drop(measure);

    let mut emit = cursor(&source, &mut payer, &mut control);
    let bin = [7u8, 11, 13];
    let mut framing = payer.effect(&mut control, wide_grant(), WORK, |_, effect| {
        assert!(effect.performed(1).unwrap());
        glb_pages::GlbStream::new(measured, Some(&bin)).unwrap()
    });
    let mut pending = [0u8; 7];
    let mut start = 0usize;
    let mut end = 0usize;
    let mut output = Vec::new();
    for _ in 0..100_000 {
        if framing.finished() { break; }
        if start == end && !emit.is_complete() {
            start = 0;
            end = next_page(&mut emit, &mut pending, &mut payer, &mut control);
        }
        let mut page = [0u8; 5];
        let eof = emit.is_complete();
        let step = payer.effect(&mut control, wide_grant(), WORK, |_, effect| {
            assert!(effect.remaining_work_units().unwrap() >= page.len() as u64);
            let step = framing.advance(&pending[start..end], eof, Some(&bin), &mut page, 5).unwrap();
            assert!(effect.performed(step.work as u64).unwrap());
            step
        });
        assert!(step.written <= 5 && step.work <= 5);
        start += step.json_consumed;
        output.extend_from_slice(&page[..step.written]);
    }
    assert!(emit.is_complete() && framing.finished());
    assert_eq!(start, end);
    assert_eq!(output, expected_glb);
    drop(emit);

    let mut cancelled = cursor(&source, &mut payer, &mut control);
    for _ in 0..20 {
        let mut page = [0; 7];
        next_page(&mut cancelled, &mut page, &mut payer, &mut control);
    }
    cancelled.begin_close();
    for _ in 0..100_000 {
        if cancelled.terminal_is_empty() { break; }
        let mut page = [0; 7];
        assert_eq!(next_page(&mut cancelled, &mut page, &mut payer, &mut control), 0);
    }
    assert!(cancelled.terminal_is_empty() && !cancelled.is_complete());
    drop(cancelled);
    close_source(&mut source, &mut payer, &mut control);
    assert!(source.terminal_is_empty());
}
