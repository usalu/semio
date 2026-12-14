// 🔬️ Support module 1 of the split test module `🔬️plugin-runtime-plugin-builder-contract`: the fixtures that more than one piece uses, as real definitions the pieces import.
use semio_plugin_reactor_app::InstanceBirth;
use semio_plugin_operation::original_catalog_constructor::ArtifactStoreConstructorPhase;
use semio_plugin_decl_app::tool_contract::{ArtifactToolPublicContract, ToolOwnerWitness};
use semio_framework_tool_run::ToolRunTraceCursor;
use semio_plugin_job::{EmitWire, TransactionProposalDraft, TypedOperationCompletion, TypedOperationResultPage, TypedOperationResultToken, TypedOperationUiProgress};
use semio_plugin_job::reserved_jobs::FrameworkReservedCommitProgress;
use semio_plugin_composition_publication::ComposedGestureResult;
use semio_plugin_decl_media::{ArtifactMediaExportHandle, ArtifactMediaExportPoll};
use semio_plugin_document_media::lifted_app::MediaArtifact;
use semio_plugin_ownership::bounded_ownership::plugin_demand_grant;
use semio_plugin_operation::original_catalog_constructor::ArtifactStoreConstructorKind;
use semio_plugin_store_lifecycle::store_lifecycle::bounded_document_store_initialization_job;
use semio_plugin_mounted_owner::MountedOwnerPhaseV1;
use semio_plugin_ownership::sdk_fault::PluginAssemblyError;
use semio_plugin_decl_app::MediaArtifactError;
use semio_plugin_decl_app::EphemeralSnapshot;
use semio_plugin_store_lifecycle::store_lifecycle::ArtifactOwnedDisposer;
use semio_plugin_ownership::bounded_ownership::PluginLifecycleStep;
use semio_plugin_mounted_owner::MountedOwnerTurnV1;
use semio_plugin_store_lifecycle::store_lifecycle::bounded_document_store_disposer;
use semio_plugin_decl_app::MediaConsumption;
use semio_plugin_decl_app::TransactionPrepareOutcome;
use semio_ui_layout::layout::WindowEngagement;
use semio_plugin_window_config::WindowConfigPack;
use semio_plugin_peer::PresenceRosterAdmission;
use semio_plugin_store_lifecycle::store_lifecycle::bounded_config_store_disposer;
use semio_plugin_reactor_app::__semio_dispatch_PluginApp;
use semio_framework_value::DslValue;
use semio_framework_value_derive::{FromValue, ToValue};
use semio_ui_locale::Locale;
use semio_ui_locale::LocalizedLabel;
use semio_ui_locale::Terminology;
use semio_plugin_decl_emission::{ActionMeta, AsyncTask, ChildEmit, Emit, TaskCtx, TaskResolution};
use semio_plugin_app_builder::App;
use semio_plugin_decl_app::ArtifactApp;
use semio_plugin_reactor_app::{OriginalMediaImport, PluginApp};
use semio_plugin_window_kits::AppActionRegistry;
use semio_plugin_decl_media::ArtifactOutputChunks;
use semio_plugin_decl_views::{ArtifactView, ConfigView, DraftView, InteractionHoverState, InteractionView, NoDraft, NoDraftMutation, NoPresence, NoPresenceMutation};
use semio_plugin_decl_views::history_view::HistoryView;
use semio_plugin_window_kits::Menu;
use semio_plugin_instance_app::VcsArtifactApp;
use semio_plugin_abi::{ArtifactDeserializer, ArtifactSerializer};
use semio_framework_artifact_reference::{Dialect, StandardId, SubsetId};
use semio_plugin_testing_fixtures_publication::publication_fixture::presence::mutations::change_publication_presence::ChangePublicationPresence;
use semio_plugin_testing_fixtures_publication::publication_fixture::transient::mutations::change_publication_transient::ChangePublicationTransient;
use semio_plugin_testing_fixtures_publication::publication_fixture::presence::PublicationPresence;
use semio_plugin_testing_fixtures_publication::publication_fixture::presence::mutations::PublicationPresenceMutation;
use semio_plugin_testing_fixtures_publication::publication_fixture::transient::PublicationTransient;
use semio_plugin_testing_fixtures_publication::publication_fixture::transient::mutations::PublicationTransientMutation;
use semio_framework_diagnostic::FaultFrom;
use semio_framework::IconName;
use semio_framework::ViewModel;
use semio_framework::{MediaClass, MediaType};
use semio_os_kernel::Mutation;
use semio_framework::Fault;
use semio_framework::kernel::{AppEvent, ClipboardError, ClipboardFragment, Effect, PasteAnchor, PastePlacement, UiDirtyScope};
use semio_framework::{ActionArgDef, ActionKind, CommandDefinition, InteractionVerb, MediaForm};
use semio_framework_job::InteractiveJob as _;
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::collections::BTreeMap;
use semio_framework_artifact_reference::ArtifactRef;
use pack::snapshot::ArtifactPack;
use semio_os_kernel::os_store::backbone::Backbone;
use semio_os_kernel::{MemberFactory, SpaceMember};
use semio_ui_layout::layout::FRAMEWORK_HISTORY_BODY_KEY;
use semio_ui_layout::layout::{ContextMenuItemSpec, ContextMenuRequest};
use semio_plugin_testing_fixtures::test_app_mutation_fixture::document::TestSnapshot;
use semio_plugin_testing_fixtures::test_app_mutation_fixture::document::mutations::set_slot_children::SetSlotChildren;
use semio_plugin_testing_fixtures::test_app_mutation_fixture::document::mutations::set_count::SetCount;
use semio_plugin_testing_fixtures::test_app_mutation_fixture::document::mutations::set_label::SetLabel;
use semio_plugin_testing_fixtures::test_app_mutation_fixture::document::mutations::TestMutation;
use semio_plugin_testing_fixtures::test_app_mutation_fixture::config::mutations::change_test_config_selection::ChangeTestConfigSelection;
use semio_plugin_testing_fixtures::test_app_mutation_fixture::config::TestConfig;
use semio_plugin_testing_fixtures::test_app_mutation_fixture::config::mutations::TestConfigMutation;
use semio_plugin_app_builder::AppBuilder;
use semio_framework::{AppDefinition, *};
use semio_plugin_decl_views::{AppOperationContext, NoTransient, NoTransientMutation, PresenceView};
use semio_plugin_abi::{ArtifactAnalysis, ArtifactAnalyzer, ArtifactBuilder, ArtifactChildren, ArtifactComposer, ArtifactComposition, ArtifactDecomposer, DerivedArtifactSpec};
use semio_plugin_decl_app::tool_contract::{ArtifactBoundedFirstStepProof, ArtifactOwnedToolJobContext, ArtifactOwnedToolJobFactory, ArtifactOwnedToolJobRequest, ArtifactReservedJob, ArtifactReservedToolInput, ArtifactReservedToolJob, ArtifactReservedToolJobRequest, ArtifactToolCompletion, ArtifactToolCompletionRejection, ArtifactToolFactoryRegistry, ArtifactToolPublicationContract, ArtifactToolPublicationLane, ArtifactToolRawInput, ReservedJobOutcomes};
use semio_framework_artifact_reference::ArtifactDialect;
use semio_plugin_decl_surface::{ArtifactEditor, ArtifactViewer, Editor};
use semio_plugin_decl_tool_contract::{ArtifactInstanceOperationOwner, ArtifactInstanceOperationOwnerHandle};
use semio_plugin_decl_app::{ArtifactOwnedContextHandle, NaturalFileDecodeCursor, app_emission, media_type, tool_contract};
use store::ArtifactStoreInitializationAuthority;
use semio_plugin_decl_emission::{AsyncTaskRun, AsyncTaskSource, HostEvent, ToolCommandCatalog, child_emit_preparation};
use semio_plugin_decl_views::child_view::{ChildContentRetainers, ChildContentView};
use semio_plugin_decl_emission::child_emit_preparation::{ChildEmitPreparation, ChildEmitPreparationStep};
use semio_ui_runtime::{ComponentTree, TreeNode};
use semio_plugin_decl_app::app_emission::EphemeralEmit;
use std::collections::HashMap;
use protocol::LOCAL_ACTOR_ID;
use semio_plugin_window_kits::{LabelAxes, WindowKit, context_menu};
use semio_plugin_instance_ladders::ladders_plugin_app_impl::MAINTENANCE_STAGES;
use semio_plugin_plugin_program::{Plugin, plugin_runtime};
use semio_plugin_builder::{PluginBuilder, Ready};
use semio_plugin_peer::PresenceRosterOutcome;
use semio_framework_value::retained_clone::{RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep};
use semio_framework_value::{RetirementDemand, ValueError};
use semio_os_kernel::io::{SubsetValidator, resolve};
use semio_plugin_decl_views::tool_run_contract::ToolRunRetargetableJob;
use semio_plugin_window_transient::window_transient::{TransientView, WindowTransientOwner};
use semio_plugin_interaction::UiAssemblyResult;
use serde_json::Value;
use semio_plugin_window_config::{WindowConfigOwner, WindowConfigReplaceMutation, WindowConfigSnapshot};
use semio_ui_layout::layout::WindowMeasure;
use semio_plugin_testing_laws::artifact_app_laws;
use semio_plugin_transient_publication::transient_publication::{bounded_transient_preparation_factory, bounded_transient_root_retirement_factory, transient_store_disposer};
use semio_plugin_window_transient::{built_text_to_component_tree, window_transient};
use semio_plugin_instance_docs::docs_maintenance_ladder::item;
use semio_os_kernel as protocol;
use semio_os_kernel as store;
use semio_plugin_tool_run as tool_run;
use crate::app_testing::artifact_app_laws::settle_framework_reserved_admission;
use semio_ui_contract::*;
use semio_framework::kernel::*;

pub use semio_plugin_tests_05_5::plugin_runtime_plugin_builder_contract_support_1::*;
pub use semio_plugin_tests_05_5::plugin_runtime_plugin_builder_contract_support_1::{TestApp, prepare_original_fixture_child};

    #[doc(hidden)]
pub fn meta() -> ActionMeta {
        ActionMeta { expected_document_revision:None, actor: "local".into(), instance_id: 1, view_state: None }
    }

    
    /// 🪪️ Every verb `TestApp::command_id` can answer, declared under the kind its reducer actually
    /// emits — `View` for the config/scope-only verbs, `Shell` for the host-effect one, `Mutation`
    /// for the document ones. `admit_command_wire_with_proof` looks a verb up here before every
    /// typed dispatch, so a verb missing from this roster is `interactive-job.unknown-key` and a
    /// verb declared non-`Migrated` is `interactive-job.not-ui-safe`.
    /// 🪪️ Every verb `TestApp::command_id` can answer, declared under the kind its reducer actually
    /// emits — `View` for the config/scope-only verbs, `Shell` for the host-effect one, `Mutation`
    /// for the document ones. `admit_command_wire_with_proof` looks a verb up here before every
    /// typed dispatch, so a verb missing from this roster is `interactive-job.unknown-key` and a
    /// verb declared non-`Migrated` is `interactive-job.not-ui-safe`.
    ///
    /// 🧵️ Synchronous on purpose: `AppBuilder`'s chain moves the whole builder through every
    /// `.await`, and an unoptimized build gives each await in ONE generator its own non-overlapping
    /// slot — twelve more of them overflowed the 2 MiB bounded thread stack that
    /// `one_framework_reserved_route_fits_a_bounded_thread_stack` pins. One `resolve_ready` per
    /// statement drops each temporary at its own semicolon instead.
    #[doc(hidden)]
pub fn declare_test_app_verbs(builder: semio_plugin_app_builder::AppBuilder) -> semio_plugin_app_builder::AppBuilder {
        let builder = ::semio_framework_async::poll::resolve_ready(builder.mutation("increment", LocalizedLabel::data("Increment")));
        let builder = ::semio_framework_async::poll::resolve_ready(builder.mutation("setLabel", LocalizedLabel::data("Set Label")));
        let builder = ::semio_framework_async::poll::resolve_ready(builder.mutation("streamLabel", LocalizedLabel::data("Stream Label")));
        let builder = ::semio_framework_async::poll::resolve_ready(builder.mutation("compositeEdit", LocalizedLabel::data("Composite Edit")));
        let builder = ::semio_framework_async::poll::resolve_ready(builder.mutation("probeChild", LocalizedLabel::data("Probe Child")));
        let builder = ::semio_framework_async::poll::resolve_ready(builder.mutation("spawnCountTask", LocalizedLabel::data("Spawn Count Task")));
        let builder = ::semio_framework_async::poll::resolve_ready(builder.mutation("applyCountFromTask", LocalizedLabel::data("Apply Count From Task")));
        let builder = ::semio_framework_async::poll::resolve_ready(builder.view_action("select", LocalizedLabel::data("Select")));
        let builder = ::semio_framework_async::poll::resolve_ready(builder.view_action("viewNoScope", LocalizedLabel::data("View No Scope")));
        let builder = ::semio_framework_async::poll::resolve_ready(builder.view_action("viewPartialScope", LocalizedLabel::data("View Partial Scope")));
        let builder = ::semio_framework_async::poll::resolve_ready(builder.shell_action("navigate", LocalizedLabel::data("Navigate")));
        builder
    }

    
/// 🧰️ The `Migrated` twin of [`contract_registry`]. `contract_registry` itself must stay
    /// `BatchOnlyPendingRewrite`: it is the only reason the three fail-closed laws
    /// (`unproved_command_fails_before_an_overrun_reducer_can_start`,
    /// `activated_tool_factory_keys_are_an_exact_bijection_with_migrated_declarations`,
    /// `ui_dispatch_backstop_rejects_every_non_migrated_action_and_command`) can observe a refusal at
    /// all. Every behavioural law dispatches against THIS one instead.
    #[doc(hidden)]
pub async fn migrated_contract_registry() -> AppActionRegistry {
        let builder = App::builder(test_app_surface_id().await, LocalizedLabel::data("Synthetic"))
            .await
            .document(["state"])
            .mode("edit", LocalizedLabel::data("Edit"), "pencil")
            .await
            .window_kind("main", LocalizedLabel::data("Main"), "synthetic.main", SurfaceKind::Canvas2d, IconName::AppWindow)
            .await
            .mutation("setLabelRequired", LocalizedLabel::data("Set Label"))
            .await
            .action_args("setLabelRequired", vec![ActionArgDef::text("value", LocalizedLabel::data("Value")).required()])
            .await
            .mutation("noopMutation", LocalizedLabel::data("Noop Mutation"))
            .await
            .mutation("targetWindow", LocalizedLabel::data("Target Window"))
            .await
            .view_action("badView", LocalizedLabel::data("Bad View"))
            .await
            .utility_simple("brush", LocalizedLabel::data("Brush"), IconName::Paintbrush)
            .await
            .app_command("incrementViaCommand", LocalizedLabel::data("Increment"), "counter", ActionKind::Mutation)
            .await
            .app_command("watchdogOverrun", LocalizedLabel::data("Watchdog Overrun"), "counter", ActionKind::Mutation)
            .await
            .app_command("setLabelViaCommand", LocalizedLabel::data("Set Label"), "counter", ActionKind::Mutation)
            .await
            .mode_command("edit", CommandDefinition::bounded_catalog("mode.increment", LocalizedLabel::data("Mode Increment"), "counter", ActionKind::Mutation))
            .await;
        let app = App::from_builder(declare_test_app_verbs(builder).interactive_jobs(InteractiveJobClassification::Migrated).await).await;
        AppActionRegistry::from_definition(&app.definition)
    }

    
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


    /// 🤝️ [`declare_test_child`], then the RUNTIME's half: a fresh [`new_test_child`] registered as that declared member.
    #[doc(hidden)]
pub async fn register_test_child(app: &mut VcsArtifactApp<TestApp, TestMembers>, child_id: &str) {
        declare_test_child(app, child_id).await;
        let dialect = test_child_dialect().await;
        let mut child = <TestMembers as semio_os_kernel::MemberFactory>::create(child_id, &dialect, &pack::snapshot::ArtifactPack::encode_pack(&TestSnapshot::default()), protocol::ActorId(protocol::LOCAL_ACTOR_ID.into())).await.expect("construct child");
        semio_os_kernel::ReferenceSpaceMember::set_owner(&mut child, Some(store::OwnerRef { parent: ArtifactRef { artifact_id: app.stores.store.envelope().id.clone(), dialect: <TestApp as ArtifactApp>::DIALECT.into() }, slot: "slot".into(), child_id: child_id.into() })).await;
        app.register_child("slot", child_id, test_child_dialect().await, child, &mut semio_plugin_testing_laws::artifact_app_laws::fixture_identity()).await.expect("register the declared child");
    }

    
    #[doc(hidden)]
pub async fn test_child_dialect() -> ArtifactDialect {
        ArtifactDialect { artifact_kind: "s.test.child".into(), standard: "native".into(), subset: "*".into() }
    }

    
    /// 🪜️ The policy a contract app is mounted under: the requested one raised, axis by axis, to the interactive component floor that every driver here dispatches and settles under. A mounted app granted fewer items than one tool-job construction quotes can never build its producer, so the requested grant may only widen.
    #[doc(hidden)]
pub fn contract_mounted_policy(requested: semio_plugin_mounted_owner::MountedOwnerPolicyV1) -> semio_plugin_mounted_owner::MountedOwnerPolicyV1 {
        let floor = semio_plugin_testing_laws::artifact_app_laws::fixture_mounted_policy();
        let raise = |requested: RetainedCloneGrant, floor: RetainedCloneGrant| RetainedCloneGrant { maximum_items: requested.maximum_items.max(floor.maximum_items), maximum_copy_bytes: requested.maximum_copy_bytes.max(floor.maximum_copy_bytes), maximum_capacity_bytes: requested.maximum_capacity_bytes.max(floor.maximum_capacity_bytes), maximum_release_bytes: requested.maximum_release_bytes.max(floor.maximum_release_bytes), maximum_depth: requested.maximum_depth.max(floor.maximum_depth) };
        semio_plugin_mounted_owner::MountedOwnerPolicyV1 { preparation: raise(requested.preparation, floor.preparation), maintenance: raise(requested.maintenance, floor.maintenance), close: raise(requested.close, floor.close) }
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

    