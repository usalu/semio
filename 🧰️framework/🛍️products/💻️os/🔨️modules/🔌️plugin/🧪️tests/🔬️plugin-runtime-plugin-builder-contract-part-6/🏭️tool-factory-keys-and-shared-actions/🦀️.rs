/// 🏭️ Tool factory keys and shared actions: the retained command factory wrapper, the copy draw app and the exact bijection between activated tool factory keys, migrated actions and the shared framework action route.

    struct OtherTestRetainedCommandFactory(TestRetainedCommandFactory);

    impl ToolJobFactory for OtherTestRetainedCommandFactory {
        type Payload = semio_plugin_retained_command::ArtifactRetainedCommandPayload<TestApp>;
        type Job = semio_plugin_retained_command::ArtifactRetainedCommandJob<TestApp>;
        fn keys(&self) -> &[ToolFactoryKey] {
            &self.0.keys
        }
        fn payload_schema_id(&self) -> &str {
            TEST_RETAINED_COMMAND_SCHEMA
        }
        fn classification(&self) -> InteractiveJobClassification {
            InteractiveJobClassification::Migrated
        }
        fn execution_contract(&self) -> ToolExecutionContract {
            ToolJobFactory::execution_contract(&self.0)
        }
        fn admission_demands(&self,operation:&semio_framework_job::Operation,payload:&Self::Payload,input:Option<&action_bus::RetainedToolWireInput>,checkpoint:Option<&action_bus::RetainedToolWireInput>)->Result<action_bus::ToolJobAdmissionDemand,semio_framework_value::ValueError>{ToolJobFactory::admission_demands(&self.0,operation,payload,input,checkpoint)}
fn admit_job(&mut self,cx:&mut semio_framework_job::StepContext<'_>,admission:&mut semio_framework_job::OriginalConstructionAdmission,operation:&semio_framework_job::Operation,payload:&mut Option<Box<Self::Payload>>,input:&mut Option<action_bus::RetainedToolWireInput>,checkpoint:&mut Option<action_bus::RetainedToolWireInput>,output:&mut Option<Box<Self::Job>>)->Result<semio_framework_job::OriginalConstructionStatus,semio_framework_job::OriginalTurnFailure>{ToolJobFactory::admit_job(&mut self.0,cx,admission,operation,payload,input,checkpoint,output)}
    }

    impl ArtifactOwnedToolJobFactory for OtherTestRetainedCommandFactory {
        type Owner = TestApp;
        const TOOL_IDS: &'static [&'static str] = &[TEST_RETAINED_COMMAND_TOOL];
        const DOCUMENT_SCHEMA: &'static str = TestApp::<false>::DOCUMENT_SCHEMA;
        const PUBLICATION_CONTRACTS: &'static [ArtifactToolPublicationContract] = TestRetainedCommandFactory::PUBLICATION_CONTRACTS;
    }

    /// 🧬️ A hostile structural copy of Draw's public controller/schema/tool constants. Its
    /// concrete Rust type is deliberately not the audited Draw owner type.
    #[derive(Default)]
    struct CopyDrawApp;

    impl ArtifactApp for CopyDrawApp {
        const DIALECT: Dialect = Dialect { artifact_kind: "s.draw.draw", standard: StandardId("1"), subset: SubsetId::ANY };
        const APP_ID: &'static str = "s.draw.draw@1/*#editor";
        const DOCUMENT_SCHEMA: &'static str = "draw.document";
        type Snapshot = TestSnapshot;
        type Mutation = TestMutation;
        type Config = TestConfig;
        type ConfigMutation = TestConfigMutation;
        type Draft = NoDraft;
        type DraftMutation = NoDraftMutation;
        type Presence = NoPresence;
        type PresenceMutation = NoPresenceMutation;
        type Transient = NoTransient;
        type TransientMutation = NoTransientMutation;
        type Command = TestCommand;

        fn reference_birth()->Option<fn()->Result<TestSnapshot,semio_framework::Fault>>{Some(||{
            Ok(TestSnapshot::default())
        })}

        async fn command_id(_command: &TestCommand) -> &'static str {
            "canvasPointerDown"
        }

        async fn handle(
            command: &TestCommand,
            doc: &ArtifactView<'_, TestSnapshot>,
            cfg: &ConfigView<'_, TestConfig>,
            interaction: &InteractionView<'_>, _view_state: Option<&ViewModel>,
            draft: &DraftView<'_, NoDraft>,
            engines: &semio_framework_2d_compute::EngineHandles,
        ) -> Result<Emit<TestMutation, TestConfigMutation>, Fault> {
            TestApp::<false>::handle(command, doc, cfg, interaction, _view_state, draft, engines).await
        }

        async fn render(body_key: &str, doc: &ArtifactView<'_, TestSnapshot>, cfg: &ConfigView<'_, TestConfig>, _view_state: &ViewModel) -> UiAssemblyResult<ComponentTree> {
            TestApp::<false>::render(body_key, doc, cfg, _view_state).await
        }
    }

    /// 🧵️ Source text of the mounted artifact instance: its module tree and its command-route crate's, each the parent file followed by every staged impl slice in declaration order, read at run time from the manifest folder of the hosting crate.
    #[doc(hidden)]
pub fn instance_source() -> String {
        ["../../../../🧵️instance/🦀️.rs", "../../../../🧵️instance/🧷️command-routes/🦀️.rs", "../../../../🧵️instance/📨️dispatch/🦀️.rs"].iter().map(|root| semio_plugin_test_support::read_module_tree_source(&fixture_path!(*root)).expect("the instance module tree reads")).collect::<Vec<_>>().join("\n")
    }

    /// 🧭️ The bijection has exactly two named residues, and both are asserted as exact sets so a
    /// drift in either direction fails on the clause that names its cause.
    ///
    /// 1. Framework-reserved factories registered without a fixture declaration. Surface verbs
    ///    are refused by `require_ui_safe_declaration`; projection capture instead has its own
    ///    source-bound internal producer and a host-only publication lane.
    /// 2. Migrated verbs the framework serves without a tool factory, so a missing registration
    ///    is not the dead-action defect it would be for any other migrated verb: `setActiveUtility`
    ///    (injected whenever the app declares utilities; `handle_action_invocation` routes it
    ///    DIRECTLY to `dispatch_emit`) and `cancelTypedOperation` (every app's operation-progress
    ///    cancel; the head of `dispatch_action` routes it DIRECTLY to `dispatch_operation_cancellation`).
    ///
    /// 🚦️ `not-ui-safe`, not `missing-factory`: `contract_registry` declares every verb
    /// `BatchOnlyPendingRewrite`, and the UI-safety backstop is read from the manifest declaration
    /// at the HEAD of `admit_command_wire`, before any proof is resolved. A non-migrated verb has
    /// no factory precisely BECAUSE it is not migrated, so `missing-factory` was the consequence,
    /// not the cause — the clause above still proves there is no factory to find.
    #[semio_framework_async_macros::async_test]
    async fn activated_tool_factory_keys_are_an_exact_bijection_with_migrated_declarations() {
        let mut original_caller=semio_plugin_testing_caller::OriginalFixtureCaller::admit().expect("original builder fixture caller admission");let mut original_context=original_caller.context();let cx=&mut original_context;let result=async{

        let mounted_grant=semio_framework_value::retained_clone::RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:32_768,maximum_capacity_bytes:262_144,maximum_release_bytes:1_048_576,maximum_depth:4_096};
        let mounted_policy=semio_plugin_mounted_owner::MountedOwnerPolicyV1{preparation:mounted_grant,maintenance:mounted_grant,close:mounted_grant};
        let identity_started=std::time::Instant::now();
        let mut identity_progress=|progress:semio_framework_value::native_encoding::NativeEncodeProgress|{progress.owned_bytes<=1_048_576&&identity_started.elapsed()<std::time::Duration::from_secs(60)};
        let mut identity=semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority::new(1_048_576,&mut identity_progress as &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::Observer<'_>).expect("explicit original fixture identity authority");

        let platform = Platform::new(None).await;
        let registry = contract_registry().await;
        let declared = registry.test_migrated_tool_ids();
        let controller_id = registry.test_controller_id().to_string();
        let mut app = VcsArtifactApp::<TestApp<false, TEST_APP_TOOLS_NONE>>::with_registry_on_bus(TestApp::<false, TEST_APP_TOOLS_NONE>::default(), registry, platform.action_bus.clone(), protocol::ActorId(LOCAL_ACTOR_ID.into()), mounted_policy, &mut identity).await.expect("the reference snapshot births");
        semio_plugin_testing_laws::artifact_app_laws::settle_store_constructor(&mut app, mounted_policy);
        PluginApp::bind_instance_id(&mut app, 1).await;
        let registered: std::collections::BTreeSet<String> = app.tools.test_registered_tool_keys()
            .into_iter()
            .map(|key| {
                assert_eq!(key.0, controller_id);
                key.1
            })
            .collect();
        let law: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).expect("tool switch publication law");
        let tool_switches = law["toolSwitchPublications"].as_array().expect("tool switch rows");
        for route in tool_switches {
            let action = route["action"].as_str().expect("tool switch action");
            let registration = app.tools.framework_registration(action).unwrap_or_else(|| panic!("missing native publication owner for {action}"));
            assert_eq!(registration.key, semio_framework::ToolFactoryKey::new(&controller_id, action));
            assert_eq!(registration.schema_id, route["schema"].as_str().expect("tool switch schema"));
            let lanes: Vec<_> = registration.publication_lanes.iter().map(|lane| format!("{lane:?}")).collect();
            assert_eq!(serde_json::json!(lanes), route["lanes"]);
        }
        let projection = app.tools.framework_registration(semio_plugin_decl_app::tool_contract::PROJECTION_CAPTURE_TOOL_ID).expect("reserved projection capture factory");
        assert_eq!(projection.schema_id, semio_plugin_decl_app::tool_contract::PROJECTION_CAPTURE_TOOL_SCHEMA);
        assert_eq!(projection.publication_lanes.iter().map(|lane| format!("{lane:?}")).collect::<Vec<_>>(), ["HostOnly"]);
        let framework_registered_without_declaration: std::collections::BTreeSet<String> =
            ["clearSelection", "configuration-binary", "import-media", "interactionHover", "interactionSelect", "selectAll", "setInteractionGranularity", "setSelectionMode", semio_plugin_decl_app::tool_contract::PROJECTION_CAPTURE_TOOL_ID]
            .into_iter().chain(tool_switches.iter().map(|row| row["action"].as_str().unwrap()).filter(|action| !declared.contains(*action))).map(String::from).collect();
        let framework_directly_routed_migrated: std::collections::BTreeSet<String> = ["cancelTypedOperation", semio_framework::EXPORT_ARTIFACT_DOCUMENT_ACTION_ID, semio_framework::IMPORT_ARTIFACT_DOCUMENT_ACTION_ID, semio_framework::HOST_EVENT_ACTION_ID]
            .into_iter()
            .chain(semio_framework::history_edit::HISTORY_EDIT_ACTION_IDS)
            .map(String::from)
            .collect();
        assert_eq!(registered.difference(&declared).cloned().collect::<std::collections::BTreeSet<_>>(), framework_registered_without_declaration, "an activated factory without a manifest declaration must be one of the framework's own reserved factories");
        assert_eq!(declared.difference(&registered).cloned().collect::<std::collections::BTreeSet<_>>(), framework_directly_routed_migrated, "a migrated declaration with no activated factory is a dead action unless the framework routes it directly");
        assert!(
            instance_source().split_whitespace().collect::<String>().contains("ifaction==CANCEL_TYPED_OPERATION_ACTION_ID{returnself.tools.dispatch_operation_cancellation(args,meta)"),
            "the only reason `cancelTypedOperation` may carry no factory is its direct `dispatch_operation_cancellation` arm at the head of `dispatch_action`"
        );
        let runtime_source: String = instance_source().split_whitespace().collect();
        assert!(
            runtime_source.contains("ifX::claims_action(action){returnBox::pin(X::dispatch_action(&mutself.as_extension(),action,args,meta,identity,cx)).await"),
            "the only reason the history-edit verbs may carry no factory is their boxed instance-extension route at the head of `dispatch_action`"
        );
        assert!(
            instance_source().split_whitespace().collect::<String>().contains("letis_action=action==semio_framework::HOST_EVENT_ACTION_ID;"),
            "the only reason `hostEvent` may carry no factory is its host-driven route through the instance host-event ingress"
        );
        assert!(
            instance_source().split_whitespace().collect::<String>().contains("ifshell_owned_verb(action){returnErr((Fault::new(FaultOrigin::Framework,FaultCode::new(\"framework.document-transfer.shell-owned\")")&&instance_source().split_whitespace().collect::<String>().contains("ifshell_owned_verb(command_id){returnErr((Fault::new(FaultOrigin::Framework,FaultCode::new(\"framework.document-transfer.shell-owned\")"),
            "the only reason the document transfer verbs may carry no factory is their shell-owned refusal at the head of `dispatch_action`"
        );
        assert!(semio_plugin_job::reserved_jobs::is_framework_reserved_action_id(semio_framework::EXPORT_MEDIA_FILE_ACTION_ID));
        assert!(semio_plugin_job::reserved_jobs::is_framework_reserved_action_id("exportMediaFile:geometry:obj"));
        assert!(!semio_plugin_job::reserved_jobs::is_framework_reserved_action_id("exportMediaFile:"));
        assert!(semio_plugin_job::reserved_jobs::is_framework_reserved_action_id(semio_framework::EXPORT_SNAPSHOT_FILE_ACTION_ID));
        assert!(semio_plugin_job::reserved_jobs::is_framework_reserved_action_id(semio_framework::NODE_GRAPH_FIT_ACTION_ID));
        let platform_visible = platform.action_bus.keys().into_iter().filter(|key| key.controller_id == controller_id).map(|key| key.tool_id).collect::<std::collections::BTreeSet<_>>();
        assert_eq!(platform_visible, registered, "every activated factory key is joined on the platform bus under this controller, and nothing else is");
        let before = platform.action_bus.dispatch_count();
        let verb = <TestApp<false, TEST_APP_TOOLS_NONE> as ArtifactApp>::command_id(&TestCommand::IncrementViaCommand).await;
        assert!(!registered.contains(verb), "the unproved verb has no activated factory of its own");
        assert!(!declared.contains(verb), "and this registry does not declare it migrated either");
        let error = semio_plugin_testing_laws::artifact_app_laws::dispatch_original_fixture_command(&mut app, &TestCommand::IncrementViaCommand, &meta(), semio_plugin_testing_laws::artifact_app_laws::fixture_mounted_policy(), &mut identity, cx).await.expect_err("an unproved typed command must remain fail closed");
        assert_eq!(error.primary_fault().expect("a diagnostic fault").code.0, "interactive-job.not-ui-safe");
        assert_eq!(platform.action_bus.dispatch_count(), before);
        artifact_app_laws::close_registered_fixture_app(&mut app, mounted_policy,cx).expect("original contract fixture paid terminal close");

        }.await;let fuel=cx.fuel_remaining();drop(original_context);original_caller.retire(fuel).expect("original builder fixture paid terminal retirement");result
    }

    //#region 🧪️SharedFrameworkActionRouteTests
    /// 🪪️ Every framework-reserved factory is parameterized by its OWNING app type, so the
    /// identity this law joins must name the exact owner the wrapper above was built on — a bare
    /// `TestApp` is `TestApp<false, TEST_APP_TOOLS_FULL>`, a DIFFERENT owner and a different TypeId.
    ///
    /// 📏️ The last column is `ToolExecutionContract::max_raw_wire_bytes`, i.e. the `$raw` column of
    /// this verb's own `framework_reserved_job!(..)` line — NOT its output cap. `copy`/`cut` carry
    /// an 8 KiB raw wire and a 1 MiB OUTPUT; recording the output cap here made the law demand a
    /// 1 MiB wire admission that the bus has never granted them.
    #[semio_framework_async_macros::async_test]
    async fn shared_framework_actions_have_exact_registered_factory_and_joined_bus_identity() {
        let mut original_caller=semio_plugin_testing_caller::OriginalFixtureCaller::admit().expect("original builder fixture caller admission");let mut original_context=original_caller.context();let cx=&mut original_context;let result=async{

        let mounted_grant=semio_framework_value::retained_clone::RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:32_768,maximum_capacity_bytes:262_144,maximum_release_bytes:1_048_576,maximum_depth:4_096};
        let mounted_policy=semio_plugin_mounted_owner::MountedOwnerPolicyV1{preparation:mounted_grant,maintenance:mounted_grant,close:mounted_grant};
        let identity_started=std::time::Instant::now();
        let mut identity_progress=|progress:semio_framework_value::native_encoding::NativeEncodeProgress|{progress.owned_bytes<=1_048_576&&identity_started.elapsed()<std::time::Duration::from_secs(60)};
        let mut identity=semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority::new(1_048_576,&mut identity_progress as &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::Observer<'_>).expect("explicit original fixture identity authority");

        let platform = Platform::new(None).await;
        let registry = contract_registry().await;
        let controller_id = registry.test_controller_id().to_string();
        let app = VcsArtifactApp::<TestApp<false, TEST_APP_TOOLS_NONE>>::with_registry_on_bus(TestApp::<false, TEST_APP_TOOLS_NONE>::default(), registry, platform.action_bus.clone(), protocol::ActorId(LOCAL_ACTOR_ID.into()), mounted_policy, &mut identity).await.expect("the reference snapshot births");
        let mut app = app;
        semio_plugin_testing_laws::artifact_app_laws::settle_store_constructor(&mut app, mounted_policy);
        type UnprovedFrameworkOwner = TestApp<false, TEST_APP_TOOLS_NONE>;
        let expected: [(&str, &str, std::any::TypeId, &'static str, usize); 12] = [
            ("copy", "framework.reserved.copy.v1", std::any::TypeId::of::<FrameworkCopyJobFactory<UnprovedFrameworkOwner>>(), std::any::type_name::<FrameworkCopyJobFactory<UnprovedFrameworkOwner>>(), 8_192),
            ("cut", "framework.reserved.cut.v1", std::any::TypeId::of::<FrameworkCutJobFactory<UnprovedFrameworkOwner>>(), std::any::type_name::<FrameworkCutJobFactory<UnprovedFrameworkOwner>>(), 8_192),
            ("paste", "framework.reserved.paste.v1", std::any::TypeId::of::<FrameworkPasteJobFactory<UnprovedFrameworkOwner>>(), std::any::type_name::<FrameworkPasteJobFactory<UnprovedFrameworkOwner>>(), semio_framework::kernel::CLIPBOARD_PASTE_MAX_WIRE_BYTES),
            ("noteShellCommand", "framework.reserved.noteShellCommand.v1", std::any::TypeId::of::<FrameworkNoteShellCommandJobFactory<UnprovedFrameworkOwner>>(), std::any::type_name::<FrameworkNoteShellCommandJobFactory<UnprovedFrameworkOwner>>(), 65_536),
            (
                "setHistoryCommandFilter",
                "framework.reserved.setHistoryCommandFilter.v1",
                std::any::TypeId::of::<FrameworkSetHistoryCommandFilterJobFactory<UnprovedFrameworkOwner>>(),
                std::any::type_name::<FrameworkSetHistoryCommandFilterJobFactory<UnprovedFrameworkOwner>>(),
                4_096,
            ),
            ("recordTutorial", "framework.reserved.recordTutorial.v1", std::any::TypeId::of::<FrameworkRecordTutorialJobFactory<UnprovedFrameworkOwner>>(), std::any::type_name::<FrameworkRecordTutorialJobFactory<UnprovedFrameworkOwner>>(), 4_096),
            ("clearSelection", "framework.reserved.clearSelection.v1", std::any::TypeId::of::<FrameworkClearSelectionJobFactory<UnprovedFrameworkOwner>>(), std::any::type_name::<FrameworkClearSelectionJobFactory<UnprovedFrameworkOwner>>(), 4_096),
            ("interactionHover", "framework.reserved.interactionHover.v1", std::any::TypeId::of::<FrameworkInteractionHoverJobFactory<UnprovedFrameworkOwner>>(), std::any::type_name::<FrameworkInteractionHoverJobFactory<UnprovedFrameworkOwner>>(), 65_536),
            ("interactionSelect", "framework.reserved.interactionSelect.v1", std::any::TypeId::of::<FrameworkInteractionSelectJobFactory<UnprovedFrameworkOwner>>(), std::any::type_name::<FrameworkInteractionSelectJobFactory<UnprovedFrameworkOwner>>(), 65_536),
            ("selectAll", "framework.reserved.selectAll.v1", std::any::TypeId::of::<FrameworkSelectAllJobFactory<UnprovedFrameworkOwner>>(), std::any::type_name::<FrameworkSelectAllJobFactory<UnprovedFrameworkOwner>>(), 4_096),
            (
                "setInteractionGranularity",
                "framework.reserved.setInteractionGranularity.v1",
                std::any::TypeId::of::<FrameworkSetInteractionGranularityJobFactory<UnprovedFrameworkOwner>>(),
                std::any::type_name::<FrameworkSetInteractionGranularityJobFactory<UnprovedFrameworkOwner>>(),
                16_384,
            ),
            ("setSelectionMode", "framework.reserved.setSelectionMode.v1", std::any::TypeId::of::<FrameworkSetSelectionModeJobFactory<UnprovedFrameworkOwner>>(), std::any::type_name::<FrameworkSetSelectionModeJobFactory<UnprovedFrameworkOwner>>(), 16_384),
        ];
        let joined = platform.action_bus.keys().into_iter().filter(|key| key.controller_id == controller_id).map(|key| key.tool_id).collect::<std::collections::BTreeSet<_>>();
        let registrations = app.tools.test_framework_tool_registrations();
        for (tool_id, schema_id, factory_type_id, factory_type_name, maximum) in expected {
            let (key, registered_schema_id, registered_factory_type_id, registered_factory_type_name, contract) = registrations.get(tool_id).unwrap_or_else(|| panic!("shared framework registration for {tool_id}"));
            assert_eq!(key, &ToolFactoryKey::new(&controller_id, tool_id));
            assert_eq!(registered_schema_id, schema_id);
            assert_eq!(*registered_factory_type_id, factory_type_id);
            assert_eq!(*registered_factory_type_name, factory_type_name);
            assert_eq!(contract.max_raw_wire_bytes, maximum);
            assert!(joined.contains(tool_id));
            let exact = vec![0_u8; maximum];
            let admission = platform.action_bus.admit_exact_wire(&controller_id, tool_id, schema_id, &exact).expect("exact maximum admission");
            assert_eq!(admission.factory_type_id, factory_type_id);
            assert_eq!(admission.factory_type_name, factory_type_name);
            assert!(platform.action_bus.admit_exact_wire(&controller_id, tool_id, schema_id, &vec![0_u8; maximum + 1]).is_err());
        }
        artifact_app_laws::close_registered_fixture_app(&mut app, mounted_policy,cx).expect("original contract fixture paid terminal close");

        }.await;let fuel=cx.fuel_remaining();drop(original_context);original_caller.retire(fuel).expect("original builder fixture paid terminal retirement");result
    }
    //#endregion 🧪️SharedFrameworkActionRouteTests

    #[semio_framework_async_macros::async_test]
    async fn typed_cancellation_projection_obeys_the_neutral_contract() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("cancellation.json")).unwrap();
        let proofs = TestApp::<false>::bounded_first_step_tool_proofs();
        assert!(!proofs.is_empty());
        let mut builder = App::builder(proofs[0].controller_id, LocalizedLabel::data("Cancellation")).await
            .document(["state"])
            .window_kind("main", LocalizedLabel::data("Main"), "fixture.main", SurfaceKind::Canvas2d, IconName::AppWindow).await
            .mode("edit", LocalizedLabel::data("Edit"), "pencil").await;
        for proof in &proofs {
            builder = builder.mutation(proof.tool_id, LocalizedLabel::data(proof.tool_id)).await;
        }
        let mut base = App::from_builder(builder.interactive_jobs(InteractiveJobClassification::Migrated).await).await.definition;
        base.io.artifact_schema = TestApp::<false>::DOCUMENT_SCHEMA.into();
        for case in fixture["cases"].as_array().unwrap() {
            let mut definition = base.clone();
            let mut rows = proofs.clone();
            let mut action = definition.actions.iter().find(|action| action.id == proofs[0].tool_id).unwrap().clone();
            action.semantics.execution.cancellable = case["initial"].as_bool().unwrap();
            if case["proof"] == "absent-unrelated" { action.id = "unrelated".into(); }
            let id = action.id.clone();
            if case["surface"] == "window" { definition.window_kinds.first_mut().actions.push(action); }
            else if case["surface"] == "command" || case["surface"] == "mode-command" {
                let mut command = CommandDefinition::bounded_catalog(&id, LocalizedLabel::data(&id), "fixture", ActionKind::Mutation);
                command.semantics.execution.interactive_job = InteractiveJobClassification::Migrated;
                command.semantics.execution.cancellable = case["initial"].as_bool().unwrap();
                if case["surface"] == "command" { definition.commands.push(command); }
                else { definition.modes.first_mut().commands.push(command); }
            } else { definition.actions.retain(|candidate| candidate.id != id); definition.actions.push(action); }
            match case["proof"].as_str().unwrap() {
                "wrong-owner" => rows[0].owner = semio_plugin_decl_tool_records::ToolOwnerWitness::of::<CopyDrawApp>(),
                "wrong-schema" => rows[0].artifact_schema = "wrong.schema",
                "wrong-controller" => rows[0].controller_id = "foreign.controller",
                "wrong-registry-controller" => definition.controller_id = "foreign.controller".into(),
                "registry-less" => {
                    assert!(AppActionRegistry::default().is_registry_less(), "{case}");
                    assert!(!AppActionRegistry::from_definition(&definition).is_registry_less(), "a declared definition always owns its non-empty window kinds and modes: {case}");
                    continue;
                },
                "duplicate" => rows.push(rows[0]),
                "missing-migrated" => { rows.remove(0); },
                "exact" | "absent-unrelated" => {},
                other => panic!("unknown cancellation proof case {other}"),
            }
            let before = serde_json::to_value(&definition).unwrap();
            let result = semio_plugin_decl_registry::declarations::project_tool_cancellation::<TestApp<false>>(&mut definition, &rows);
            if case["outcome"] == "refused" {
                assert!(result.is_err(), "{case}");
                assert_eq!(serde_json::to_value(&definition).unwrap(), before, "refusal must be atomic");
            } else {
                result.unwrap();
                let actual = match case["surface"].as_str().unwrap() {
                    "window" => definition.window_kinds[0].actions.iter().find(|action| action.id == id).unwrap().semantics.execution.cancellable,
                    "command" => definition.commands.iter().find(|command| command.id == id).unwrap().semantics.execution.cancellable,
                    "mode-command" => definition.modes[0].commands.iter().find(|command| command.id == id).unwrap().semantics.execution.cancellable,
                    _ => definition.actions.iter().find(|action| action.id == id).unwrap().semantics.execution.cancellable,
                };
                assert_eq!(actual, case["expected"].as_bool().unwrap(), "{case}");
            }
        }
    }
