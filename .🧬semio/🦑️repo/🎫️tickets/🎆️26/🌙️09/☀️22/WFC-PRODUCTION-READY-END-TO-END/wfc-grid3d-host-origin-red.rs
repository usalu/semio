#[semio_framework_async_macros::async_test]
async fn waited_tool_effect_must_not_lose_its_run_origin() {
    let mut original_caller = semio_plugin_testing_caller::OriginalFixtureCaller::admit().expect("original external fixture caller admission");
    let mut original_context = original_caller.context();
    let cx = &mut original_context;
    let owner = {
        let (mounted_policy, maximum_identity_bytes) = toy_fixture_caller_policy();
        let mut observer = |_| true;
        let identity = semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority::<semio_os_kernel::os_vcs::io::binary::entity_identity::control::Observer<'_>>::new(maximum_identity_bytes, &mut observer).unwrap();
        let mut caller = ToyFixtureCaller { context: cx, policy: mounted_policy, identity, receipts: Vec::new() };
        let fixture = fixture();
        let expected = &fixture["port"];
        let mut app = toy_app(1, &mut caller).await;
        start(&mut app, text(&expected["toolId"]), &mut caller).await;
        pump_until(&mut app, "the first hop is handed to the host", |app| {
            app.tool_runs.port().is_some_and(ToolRunJobPort::is_waiting)
                && !app.tool_runs.port().is_some_and(ToolRunJobPort::has_effects)
        }, &mut caller).await;
        let queued = app.tools.typed_effect_outbox.items.front().expect("the real host effect is queued");
        assert!(matches!(&queued.effect, Effect::DispatchAction { action, .. } if action == text(&expected["hopAction"])));
        let owner = format!("{:?}", queued.owner);
        abort_and_close(&mut app, &mut caller).await;
        owner
    };
    let fuel = cx.fuel_remaining();
    drop(original_context);
    original_caller.retire(fuel).expect("original external fixture paid terminal retirement");
    assert_ne!(owner, "Independent", "a tool-run dispatch must retain its authenticated run origin");
}
