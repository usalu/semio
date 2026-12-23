//#region 💉️InjectedFailure
/// 💉️ One injected step failure ends only its run: every turn still settles, the next run of the same tool completes and the close retires every owner.
#[semio_framework_async_macros::async_test]
async fn an_injected_step_failure_faults_only_its_run_and_the_next_run_completes() {
    let mut original_caller=semio_plugin_testing_caller::OriginalFixtureCaller::admit().expect("original external fixture caller admission");let mut original_context=original_caller.context();let cx=&mut original_context;let result=async{

    let (mounted_policy,maximum_identity_bytes)=toy_fixture_caller_policy();
    let mut observer=|_|true;
    let identity:semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>=semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority::<semio_os_kernel::os_vcs::io::binary::entity_identity::control::Observer<'_>>::new(maximum_identity_bytes,&mut observer).unwrap();
    let mut caller=ToyFixtureCaller{context:cx,policy:mounted_policy,identity,receipts:Vec::new()};

    let fixture = fixture();
    let row = fixture["terminalQuiet"]["rows"].as_array().expect("the terminalQuiet rows").iter().find(|row| text(&row["terminalBy"]) != "abort").expect("a run that ends by itself");
    let tool = text(&row["toolId"]);
    let terminal = |app: &ToyApp| app.tool_runs.state().is_some_and(ToolRunState::is_terminal) && !app.tool_runs.has_pending_work();
    let mut app = toy_app(number(&row["units"]), &mut caller).await;
    semio_framework_job::arm_fault_injections(&format!("tool-run:{tool}"));
    start(&mut app, tool, &mut caller).await;
    pump_until(&mut app, "the injected run ends", terminal, &mut caller).await;
    assert_eq!(app.tool_runs.state(), Some(ToolRunState::Faulted), "the injected failure faults its run");
    start(&mut app, tool, &mut caller).await;
    pump_until(&mut app, "the next run ends", terminal, &mut caller).await;
    assert_ne!(app.tool_runs.state(), Some(ToolRunState::Faulted), "the entry is consumed, so the next run is untouched");
    close(&mut app, &mut caller);

    }.await;let fuel=cx.fuel_remaining();drop(original_context);original_caller.retire(fuel).expect("original external fixture paid terminal retirement");result
}
//#endregion 💉️InjectedFailure
