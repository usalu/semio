//! 🪞️ Red law, not mounted: goes into the sourcing editor's `🧪️tests/🧬️app`, fixture `repaint-after-undo.json` = {"within":200000,"body":"sourcing.pool","preview":{"name":"length","value":"14.6"}}.
/// 🪞️ LAW: whatever a window was painted from, the guest either still renders the same or has asked the shell for the
/// window again by the time it goes idle: here a document change lands under an open slider preview.
#[semio_framework_async_macros::async_test]
async fn a_window_painted_before_the_guest_went_idle_is_still_current_or_asked_for_again() {
    use crate::editor_unit_tests::context::{dispatch_wire_unsettled, table_of};
    use semio_plugin::artifact_app_laws::{advance_registered_typed_operation_within, fixture_identity};
    use semio_plugin::MountedOwnerPolicyV1;
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../../../🧪️tests/🧫️fixtures/repaint-after-undo.json")).unwrap();
    let within = fixture["within"].as_u64().unwrap() as usize;
    let body = fixture["body"].as_str().unwrap();
    let mut app = new_app().await;
    let _browser = browser_grant();
    let stock: Vec<String> = crate::stock_of(&app.snapshot().expect("boot snapshot")).iter().take(2).map(|object| object.id.clone()).collect();
    let preview = serde_json::json!({"objectId": stock[0], "name": fixture["preview"]["name"], "value": fixture["preview"]["value"], "gesture": "sourcing-field-length-slider:1:1", "commit": false}).to_string();
    dispatch_wire_unsettled(&mut app, "changeObjectValue", &preview).await.expect("preview");
    advance_registered_typed_operation_within(&mut app.0, 1, MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut fixture_identity(), app.1.cx(), within).await.expect("preview turns");
    dispatch_wire_unsettled(&mut app, "curationSetCount", &serde_json::json!({"objectId": stock[1], "delta": 1}).to_string()).await.expect("edit under the preview");
    let (mut painted, mut scopes, mut units) = (None, Vec::new(), 0);
    while app.0.has_pending_typed_operations() {
        let (receipt, _, _) = advance_registered_typed_operation_within(&mut app.0, 1, MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut fixture_identity(), app.1.cx(), 1).await.expect("edit turns");
        let asked = receipt.ui_scopes.iter().any(|scope| !matches!(scope, semio_framework::kernel::UiDirtyScope::None));
        if painted.is_some() {
            scopes.extend(receipt.ui_scopes);
        } else if asked {
            painted = Some(table_of(&mut app, body).await.1);
        }
        units += 1;
        assert!(units < within, "still pending: {}", app.0.typed_operation_diagnostic());
    }
    let painted = painted.expect("the edit asked for a repaint");
    let current = table_of(&mut app, body).await.1;
    let asked = scopes.iter().any(|scope| !matches!(scope, semio_framework::kernel::UiDirtyScope::None));
    assert!(painted == current || asked, "the window painted at the first request is stale and was not asked for again: {:?}", painted.iter().zip(&current).find(|(old, new)| old != new));
}

