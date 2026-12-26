// 💾️ A finalized run survives its export: the edit that carries every operation of the run is read back.

/// ⚖️ LAW: a document whose finalized run is one edit of more than 128 operations exports, loads into a fresh program with the
/// same content, and one undo there removes the whole run.
#[semio_framework_async_macros::async_test]
async fn a_finalized_run_of_many_operations_reloads_with_the_same_content_and_a_working_undo() {
    let mut original_caller=semio_plugin_testing_caller::OriginalFixtureCaller::admit().expect("original external fixture caller admission");let mut original_context=original_caller.context();let cx=&mut original_context;let result=async{
    let (mounted_policy,maximum_identity_bytes)=toy_fixture_caller_policy();
    let mut observer=|_|true;
    let identity:semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>=semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority::<semio_os_kernel::os_vcs::io::binary::entity_identity::control::Observer<'_>>::new(maximum_identity_bytes,&mut observer).unwrap();
    let mut caller=ToyFixtureCaller{context:cx,policy:host_policy(),identity,receipts:Vec::new()};
    let fixture = fixture();
    let units = 100_u64;
    let mut app = toy_app(units, &mut caller).await;
    let before = app.snapshot().expect("committed before the run");
    start(&mut app, text(&fixture["toolId"]), &mut caller).await;
    drive_until(&mut app, "run completes", |app| app.tool_runs.state() == Some(ToolRunState::Complete), &mut caller).await;
    run_action(&mut app, "toolRunFinalize", &mut caller).await;
    drive_until(&mut app, "finalize publishes", |app| app.tool_runs.state() == Some(ToolRunState::Finalized) && !app.tool_runs.has_pending_work(), &mut caller).await;
    let operations = app.stores.store.envelope().vcs.edits.last().expect("finalized edit").forwards.len();
    assert!(operations > 128, "the run must exceed the former bound: {operations} operations");
    let finished = app.snapshot().expect("committed after finalize");
    let files = PluginApp::document_pack(&app).await.expect("the finished document exports");

    let mut reopened = toy_app(units, &mut caller).await;
    artifact_app_laws::load_document(&mut reopened, &files, &mut caller.identity, caller.context).await.expect("the exported document loads again");
    let loaded = reopened.snapshot().expect("committed after the reload");
    assert_eq!((loaded.count, loaded.label.as_str()), (finished.count, finished.label.as_str()), "the reloaded document holds the run's result");
    semio_plugin_testing_laws::with_authoring_identity!(|identity| reopened.stores.store.dispatch(ArtifactCommand::Undo, &mut identity).await).expect("undo the reloaded run");
    let undone = reopened.snapshot().expect("committed after undo");
    assert_eq!((undone.count, undone.label.as_str()), (before.count, before.label.as_str()), "one undo removes the whole reloaded run");
    close(&mut reopened, &mut caller);
    close(&mut app, &mut caller);
    }.await;let fuel=cx.fuel_remaining();drop(original_context);original_caller.retire(fuel).expect("original external fixture paid terminal retirement");result
}
