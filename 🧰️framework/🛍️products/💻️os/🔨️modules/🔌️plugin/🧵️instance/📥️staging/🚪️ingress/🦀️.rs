//! 🚪️ Mount constructors, store and envelope ingress, document archives, and child members.
use semio_plugin_instance_stores::stores_components::{ActionIngress, ConstructorState, InstanceStores, LocalInteraction, PeerRoster};
use semio_framework::kernel::ActorId;
use semio_plugin_window_kits::AppActionRegistry;
use semio_plugin_decl_app::ArtifactApp;
use store::os_store::store_schema::ArtifactCommand;
use semio_plugin_decl_tool_contract::ArtifactInstanceOperationOwnerHandle;
use semio_plugin_store_lifecycle::store_lifecycle::ArtifactOwnedDisposer;
use pack::snapshot::ArtifactPack;
use store::{ArtifactStore, ConfigStore, create_config_envelope, MemberFactory, Mutation, ReferenceSpaceMember};
use semio_plugin_decl_app::tool_contract::{ArtifactToolFactoryRegistry, ArtifactToolPublicContract, ArtifactToolPublicationLane};
use std::collections::BTreeMap;
use semio_plugin_instance_children::children_components::ChildComposition;
use semio_plugin_instance_ladders::ladders_components::{CloseCursors, MaintenanceCursors};
use semio_plugin_instance_history::history_components::{CommandHistory, HostEvents, Transactions};
use store::os_store::composition_coordinator::CompositionCoordinator;
use semio_plugin_decl_emission::Emit;
use semio_plugin_instance_docs::docs_components::{EnvelopeJobs, MediaTransfers};
use semio_framework::{Fault,FaultCode,FaultFrom,FaultOrigin};
use std::future::Future;
use semio_plugin_instance_extension::InstanceExtension;
use semio_plugin_interaction::mutations::InteractionConfigMutation;
use protocol::OpText;
use semio_plugin_instance_jobs::jobs_components::{PendingReserved, ToolOperations};
use semio_plugin_reactor_app::PluginApp;
use semio_plugin_decl_registry::artifact_registration::PluginRuntimeRegistry;
use semio_plugin_time_travel::TimeTravelLedger;
use semio_plugin_tool_machine::ToolMachineRuntime;
use semio_plugin_tool_run::ToolRunLedger;
use semio_plugin_job::lifted_full_operation_job::TypedCommandFullOperationJobFactory;
use crate::VcsArtifactApp;
use semio_plugin_window_config::WindowConfigOwnerRegistry;
use semio_plugin_window_transient::window_transient::WindowTransientOwnerRegistry;
use store::os_store::document_materialize::create_document_envelope;
use semio_plugin_job::reserved_jobs::register_framework_reserved_factories;
use semio_ui_contract::*;
use semio_plugin_time_travel as time_travel;

/// 📦️ Builds one owner into its heap allocation from a frame of its own, so the owner never joins the constructor's stack frame or its future.
#[inline(never)]
fn boxed<T>(build: impl FnOnce() -> T) -> Box<T> {
    Box::new(build())
}

impl<A: ArtifactApp, M: ReferenceSpaceMember + MemberFactory + 'static> VcsArtifactApp<A, M> {
    /// 🧬️ Constructs a store-only wrapper with an empty registry. Every action and typed
    /// command fails closed before decoding until a registry-backed wrapper is constructed.
    pub async fn new(app: A, actor: ActorId, mounted_policy: semio_plugin_mounted_owner::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self, Fault> {
        Self::with_registry(app, AppActionRegistry::default(), actor, mounted_policy, identity).await
    }

    /// 🧬️ Mounts with the action registry for defaults, required arguments, and kind checks.

    /// 🧱 Runs `initial_snapshot` on its own frame so fixture sync cannot nest inside envelope construction.
    #[inline(never)]
    async fn isolate_artifact_app_initial_snapshot() -> Result<A::Snapshot, Fault> {
        let birth = A::reference_birth().ok_or_else(|| Fault::new(FaultOrigin::App, FaultCode::new("app.reference-birth.missing"), "reference construction requires its explicit initial source"))?;
        birth()
    }

    pub async fn with_registry(app: A, registry: AppActionRegistry, actor: ActorId, mounted_policy: semio_plugin_mounted_owner::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self, Fault> {
        Ok(*Self::with_registry_boxed(app, registry, actor, mounted_policy, identity).await?)
    }

    /// 📦️ [`Self::with_registry`] built in place on the heap: the instance handle is small and each large owner is its own heap allocation, so this constructor hands out the box when a caller wants one allocation for the handle too.
    pub async fn with_registry_boxed(app: A, registry: AppActionRegistry, actor: ActorId, mounted_policy: semio_plugin_mounted_owner::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Box<Self>, Fault> {
        Self::with_registry_on_bus_boxed(app, registry, semio_framework::ActionBus::new(), actor, mounted_policy, identity).await
    }

    /// 🫂️ Activates an app controller against Platform's injected shared production registry.
    pub async fn with_registry_on_bus(app: A, registry: AppActionRegistry, tool_jobs: semio_framework::ActionBus, actor: ActorId, mounted_policy: semio_plugin_mounted_owner::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self, Fault> {
        Ok(*Self::with_registry_on_bus_boxed(app, registry, tool_jobs, actor, mounted_policy, identity).await?)
    }

    /// 📦️ [`Self::with_registry_on_bus`] initialized field by field in its final heap allocation, never as one inline value.
    pub async fn with_registry_on_bus_boxed(app: A, registry: AppActionRegistry, tool_jobs: semio_framework::ActionBus, actor: ActorId, mounted_policy: semio_plugin_mounted_owner::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Box<Self>, Fault> {
        let mounted_policy = mounted_policy.validate().expect("explicit app embedding policy");
        let app_id = app.instance_id().await.to_string();
        PluginRuntimeRegistry::publish_framework_schema_documents().expect("the OS's own schema documents never conflict");
        for documents in <A::Mutation as ::protocol::Mutation<A::Snapshot>>::INPUT_SCHEMA_DOCUMENTS {
            semio_framework_schema_registry::register_referenced_schema_documents(documents);
        }
        let snapshot = Self::isolate_artifact_app_initial_snapshot().await?;
        let mut envelope = create_document_envelope::<A::Snapshot, A::Mutation>(A::DOCUMENT_SCHEMA, &semio_os_kernel::os_identity::time_ordered_id(), snapshot, None, &::semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer);
        envelope.dialect = Some(A::DIALECT.into());
        let config_id = format!("{}-config", app_id);
        let config_envelope = create_config_envelope::<A::Config, A::ConfigMutation>(A::config_schema().await, &config_id, A::initial_config().await, None);
        let draft_id = format!("{}-draft", app_id);
        let draft_envelope = create_document_envelope::<A::Draft, A::DraftMutation>("draft.empty", &draft_id, A::initial_draft().await, None, &::semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer);
        let interaction_id = format!("{}-interaction", app_id);
        let interaction_envelope = create_document_envelope::<protocol::InteractionState, InteractionConfigMutation>("framework.interaction", &interaction_id, protocol::InteractionState::default(), None, &::semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer);
        let mut store = ArtifactStore::new::<::semio_os_kernel::os_store::ArtifactSnapshotPublication>(envelope, actor.clone()).await.expect("failed to create document store");
        store.install_operation_wire(A::persisted_operation_wire());
        store.enable_convergence_early_exit();
        store.defer_remote_replays(Some(time_travel::time_travel_replay_turn_budget()));
        store.defer_local_replays(Some(time_travel::time_travel_replay_turn_budget()));
        let config_store = ConfigStore::new::<::semio_os_kernel::os_store::ArtifactSnapshotPublication>(config_envelope.await, actor.clone()).await.expect("failed to create config store");
        let draft_store = store::DraftStore::new::<::semio_os_kernel::os_store::ArtifactSnapshotPublication>(draft_envelope, actor.clone()).await.expect("failed to create draft store");
        let interaction_store = ConfigStore::new::<::semio_os_kernel::os_store::ArtifactSnapshotPublication>(interaction_envelope, actor.clone()).await.expect("failed to create interaction store");
        let genesis_mutations = A::genesis().await;
        if !genesis_mutations.is_empty() {
            store.dispatch(ArtifactCommand::Apply { mutations: genesis_mutations, transaction: None }, identity).await.expect("ArtifactApp::genesis mutations must apply cleanly onto a freshly constructed store");
        }
        let dispatch_report = protocol::DispatchReport { policy: store.merge_policy(), worst: None, messages: Vec::new() };
        let mut framework_tool_registry = ArtifactToolFactoryRegistry::<A>::new(&tool_jobs, &app_id);
        register_framework_reserved_factories(&mut framework_tool_registry).expect("framework-owned reserved factories must preserve exact owner/controller/schema/tool authority");
        let framework_tool_registrations = framework_tool_registry.finish();
        let mut app_tool_registry = ArtifactToolFactoryRegistry::<A>::new(&tool_jobs, &app_id);
        A::register_tool_job_factories(&mut app_tool_registry).expect("app-owned tool factories must preserve exact owner/controller/schema/tool authority");
        let app_tool_registrations = app_tool_registry.finish();
        let (tool_job_controller_id, tool_job_registrations) = semio_plugin_job::reserved_jobs::tool_job_registration::<A>(&registry, &app_id, A::DOCUMENT_SCHEMA, <A::Command as ::protocol::OpBinary>::TOOL_JOB_IDS, &tool_jobs, &app_tool_registrations)
            .expect("tool proof catalog must exactly join migrated generated declarations to live concrete factories");
        let artifact_one_item_factory = A::build_artifact_store_one_item_preparation_factory();
        let config_one_item_factory = A::build_config_store_one_item_preparation_factory();
        let draft_one_item_factory = A::build_draft_store_one_item_preparation_factory();
        let presence_one_item_factory = A::build_presence_store_one_item_preparation_factory();
        let transient_one_item_factory = A::build_transient_store_one_item_preparation_factory();
        let presence_local_root_retirement_factory = A::build_presence_local_root_retirement_factory();
        let transient_local_root_retirement_factory = A::build_transient_local_root_retirement_factory();
        let mut window_config_store = WindowConfigOwnerRegistry::new(actor);
        A::register_window_config_owners(&mut window_config_store).expect("window config owners must be uniquely registered by exact window kind");
        let mut window_transient_store = WindowTransientOwnerRegistry::default();
        A::register_window_transient_owners(&mut window_transient_store).expect("window transient owners must be uniquely registered by exact window kind");
        let mut unsupported_publication_contracts = BTreeMap::new();
        for registration in framework_tool_registrations.values().chain(app_tool_registrations.values()) {
            let unsupported = registration.publication_lanes.iter().copied().find_map(|lane| match lane {
                ArtifactToolPublicationLane::Artifact if artifact_one_item_factory.is_none() => Some("artifact"),
                ArtifactToolPublicationLane::Config if config_one_item_factory.is_none() => Some("config"),
                ArtifactToolPublicationLane::Draft if draft_one_item_factory.is_none() => Some("draft"),
                ArtifactToolPublicationLane::Presence if presence_one_item_factory.is_none() || presence_local_root_retirement_factory.is_none() => Some("presence"),
                ArtifactToolPublicationLane::Transient if transient_one_item_factory.is_none() || transient_local_root_retirement_factory.is_none() => Some("transient"),
                ArtifactToolPublicationLane::WindowConfig if window_config_store.is_empty() => Some("window-config"),
                ArtifactToolPublicationLane::WindowTransient if window_transient_store.is_empty() => Some("window-transient"),
                ArtifactToolPublicationLane::Child => None,
                ArtifactToolPublicationLane::Interaction => None,
                ArtifactToolPublicationLane::HostOnly
                | ArtifactToolPublicationLane::Artifact
                | ArtifactToolPublicationLane::Config
                | ArtifactToolPublicationLane::Draft
                | ArtifactToolPublicationLane::Presence
                | ArtifactToolPublicationLane::Transient => None,
                ArtifactToolPublicationLane::WindowConfig => None,
                ArtifactToolPublicationLane::WindowTransient => None,
            });
            if let Some(lane) = unsupported {
                unsupported_publication_contracts.insert(registration.key.tool_id.clone(), lane);
            }
        }
        let instance_operation_owner = ArtifactInstanceOperationOwnerHandle::new(A::build_instance_operation_owner());
        let mut bounded_tool_proofs = BTreeMap::new();
        let mut bounded_tool_contracts = Vec::with_capacity(tool_job_registrations.len());
        for proof in tool_job_registrations {
            let tool_id = proof.row.tool_id.to_string();
            if app_tool_registrations.contains_key(&tool_id) || framework_tool_registrations.contains_key(&tool_id) {
                continue;
            }
            bounded_tool_contracts.push(ArtifactToolPublicContract {
                owner: proof.owner,
                controller_id: proof.row.controller_id.to_string(),
                tool_id: tool_id.clone(),
                schema_id: proof.schema_id(),
                max_raw_wire_bytes: proof.contract().max_raw_wire_bytes,
                publication_lanes: &[ArtifactToolPublicationLane::HostOnly],
            });
            let factory = TypedCommandFullOperationJobFactory::<A>::from_proof(proof.clone()).expect("validated bounded reducer proof must retain its concrete owner authority");
            tool_jobs.register_once(factory).expect("validated bounded reducer factory must register exactly once");
            assert!(bounded_tool_proofs.insert(tool_id, proof).is_none(), "validated bounded reducer proofs must remain unique by tool id");
        }
        let mut presence_store = store::PresenceStore::new(A::Presence::default());
        if let Some(factory) = presence_local_root_retirement_factory.as_ref() {
            presence_store.install_local_retirement_factory(factory.clone()).expect("presence local retirement factory installs exactly once during app construction");
        }
        if let Some(factory) = A::build_presence_peer_retirement_factory() {
            presence_store.install_peer_retirement_factory(factory).expect("presence peer retirement factory installs exactly once during app construction");
        }
        let composition = CompositionCoordinator::new().await;
        let mut slot = Box::<Self>::new_uninit();
        let target = slot.as_mut_ptr();
        unsafe {
            std::ptr::addr_of_mut!((*target).app).write(app);
            std::ptr::addr_of_mut!((*target).mounted_policy).write(mounted_policy);
            std::ptr::addr_of_mut!((*target).original_controller_close).write(None);
            std::ptr::addr_of_mut!((*target).member_read_slot).write(crate::MountedMemberReadSlot::empty());
            std::ptr::addr_of_mut!((*target).constructor).write(boxed(ConstructorState::new));
            std::ptr::addr_of_mut!((*target).stores).write(boxed(move || InstanceStores::new(store, config_store, draft_store, presence_store, window_config_store, window_transient_store, artifact_one_item_factory, config_one_item_factory, draft_one_item_factory, presence_one_item_factory, transient_one_item_factory, presence_local_root_retirement_factory, transient_local_root_retirement_factory, unsupported_publication_contracts, interaction_store)));
            std::ptr::addr_of_mut!((*target).roster).write(PeerRoster::new());
            std::ptr::addr_of_mut!((*target).ingress).write(ActionIngress::new());
            std::ptr::addr_of_mut!((*target).original_typing).write(boxed(Default::default));
            std::ptr::addr_of_mut!((*target).original_emission).write(boxed(Default::default));
            std::ptr::addr_of_mut!((*target).original_typed_command).write(boxed(Default::default));
            std::ptr::addr_of_mut!((*target).original_host_event_command).write(boxed(Default::default));
            std::ptr::addr_of_mut!((*target).original_command_scope).write(Default::default());
            std::ptr::addr_of_mut!((*target).original_host_event_scope).write(None);
            std::ptr::addr_of_mut!((*target).original_typed_tag).write(std::mem::ManuallyDrop::new(None));
            std::ptr::addr_of_mut!((*target).original_typed_tag_close).write(Default::default());
            std::ptr::addr_of_mut!((*target).interaction).write(LocalInteraction::new());
            std::ptr::addr_of_mut!((*target).history).write(CommandHistory::new());
            std::ptr::addr_of_mut!((*target).host_events).write(boxed(HostEvents::new));
            std::ptr::addr_of_mut!((*target).txn).write(Transactions::new());
            std::ptr::addr_of_mut!((*target).child_composition).write(boxed(move || ChildComposition::new(composition)));
            std::ptr::addr_of_mut!((*target).pending).write(boxed(move || PendingReserved::new(dispatch_report)));
            std::ptr::addr_of_mut!((*target).tools).write(boxed(move || ToolOperations::new(registry, tool_job_controller_id, tool_jobs, bounded_tool_proofs, bounded_tool_contracts, framework_tool_registrations, app_tool_registrations, instance_operation_owner)));
            std::ptr::addr_of_mut!((*target).media).write(boxed(MediaTransfers::new));
            std::ptr::addr_of_mut!((*target).ingest).write(EnvelopeJobs::new());
            std::ptr::addr_of_mut!((*target).maintenance).write(MaintenanceCursors::new());
            std::ptr::addr_of_mut!((*target).close).write(CloseCursors::new());
            std::ptr::addr_of_mut!((*target).tool_runs).write(ToolRunLedger::default());
            std::ptr::addr_of_mut!((*target).time_travel).write(boxed(TimeTravelLedger::default));
            std::ptr::addr_of_mut!((*target).tool_machines).write(boxed(ToolMachineRuntime::default));
        }
        let mut this = unsafe { slot.assume_init() };
        this.child_composition.seed_genesis_children(&mut this.stores, identity).await.expect("ArtifactApp::genesis_child_pack members must open cleanly onto a freshly constructed store");
        this.child_composition.followed_parent_generation = this.stores.store.generation_now();
        Ok(this)
    }
}
