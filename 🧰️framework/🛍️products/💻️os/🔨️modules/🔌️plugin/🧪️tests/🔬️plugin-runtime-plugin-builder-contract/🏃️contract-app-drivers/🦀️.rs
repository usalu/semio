// 🏃️ Contract app drivers: the contract app settle and construction drivers and the composed contract app wrapper.


//#region 🗝️OriginalTypedCommandRoute
/// 🧭️ Drives one typed fixture command through the route its declaration owns: a registered action key travels the action channel (the framework-owned `setActiveTool`/`setActiveUtility` carry their value in the action args and never build a typed command source), an app- or mode-declared command (no action key) travels the native intent ingress the host gives it, with the same original turn renewal either way.
#[doc(hidden)]
pub async fn dispatch_original_typed_command<const RETAINED: bool, const TOOLS: u8, M>(app: &mut VcsArtifactApp<TestApp<RETAINED, TOOLS>, M>, command: &TestCommand, meta: &ActionMeta, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>, cx: &mut semio_framework_job::StepContext<'_>) -> Result<semio_framework::InvocationResult, semio_framework_job::OriginalTurnFailure>
where M: semio_os_kernel::ReferenceSpaceMember + semio_os_kernel::MemberFactory + Send + 'static {
    let verb = test_command_id(command);
    let framework_owned = matches!(verb, semio_framework::SET_ACTIVE_TOOL_ACTION_ID | semio_framework::SET_ACTIVE_UTILITY_ACTION_ID);
    if !framework_owned && app.tools.registry.get(verb).is_some() {
        return artifact_app_laws::dispatch_original_fixture_command(app, command, meta, artifact_app_laws::fixture_mounted_policy(), identity, cx).await;
    }
    let args = match semio_framework_value::ToValue::to_value(command) {
        semio_framework_value::DslValue::String(_) => None,
        semio_framework_value::DslValue::Object(mut rows) if rows.len() == 1 => Some(rows.pop().expect("one authored variant row").1),
        _ => return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue, "typed fixture command requires its authored external variant").into()),
    };
    if framework_owned {
        return artifact_app_laws::dispatch_fixture_action(app, verb, args, meta, identity, cx, artifact_app_laws::fixture_mounted_policy().maintenance).await;
    }
    let intent = semio_ui_contract::UiIntent {
        surface: semio_ui_contract::SurfaceId::try_from("s").expect("bounded fixture"),
        revision: semio_ui_contract::UiRevision(0),
        node: semio_ui_contract::UiNodeId::default(),
        node_key: semio_ui_contract::UiText::try_from_str("counter").expect("bounded fixture"),
        trigger: semio_ui_contract::Trigger::Activate,
        action: semio_ui_contract::ActionId::try_v1("app", verb).expect("bounded fixture"),
        args: None,
        input: None,
        seq: 1,
    };
    semio_framework_job::testkit::issue_initiating_event(cx, semio_plugin_testing_caller::OriginalFixtureCaller::event_stock())?;
    let (fresh_fuel, fresh_grant) = (semio_plugin_testing_caller::OriginalFixtureCaller::turn_fuel(), cx.original_turn_ceiling().0);
    artifact_app_laws::ensure_fixture_cancellation_issuer(app, cx)?;
    let (mut args, mut fault, mut original_meta) = (args, None, Some(meta.clone()));
    for _ in 0..semio_plugin_testing_caller::OriginalFixtureCaller::maximum_turns() {
        artifact_app_laws::fixture_renew_turn(cx, fresh_fuel, fresh_grant)?;
        semio_framework_job::testkit::renew_payload_page_grant(cx);
        if let Some(admitted) = PluginApp::handle_intent_frame(app, &intent, &mut args, &mut fault, &mut original_meta, identity, cx).await? { return Ok(admitted) }
        PluginApp::maintenance_step(app, cx, artifact_app_laws::fixture_mounted_policy().maintenance).map_err(semio_framework_job::OriginalTurnFailure::from)?;
    }
    Err(semio_framework_value::ValueError::invariant("the typed command did not settle within its authored turn bound").into())
}
//#endregion

//#region 🗝️RegisteredKeyedDispatchFixture
    impl ContractApp {
        /// 🔁️ Shadows `VcsArtifactApp::dispatch_typed` through the inherent-method-before-`Deref`
        /// rule: a mounted app answers with an ADMISSION receipt and hands the reducer to a worker,
        /// so a law that read the store right after a bare `dispatch_typed` observed the previous
        /// revision. Every dispatch here therefore settles its own operation before returning, and
        /// the returned result carries the settled effects/events/scope rather than the admission's
        /// empty ones. `mutations` stays empty by construction — read the store or the edit log.
        ///
        /// 🧩️ A COMPOSED gesture's result is published by the ladder itself, on its own bounded
        /// host outbox, so the host reads the parent's and every child's mutation under its own
        /// handle plus the single `UndoGroup` that names them — nothing is rebuilt here.
        /// 🪢️ The settle-receipt half: a migrated dispatch answers with an admission whose `mutations`
        /// and `inverse_group` are empty by construction, because the document only advances once the
        /// worker's emit has walked the publication ladder above. Rebuilt here through the SAME
        /// `result_from_last_edit` the unmigrated route calls, with the SAME `amended_same_edit` tail
        /// rule, so a coalesced gesture still reports only the operation THIS dispatch added.
        pub async fn dispatch_typed(&mut self, command: TestCommand, meta: &ActionMeta, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>,cx:&mut semio_framework_job::StepContext<'_>) -> Result<semio_framework::InvocationResult, semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure> {
            let verb = test_command_id(&command);
            let before_edit_id = self.0.stores.test_last_edit_id();
            let before_tail = self.0.stores.test_edit_tail_lengths();
            let mut admitted = dispatch_original_typed_command(&mut self.0, &command, meta, identity, cx).await?;
            let receipt = artifact_app_laws::settle_registered_typed_operation(&mut self.0, meta.instance_id, semio_plugin_testing_laws::artifact_app_laws::fixture_mounted_policy(), identity,cx).await?;
            admitted.requested_effects.extend(receipt.effects);
            admitted.events.extend(receipt.events);
            if let Some(scope) = receipt.ui_scope {
                admitted.ui_scope = scope;
            }
            let after_edit_id = self.0.stores.test_last_edit_id();
            if after_edit_id.is_some() {
                let tail_offset = if after_edit_id == before_edit_id { before_tail } else { (0, 0) };
                let settled = self.0.stores.test_result_from_last_edit(verb, meta, tail_offset).await;
                admitted.mutations = settled.mutations;
                admitted.inverse_group = settled.inverse_group;
            }
            Ok(admitted)
        }

        /// ⏪️ The addressed twin of {@link ContractApp::dispatch_typed}. `dispatch_action` admits in two
        /// different two-phase shapes and a law that reads the store right after a bare one observes the
        /// pre-dispatch revision in BOTH: a framework-reserved history verb (`undo`/`redo`/the
        /// checkpoint family) comes back as an `Effect::SpawnJob { kind: FRAMEWORK_RESERVED_JOB_KIND }`
        /// the caller has to run before the store ever sees `ArtifactCommand::Undo`, and an app verb
        /// hands its reducer to a worker. This drives both, exactly as
        /// {@link artifact_app_laws::settle_history_verb} does for the raw wrapper, and rebuilds the
        /// settled mutations/inverse through the same `result_from_last_edit`.
        pub async fn dispatch_action(&mut self, action: &str, args: Option<&DslValue>, meta: &ActionMeta, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>,cx:&mut semio_framework_job::StepContext<'_>) -> Result<semio_framework::InvocationResult, semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure> {
            let before_edit_id = self.0.stores.test_last_edit_id();
            let before_tail = self.0.stores.test_edit_tail_lengths();
            let mut admitted = artifact_app_laws::dispatch_fixture_action(&mut self.0, action, args.cloned(), meta, identity, cx, artifact_app_laws::fixture_mounted_policy().maintenance).await?;
            let mut admitted = semio_plugin_instance_app::plugin_app_impl::settle_framework_reserved_admission(&mut self.0, admitted, cx).await.map_err(semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure::from)?;
            let receipt = artifact_app_laws::settle_registered_typed_operation(&mut self.0, meta.instance_id, semio_plugin_testing_laws::artifact_app_laws::fixture_mounted_policy(), identity,cx).await?;
            admitted.requested_effects.extend(receipt.effects);
            admitted.events.extend(receipt.events);
            if let Some(scope) = receipt.ui_scope {
                admitted.ui_scope = scope;
            }
            let after_edit_id = self.0.stores.test_last_edit_id();
            if after_edit_id.is_some() {
                let tail_offset = if after_edit_id == before_edit_id { before_tail } else { (0, 0) };
                let settled = self.0.stores.test_result_from_last_edit(action, meta, tail_offset).await;
                admitted.mutations = settled.mutations;
                admitted.inverse_group = settled.inverse_group;
            }
            Ok(admitted)
        }
    }

    /// ⏳️ Drives the admission a manifest-addressed dispatch answers with to its publication, the way
    /// {@link ContractApp::dispatch_typed} does for the direct route: an addressed action or command
    /// hands its reducer to a worker too, so a law that reads the store right after one observed the
    /// pre-dispatch revision.
    #[doc(hidden)]
pub async fn settle_contract_app(app: &mut ContractApp,identity:&mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>,cx:&mut semio_framework_job::StepContext<'_>) {
        artifact_app_laws::settle_registered_typed_operation(&mut app.0, meta().instance_id, semio_plugin_testing_laws::artifact_app_laws::fixture_mounted_policy(), identity,cx).await.expect("registered fixture settles its addressed dispatch");
    }

    /// 🪜️ The policy a contract app is mounted under: the requested one raised, axis by axis, to the interactive component floor that every driver here dispatches and settles under. A mounted app granted fewer items than one tool-job construction quotes can never build its producer, so the requested grant may only widen.
    #[doc(hidden)]
pub fn contract_mounted_policy(requested: semio_plugin_mounted_owner::MountedOwnerPolicyV1) -> semio_plugin_mounted_owner::MountedOwnerPolicyV1 {
        let floor = semio_plugin_testing_laws::artifact_app_laws::fixture_mounted_policy();
        let raise = |requested: RetainedCloneGrant, floor: RetainedCloneGrant| RetainedCloneGrant { maximum_items: requested.maximum_items.max(floor.maximum_items), maximum_copy_bytes: requested.maximum_copy_bytes.max(floor.maximum_copy_bytes), maximum_capacity_bytes: requested.maximum_capacity_bytes.max(floor.maximum_capacity_bytes), maximum_release_bytes: requested.maximum_release_bytes.max(floor.maximum_release_bytes), maximum_depth: requested.maximum_depth.max(floor.maximum_depth) };
        semio_plugin_mounted_owner::MountedOwnerPolicyV1 { preparation: raise(requested.preparation, floor.preparation), maintenance: raise(requested.maintenance, floor.maintenance), close: raise(requested.close, floor.close) }
    }

    #[doc(hidden)]
pub async fn contract_app_under_test(mounted_policy: semio_plugin_mounted_owner::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> ContractApp {
        contract_app_with(migrated_contract_registry().await, mounted_policy, identity).await
    }

    /// 🧪️ [`contract_app_under_test`] over an explicit registry — the flat-menu and interaction
    /// fixtures declare their own manifests but need the same mounted shape with explicit original paid closure.
    #[doc(hidden)]
pub async fn contract_app_with(registry: AppActionRegistry, mounted_policy: semio_plugin_mounted_owner::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> ContractApp {
        let mounted_policy = contract_mounted_policy(mounted_policy);
        let mut app = Box::pin(VcsArtifactApp::with_registry(TestApp::<false>::default(), registry, protocol::ActorId(protocol::LOCAL_ACTOR_ID.into()), mounted_policy, identity)).await.expect("the reference snapshot births");
        semio_plugin_testing_laws::artifact_app_laws::settle_store_constructor(&mut app, mounted_policy);
        app.bind_instance_id(meta().instance_id).await;
        ContractApp(app, mounted_policy)
    }

    /// 🧪️ The fixture every law that used to build a bare `VcsArtifactApp::<TestApp>::new` wrapper
    /// uses now. A registry-less wrapper can no longer dispatch anything at all (it has no manifest
    /// declaration for the verb), so "no registry" was never what those laws were testing.
    #[doc(hidden)]
pub async fn contract_app(mounted_policy: semio_plugin_mounted_owner::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> ContractApp {
        contract_app_with(migrated_contract_registry().await, mounted_policy, identity).await
    }

    /// 🧪️ [`contract_app`] without the self-closing wrapper — for the laws that MOVE the app into a
    /// `PluginRuntime` cell or a `dyn_enum_close!` arm, or that drive it through `PluginApp`'s
    /// generic surface (a generic bound never applies a `Deref` coercion). Those laws own the close
    /// themselves, exactly as they did before.
    #[doc(hidden)]
pub async fn contract_app_raw(mounted_policy: semio_plugin_mounted_owner::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> VcsArtifactApp<TestApp> {
        let mounted_policy = contract_mounted_policy(mounted_policy);
        let mut app = Box::pin(VcsArtifactApp::with_registry(TestApp::<false>::default(), migrated_contract_registry().await, protocol::ActorId(protocol::LOCAL_ACTOR_ID.into()), mounted_policy, identity)).await.expect("the reference snapshot births");
        semio_plugin_testing_laws::artifact_app_laws::settle_store_constructor(&mut app, mounted_policy);
        app.bind_instance_id(meta().instance_id).await;
        app
    }

    /// 🧩️ [`contract_app_raw`] over the composed member roster.
    #[doc(hidden)]
pub async fn contract_composed_app_raw(mounted_policy: semio_plugin_mounted_owner::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> VcsArtifactApp<TestApp, TestMembers> {
        let mounted_policy = contract_mounted_policy(mounted_policy);
        let mut app = Box::pin(VcsArtifactApp::<TestApp, TestMembers>::with_registry(TestApp::<false>::default(), migrated_contract_registry().await, protocol::ActorId(protocol::LOCAL_ACTOR_ID.into()), mounted_policy, identity)).await.expect("the reference snapshot births");
        semio_plugin_testing_laws::artifact_app_laws::settle_store_constructor(&mut app, mounted_policy);
        app.bind_instance_id(meta().instance_id).await;
        app
    }

    /// 🧩️ [`ContractApp`] over the composed member roster — same three laws by construction.
    #[doc(hidden)]
pub struct ContractComposedApp(VcsArtifactApp<TestApp, TestMembers>, semio_plugin_mounted_owner::MountedOwnerPolicyV1);

    impl std::ops::Deref for ContractComposedApp {
        type Target = VcsArtifactApp<TestApp, TestMembers>;
        fn deref(&self) -> &Self::Target {
            &self.0
        }
    }

    impl std::ops::DerefMut for ContractComposedApp {
        fn deref_mut(&mut self) -> &mut Self::Target {
            &mut self.0
        }
    }

    impl Drop for ContractComposedApp {
        fn drop(&mut self) {
            assert!(std::thread::panicking() || self.0.close_terminal_is_empty(), "original contract fixture requires explicit funded closure before Drop");
        }
    }

    impl ContractComposedApp {
        /// 🧩️ A COMPOSED gesture's result is published by the ladder itself, on its own bounded
        /// host outbox, so the host reads the parent's and every child's mutation under its own
        /// handle plus the single `UndoGroup` that names them — nothing is rebuilt here.
        ///
        /// 🔎️ A composed law that reads the WRONG number of documents needs to know whether the
        /// composed lane answered at all or answered short — the two have different causes and
        /// the same symptom.
        ///
        /// 🪢️ The settle-receipt half: a migrated dispatch answers with an admission whose `mutations`
        /// and `inverse_group` are empty by construction, because the document only advances once the
        /// worker's emit has walked the publication ladder above. Rebuilt here through the SAME
        /// `result_from_last_edit` the unmigrated route calls, with the SAME `amended_same_edit` tail
        /// rule, so a coalesced gesture still reports only the operation THIS dispatch added.
        /// 🧩️ `test_result_from_last_edit` rebuilds from the PARENT store's tail edit only and
        /// leaves `member_edits` empty by construction, so it must never overwrite a composed
        /// result the pipeline itself already filled — a composite gesture's child lane would
        /// vanish into the rebuild.
        pub async fn dispatch_typed(&mut self, command: TestCommand, meta: &ActionMeta, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>,cx:&mut semio_framework_job::StepContext<'_>) -> Result<semio_framework::InvocationResult, semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure> {
            let verb = test_command_id(&command);
            let before_edit_id = self.0.stores.test_last_edit_id();
            let before_tail = self.0.stores.test_edit_tail_lengths();
            let mut admitted = dispatch_original_typed_command(&mut self.0, &command, meta, identity, cx).await?;
            let mut receipt = artifact_app_laws::settle_registered_typed_operation(&mut self.0, meta.instance_id, semio_plugin_testing_laws::artifact_app_laws::fixture_mounted_policy(), identity,cx).await?;
            admitted.requested_effects.extend(receipt.effects);
            admitted.events.extend(receipt.events);
            if let Some(scope) = receipt.ui_scope {
                admitted.ui_scope = scope;
            }
            let composed_results = receipt.composed.len();
            if let Some(composed) = receipt.composed.pop() {
                admitted.mutations = composed.mutations;
                admitted.inverse_group = composed.inverse_group;
            }
            admitted.output = semio_framework_value::DslValue::Object(vec![("composedResults".into(), semio_framework_value::DslValue::String(composed_results.to_string()))]);
            let after_edit_id = self.0.stores.test_last_edit_id();
            if after_edit_id.is_some() {
                let tail_offset = if after_edit_id == before_edit_id { before_tail } else { (0, 0) };
                let settled = self.0.stores.test_result_from_last_edit(verb, meta, tail_offset).await;
                if admitted.mutations.is_empty() {
                    admitted.mutations = settled.mutations;
                }
                if admitted.inverse_group.member_edits.is_empty() && admitted.inverse_group.mutations.is_empty() {
                    admitted.inverse_group = settled.inverse_group;
                }
            }
            Ok(admitted)
        }
        /// ⏪️ See {@link ContractApp::dispatch_action}: a framework-reserved history verb admits an
        /// `Effect::SpawnJob` the caller must run, and an app verb hands its reducer to a worker.
        pub async fn dispatch_action(&mut self, action: &str, args: Option<&DslValue>, meta: &ActionMeta, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>,cx:&mut semio_framework_job::StepContext<'_>) -> Result<semio_framework::InvocationResult, semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure> {
            let before_edit_id = self.0.stores.test_last_edit_id();
            let before_tail = self.0.stores.test_edit_tail_lengths();
            let mut admitted = artifact_app_laws::dispatch_fixture_action(&mut self.0, action, args.cloned(), meta, identity, cx, artifact_app_laws::fixture_mounted_policy().maintenance).await?;
            let mut admitted = semio_plugin_instance_app::plugin_app_impl::settle_framework_reserved_admission(&mut self.0, admitted, cx).await.map_err(semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure::from)?;
            let receipt = artifact_app_laws::settle_registered_typed_operation(&mut self.0, meta.instance_id, semio_plugin_testing_laws::artifact_app_laws::fixture_mounted_policy(), identity,cx).await?;
            admitted.requested_effects.extend(receipt.effects);
            admitted.events.extend(receipt.events);
            if let Some(scope) = receipt.ui_scope {
                admitted.ui_scope = scope;
            }
            let after_edit_id = self.0.stores.test_last_edit_id();
            if after_edit_id.is_some() {
                let tail_offset = if after_edit_id == before_edit_id { before_tail } else { (0, 0) };
                let settled = self.0.stores.test_result_from_last_edit(action, meta, tail_offset).await;
                admitted.mutations = settled.mutations;
                admitted.inverse_group = settled.inverse_group;
            }
            Ok(admitted)
        }
    }

    #[doc(hidden)]
pub async fn contract_composed_app(mounted_policy: semio_plugin_mounted_owner::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> ContractComposedApp {
        let mounted_policy = contract_mounted_policy(mounted_policy);
        let mut app = Box::pin(VcsArtifactApp::<TestApp, TestMembers>::with_registry(TestApp::<false>::default(), migrated_contract_registry().await, protocol::ActorId(protocol::LOCAL_ACTOR_ID.into()), mounted_policy, identity)).await.expect("the reference snapshot births");
        semio_plugin_testing_laws::artifact_app_laws::settle_store_constructor(&mut app, mounted_policy);
        app.bind_instance_id(meta().instance_id).await;
        ContractComposedApp(app, mounted_policy)
    }
//#endregion 🗝️RegisteredKeyedDispatchFixture
