/// ⚖️ LAW: a READ-ONLY run's completion is its finalization — the driver turn that completes its job
/// leaves `complete` on its own, and the tool can be started again without any finalize action ever
/// being dispatched.
///
/// 🪪️ `complete` means "the job is done and the run awaits the finalize that publishes its provisional
/// edits". A `mutating: false` run authors none, so there is nothing to publish and nothing to review;
/// parking it in `complete` only holds the tool's single run slot, and a `toolRunStart` against a
/// non-terminal run is `toolRun.busy`. Generation3d's read-only `previewEval` therefore ran exactly ONCE
/// per session and its 3d preview stopped re-evaluating after the first evaluation
/// (`📓️preview-rearm-after-inspector-edit-2026-09-14.md`).
///
/// ▶️ And the slot is free: the next start is admitted, with no finalize action anywhere in this test.
#[semio_framework_async_macros::async_test]
async fn a_read_only_run_finalizes_itself_and_frees_its_slot_for_the_next_start() {
    let mut original_caller=semio_plugin_testing_caller::OriginalFixtureCaller::admit().expect("original external fixture caller admission");let mut original_context=original_caller.context();let cx=&mut original_context;let result=async{

    let (mounted_policy,maximum_identity_bytes)=toy_fixture_caller_policy();
    let mut observer=|_|true;
    let identity:semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>=semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority::<semio_os_kernel::os_vcs::io::binary::entity_identity::control::Observer<'_>>::new(maximum_identity_bytes,&mut observer).unwrap();
    let mut caller=ToyFixtureCaller{context:cx,policy:mounted_policy,identity,receipts:Vec::new()};

    let fixture = fixture();
    let expected = &fixture["readOnlyRun"];
    let tool_id = text(&expected["toolId"]);
    let mut app = toy_app(number(&expected["units"]), &mut caller).await;
    start(&mut app, tool_id, &mut caller).await;
    pump_until(&mut app, "the read-only run leaves complete on its own", |app| app.tool_runs.state().is_some_and(|state| state != ToolRunState::Running && state != ToolRunState::Starting && state != ToolRunState::Complete), &mut caller).await;
    let state = app.tool_runs.state().expect("a state");
    println!("[STATS] readOnlyRun state={} after its job completed, with no finalize action dispatched", state.as_str());
    assert_ne!(state, ToolRunState::Complete, "a read-only run never parks in complete waiting for a finalize nobody owes it");
    pump_until(&mut app, "the read-only run settles", |app| app.tool_runs.state().is_some_and(ToolRunState::is_terminal) && !app.tool_runs.has_pending_work(), &mut caller).await;
    let progress = app.tool_runs.progress().expect("final progress");
    let projected = &expected["finalPanelProgress"];
    assert_eq!(progress.completed, number(&projected["completed"]));
    assert_eq!(progress.total, Some(number(&projected["total"])));
    let panel: Value = serde_json::from_str(&render_text(&mut app, FRAMEWORK_TOOL_RUN_BODY_KEY, &mut caller).await).expect("panel parses");
    let progress_id = panel_id(&fixture["panel"]["progress"]["id"], progress.identity.id.run);
    let bar = &find_node(&panel, &progress_id).expect("running tool progress bar")["component"];
    assert_eq!(bar["completed"].as_f64(), projected["completed"].as_f64());
    assert_eq!(bar["total"].as_f64(), projected["total"].as_f64());
    let output = tool_run_action(&mut app, "toolRunStart", vec![("toolId".into(), DslValue::String(tool_id.into()))], &mut caller).await;
    assert_eq!(output.get("rejected").and_then(DslValue::as_str), None, "the finished read-only run never refuses the next start as busy");
    assert_eq!(output.get("toolRun").and_then(DslValue::as_str), Some("spawnJob"), "and the next start really spawns a job");
    assert_eq!(expected["startsAgainWithoutAnyFinalizeAction"].as_bool(), Some(true));
    abort_and_close(&mut app, &mut caller).await;

    }.await;let fuel=cx.fuel_remaining();drop(original_context);original_caller.retire(fuel).expect("original external fixture paid terminal retirement");result
}

