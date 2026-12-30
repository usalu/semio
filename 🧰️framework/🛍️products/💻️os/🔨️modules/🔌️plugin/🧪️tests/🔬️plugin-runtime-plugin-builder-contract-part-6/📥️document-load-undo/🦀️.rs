/// ⏪️ A whole-document load is one undoable step: undo hands the host the replaced document back and redo the loaded one.
#[semio_framework_async_macros::async_test]
async fn a_whole_document_load_is_one_undoable_step() {
    let law: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let mut caller = semio_plugin_testing_laws::OriginalFixtureCaller::admit().expect("original composition caller input");
    let mut cx = caller.context();
    let mut app = Box::pin(VcsArtifactApp::<SingleDocumentApp, TestMembers>::new(SingleDocumentApp, protocol::ActorId(protocol::LOCAL_ACTOR_ID.into()), artifact_app_laws::fixture_mounted_policy(), &mut artifact_app_laws::fixture_identity())).await.expect("the reference snapshot births");
    PluginApp::bind_instance_id(&mut app, meta().instance_id).await;
    PluginApp::bind_actor(&mut app, protocol::LOCAL_ACTOR_ID).await;
    let shown = |app: &VcsArtifactApp<SingleDocumentApp, TestMembers>| {
        let snapshot = app.snapshot().expect("projection");
        (u64::try_from(snapshot.count).expect("count"), snapshot.label.clone())
    };
    let replaced = shown(&app);
    let loaded = (law["loaded"]["count"].as_u64().unwrap(), law["loaded"]["label"].as_str().unwrap().to_string());
    for step in law["steps"].as_array().unwrap() {
        let verb = step["verb"].as_str().unwrap();
        let effects = if verb == "load" {
            Box::pin(artifact_app_laws::fixture_pending_effects(&mut app, None)).await.unwrap().expect("the refresh poll lane publishes the load")
        } else {
            let policy = artifact_app_laws::fixture_mounted_policy();
            let admitted = Box::pin(artifact_app_laws::dispatch_fixture_action(&mut app, verb, None, &meta(), &mut artifact_app_laws::fixture_identity(), &mut cx, policy.maintenance)).await.expect("history verb admission");
            let mut settled = Box::pin(artifact_app_laws::settle_framework_reserved_admission(&mut app, admitted, &mut cx)).await.expect("history verb commit");
            let receipt = Box::pin(artifact_app_laws::settle_registered_typed_operation(&mut app, meta().instance_id, artifact_app_laws::fixture_mounted_policy(), &mut artifact_app_laws::fixture_identity(), &mut cx)).await.expect("history verb publication");
            settled.requested_effects.extend(receipt.effects);
            settled.requested_effects
        };
        let hosted = Box::pin(artifact_app_laws::load_published_documents(&mut app, &effects, &mut artifact_app_laws::fixture_identity(), &mut cx)).await.expect("the host loads the published document");
        assert_eq!(hosted, 1, "{verb} publishes one whole-document load: {effects:?}");
        let expected = if step["shows"] == "loaded" { &loaded } else { &replaced };
        assert_eq!(&shown(&app), expected, "after {verb}");
        let answer = Box::pin(PluginApp::read_state(&mut app, br#"{"part":"archive-byte-references-v1"}"#)).await.expect("a history with a load answers its whole byte references");
        let answer: serde_json::Value = serde_json::from_slice(&answer).expect("a JSON receipt");
        assert_eq!(answer["references"], law["keptByteReferences"], "the shown and the kept document after {verb}");
    }
    close_member_admission_app(&mut app, &mut cx);
    let fuel = cx.fuel_remaining();
    drop(cx);
    caller.retire(fuel).expect("original composition caller paid retirement");
}
