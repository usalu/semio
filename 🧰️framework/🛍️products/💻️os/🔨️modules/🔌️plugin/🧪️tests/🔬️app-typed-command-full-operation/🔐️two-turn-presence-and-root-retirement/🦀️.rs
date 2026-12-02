    /// 🔐️ Two-turn presence and root retirement: the two-turn presence preparation, the local root retirement with its factory and the mounted close and registry helpers.

    use semio_plugin_ownership::bounded_ownership::PluginLifecycleStep;
use semio_plugin_decl_app::ArtifactApp;
use semio_plugin_retained_command_operation::typed_operation::MountedTypedCommandFullOperation;
#[derive(semio_framework_value::FactoryPayloadRetirement)]
    struct TwoTurnPublicationPresencePreparationFactory;

    struct TwoTurnPublicationPresencePreparation {
        pub request: Option<store::ArtifactEphemeralOneItemPreparationRequest<PublicationPresence, PublicationPresenceMutation>>,
        pub prepared: Option<store::ArtifactEphemeralOneItemPrepared<PublicationPresence>>,
        pub checkpoint: store::os_store::one_item::ArtifactStoreOneItemCheckpoint,
        pub turn: u8,
        pub closing: bool,
    }

    impl store::ArtifactEphemeralOneItemPreparationFactory<PublicationPresence, PublicationPresenceMutation> for TwoTurnPublicationPresencePreparationFactory {
        fn preflight(&self, _mutation: &PublicationPresenceMutation) -> Result<store::os_store::one_item::ArtifactStoreOneItemFootprint, String> {
            Ok(store::os_store::one_item::ArtifactStoreOneItemFootprint { work_items: 2, retained_bytes: 64 })
        }

        fn begin(
            &self,
            request: store::ArtifactEphemeralOneItemPreparationRequest<PublicationPresence, PublicationPresenceMutation>,
        ) -> Result<Box<dyn store::ArtifactEphemeralOneItemPreparation<PublicationPresence, PublicationPresenceMutation>>, store::ArtifactEphemeralOneItemPreparationRequest<PublicationPresence, PublicationPresenceMutation>> {
            Ok(Box::new(TwoTurnPublicationPresencePreparation { request: Some(request), prepared: None, checkpoint: store::os_store::one_item::ArtifactStoreOneItemCheckpoint::default(), turn: 0, closing: false }))
        }
    }

    impl store::ArtifactEphemeralOneItemPreparation<PublicationPresence, PublicationPresenceMutation> for TwoTurnPublicationPresencePreparation {
        fn advance(&mut self, grant: store::os_store::one_item::ArtifactStoreOneItemGrant, receiving: &mut semio_framework_value::NativeDecodeControl<'_>) -> Result<store::os_store::one_item::ArtifactStoreOneItemPreparationStep, semio_framework_value::ValueError> {
            if self.prepared.is_some() { return Ok(store::os_store::one_item::ArtifactStoreOneItemPreparationStep::Prepared(self.checkpoint, Default::default())); }
            if self.turn == 2 { return Err(semio_framework_value::ValueError::invariant("two-turn publication-presence root was already transferred")); }
            if !grant.permits_one() {
                return Ok(store::os_store::one_item::ArtifactStoreOneItemPreparationStep::Blocked);
            }
            if self.turn == 0 {
                self.turn = 1;
                self.checkpoint = store::os_store::one_item::ArtifactStoreOneItemCheckpoint { cursor: 1, completed_items: 1, completed_bytes: 1, digest: [1; 32] };
                return Ok(store::os_store::one_item::ArtifactStoreOneItemPreparationStep::Progress(self.checkpoint, semio_framework_value::RetainedCloneProgress { copied_items: 1, ..Default::default() }));
            }
            if self.prepared.is_none() {
                let capacity = semio_framework_value::retirement::arc_custody::shared_allocation_bytes::<PublicationPresence>();
                if grant.maximum_copy_bytes < std::mem::size_of::<u64>() || grant.maximum_capacity_bytes < capacity {
                    return Ok(store::os_store::one_item::ArtifactStoreOneItemPreparationStep::Blocked);
                }
                let request = self.request.as_ref().ok_or_else(|| semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "two-turn publication-presence preparation lost its owner bundle"))?;
                let PublicationPresenceMutation::ChangePublicationPresence(change) = &request.mutation;
                let revision = change.revision;
                receiving.charge(capacity)?;
                self.prepared = Some(store::ArtifactEphemeralOneItemPrepared { next_root: std::sync::Arc::new(PublicationPresence { revision }) });
                drop(self.request.take());
                self.turn = 2;
                self.checkpoint = store::os_store::one_item::ArtifactStoreOneItemCheckpoint { cursor: 2, completed_items: 2, completed_bytes: 2, digest: [2; 32] };
            }
            Ok(store::os_store::one_item::ArtifactStoreOneItemPreparationStep::Prepared(self.checkpoint, semio_framework_value::RetainedCloneProgress { copied_items: 1, copied_bytes: std::mem::size_of::<u64>(), retained_capacity_bytes: semio_framework_value::retirement::arc_custody::shared_allocation_bytes::<PublicationPresence>(), ..Default::default() }))
        }

        fn checkpoint(&self) -> store::os_store::one_item::ArtifactStoreOneItemCheckpoint {
            self.checkpoint
        }

        fn prepared(&self) -> Option<&store::ArtifactEphemeralOneItemPrepared<PublicationPresence>> {
            self.prepared.as_ref()
        }

        fn take_prepared(&mut self) -> Option<store::ArtifactEphemeralOneItemPrepared<PublicationPresence>> {
            self.prepared.take()
        }

        fn cancel(&mut self) {}

        fn begin_close(&mut self) {
            self.closing = true;
        }

        fn close_step(&mut self, _body: usize, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> semio_framework_value::OriginalRetirementPoll {
            use semio_framework_value::retained_clone::{RetainedCloneProgress, RetainedCloneStep};
            if !self.closing || effect.grant().maximum_items == 0 {
                return semio_framework_value::RetainedWorkPoll::Complete(semio_framework_value::RetainedWorkOutcome { result: Ok(RetainedCloneStep::Progress(RetainedCloneProgress::default())), work: effect.performed_work() });
            }
            let result = if self.prepared.take().is_some() || self.request.take().is_some() {
                semio_framework_value::retirement::record_retirement_work(effect, 1).map(|_| RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, ..Default::default() })).map_err(|(error, _)| error.into())
            } else {
                Ok(RetainedCloneStep::Complete(RetainedCloneProgress::default()))
            };
            semio_framework_value::RetainedWorkPoll::Complete(semio_framework_value::RetainedWorkOutcome { result, work: effect.performed_work() })
        }

        fn next_close_copy_byte_demand(&self) -> Result<usize, semio_framework_value::ValueError> {
            Ok(0)
        }

        fn next_close_capacity_byte_demand(&self, _: usize) -> Result<usize, semio_framework_value::ValueError> {
            Ok(0)
        }

        fn next_close_release_byte_demand(&self) -> Result<usize, semio_framework_value::ValueError> {
            Ok(0)
        }

        fn next_close_depth_demand(&self) -> Result<usize, semio_framework_value::ValueError> {
            Ok(usize::from(!self.terminal_is_empty()))
        }

        fn terminal_is_empty(&self) -> bool {
            self.closing && self.request.is_none() && self.prepared.is_none()
        }
    }

    fn close_mounted<A: ArtifactApp>(mounted: &mut MountedTypedCommandFullOperation<A>, issuer: &ToolCancellationHandle, context: &str, original_grant:RetainedCloneGrant, cx: &mut semio_framework_job::StepContext<'_>) {
        for _ in 0..100_000 {
            if mounted.terminal_is_empty() {
                return;
            }
            let quoted = original_grant;
            assert!(quoted.maximum_items>0 && quoted.maximum_depth>0, "{context}");
            if mounted.lease_retirement_ready() {
                let demand = mounted.lease_retirement_demands(issuer, quoted.maximum_copy_bytes).unwrap();
                let step = cx.with_retained_loan(quoted, |same| {
                    semio_framework_job::close_original_effect_step(same, demand, |effect| {
                        semio_framework_value::RetainedWorkPoll::Complete(mounted.lease_retirement_step(issuer, effect))
                    })
                }).expect("the canonical issuer retires its cancellation lease");
                assert!(step.progress().fits(quoted), "{context}: {:?} exceeds {quoted:?}", step.progress());
                continue;
            }
            match cx.with_retained_loan(quoted, |same| mounted.retirement_step(same).map_err(Into::into)).unwrap() {
                PluginLifecycleStep::Progress(progress) => assert!(progress.fits(quoted), "{context}: {progress:?} exceeds {quoted:?}"),
                PluginLifecycleStep::Complete(progress) => {
                    assert!(progress.fits(quoted), "{context}: {progress:?} exceeds {quoted:?}");
                    return;
                }
                PluginLifecycleStep::AwaitingInput { reason } => panic!("{context} awaited input: {reason}"),
                PluginLifecycleStep::Blocked { reason } => panic!("{context} blocked: {reason}"),
            }
        }
    }

    fn close_app<A: ArtifactApp>(app: &mut VcsArtifactApp<A>, context: &str, cx: &mut semio_framework_job::StepContext<'_>) {
        for _ in 0..100_000 {
            if app.close_terminal_is_empty() {
                return;
            }
            let quoted = app.mounted_policy.close;
            assert!(quoted.maximum_items>0 && quoted.maximum_depth>0, "{context}");
            match app.close_step(cx, quoted).unwrap() {
                PluginLifecycleStep::Progress(progress) => assert!(progress.fits(quoted), "{context}: {progress:?} exceeds {quoted:?}"),
                PluginLifecycleStep::Complete(progress) => {
                    assert!(progress.fits(quoted), "{context}: {progress:?} exceeds {quoted:?}");
                    return;
                }
                PluginLifecycleStep::AwaitingInput { reason } => panic!("{context} awaited input: {reason}"),
                PluginLifecycleStep::Blocked { reason } => panic!("{context} blocked: {reason}"),
            }
        }
    }

    fn advance_registry(registry: &mut ToolLatestWinsRegistry, context: &str, scope: &mut artifact_app_laws::OriginalFixtureScope) -> bool {
        let base = RetainedCloneGrant { maximum_items:1, maximum_copy_bytes:4096, maximum_capacity_bytes:4096, maximum_release_bytes:4096, maximum_depth:semio_framework_value_ordered::ordered::MAX_AVL_HEIGHT * 5 + 16 };
        let demand = registry.advance_demands().unwrap();
        let oversized = demand.release_bytes > base.maximum_release_bytes;
        if oversized {
            assert!(demand.release_bytes <= artifact_app_laws::fixture_mounted_policy().close.maximum_release_bytes, "production close policy cannot fund {demand:?}");
            let before = (registry.terminal_is_empty(), registry.can_begin(), registry.active_operation, registry.outcome, registry.retirement.as_ref().map(|owner| owner.allocated_bytes()));
            let refused = semio_plugin_ownership::bounded_ownership::plugin_effect_close(scope.cx(), base, |effect| registry.advance(effect).map_err(semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure::from)).unwrap();
            assert_eq!(refused.progress(), RetainedCloneProgress::default(), "an underfunded backing release must yield");
            assert_eq!(registry.advance_demands().unwrap(), demand);
            assert_eq!((registry.terminal_is_empty(), registry.can_begin(), registry.active_operation, registry.outcome, registry.retirement.as_ref().map(|owner| owner.allocated_bytes())), before);
        }
        let quoted = RetainedCloneGrant { maximum_release_bytes: base.maximum_release_bytes.max(demand.release_bytes), ..base };
        assert!(quoted.maximum_items>0 && quoted.maximum_depth>0, "{context}");
        let step = semio_plugin_ownership::bounded_ownership::plugin_effect_close(scope.cx(), quoted, |effect| registry.advance(effect).map_err(semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure::from)).unwrap();
        let (semio_framework_value::retained_clone::RetainedCloneStep::Progress(progress) | semio_framework_value::retained_clone::RetainedCloneStep::Complete(progress)) = step;
        assert!(progress.fits(quoted) && progress.copied_bytes<=TYPED_OPERATION_RESULT_PAGE_BYTES, "{context}: progress {progress:?}, grant {quoted:?}, page bytes {TYPED_OPERATION_RESULT_PAGE_BYTES}");
        oversized
    }
