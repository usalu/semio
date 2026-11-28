// 👥️ Interaction, presence and child fixtures: the interaction registry and app, the command page budget, the presence roster, the test children, the close admission fixture and the test task source.

//#region 🗝️RegisteredKeyedDispatchFixture
    /// 🧪️ A registry declaring one `HierarchyProvider::Topology` interaction domain ("items", see
    /// `TestApp::interaction_topology`) — the `🕹️InteractionDispatch` fixture. Auto-injects the six
    /// framework interaction actions via `interaction_action_definitions` (verified by
    /// `build_definition_carries_window_interactions_and_injects_framework_actions` above).
    #[doc(hidden)]
pub async fn interaction_registry() -> AppActionRegistry {
        AppActionRegistry::from_definition(&interaction_app_definition().await)
    }

    /// 🕹️ The synthetic app the interaction laws dispatch against: ONE window kind, ONE declared
    /// domain, and the `window_kind_interactions` ref that binds them — the whole input the framework's
    /// `interaction_declared_refresh_scope` derives a verb's refresh scope from.
    #[doc(hidden)]
pub async fn interaction_app_definition() -> AppDefinition {
        interaction_app_definition_with(HierarchyProvider::Topology).await
    }

    /// 🕹️ [`interaction_app_definition`] with the declared domain's hierarchy chosen by the law — a `Flat` domain still has its entities enumerated by `TestApp::interaction_topology` for `selectAll`.
    #[doc(hidden)]
pub async fn interaction_app_definition_with(hierarchy: HierarchyProvider) -> AppDefinition {
        let builder = App::builder(test_app_surface_id().await, LocalizedLabel::data("Synthetic"))
                .await
                .document(["state"])
                .mode("edit", LocalizedLabel::data("Edit"), "pencil")
                .await
                .window_kind("main", LocalizedLabel::data("Main"), TEST_APP_WINDOW_BODY_KEY, SurfaceKind::Canvas2d, IconName::AppWindow)
                .await
                .interaction(InteractionDefinition {
                    id: "items".into(),
                    label: LocalizedLabel::data("Items"),
                    granularities: vec![GranularityDefinition { id: "item".into(), label: LocalizedLabel::data("Item"), icon_id: IconName::AppWindow }],
                    hierarchy,
                    hover: HoverSpec::default(),
                    selection: SelectionSpec {
                        modes: vec![SelectionMode::Multiple, SelectionMode::Single],
                        methods: vec![SelectionMethod::Pick],
                        merges: vec![MergeMode::Replace, MergeMode::Additive, MergeMode::Subtractive, MergeMode::Invertive, MergeMode::Range],
                        transitive: false,
                        broadcast: true,
                    },
                })
                .await
                .window_kind_interactions("main", vec![InteractionRef::new("items")])
                .await;
        let app = App::from_builder(declare_test_app_verbs(builder).interactive_jobs(InteractiveJobClassification::Migrated).await).await;
        app.definition
    }

    #[doc(hidden)]
pub async fn flat_interaction_app_under_test(mounted_policy: semio_plugin_mounted_owner::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> ContractApp {
        contract_app_with(AppActionRegistry::from_definition(&interaction_app_definition_with(HierarchyProvider::Flat).await), mounted_policy, identity).await
    }

    #[doc(hidden)]
pub async fn interaction_app_under_test(mounted_policy: semio_plugin_mounted_owner::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> ContractApp {
        contract_app_with(interaction_registry().await, mounted_policy, identity).await
    }

    /// 🕹️ [`interaction_app_under_test`] without the self-closing wrapper — for the local-interaction
    /// laws that move the app into a `PluginRuntime` cell.
    #[doc(hidden)]
pub async fn interaction_app_raw(mounted_policy: semio_plugin_mounted_owner::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> VcsArtifactApp<TestApp> {
        let mut app = Box::pin(VcsArtifactApp::with_registry(TestApp::<false>::default(), interaction_registry().await, protocol::ActorId(protocol::LOCAL_ACTOR_ID.into()), mounted_policy, identity)).await.expect("the reference snapshot births");
        semio_plugin_testing_laws::artifact_app_laws::settle_store_constructor(&mut app, mounted_policy);
        app.bind_instance_id(meta().instance_id).await;
        app
    }

    /// 🧪️ Builds the JSON `args` an `interactionSelect`/`interactionHover` dispatch carries — the
    /// `targets` arg is itself a JSON-encoded string (an `ActionArgDef::text`, matching
    /// `interaction_action_definitions`'s declaration), not a nested JSON array.
    #[doc(hidden)]
pub fn interaction_target_args(extra: Value, id: &str) -> DslValue {
        let targets = serde_json::to_string(&vec![InteractionTarget { granularity: "item".into(), id: id.into() }]).expect("targets serialize");
        let mut object = semio_framework_value::DslValue::from(&extra);
        if let semio_framework_value::DslValue::Object(entries) = &mut object {
            entries.retain(|(key, _)| key != "targets");
            entries.push(("targets".to_string(), semio_framework_value::DslValue::String(targets)));
        }
        object
    }
    
    /// ⏱️ Turns one command may take to reach its terminal ingress status before the law calls it stuck.
    #[doc(hidden)]
pub const INGRESS_TURNS_PER_COMMAND: usize = 512;
    
    #[doc(hidden)]
pub fn command_page_authority_budget(cx: &mut semio_framework_job::StepContext<'_>) -> Budget {
        Budget::from_retained(reactor_native_retained_turn(cx), 64, 16, 65536, 16)
    }

    #[doc(hidden)]
    /// 🚚️ One native ingress turn through the real `poll_kernel`: the persistent host caller runs it as its own renewed host turn, with the command page (and event) the host hands the guest on that turn.
pub async fn reactor_native_command_poll(runtime: &semio_plugin_reactor_lifecycle::life_instance_registry::PluginRuntime<TestRuntimeApps>, events: &mut Option<Event>, command_page: &mut Option<(semio_framework::kernel::CommandPageCursor, semio_framework::kernel::FixedCommandPage)>, host: &mut semio_plugin_testing_caller::OriginalFixtureCaller) -> TurnResult {
        thread_local! { static COMMAND_ARENA: semio_plugin_testing_laws::FixtureUiArena = semio_plugin_testing_laws::FixtureUiArena::admit(); }
        COMMAND_ARENA.with(|_| ());
        host.host_turn(|cx| {
            let budget = command_page_authority_budget(cx);
            ::semio_framework_async::poll::resolve_ready(semio_plugin_reactor_turn::poll_kernel(runtime, events, command_page, None, budget, &mut semio_plugin_testing_laws::artifact_app_laws::fixture_identity(), cx))
        }).expect("one native ingress turn")
    }

    #[doc(hidden)]
pub async fn __semio_plugin_bundle() -> Result<Plugin<TestRuntimeApps>, PluginAssemblyError> {
        PluginBuilder::<_, TestRuntimeApps>::new("test").label(LocalizedLabel::native("Synthetic", "Synthetisch")).version("0.0.1").package_id("semio:test").document_app::<TestApp>(synthetic_play_app().await).document_app_mutation_roster::<TestApp>().try_build()
    }
    //#endregion 🔖️EphemeralLaneTests

    //#region 🔖️AdoptPresenceTests
    /// 🌱️ Seeds an interaction fixture and queues its initially empty peer root for retirement.
    #[doc(hidden)]
    pub fn seed_presence_root(app: &mut VcsArtifactApp<TestApp>, root: semio_plugin_decl_views::PeerPresenceRoot) {
        let previous = app.roster.peer_presence.replace(std::sync::Arc::new(root)).expect("live fixture peer root");
        assert!(previous.is_empty());
        app.roster.peer_presence_retirements.insert_admitted(0, semio_plugin_peer::PeerPresenceRootRetirement::new(previous));
    }

    #[doc(hidden)]
pub fn sample_presence_peer(actor: &str, color: Option<u8>, with_pack: bool) -> PresencePeer {
        PresencePeer {
            actor: actor.to_string(),
            connected_at_ms: 1,
            label: None,
            presence_pack: with_pack.then(|| PublicationPresence::default().encode_pack()),
            user_id: None,
            role: None,
            drag_ghost_json: None,
            interaction: None,
            color,
            surface: None,
            views: Vec::new(),
            ui: None,
            tool_run: None,
            principal_kind: None,
            active_tool: None,
            history_edit: None,
            typing: Vec::new(),
        }
    }

    #[doc(hidden)]
pub async fn publish_presence_roster(app: &mut VcsArtifactApp<TestApp>, seq: u64, own_color: Option<u8>, peers: &[PresencePeer], now_ms: i64,cx:&mut semio_framework_job::StepContext<'_>) -> PresenceRosterOutcome {
        let roster = peers.iter().map(|peer| ::semio_framework_async::poll::resolve_ready(encode_presence_peer(peer))).collect::<Vec<_>>();
        let admission = app.reserve_presence_ingress(seq).expect("reserve roster before decode");
        let first = roster.iter().next().map(|bytes| bytes.to_vec()).unwrap_or_default();
        let cursor = protocol::PresenceCommandCursor::admit_page(seq, own_color, roster.len() as u32, FixedCommandPage::try_copy_from(&first).expect("test peer page is fixed-authority")).map_err(|(error, _)| error).expect("admit first roster page");
        let generation = admission.generation();
        app.admit_presence_ingress(admission, cursor, now_ms);
        let mut next_page = 1usize;
        for _ in 0..512 {
            app.maintenance.maintenance_stage = 7;
            let _ = app_maintenance_turn(app,cx).expect("bounded roster step");
            if next_page < roster.len() {
                let page = FixedCommandPage::try_copy_from(roster.iter().nth(next_page).expect("retained roster page")).expect("test peer page is fixed-authority");
                match app.push_presence_ingress(generation, next_page as u32, page) {
                    Ok(()) => next_page += 1,
                    Err((_fault, _page)) => {}
                }
            }
            if let Some(outcome) = app.take_presence_outcome() {
                return outcome;
            }
        }
        panic!("retained roster did not reach an observable terminal outcome");
    }
    //#endregion 🔖️InteractionViewPeersTests

    /// 📦️ A member opens its typed snapshot by decoding the whole original pack through its own `ArtifactPack` codec, one funded chunk per turn.
    #[doc(hidden)]
    pub struct PackMemberSnapshotOpen<P: ArtifactPack + semio_framework_value::retirement::RetireOwned + Send + 'static> {
        pub request: std::mem::ManuallyDrop<Option<store::MemberOpenRequest>>,
        pub snapshot: std::mem::ManuallyDrop<Option<P>>,
        pub active: std::mem::ManuallyDrop<Option<Box<dyn store::ErasedSnapshotRetirement>>>,
        pub input: Vec<u8>,
        pub expected_bytes: Option<usize>,
        pub diagnostic: Option<store::MemberOpenDiagnostic>,
        pub terminal: bool,
    }

    impl<P: ArtifactPack + semio_framework_value::retirement::RetireOwned + Send + 'static> PackMemberSnapshotOpen<P> {
        pub fn reject(&mut self, diagnostic: store::MemberOpenDiagnostic) -> store::MemberSnapshotOpenStep {
            self.diagnostic.get_or_insert(diagnostic);
            store::MemberSnapshotOpenStep::Rejected(self.diagnostic.expect("pack member snapshot diagnostic"))
        }
    }

    impl<P: ArtifactPack + semio_framework_value::retirement::RetireOwned + Send + 'static> store::MemberSnapshotOpenOperation for PackMemberSnapshotOpen<P> {
        type Snapshot = P;
        fn begin_birth_bytes(request: &store::MemberOpenRequest) -> Result<usize, store::MemberOpenDiagnostic> { request.admitted_expected().map(|_| 0) }

        fn begin(request: store::MemberOpenRequest) -> Result<Self, store::MemberOpenAdmissionError> {
            if let Err(diagnostic) = request.admitted_expected() {
                return Err(store::MemberOpenAdmissionError { diagnostic, request });
            }
            Ok(Self {
                request: std::mem::ManuallyDrop::new(Some(request)),
                snapshot: std::mem::ManuallyDrop::new(None),
                active: std::mem::ManuallyDrop::new(None),
                input: Vec::new(),
                expected_bytes: None,
                diagnostic: None,
                terminal: false,
            })
        }

        fn step(&mut self, cx: &mut semio_framework_job::StepContext<'_>, grant: semio_framework_value::retained_clone::RetainedCloneGrant) -> Result<store::MemberSnapshotOpenStep, semio_framework_job::OriginalTurnFailure> {
            Ok(self.advance(cx, grant))
        }

        fn take_ready(&mut self, cx: &mut semio_framework_job::StepContext<'_>) -> Result<Option<(Self::Snapshot, store::MemberOpenRequest)>, semio_framework_job::OriginalTurnFailure> {
            Ok(self.take_ready_snapshot(cx))
        }
    }

    impl<P: ArtifactPack + semio_framework_value::retirement::RetireOwned + Send + 'static> PackMemberSnapshotOpen<P> {
        fn advance(&mut self, cx: &mut semio_framework_job::StepContext<'_>, grant: semio_framework_value::retained_clone::RetainedCloneGrant) -> store::MemberSnapshotOpenStep {
            if let Some(diagnostic) = self.diagnostic {
                return store::MemberSnapshotOpenStep::Rejected(diagnostic);
            }
            if self.terminal {
                return store::MemberSnapshotOpenStep::Rejected(store::MemberOpenDiagnostic::Stale);
            }
            if let Err(diagnostic) = self.request.as_ref().expect("pack member snapshot retains request").check_step_authority(cx) { return self.reject(diagnostic); }
            if grant.maximum_items == 0 || grant.maximum_depth == 0 || cx.should_yield() { return store::MemberSnapshotOpenStep::Pending(store::MemberSnapshotOpenProgress { opening: store::MemberOpenProgress { phase: store::MemberOpenPhase::Snapshot, completed: self.input.len() as u64, total: self.expected_bytes.unwrap_or(0) as u64 }, retained_progress: Default::default() }); }
            let frame = match self.request.as_mut().expect("pack member snapshot retains request").step_input(cx) {
                store::MemberOpenInputStep::Framed(frame) => frame,
                store::MemberOpenInputStep::Pending(progress) => return store::MemberSnapshotOpenStep::Pending(store::MemberSnapshotOpenProgress { opening: progress, retained_progress: semio_framework_value::retained_clone::RetainedCloneProgress { copied_items: 1, ..Default::default() } }),
                store::MemberOpenInputStep::Rejected(diagnostic) => return self.reject(diagnostic),
            };
            let expected_bytes = frame.snapshot_range().1;
            if self.expected_bytes.is_none() {
                let mut retained = None;
                let result = store::admit_member_input_buffer(&mut retained, expected_bytes, grant);
                if let Some(input) = retained { self.input = input; self.expected_bytes = Some(expected_bytes); }
                return match result {
                    Ok(progress) => { let progress = progress.unwrap_or_default(); cx.consume_fuel(progress.copied_items as u64); store::MemberSnapshotOpenStep::Pending(store::MemberSnapshotOpenProgress { opening: store::MemberOpenProgress { phase: store::MemberOpenPhase::Snapshot, completed: 0, total: expected_bytes as u64 }, retained_progress: progress }) }
                    Err(_) => self.reject(store::MemberOpenDiagnostic::Capacity),
                };
            }
            if self.input.len() < expected_bytes {
                let mut chunk = [0u8; 256];
                let maximum = chunk.len().min(expected_bytes - self.input.len()).min(grant.maximum_copy_bytes / 2).min(usize::try_from(cx.fuel_remaining() / 2).unwrap_or(usize::MAX));
                let copied = match self.request.as_ref().expect("pack member snapshot retains request").copy_snapshot_chunk(self.input.len(), &mut chunk[..maximum], cx) {
                    Ok(copied) => copied,
                    Err(diagnostic) => return self.reject(diagnostic),
                };
                self.input.extend_from_slice(&chunk[..copied]);
                cx.consume_fuel(copied as u64);
                return store::MemberSnapshotOpenStep::Pending(store::MemberSnapshotOpenProgress { opening: store::MemberOpenProgress { phase: store::MemberOpenPhase::Snapshot, completed: self.input.len() as u64, total: expected_bytes as u64 }, retained_progress: semio_framework_value::retained_clone::RetainedCloneProgress { copied_items: usize::from(copied != 0), copied_bytes: copied * 2, ..Default::default() } });
            }
            if self.snapshot.is_none() {
                let snapshot = match <P as ArtifactPack>::decode_pack(&self.input) {
                    Ok(snapshot) => snapshot,
                    Err(_) => return self.reject(store::MemberOpenDiagnostic::Decode),
                };
                *self.snapshot = Some(snapshot);
            }
            store::MemberSnapshotOpenStep::Ready
        }

        fn take_ready_snapshot(&mut self, cx: &mut semio_framework_job::StepContext<'_>) -> Option<(P, store::MemberOpenRequest)> {
            if self.terminal || self.diagnostic.is_some() || self.request.as_ref()?.check_step_authority(cx).is_err() || self.input.len() != self.expected_bytes? {
                return None;
            }
            let snapshot = self.snapshot.take()?;
            let request = self.request.take()?;
            drop(std::mem::take(&mut self.input));
            self.expected_bytes = None;
            self.terminal = true;
            Some((snapshot, request))
        }

        pub fn close_demands(&self, maximum_copy_bytes: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
            if let Some(active) = self.active.as_ref() {
                return store::os_store::snapshot_read::artifact_retirement_box_demands(active, maximum_copy_bytes);
            }
            if self.snapshot.is_some() {
                return store::os_store::snapshot_read::artifact_retirement_owned_birth_demands(&self.snapshot);
            }
            if self.request.is_some() {
                return semio_framework_value_retirement_owner::retirement_owner_demands(&self.request, maximum_copy_bytes);
            }
            Ok(semio_framework_value::RetirementDemand { release_bytes: self.input.capacity(), depth: usize::from(!self.terminal), ..Default::default() })
        }
    }

    impl<P: ArtifactPack + semio_framework_value::retirement::RetireOwned + Send + 'static> store::ErasedSnapshotRetirement for PackMemberSnapshotOpen<P> {
     fn next_demand(&self,maximum_body_bytes:usize)->Result<semio_framework_value::RetirementDemand,semio_framework_value::ValueError>{self.close_demands(maximum_body_bytes)}

        fn close_step(&mut self, body: usize, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> semio_framework_value::OriginalRetirementPoll {
            use semio_framework_value::RetirementPollExit as Exit;
            let grant = effect.grant();
            let result = (|| -> Result<store::RetainedCloneStep, Exit> {
                let empty = store::RetainedCloneProgress::default();
                if self.terminal {
                    return Ok(store::RetainedCloneStep::Complete(empty));
                }
                if grant.maximum_items == 0 {
                    return Ok(store::RetainedCloneStep::Progress(empty));
                }
                let demand = self.close_demands(grant.maximum_copy_bytes)?;
                if grant.maximum_depth < demand.depth {
                    return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::DepthLimit, "pack member snapshot retirement exceeds admitted depth").into());
                }
                if grant.maximum_capacity_bytes < demand.capacity_bytes || grant.maximum_release_bytes < demand.release_bytes {
                    return Ok(store::RetainedCloneStep::Progress(empty));
                }
                self.diagnostic.get_or_insert(store::MemberOpenDiagnostic::Cancelled);
                if self.active.is_some() {
                    return Exit::resume(store::os_store::snapshot_read::artifact_retirement_box_close_step(&mut self.active, body, effect));
                }
                if self.snapshot.is_some() {
                    return Ok(store::os_store::snapshot_read::artifact_retirement_admit_owned(&mut self.snapshot, &mut self.active, effect).result?);
                }
                if self.request.is_some() {
                    let step = Exit::resume(semio_framework_value_retirement_owner::retirement_owner_close(&mut self.request, effect))?;
                    return Ok(store::RetainedCloneStep::Progress(step.progress()));
                }
                if self.input.capacity() != 0 {
                    let released_bytes = self.input.capacity();
                    drop(std::mem::take(&mut self.input));
                    self.expected_bytes = None;
                    return Ok(store::RetainedCloneStep::Progress(store::RetainedCloneProgress { copied_items: 1, released_bytes, ..empty }));
                }
                self.expected_bytes = None;
                self.terminal = true;
                Ok(store::RetainedCloneStep::Complete(store::RetainedCloneProgress { copied_items: 1, ..empty }))
            })();
            Exit::settle(effect, result)
        }

        fn terminal_is_empty(&self) -> bool {
            self.terminal && self.request.is_none() && self.snapshot.is_none() && self.active.is_none() && self.input.capacity() == 0 && self.expected_bytes.is_none()
        }

        fn next_copy_byte_demand(&self) -> Result<usize, semio_framework_value::ValueError> {
            Ok(self.close_demands(0)?.copy_bytes)
        }

        fn next_capacity_byte_demand(&self, maximum_copy_bytes: usize) -> Result<usize, semio_framework_value::ValueError> {
            Ok(self.close_demands(maximum_copy_bytes)?.capacity_bytes)
        }

        fn next_release_byte_demand(&self) -> Result<usize, semio_framework_value::ValueError> {
            Ok(self.close_demands(0)?.release_bytes)
        }

        fn next_depth_demand(&self) -> Result<usize, semio_framework_value::ValueError> {
            Ok(self.close_demands(0)?.depth)
        }
    }

    impl<P: ArtifactPack + semio_framework_value::retirement::RetireOwned + Send + 'static> Drop for PackMemberSnapshotOpen<P> {
        fn drop(&mut self) {
            assert!(std::thread::panicking() || store::ErasedSnapshotRetirement::terminal_is_empty(self), "pack member snapshot decoder dropped before exact handoff or bounded retirement");
        }
    }


    /// 🧭️ Stateless member selection of the fixture child: the cold document family opened through its own pack codec, behind the one-item preparation the fixture app publishes with.
    #[derive(Clone, Copy)]
    pub struct TestMemberStoreProducer;

    impl store::os_store::document_store_owners::MemberStoreProducer<TestSnapshot, TestMutation> for TestMemberStoreProducer {
        type SnapshotOpen = PackMemberSnapshotOpen<TestSnapshot>;

        fn member_store_owners_copy_byte_demand(&self) -> Result<usize, semio_framework_value::ValueError> {
            Ok(0)
        }

        fn member_store_owners_birth_demand(&self) -> Result<semio_framework_value::retained_clone::RetainedCloneBirthDemand, semio_framework_value::ValueError> {
            let base = store::os_store::document_store_owners::DocumentStoreOwners::<TestSnapshot, TestMutation>::source_birth_bytes::<semio_framework_value::factory::SharedValueRetirementFactory<TestSnapshot>, semio_framework_value::factory::OwnedValueRetirementFactory<TestSnapshot>, semio_framework_value::factory::OwnedValueRetirementFactory<TestMutation>, store::ArtifactStoreCursorDisposer<TestSnapshot, TestMutation>>()?;
            let preparation = test_member_preparation_birth()?;
            let capacity_bytes = base.checked_add(preparation.capacity_bytes).ok_or_else(|| semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::OwnershipLimit, "member original source tree capacity overflow"))?;
            Ok(semio_framework_value::retained_clone::RetainedCloneBirthDemand { capacity_bytes, depth: preparation.depth.max(1) })
        }

        fn member_store_owners(&self, grant: semio_framework_value::retained_clone::RetainedCloneGrant) -> Result<(store::os_store::document_store_owners::DocumentStoreOwners<TestSnapshot, TestMutation>, semio_framework_value::retained_clone::RetainedCloneProgress), store::os_store::document_store_owners::DocumentStoreOwnersAdmissionError<TestSnapshot, TestMutation>> {
            let preparation = test_member_preparation_birth().expect("fixture member preparation birth quote");
            store::os_store::document_store_owners::DocumentStoreOwners::admit_source_constructor_with_one_item_preparation(grant, preparation, || (
                semio_framework_value::factory::SharedValueRetirementFactory::<TestSnapshot>::default(),
                semio_framework_value::factory::OwnedValueRetirementFactory::<TestSnapshot>::default(),
                semio_framework_value::factory::OwnedValueRetirementFactory::<TestMutation>::default(),
                store::ArtifactStoreCursorDisposer::<TestSnapshot, TestMutation>::new(),
                test_document_preparation_factory(),
            )).map(|(mut owners, progress)| {
                owners.operation_wire = <TestMutation as store::ArtifactPersistedOperation>::install_persisted_receiving(owners.operation_wire);
                (owners, progress)
            })
        }
    }

    fn test_member_preparation_birth() -> Result<semio_framework_value::retained_clone::RetainedCloneBirthDemand, semio_framework_value::ValueError> {
        store::operation_wire_preparation_factory_source_birth_demand::<TestSnapshot, TestMutation>(semio_framework_value::retained_clone::RetainedCloneBirthDemand { capacity_bytes: semio_framework_value::factory_constructor_birth_bytes::<store::ColdMutationApplyFactory<TestSnapshot, TestMutation>>(0), depth: 1 })
    }

    store::space_members! {
    native_producer:&::semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer,
        history_limits:semio_os_kernel::os_store::HistoryReadLimits{file_bytes:67108864,frame_body_bytes:1048576,records:8192,maximum_fields:128,maximum_text_bytes:1048576,maximum_binary_bytes:1048576,maximum_json_bytes:1048576,maximum_json_allocation_bytes:8388608,maximum_json_items:65536,maximum_json_depth:64},
    maximum_history_allocation_bytes:8388608,
    pub enum TestMembers, TestMembersOpen {
            Child("s.test.child", "native", "*", "semio.test/v1") => (TestSnapshot, TestMutation, TestMemberStoreProducer, TestMemberStoreProducer),
        }
    }

    /// 📇️ The APP's half of a composition: declares `child_id` in the parent's one owned-child slot beside every member
    /// it already declares. The runtime admits a member only under the identity its parent's snapshot declares
    /// (`declared_child_reference`), so a law that registers a live member declares it first — exactly as a product
    /// parent's own leaf does before its member is opened.
    #[doc(hidden)]
pub async fn declare_test_child(app: &mut VcsArtifactApp<TestApp, TestMembers>, child_id: &str) {
use semio_framework_artifact_reference::io::text::artifact_reference::{ArtifactReferenceText as _};

        let mut children: Vec<String> = app.stores.test_snapshot().await.slot.iter().map(|child| child.target.to_uri()).collect();
        children.push(ArtifactRef { artifact_id: child_id.into(), dialect: test_child_dialect().await }.to_uri());
        apply_test_mutations(app.stores.test_store_mut().await, vec![TestMutation::SetSlotChildren(SetSlotChildren { children })]).await.expect("the parent declares the member it is about to own");
    }

    /// 🧪️ [`new_bare_test_child`] under the slot owner its parent declares for it, as every product path admits a member.
    #[doc(hidden)]
pub async fn new_owned_bare_test_child(app: &VcsArtifactApp<TestApp, TestMembers>, child_id: &str) -> Result<TestMembers, store::VcsError> {
        let mut child = new_bare_test_child(child_id).await?;
        semio_os_kernel::ReferenceSpaceMember::set_owner(&mut child, Some(store::OwnerRef { parent: ArtifactRef { artifact_id: app.stores.store.envelope().id.clone(), dialect: <TestApp as ArtifactApp>::DIALECT.into() }, slot: "slot".into(), child_id: child_id.into() })).await;
        Ok(child)
    }

    /// 🤝️ [`declare_test_child`], then the RUNTIME's half: a fresh [`new_test_child`] registered as that declared member.
    #[doc(hidden)]
pub async fn register_test_child(app: &mut VcsArtifactApp<TestApp, TestMembers>, child_id: &str) {
        declare_test_child(app, child_id).await;
        let dialect = test_child_dialect().await;
        let mut child = <TestMembers as semio_os_kernel::MemberFactory>::create(child_id, &dialect, &pack::snapshot::ArtifactPack::encode_pack(&TestSnapshot::default()), protocol::ActorId(protocol::LOCAL_ACTOR_ID.into())).await.expect("construct child");
        semio_os_kernel::ReferenceSpaceMember::set_owner(&mut child, Some(store::OwnerRef { parent: ArtifactRef { artifact_id: app.stores.store.envelope().id.clone(), dialect: <TestApp as ArtifactApp>::DIALECT.into() }, slot: "slot".into(), child_id: child_id.into() })).await;
        app.register_child("slot", child_id, test_child_dialect().await, child, &mut semio_plugin_testing_laws::artifact_app_laws::fixture_identity()).await.expect("register the declared child");
    }

    /// 🧪️ A live child `ArtifactStore<TestSnapshot, TestMutation>`, wrapped as `TestMembers` —
    /// the shape `VcsArtifactApp::register_child`/`open_child` expect. Built directly (no
    /// runtime `ChildStoreFactory`/`MemberFactory` registration needed — `TestMembers::open`
    /// dispatches by kind at compile time) — the SAME `TestSnapshot`/`TestMutation` pair
    /// `TestApp` itself uses, so a "child" here is just a second, independently-owned instance
    /// of the identical document shape.
    #[doc(hidden)]
pub async fn new_test_child(id: &str) -> Result<TestMembers, store::VcsError> {
        let mut envelope = store::os_store::document_materialize::create_document_envelope::<TestSnapshot, TestMutation>("semio.test/v1", id, TestSnapshot::default(), None, &::semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer);
        envelope.dialect = Some(test_child_dialect().await);
        let mut child = store::ArtifactStore::new::<::semio_os_kernel::os_store::ArtifactSnapshotPublication>(envelope, protocol::ActorId(protocol::LOCAL_ACTOR_ID.into())).await?;
        store::install_funded_member_store_owners(&mut child,&TestMemberStoreProducer)?;
        Ok(TestMembers::Child(Box::new(child)))
    }

    /// 🫙️ The owner-less twin of {@link new_test_child}, for the laws whose whole subject is a
    /// member that has NOT yet adopted its bounded retirement authority. Every product path mints a
    /// member through `create_member_store`/`open_member_store`, which install the catalog, so this
    /// shape exists only to drive the refusal those laws assert.
    #[doc(hidden)]
pub async fn new_bare_test_child(id: &str) -> Result<TestMembers, store::VcsError> {
        let mut envelope = store::os_store::document_materialize::create_document_envelope::<TestSnapshot, TestMutation>("semio.test/v1", id, TestSnapshot::default(), None, &::semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer);
        envelope.dialect = Some(test_child_dialect().await);
        Ok(TestMembers::Child(Box::new(store::ArtifactStore::new::<::semio_os_kernel::os_store::ArtifactSnapshotPublication>(envelope, protocol::ActorId(protocol::LOCAL_ACTOR_ID.into())).await?)))
    }

    #[doc(hidden)]
pub async fn test_child_dialect() -> ArtifactDialect {
        ArtifactDialect { artifact_kind: "s.test.child".into(), standard: "native".into(), subset: "*".into() }
    }

    #[doc(hidden)]
pub fn close_member_admission_fixture(member: &mut TestMembers) {
        for _ in 0..65_536 {
            let grant = semio_plugin_testing_laws::artifact_app_laws::fixture_mounted_policy().close;
            let demand=member.close_owned_demands(grant.maximum_copy_bytes).expect("actual member close demand");
            assert!(grant.maximum_copy_bytes>=demand.copy_bytes&&grant.maximum_capacity_bytes>=demand.capacity_bytes&&grant.maximum_release_bytes>=demand.release_bytes&&grant.maximum_depth>=demand.depth,"member demand exceeds its original fixture close policy");
            let step = member.close_owned_step_cold(grant).expect("actual member original close");
            assert!(step.progress().fits(grant));
            if matches!(step, semio_framework_value::retained_clone::RetainedCloneStep::Complete(_)) {
                assert!(member.close_owned_terminal_is_empty());
                return;
            }
        }
        panic!("member admission fixture did not close");
    }

    #[doc(hidden)]
pub fn close_member_admission_app<A: ArtifactApp>(app: &mut VcsArtifactApp<A, TestMembers>,cx:&mut semio_framework_job::StepContext<'_>) {
        artifact_app_laws::close_registered_fixture_app(app, semio_plugin_testing_laws::artifact_app_laws::fixture_mounted_policy(),cx).expect("original contract fixture paid terminal close");
    }

    /// 🧪️ One reactor-turn continuation unit, polled exactly the way the guest bridges it: ONCE, with
    /// a no-op waker. A unit that suspends is the `resolve_ready: future was not ready on first poll`
    /// trap that killed the gis actor on its first auto check-in.
    #[doc(hidden)]
pub fn original_publication_turn<P:PluginApp>(app:&mut P,identity:&mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>,caller:&mut semio_framework_job::OriginalJobFixtureCaller,grant:semio_framework_value::retained_clone::RetainedCloneGrant)->Result<(),semio_framework_job::OriginalTurnFailure>{
        caller.turn(grant,|original|{
            let mut task=std::task::Context::from_waker(std::task::Waker::noop());
            let mut unit=std::pin::pin!(PluginApp::advance_typed_operation_publication(app,identity,original));
            match std::future::Future::poll(unit.as_mut(),&mut task){std::task::Poll::Ready(result)=>result.map_err(Into::into),std::task::Poll::Pending=>panic!("a reserved commit unit suspended inside its original turn")}
        })
    }

    /// 🧪️ The child's current `count`, read through the same `ChildContentView` seam an app uses.
    #[doc(hidden)]
pub async fn reads_child_count(app: &VcsArtifactApp<TestApp, TestMembers>) -> i32 {
        let view = ChildContentView::clone(&app.child_composition.child_content_root);
        view.typed_read::<TestSnapshot>("slot", "child-1").expect("child readable through the view").count
    }

    /// 🔀️ The exact effect every app's `interaction_select_effect` builds — a guest asking the host
    /// to replay one framework interaction verb.
    #[doc(hidden)]
pub fn inline_interaction_select(args: DslValue) -> Effect {
        Effect::ReplayShellCommand { action_id: INTERACTION_SELECT_ACTION_ID.into(), args: Some(args) }
    }

    /// 🧵️ Test-only typed task source: the closure is the whole captured state and retires as one leaf.
    #[doc(hidden)]
pub struct TestTaskSource<F>(F);

    impl<F, Fut> semio_plugin_decl_emission::AsyncTaskSource<TestMutation, TestConfigMutation, NoDraftMutation> for TestTaskSource<F>
    where
        F: FnOnce(TaskCtx) -> Fut + Send + 'static,
        Fut: std::future::Future<Output = Result<TaskResolution<TestMutation, TestConfigMutation, NoDraftMutation>, Fault>> + 'static,
    {
        type Future = Fut;
        fn run(self, context: TaskCtx) -> Fut { (self.0)(context) }
    }

    #[doc(hidden)]
pub struct TestTaskDrop<F>(std::mem::ManuallyDrop<Option<F>>);

    impl<F: Send + 'static> semio_framework_value::retirement::RetirementCursor for TestTaskDrop<F> {
 fn next_demand(&self,maximum_body_bytes:usize)->Result<semio_framework_value::RetirementDemand,semio_framework_value::ValueError>{let _=maximum_body_bytes;Ok(semio_framework_value::RetirementDemand{depth:usize::from(self.0.is_some()),..Default::default()})}

        semio_framework_value::native_retirement_reply!();
        fn terminal_is_empty(&self) -> bool { self.0.is_none() }
        fn next_work_byte_demand(&self) -> Result<usize, semio_framework_value::ValueError> { Ok(0) }
        fn next_birth_bytes(&self, _: usize) -> Option<usize> { Some(0) }
        fn next_close_byte_demand(&self) -> Option<usize> { Some(0) }
        fn next_depth_demand(&self) -> Result<usize, semio_framework_value::ValueError> { Ok(1) }
        fn allows_admitted_narrow_work(&self) -> bool { true }
        fn terminal_release_bytes(&self) -> Option<usize> { self.0.is_none().then_some(std::mem::size_of::<Self>()) }
    }

    impl<F: Send + 'static> TestTaskDrop<F> {
        fn close_step(&mut self, _body: usize, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> semio_framework_value::retirement::RetirementStep {
            use semio_framework_value::retirement::RetirementStep;
            if self.0.is_none() { return RetirementStep::Complete(0); }
            if effect.grant().maximum_items == 0 { return RetirementStep::BudgetExhausted; }
            let work = match semio_framework_value::retirement::record_retirement_work(effect, 1) { Ok(work) => work, Err((error, work)) => return RetirementStep::Failure(error.into(), work) };
            drop(self.0.take());
            RetirementStep::Progress(semio_framework_value::RetainedCloneProgress { copied_items: 1, ..Default::default() }, work)
        }
    }

    impl<F: Send + 'static> semio_framework_value::retirement::RetireOwned for TestTaskSource<F> {
        type RetirementCursor = TestTaskDrop<F>;
        fn retirement_seed(self) -> Self::RetirementCursor { TestTaskDrop(std::mem::ManuallyDrop::new(Some(self.0))) }
        fn retirement_birth_bytes(&self) -> Option<usize> { Some(std::mem::size_of::<TestTaskDrop<F>>()) }
        fn controlled_retirement_supported() -> bool { true }
    }

    #[doc(hidden)]
pub fn test_task<F, Fut>(label: &str, run: F) -> AsyncTask<TestMutation, TestConfigMutation, NoDraftMutation>
    where
        F: FnOnce(TaskCtx) -> Fut + Send + 'static,
        Fut: std::future::Future<Output = Result<TaskResolution<TestMutation, TestConfigMutation, NoDraftMutation>, Fault>> + 'static,
    {
        AsyncTask::new(label.to_string(), TestTaskSource(run), semio_plugin_testing_laws::artifact_app_laws::fixture_mounted_policy().preparation).unwrap_or_else(|(error, _, _)| panic!("test task constructor refused: {error}")).0
    }
