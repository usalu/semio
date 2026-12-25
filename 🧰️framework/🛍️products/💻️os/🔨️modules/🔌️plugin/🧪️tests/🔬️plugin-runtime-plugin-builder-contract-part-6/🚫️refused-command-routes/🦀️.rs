    /// 🚫️ One command of `route` driven through its own app entry until it is answered.
    async fn drive_command_route(app: &mut semio_plugin_instance_app::VcsArtifactApp<TestApp>, route: &str, verb: &str, value: &str, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>, cx: &mut semio_framework_job::StepContext<'_>) -> Result<semio_framework::InvocationResult, semio_framework_job::OriginalTurnFailure> {
        use semio_plugin_reactor_app::PluginApp;
        let arguments = BTreeMap::from([("value".to_string(), semio_framework_value::DslValue::String(value.to_string()))]);
        let address = semio_framework::manifest::CommandAddress { owner: semio_framework::manifest::CommandOwnerAddress::App { plugin_id: String::new(), app_id: app.app.instance_id().await.to_string() }, command_id: verb.to_string() };
        let frame = semio_plugin_plugin_program::encode_wire_serialized(&semio_framework::kernel::PureCommandRequest { invocation: semio_framework::kernel::PureInvocation::Command(semio_framework::manifest::CommandInvocation { address: address.clone(), arguments: arguments.clone() }), view_state: None, expected_document_witness: None });
        let intent = semio_ui_contract::UiIntent { surface: semio_ui_contract::SurfaceId::try_from("s").expect("bounded fixture"), revision: semio_ui_contract::UiRevision(0), node: semio_ui_contract::UiNodeId::default(), node_key: semio_ui_contract::UiText::try_from_str("counter").expect("bounded fixture"), trigger: semio_ui_contract::Trigger::Activate, action: semio_ui_contract::ActionId::try_v1("app", verb).expect("bounded fixture"), args: None, input: None, seq: 1 };
        let command_meta = meta();
        let (mut args, mut fault, mut original_meta) = (Some(semio_framework_value::DslValue::Object(arguments.into_iter().collect())), None, Some(command_meta.clone()));
        semio_framework_job::testkit::issue_initiating_event(cx, semio_plugin_testing_caller::OriginalFixtureCaller::event_stock())?;
        artifact_app_laws::ensure_fixture_cancellation_issuer(app, cx)?;
        let (fuel, grant) = (semio_plugin_testing_caller::OriginalFixtureCaller::turn_fuel(), cx.original_turn_ceiling().0);
        for _ in 0..semio_plugin_testing_caller::OriginalFixtureCaller::maximum_turns() {
            artifact_app_laws::fixture_renew_turn(cx, fuel, grant)?;
            semio_framework_job::testkit::renew_payload_page_grant(cx);
            let answered = match route {
                "action" => PluginApp::handle_action(app, verb, &mut args, &mut original_meta, identity, cx).await?,
                "command" => PluginApp::handle_command(app, &address, &mut args, &mut fault, None, false, &mut original_meta, identity, cx).await?,
                "intent" => PluginApp::handle_intent_frame(app, &intent, &mut args, &mut fault, &mut original_meta, None, identity, cx).await?,
                "response" => PluginApp::handle_response_action(app, verb, &mut args, &mut fault, &mut original_meta, identity, cx).await?,
                "preview" => PluginApp::handle_command_frame(app, &frame, &command_meta, identity, cx).await?,
                other => panic!("unknown command route {other}"),
            };
            if let Some(result) = answered { return Ok(result) }
            let grant = cx.retained_grant();
            PluginApp::maintenance_step(app, cx, grant)?;
        }
        Err(semio_framework_value::ValueError::invariant("the command route did not answer within its turn bound").into())
    }

    /// 🛡️ LAW: a command refused after its typed source was armed is answered by its own fault, and the next command of the same route simply works.
    #[semio_framework_async_macros::async_test]
    async fn a_refused_command_leaves_the_next_command_of_every_route_working() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).expect("the refused command fixture parses");
        let refused = "x".repeat(fixture["refusedCharacters"].as_u64().expect("refused size") as usize);
        let accepted = fixture["acceptedLabel"].as_str().expect("accepted label");
        for row in fixture["routes"].as_array().expect("routes") {
            let (route, verb) = (row["route"].as_str().expect("route"), row["verb"].as_str().expect("verb"));
            let mut original_caller=semio_plugin_testing_caller::OriginalFixtureCaller::admit().expect("original builder fixture caller admission");let mut original_context=original_caller.context();let cx=&mut original_context;let result=async{
            let mounted_policy = semio_plugin_testing_laws::artifact_app_laws::fixture_mounted_policy();
            let mut identity = semio_plugin_testing_laws::artifact_app_laws::fixture_identity();
            let mut app = contract_app_raw(mounted_policy, &mut identity).await;
            let failure = drive_command_route(&mut app, route, verb, &refused, &mut identity, cx).await.expect_err(route);
            assert!(failure.diagnostic().contains(fixture["refusalCode"].as_str().expect("refusal code")), "{route}: {}", failure.diagnostic());
            drive_command_route(&mut app, route, verb, accepted, &mut identity, cx).await.unwrap_or_else(|failure| panic!("{route} after the refusal: {}", failure.diagnostic()));
            if route != "preview" {
                artifact_app_laws::settle_registered_typed_operation(&mut app, meta().instance_id, mounted_policy, &mut identity, cx).await.expect("the accepted command publishes");
                assert_eq!(app.stores.test_snapshot().await.label, accepted, "{route}");
            }
            artifact_app_laws::close_registered_fixture_app(&mut app, mounted_policy, cx).expect("original contract fixture paid terminal close");
            }.await;let fuel=cx.fuel_remaining();drop(original_context);original_caller.retire(fuel).expect("original builder fixture paid terminal retirement");result
        }
    }
