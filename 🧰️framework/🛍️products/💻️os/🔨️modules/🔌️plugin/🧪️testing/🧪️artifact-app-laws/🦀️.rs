//! 🧪️ The generic test-harness helpers for `ArtifactApp` implementors, with the shared imports of the former inline module. See [`super`].

//! 🧰️ Generic test-harness helpers for `ArtifactApp` implementors. Factors out the ~24x duplicated
//! `meta()`/`new_app()`/`new_app_with_registry()`/`paired_apps()` boilerplate plus the repeated
//! undo-redo / two-instance-convergence / ingest-idempotency test *bodies* (parameterized by closures
//! for the app-specific action names/snapshot shape, so only the control flow is shared). Not
//! Enabled only by this crate's tests or the explicit `artifact-app-testing` feature; see
//! `terminology_tests`/`panel_kit_tests` above for the sibling pattern of testing SDK primitives
//! themselves inline.

use semio_plugin_job::reserved_jobs::register_framework_reserved_factories;
use semio_plugin_decl_emission::ActionMeta;
use semio_plugin_app_builder::App;
use semio_plugin_window_kits::AppActionRegistry;
use semio_plugin_decl_app::ArtifactApp;
use semio_plugin_decl_app::tool_contract::{ArtifactToolFactoryRegistry, TypedOperationResultLane};
use semio_plugin_reactor_app::PluginApp;
use semio_plugin_instance_app::VcsArtifactApp;
use semio_plugin_job::{TypedOperationResultPage, TypedOperationResultToken};
use semio_plugin_ownership::bounded_ownership::{original_lifecycle_source_effect_step, PluginLifecycleFailure, PluginLifecycleStep};
use semio_framework_value::retained_clone::{RetainedCloneGrant, RetainedCloneProgress};
use store::os_store::backbone::{Backbone, BackboneMessage, MemoryBackbone};
pub use super::{FixtureUiArena, OriginalFixtureCaller, OriginalFixtureScope, OriginalWorkFixture, receive_persistent_fixture, receive_view_fixture, typing_run, TypingRun};
    use semio_framework_value::ErasedSnapshotRetirement;

    /// 🧮️ Refuses a test binary whose allocator is not the heap witness: every heap-equality assertion of these laws would otherwise read `(0, 0)` and fail any non-zero retained page.  Linking the testing caller installs it.
    pub fn assert_heap_witness_installed(){
        let(_,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||std::hint::black_box(Box::new([0u8;64])));
        assert!(heap.requested_bytes>=64,"fixture heap witness missing: link semio-plugin-testing-caller into this test binary");
    }

    /// ⛽️ The computational work one cold fixture effect may spend: the stock of its finite authoring wallet.
    pub const FIXTURE_EFFECT_WORK:u64=1<<16;

    /// 🪙️ Runs one effect-shaped step of a fixture without a job turn inside a finite wallet of exactly its grant; `None` means the work quote was not admitted and nothing ran.
    pub fn run_fixture_effect<R>(grant:RetainedCloneGrant,operation:impl FnOnce(&mut semio_framework_value::RetainedAllocationEffect<'_>)->R)->Option<R>{
        semio_framework_value::AuthoringWallet::new(grant,u128::from(FIXTURE_EFFECT_WORK)).run(grant,FIXTURE_EFFECT_WORK,operation).expect("fixture wallet admits its finite step stock").map(|authored|authored.output)
    }

    /// 🪙️ Presents one result page under the fixture's original caller and checks the physical receipt.
    pub fn take_fixture_result_turn<P: PluginApp>(
        app: &mut P, receiver: u32, grant: RetainedCloneGrant, cx: &mut semio_framework_job::StepContext<'_>,
    ) -> Result<(Option<TypedOperationResultPage>, RetainedCloneProgress), PluginLifecycleFailure> {
        let demand = app.typed_operation_result_page_demands(receiver)?;
        if demand == Default::default() {
            return Ok((None, Default::default()));
        }
        let mut output = None;
        let step = original_lifecycle_source_effect_step(cx, grant, demand, |_, effect| {
            let (result, heap) = semio_framework_trace::observe_heap_allocations_on_this_thread(|| {
                app.take_typed_operation_result_page(receiver, effect)
            });
            let (page, progress) = result?;
            assert_eq!((heap.requested_bytes, heap.released_bytes), (progress.retained_capacity_bytes, progress.released_bytes));
            output = page;
            let complete = output.is_some();
            Ok((if complete { PluginLifecycleStep::Complete(progress) } else { PluginLifecycleStep::Progress(progress) }, complete))
        })?;
        Ok((output, step.progress().unwrap_or_default()))
    }

    /// 📃️ Observes each production page presentation with the exact original fixture grant.
    pub fn take_fixture_result_page<P: PluginApp>(
        app: &mut P, receiver: u32, grant: RetainedCloneGrant, cx: &mut semio_framework_job::StepContext<'_>,
    ) -> Result<Option<TypedOperationResultPage>, PluginLifecycleFailure> {
        assert_heap_witness_installed();
        for _ in 0..OriginalFixtureCaller::maximum_turns() {
            let (page, progress) = take_fixture_result_turn(app, receiver, grant, cx)?;
            if page.is_some() || progress == Default::default() {
                return Ok(page);
            }
        }
        Err(semio_framework_value::ValueError::invariant("fixture page presentation exceeded its original caller bound").into())
    }

    /// ♻️ Returns a projected page's token only after its original caller closes the exact physical alias.
    pub fn close_fixture_result_page(
        page: &mut TypedOperationResultPage, grant: RetainedCloneGrant, cx: &mut semio_framework_job::StepContext<'_>,
    ) -> Result<TypedOperationResultToken, PluginLifecycleFailure> {
        for _ in 0..OriginalFixtureCaller::maximum_turns() {
            if page.terminal_is_empty() {
                return Ok(page.token);
            }
            let demand = page.next_close_demand(grant.maximum_copy_bytes)?;
            let step = original_lifecycle_source_effect_step(cx, grant, demand, |_, effect| {
                let (step, heap) = semio_framework_trace::observe_heap_allocations_on_this_thread(|| page.close_step(effect));
                let progress = step?.progress();
                assert_eq!((heap.requested_bytes, heap.released_bytes), (progress.retained_capacity_bytes, progress.released_bytes));
                let complete = page.terminal_is_empty();
                Ok((if complete { PluginLifecycleStep::Complete(progress) } else { PluginLifecycleStep::Progress(progress) }, complete))
            })?;
            assert_ne!(step.progress().unwrap_or_default(), Default::default(), "original fixture close grant must fund its unchanged page authority");
        }
        Err(semio_framework_value::ValueError::invariant("fixture page closure exceeded its original caller bound").into())
    }

    /// 🧳️ Retires caller-owned fixture custody without losing its pending cursor on refusal or pause.
    pub fn retire_fixture_owned<T:semio_framework_value::retirement::RetireOwned+'static>(pending:&mut Option<T>,active:&mut Option<Box<dyn semio_framework_value::ErasedSnapshotRetirement>>,grant:RetainedCloneGrant,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
        for _ in 0..OriginalFixtureCaller::maximum_turns(){
            if pending.is_none()&&active.is_none(){return Ok(true)}
            let demand=if let Some(owner)=active.as_ref(){store::os_store::snapshot_read::artifact_retirement_box_demands(owner,grant.maximum_copy_bytes)}else{store::os_store::snapshot_read::artifact_retirement_owned_birth_demands(pending)}?;
            let (result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||cx.with_retained_loan(grant,|same|semio_plugin_job::original_steps::retired(same,demand,|effect|{
                if active.is_some(){semio_plugin_ownership::bounded_ownership::plugin_settle_value(store::os_store::snapshot_read::artifact_retirement_box_close_step(active,grant.maximum_copy_bytes,effect))}else{store::os_store::snapshot_read::artifact_retirement_admit_owned(pending,active,effect).result}
            })));
            let progress=match &result{Ok(step)=>step.progress(),Err(failure)=>failure.effects};
            assert!(progress.fits(grant));
            assert_eq!((heap.requested_bytes,heap.released_bytes),(progress.retained_capacity_bytes,progress.released_bytes));
            result?;
            if progress==Default::default(){return Ok(pending.is_none()&&active.is_none())}
        }
        Ok(pending.is_none()&&active.is_none())
    }

    /// 📨️ Presents a real mounted page under its caller, returning when the current turn cannot advance.
    pub fn present_fixture_mounted_page<A: semio_plugin_decl_app::ArtifactApp>(mounted:&mut semio_plugin_retained_command_operation::typed_operation::MountedTypedCommandFullOperation<A>,grant:semio_framework_value::RetainedCloneGrant,cx:&mut semio_framework_job::StepContext<'_>)->Result<Option<semio_plugin_job::TypedOperationResultPage>,semio_framework_job::OriginalTurnFailure>{
        use semio_plugin_ownership::bounded_ownership::PluginLifecycleStep;
        for _ in 0..OriginalFixtureCaller::maximum_turns(){
            let mut output=None;
            let demand=mounted.result_page_presentation_demands()?;
            let (result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||semio_plugin_ownership::bounded_ownership::original_lifecycle_source_effect_step(cx,grant,demand,|_,effect|{
                let (page,progress)=mounted.take_result_page(effect)?;
                let complete=page.is_some();output=page;
                Ok((if complete{PluginLifecycleStep::Complete(progress)}else{PluginLifecycleStep::Progress(progress)},complete))
            }));
            let step=result?;
            let progress=match step{PluginLifecycleStep::Progress(progress)|PluginLifecycleStep::Complete(progress)=>progress,_=>Default::default()};
            assert!(progress.fits(grant));
            assert_eq!((heap.requested_bytes,heap.released_bytes),(progress.retained_capacity_bytes,progress.released_bytes));
            if output.is_some()||progress==Default::default(){return Ok(output)}
        }
        Err(semio_framework_value::ValueError::invariant("mounted page presentation exceeded its original caller bound").into())
    }

    /// 📫️ Retires the acknowledged producer through its financed public port without renewing the caller's turn.
    pub fn retire_fixture_acknowledged_mounted_page<A: semio_plugin_decl_app::ArtifactApp>(mounted:&mut semio_plugin_retained_command_operation::typed_operation::MountedTypedCommandFullOperation<A>,grant:semio_framework_value::RetainedCloneGrant,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
        use semio_plugin_ownership::bounded_ownership::PluginLifecycleStep;
        for _ in 0..OriginalFixtureCaller::maximum_turns(){
            if !mounted.result_page_retirement_pending(){return Ok(true)}
            let (result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||cx.with_retained_loan(grant,|same|mounted.advance_acknowledged_result_page(same)));
            let step=result?;
            let progress=match step{PluginLifecycleStep::Progress(progress)|PluginLifecycleStep::Complete(progress)=>progress,_=>Default::default()};
            assert!(progress.fits(grant));
            assert_eq!((heap.requested_bytes,heap.released_bytes),(progress.retained_capacity_bytes,progress.released_bytes));
            if progress==Default::default(){return Ok(!mounted.result_page_retirement_pending())}
        }
        Err(semio_framework_value::ValueError::invariant("mounted page retirement exceeded its original caller bound").into())
    }





#[path = "🎟️fixture-dispatch-steps-and-document-loading/🦀️.rs"]
mod fixture_dispatch_steps_and_document_loading;
pub use fixture_dispatch_steps_and_document_loading::{
    assert_editor_genesis_children_declared, assert_viewer_genesis_children_declared,
    admit_document_archive_inspection, admit_document_archive_load, admit_document_archive_merge, arm_host_lifetime, arm_host_turn_fuel, arm_host_turn_grant, arm_host_worker_turns, host_worker_turns_armed, HostWorkerTurnsGuard, fixture_end_turn, fixture_next_event_turn, fixture_next_host_turn, fixture_renew_turn, settle_framework_reserved_admission, settle_framework_reserved_admission_counted, fixture_succeed_event_stock, HostLifetimeGuard, HostLifetimeStock, HostTurnFuelGuard, HostTurnGrantGuard,
    dispatch_fixture_action, dispatch_fixture_app_command, dispatch_fixture_action_overtaken, dispatch_original_fixture_command, ensure_fixture_cancellation_issuer, FixtureOriginalJob, dispatch_fixture_command, dispatch_fixture_response_action, poll_fixture_media_export, produce_fixture_media, retain_fixture_media_export_result, submit_fixture_media_export, take_fixture_media_export_chunk, drain_maintenance_pressure, export_fixture_media,
    bare_identity, fixture_identity, CallerIdentityWork, fixture_job_outcome, fixture_mounted_policy, fixture_payload_bytes, fixture_pending_effects,
    fixture_progress, fixture_retained_turn, fixture_step, fixture_step_context,
    fixture_step_context_for,fixture_step_context_funded, take_action_turn_gates, load_document, load_paged_document, load_published_documents, load_document_measured, DocumentLoadMeasure, settle_document_archive_load_measured, settle_document_archive_load_observed, join_document, load_document_text, settle_document_archive_load, plugin_load_document, plugin_admit_document_load, plugin_poll_document_load,
    plugin_load_document_text, plugin_settle_store_constructor, with_document_view,
    FixtureStepOutcome, KeyedCancellationFixture, LAW_DOCUMENT_LOAD_OPERATION,
};


#[path = "🏗️registered-app-construction-and-typed-operation-settlement/🦀️.rs"]
mod registered_app_construction_and_typed_operation_settlement;
pub use registered_app_construction_and_typed_operation_settlement::{
    advance_registered_typed_operation_within, capture_fixture_window_config, close_registered_fixture_app, close_registered_fixture_app_within, consume_media, consume_media_refused_then_funded, drain_store_displaced_retirements, import_media,
    FixtureDownload, fixture_close_grant, fixture_document_load_diagnostic, meta, new_app, new_app_with_registry, new_app_with_registry_and_members,
    new_app_with_registry_boxed, new_app_with_registry_boxed_and_members, new_registered_app, new_registered_app_boxed_with_members, new_registered_app_with_members,
    publish_framework_schemas,
    register_framework_reserved_action_factories, retain_original_ownership_receipts,
    settle_extension_invocations, settle_registered_typed_operation, settle_registered_typed_operation_within, settle_store_constructor,
    settle_store_constructor_close, PendingExtensionInvocation, SettledExtensionInvocations, ExtensionDeliveryCost,
    TypedOperationFixtureOwnershipReceipt, TypedOperationFixtureReceipt, TypedOperationTurnCost,
};
pub use semio_plugin_reactor_app::{take_maintenance_unit_costs, MaintenanceUnitCost};
pub use semio_os_store_engine_bundle::{take_batch_branch_costs, BatchBranchCost};
pub use store::snapshot_clone_preparation::{take_last_seal_bytes, take_preparation_phase_costs, PreparationPhaseCost};
pub use store::one_item_publication::native_source::{take_seal_traversal_costs, take_seal_windows, SealTraversalCost};


#[path = "🔁️live-cleanup-zero-progress-law/🦀️.rs"]
mod live_cleanup_zero_progress_law;
pub use live_cleanup_zero_progress_law::{LiveCleanupFixture, LiveCleanupReport};

#[path = "👥️presence-round-trip-law/🦀️.rs"]
mod presence_round_trip_law;
pub use presence_round_trip_law::{assert_presence_round_trip, publish_fixture_presence_roster};



#[path = "🔭️bounded-viewer-fixture-and-viewer-laws/🦀️.rs"]
mod bounded_viewer_fixture_and_viewer_laws;
pub use bounded_viewer_fixture_and_viewer_laws::{
    assert_editor_and_viewer_share_dialect, assert_surface_dependencies_declared,
    assert_viewer_never_mutates, new_viewer, reduce_editor_command, BoundedViewerFixture,
};

#[path = "🧭️declaration-registration-laws/🦀️.rs"]
mod declaration_registration_laws;
pub use declaration_registration_laws::{
    assert_declaration_registration_is_atomic, assert_declaration_tree_registers_all,
    assert_subset_declaration_ids_are_derived,
};

pub use semio_plugin_declared_verdict::{
    DeclaredArgumentProbe, DeclaredVerbEffect, DeclaredVerbFinding, DeclaredVerbOutcome, DeclaredVerbProbe, DeclaredVerbWindowProbe, declared_argument_alternatives, declared_bridge_arguments, declared_verb_agent_divergences, declared_verb_ever_wrote_document, declared_verb_findings, declared_verb_probe, declared_verb_staged_wrote_document, declared_verb_wrote_document
};

// 🎫️ Ticket 26/08/16/ARTIFACT-VIEWERS-AND-EDITORS-PER-SUBSET contract §2.5 — lane 0-F. New
// subregion, appended after the peer `🧫️fixtures` subregion above without touching it.
use semio_plugin_decl_surface::{ArtifactEditor, ArtifactViewer, ViewerApp};
