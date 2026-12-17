//! 🧪️ Contract §2.5 surface laws, now the real framework functions (`📓️w0-f-report.md` Gap 2) —
//! no local stand-ins.
use semio_plugin::artifact_app_laws::{assert_editor_and_viewer_share_dialect, assert_viewer_never_mutates};

#[test]
fn raster_live_editor_uses_its_original_registered_construction() {
    use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller};
    use semio_framework_value_retained_clone::{RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep};
    use semio_framework_value_retirement::RetainedWorkOutcome;

    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/native-registration.json")).unwrap();
    let bytes = |key| fixture[key].as_u64().unwrap() as usize;
    let mut program = super::plugin().unwrap();
    assert_eq!(program.manifest.plugin_id, fixture["pluginId"].as_str().unwrap());
    let app_id = &program.manifest.apps[bytes("editorIndex")].id;
    assert_eq!(program.has_original_app_factory(app_id), fixture["originalEditorFactory"].as_bool().unwrap());
    assert_eq!(program.has_original_app_factory("absent.raster.editor"), fixture["unknownAppFactory"].as_bool().unwrap());

    let grant = semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.preparation;
    assert_eq!(grant.maximum_copy_bytes, bytes("copyBytes"));
    assert_eq!(grant.maximum_capacity_bytes, bytes("capacityBytes"));
    assert_eq!(grant.maximum_release_bytes, bytes("releaseBytes"));
    let underfunded = RetainedCloneGrant { maximum_copy_bytes: bytes("underfundedCopyBytes"), ..grant };
    let stock = RetainedCloneGrant {
        maximum_items: 1 << 24, maximum_copy_bytes: 1 << 30, maximum_capacity_bytes: 1 << 30,
        maximum_release_bytes: 1 << 30, maximum_depth: 4096,
    };
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(588), Generation(29), stock, || Some(1), u64::MAX, 1 << 26);
    let mut decoder = caller.receipted_decoder(grant);
    let mut birth = Default::default();
    let mut construction = None;
    for _ in 0..8 {
        assert!(!caller.turn_with_decoder(underfunded, &mut decoder, |cx| {
            program.admit_original_app(app_id, cx, &mut birth, &mut construction)
        }).unwrap());
        assert!(construction.is_none());
    }
    for _ in 0..65536 {
        if construction.is_some() { break; }
        caller.turn_with_decoder(grant, &mut decoder, |cx| {
            program.admit_original_app(app_id, cx, &mut birth, &mut construction)
        }).unwrap();
    }
    assert!(construction.is_some());
    caller.cancel().cancel_now();
    for _ in 0..65536 {
        if birth.terminal_is_empty() { break; }
        caller.retirement_turn_with_decoder(grant, &mut decoder, |cx| birth.close_step(cx)).unwrap();
    }
    assert!(birth.terminal_is_empty());
    let owner = construction.as_mut().unwrap();
    for _ in 0..65536 {
        if owner.terminal_is_empty() { break; }
        caller.retirement_turn_with_decoder(grant, &mut decoder, |cx| owner.close_step(cx)).unwrap();
    }
    assert!(owner.terminal_is_empty());
    let demand = owner.boxed_release_demands().unwrap();
    caller.retirement_turn_with_decoder(grant, &mut decoder, |cx| {
        semio_framework_job::close_original_retained_step(cx, demand, |_| {
            construction = None;
            RetainedWorkOutcome {
                result: Ok(RetainedCloneStep::Complete(RetainedCloneProgress {
                    copied_items: 1, copied_bytes: demand.copy_bytes, released_bytes: demand.release_bytes,
                    ..Default::default()
                })),
                work: 1,
            }
        })
    }).unwrap();
    assert!(construction.is_none());
    for _ in 0..65536 {
        if program.original_definitions_terminal_is_empty() { break; }
        caller.retirement_turn_with_decoder(grant, &mut decoder, |cx| program.close_original_definitions(cx)).unwrap();
    }
    assert!(program.original_definitions_terminal_is_empty());
    caller.close_decoder(&mut decoder, grant);
    caller.retire(stock);
}

#[semio_framework_async_macros::async_test]
async fn raster_viewer_never_mutates() {
    assert_viewer_never_mutates::<semio_s_artifact_raster_raster_viewer::RasterViewer>(semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity()).await;
}

#[semio_framework_async_macros::async_test]
async fn raster_editor_and_viewer_share_dialect() {
    assert_editor_and_viewer_share_dialect::<semio_s_artifact_raster_raster_editor::RasterPlayApp, semio_s_artifact_raster_raster_viewer::RasterViewer>().await;
}
