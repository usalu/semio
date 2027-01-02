//! 🧩️ App lifecycle and realm close: the captured job progress, the app creation, the extension activation and the app destroy and realm close steps. See [`super`].

use super::*;
use semio_renderer_wgpu_kernel_protocol::ExtensionActivation;

fn take_close_slot<T>(instances: &mut std::collections::HashMap<u32, ActorId>, slots: &[Option<T>], instance: u32) -> Result<Option<(ActorId, usize)>, ()> {
    if !instances.contains_key(&instance) { return Ok(None); }
    let index = slots.iter().position(Option::is_none).ok_or(())?;
    Ok(instances.remove(&instance).map(|actor| (actor, index)))
}

#[cfg(test)]
#[path = "close-slot-tests.rs"]
mod close_slot_tests;

//#region 🎠️KernelRuntime
//#region 🔖️KernelPoolState
impl KernelPoolState {
    pub(super) fn retain_job_progress_rejection(&mut self, rejected: JobProgressRejected) {
        let rejected = match self.job_progress.retain_rejected(rejected) {
            Ok(()) => return,
            Err(rejected) => rejected,
        };
        let slot = self.rejected_job_progress.iter_mut().find(|slot| slot.is_none()).expect("one kernel decision cannot exceed the fixed 64-actor rejected-publication handback registry");
        *slot = Some(rejected);
    }

    pub(super) fn publish_captured_job_progress(&mut self, actor: ActorId, authority: JobTurn, publication: JobPublication) -> JobReplayPublicationPolicy {
        let live = JobProgressLiveAuthority::new(authority.operation.operation, authority.operation.base_revision, authority.operation.generation);
        let stable_identity_matches = authority.step_sequence == 0
            && authority.operation.preview_sequence == 0
            && authority.job == publication.turn.job
            && authority.operation.operation == publication.turn.operation.operation
            && authority.operation.base_revision == publication.turn.operation.base_revision
            && authority.operation.generation == publication.turn.operation.generation;
        if !stable_identity_matches {
            self.retain_job_progress_rejection(JobProgressRejected::new(semio_framework_actor::JobProgressFault::Stale, publication));
            return JobReplayPublicationPolicy::Rejected;
        }
        match self.job_progress.live_authority(actor, authority.job) {
            Some(expected) if expected == live => {}
            None => {
                if let Err(fault) = self.job_progress.begin_operation(actor, authority.job, live) {
                    self.retain_job_progress_rejection(JobProgressRejected::new(fault, publication));
                    return JobReplayPublicationPolicy::Rejected;
                }
            }
            Some(_) => {
                self.retain_job_progress_rejection(JobProgressRejected::new(semio_framework_actor::JobProgressFault::Stale, publication));
                return JobReplayPublicationPolicy::Rejected;
            }
        }
        let now = semio_framework_job::default_now_us();
        let mut preview_sequence = publication.turn.operation.preview_sequence;
        let mut retained_progress = semio_framework_job::RetainedCloneProgress::default();
        let mut context = semio_framework_job::StepContext::new(
            semio_framework_job::OperationId(publication.turn.operation.operation),
            semio_framework_job::Generation(publication.turn.operation.generation),
            now.and_then(|now| semio_framework_job::StepBudget::from_duration(2, now, semio_framework_job::INTERACTIVE_LANE_WALL_US, JOB_REPLAY_STEP_GRANT)).unwrap_or(semio_framework_job::StepBudget::new(0, 0, JOB_REPLAY_STEP_GRANT)),
            semio_framework_job::root_cancel_token(),
            semio_framework_job::default_now_us,
            &mut preview_sequence,
            &mut retained_progress,
        );
        let admission = match self.job_progress.preflight(&mut context, actor, &publication, live) {
            Ok(admission) => admission,
            Err(fault) => {
                self.retain_job_progress_rejection(JobProgressRejected::new(fault, publication));
                return JobReplayPublicationPolicy::Rejected;
            }
        };
        let identity = JobProgressIdentity::from_publication(actor, &publication);
        let kind = match &publication.outcome {
            semio_framework_actor::JobStepOutcome::Yield => JobProgressKind::Yield,
            semio_framework_actor::JobStepOutcome::PreviewReady { .. } => JobProgressKind::Preview,
            semio_framework_actor::JobStepOutcome::CheckpointReady { .. } => JobProgressKind::Checkpoint,
            semio_framework_actor::JobStepOutcome::Complete { .. } => JobProgressKind::CommitValidated,
            semio_framework_actor::JobStepOutcome::Cancelled => JobProgressKind::Cancelled,
            semio_framework_actor::JobStepOutcome::Fault { .. } => JobProgressKind::Fault,
        };
        let displaced = kind == JobProgressKind::Preview && self.job_progress.has_visible_preview(actor, authority.job);
        let applied_progress = match &publication.outcome {
            semio_framework_actor::JobStepOutcome::CheckpointReady { checkpoint } => checkpoint.applied_progress,
            _ => publication.turn.step_sequence,
        };
        let Some(presentation_token) = job_progress_presentation_bridge().lock().expect("job progress presentation bridge lock").reserve(identity, kind, applied_progress) else {
            self.retain_job_progress_rejection(JobProgressRejected::new(semio_framework_actor::JobProgressFault::Busy, publication));
            return JobReplayPublicationPolicy::Rejected;
        };
        let receipt = match self.job_progress.publish_reserved(&mut context, admission, publication, live) {
            Ok(receipt) => receipt,
            Err(rejected) => {
                let _ = job_progress_presentation_bridge().lock().expect("job progress presentation bridge lock").cancel(presentation_token);
                self.retain_job_progress_rejection(rejected);
                return JobReplayPublicationPolicy::Rejected;
            }
        };
        if self.pending_job_progress_presentations[presentation_token.index].is_some() || !job_progress_presentation_bridge().lock().expect("job progress presentation bridge lock").publish(presentation_token) {
            let _ = job_progress_presentation_bridge().lock().expect("job progress presentation bridge lock").cancel(presentation_token);
            let actor = receipt.identity().actor;
            if self.job_progress.abort(receipt).is_err() {
                let _ = self.job_progress.begin_close_actor(actor);
            }
            return JobReplayPublicationPolicy::Rejected;
        }
        self.pending_job_progress_presentations[presentation_token.index] = Some(PendingJobProgressPresentation { token: presentation_token, receipt });
        if displaced {
            JobReplayPublicationPolicy::Displaced
        } else {
            JobReplayPublicationPolicy::Accepted
        }
    }

    fn plugin_ordinal(&mut self, plugin_id: &str) -> u16 {
        let next = self.plugin_ordinals.len() as u16;
        *self.plugin_ordinals.entry(plugin_id.to_string()).or_insert(next)
    }

    /// 🐛️ MICROKERNEL-POOLED-ACTOR-PLUGIN-RUNTIME (terra-extension-activation): compile
    /// remains a genuine suspension point on the worker-pool-owned request state machine.
    ///
    /// 🐣️ `InstanceOpen` is the first event a fresh instance must receive (`📓️design-abi.md`
    /// §2) — `actor`/`config`/`assets`/`capabilities` are placeholders until a real capability
    /// broker/asset-preload pipeline lands (A2b/T1 territory, not this packet's). It rides
    /// behind the declared `Activate` this app id justifies (`activation_turn_event`), so a
    /// guest woken by an artifact kind learns WHICH kind before it opens anything.
    ///
    /// 🧩️ MICROKERNEL-POOLED-ACTOR-PLUGIN-RUNTIME (terra-extension-activation): descriptor-driven
    /// native cascade — M6's own acceptance wording, "activating a parent brings up its N
    /// extension actors." `wasm_path` is always `<modules_root>/<plugin_id>/<file>.wasm`
    /// (`program_bridge::load_wasm_plugins`'s own layout convention), so the extensions' own
    /// wasm artifacts live as siblings under the same `modules_root`.
    /// 🔍️ Compiles the verified bytes on the existing worker without activating an instance.
    pub(super) async fn preflight_component(&mut self, owner: CreateAppRequestOwner, expected: [u8; 32], expected_bytes: Option<u64>, generation: Option<Arc<semio_renderer_wgpu_host_base::native_generation_channel::NativeModelLease>>) -> Result<(), ProgramFault> {
        if generation.as_ref().is_some_and(|lease| !lease.is_usable_for(owner.plugin(), owner.path(), &expected)) { return Err("kernel: native generation authority unavailable".into()); }
        let component = read_native_component(&owner.path()).await.map_err(|error| error.to_string())?;
        if generation.as_ref().is_some_and(|lease| !lease.is_usable_for(owner.plugin(), owner.path(), &expected)) { return Err("kernel: native generation authority unavailable".into()); }
        let bytes = component.bytes();
        if expected_bytes.is_some_and(|length| bytes.len() as u64 != length) || semio_framework_hash::Sha256::digest(bytes) != expected {
            return Err(format!("kernel: native component digest mismatch for {}", owner.plugin()).into());
        }
        let hash = PackageHash(*semio_framework_hash::hash(bytes).as_bytes());
        match self.compile_serving_others(&owner, hash, component).await {
            Ok(_) if generation.as_ref().is_none_or(|lease| lease.is_usable_for(owner.plugin(), owner.path(), &expected)) => Ok(()),
            Ok(_) => Err("kernel: native generation authority unavailable".into()),
            Err(kind) => Err(owner.into_failure(kind).into()),
        }
    }

    pub(super) async fn create_app(
        &mut self, owner: CreateAppRequestOwner, purpose: semio_framework::kernel::ActorInstanceOpenPurpose, component_sha256: Option<[u8; 32]>, generation: Option<Arc<semio_renderer_wgpu_host_base::native_generation_channel::NativeModelLease>>,
        close_preparation: Option<semio_renderer_wgpu_kernel_protocol::KernelClosePreparation>,
    ) -> Result<(u32, Option<semio_renderer_wgpu_kernel_protocol::KernelPreparedClose>), ProgramFault> {
        let (wasm_path,plugin_id,app_id,artifact_schema)=(owner.path(),owner.plugin(),owner.app(),owner.schema());
        if generation.as_ref().is_some_and(|lease| component_sha256.is_none_or(|digest| !lease.is_active_for(plugin_id, wasm_path, &digest))) { return Err("kernel: native generation authority unavailable".into()); }
        let component = read_native_component(&wasm_path).await.map_err(|error|error.to_string())?;
        let bytes = component.bytes();
        if component_sha256.is_some_and(|expected| semio_framework_hash::Sha256::digest(bytes) != expected) {
            return Err(format!("kernel: native component digest mismatch for {plugin_id}").into());
        }
        if generation.as_ref().is_some_and(|lease| component_sha256.is_none_or(|digest| !lease.is_active_for(plugin_id, wasm_path, &digest))) { return Err("kernel: native generation authority unavailable".into()); }
        let hash = PackageHash(*semio_framework_hash::hash(bytes).as_bytes());
        let plugin_digest = JobReplayRequest::from_spawn(&plugin_id, &[]).tool;
        let artifact_digest = JobReplayRequest::from_spawn(&app_id, &[]).tool;
        let compiled=match self.compile_serving_others(&owner,hash,component).await{Ok(compiled)=>compiled,Err(kind)=>return Err(owner.into_failure(kind).into())};
        let activation_budget=match owner.activation_budget().await{Ok(budget)=>budget,Err(kind)=>return Err(owner.into_failure(kind).into())};
        if generation.as_ref().is_some_and(|lease| component_sha256.is_none_or(|digest| !lease.is_active_for(plugin_id, wasm_path, &digest))) { return Err("kernel: native generation authority unavailable".into()); }
        let package_id=PackageId(plugin_id.to_owned());
        if !artifact_schema.is_empty() {
            let codec = semio_plugin_host::OwnedComponentDocumentCodec::try_new(self.guest_runtime.clone(), compiled.clone(), artifact_schema.to_owned()).map_err(|error| error.to_string())?;
            semio_os_kernel::os_store::codec_registry::register_component_document_codec(Arc::new(codec)).map_err(|error| error.to_string())?;
        }
        let replay_route_index = self.replay_routes.iter().position(Option::is_none).ok_or_else(|| "kernel: fixed replay route registry is full".to_string())?;
        let instance_id = self.next_instance_id;
        let open_request = super::activation_generation::mounted_open_request(instance_id).ok_or_else(|| ProgramFault::from("kernel: mounted activation generation exhausted"))?;
        let close = close_preparation.map(|preparation| preparation.bind(instance_id).map_err(|_| ProgramFault::from("kernel: temporary close slot unavailable"))).transpose()?;
        super::activation_generation::take_mounted_instance(&mut self.next_instance_id).ok_or_else(|| ProgramFault::from("kernel: mounted instance identity exhausted"))?;
        let plugin_ordinal = self.plugin_ordinal(&plugin_id);
        let actor = self
            .runtime
            .activate(
                package_id.clone(),
                plugin_ordinal,
                ActorKind::PluginApp { plugin: package_id, app_id: app_id.to_owned(), instance_id },
                Lane::Interactive,
                None,
                ActivationEvent::Manual,
                &compiled,
                &[] as &[BrokerCapabilityGrant],
                &activation_budget,
            )
            .await
            .map_err(|refusal| refusal.reason)?;
        if generation.as_ref().is_some_and(|lease| component_sha256.is_none_or(|digest| !lease.is_active_for(plugin_id, wasm_path, &digest))) {
            if close.is_some() { self.instances.insert(instance_id, actor); }
            else { self.runtime.unregister(actor).await.map_err(|error| error.to_string())?; }
            return Err("kernel: native generation authority unavailable".into());
        }
        self.replay_routes[replay_route_index] = Some(MountedReplayRouteSeed { actor, plugin: plugin_digest, package: hash.0, window: u64::from(instance_id), artifact: artifact_digest });
        self.instances.insert(instance_id, actor);
        let assets = semio_plugin_host::package_assets::package_assets_beside_module(&wasm_path).map_err(|message| format!("kernel: package assets of `{plugin_id}`: {message}"))?;
        let open = Event::InstanceOpen {
            purpose,
            request: open_request,
            app_id: semio_framework::kernel::AppInstanceId(app_id.to_owned()),
            actor: "local".to_string(),
            config: Vec::new(),
            assets,
            capabilities: Vec::new(),
            quotas: QuotaSchema::default(),
        };
        let mut first_turn = Vec::with_capacity(2);
        first_turn.extend(semio_plugin_host::activation::activation_turn_event(&app_id));
        first_turn.push(open);
        self.run_turn(actor, instance_id, first_turn).await?;
        if let Some(modules_root) = wasm_path.parent().and_then(|dir| dir.parent()).filter(|_| close.is_none()) {
            self.activate_extensions_of(&owner, &plugin_id, actor, modules_root, generation.as_ref()).await;
        }
        Ok((instance_id, close))
    }

    /// 🧩️ MICROKERNEL-POOLED-ACTOR-PLUGIN-RUNTIME (terra-extension-activation): for every
    /// descriptor in the generated registry with `extends == plugin_id`, compile (`guest_runtime.
    /// compile` is itself keyed/cached by `PackageRef` content hash — no extra cache layer needed
    /// here) and activate it as `ActorKind::Extension`, `Lane::Background` (design doc M6's
    /// decided default — a UI-contributing extension is re-laned on `SurfaceVisible` by whichever
    /// packet wires that event), with `scoped_grants` = [`semio_framework_actor::
    /// intersect_capabilities`] of the parent's own granted set against the extension's requests
    /// — the never-escalate-past-the-parent property. Records the [`semio_framework_actor::Kernel::
    /// link_extension`] cascade edge so [`Self::destroy_app`] takes every extension down with its
    /// parent. Best-effort per extension (mirrors `program_bridge::load_wasm_plugins`'s own "one
    /// bad plugin does not hold the batch hostage" policy) — a missing/broken extension is logged
    /// and skipped, never fails the parent's own `create_app`.
    ///
    /// 🕳️ Honest gap, not worked around: this activates the extension via `ParallelRuntime::
    /// activate` (least-loaded shard), NOT pinned to the parent's exact shard — `ParallelRuntime`
    /// has no `activate_pinned` entry point today (that facade lives in `🎯️targets/🧊️wgpu/📦️packages/🦀️rust/
    /// 🎠️runtime.rs`, owned by a different packet, `kernel-async-native`). The kernel-level
    /// primitive this method WOULD call (`Kernel::activate_pinned`) is built, tested, and green in
    /// `semio-framework-actor`; only the host-level plumbing to reach it through `ParallelRuntime`
    /// is missing. A lease-request for a small additive method is open — see this ticket's report.
    /// `link_extension` (cascade topology, zero-orphan teardown) is unaffected by this gap and
    /// works correctly regardless of which shard the extension landed on.
    ///
    /// 🕳️ Honest gap: the REAL capability enforcement point for a guest instance is the
    /// `caps: &[BrokerCapabilityGrant]` argument below, `&[]` here because this native host
    /// has no capability broker wired up for ANY actor kind yet — the parent's own
    /// activation above passes the identical empty placeholder (A2b/T1 territory). The
    /// `intersect_capabilities` call still records the correctly-scoped grant kernel-side
    /// (`set_capabilities` below) so the intersection mechanism is exercised end-to-end and
    /// ready the moment a broker starts populating `parent_grants` for real.
    async fn activate_extensions_of(&mut self, owner: &CreateAppRequestOwner, plugin_id: &str, parent: ActorId, modules_root: &std::path::Path, generation: Option<&Arc<semio_renderer_wgpu_host_base::native_generation_channel::NativeModelLease>>) {
        let extensions = extensions_of(plugin_id);
        if extensions.is_empty() {
            return;
        }
        let parent_grants = self.runtime.kernel().actor_record(parent).await.map(|record| record.capabilities).unwrap_or_default();
        for extension in extensions.to_vec() {
            let Some(replay_route_index) = self.replay_routes.iter().position(Option::is_none) else {
                crate::log_debug("kernel: fixed replay route registry is full; extension activation refused");
                break;
            };
            let Some(parent_route) = self.replay_routes.iter().flatten().find(|route| route.actor == parent).copied() else {
                crate::log_debug("kernel: parent replay route disappeared before extension activation");
                break;
            };
            let leased_source = generation.and_then(|lease| lease.active_source(&extension.extension_id));
            if generation.is_some() && leased_source.is_none() { continue; }
            let extension_dir = modules_root.join(&extension.extension_id);
            let fallback_source = if generation.is_none() {
                match find_wasm_artifact(&extension_dir).await {
                    Ok(Some(path)) => Some(path),
                    Ok(None) => { crate::log_debug(&format!("kernel: extension {} of {plugin_id} has no compiled wasm", extension.extension_id)); continue; },
                    Err(error) => { crate::log_debug(&format!("kernel: extension directory {} failed: {error}", extension_dir.display())); continue; }
                }
            } else { None };
            let extension_path = leased_source.as_ref().map(|(path, _)| path.as_path()).or_else(|| fallback_source.as_ref().map(|path| path.path())).expect("extension source was selected");
            if let (Some(lease), Some((_, digest))) = (generation, leased_source.as_ref()) { if !lease.is_active_for(&extension.extension_id, extension_path, digest) { continue; } }
            let extension_bytes_owner = match read_native_component(extension_path).await {
                Ok(bytes) => bytes,
                Err(error) => { crate::log_debug(&format!("kernel: failed reading extension {} wasm: {error}", extension.extension_id)); continue; }
            };
            let extension_bytes = extension_bytes_owner.bytes();
            if let (Some(lease), Some((_, digest))) = (generation, leased_source.as_ref()) {
                if !lease.is_active_for(&extension.extension_id, extension_path, digest) || semio_framework_hash::Sha256::digest(extension_bytes) != *digest { continue; }
            }
            let extension_hash = PackageHash(*semio_framework_hash::hash(extension_bytes).as_bytes());
            let extension_package_ref = PackageRef { package: extension.package.clone(), hash: extension_hash };
            let extension_compiled = self.guest_runtime.compile(&extension_package_ref, extension_bytes).await;
            drop(extension_bytes_owner);
            let extension_compiled = match extension_compiled {
                Ok(handle) => handle,
                Err(error) => {
                    crate::log_debug(&format!("kernel: compile failed for extension {}: {error}", extension.extension_id));
                    continue;
                }
            };
            if let (Some(lease), Some((_, digest))) = (generation, leased_source.as_ref()) { if !lease.is_active_for(&extension.extension_id, extension_path, digest) { continue; } }
            let extension_ordinal = self.plugin_ordinal(&extension.extension_id);
            let extension_kind = ActorKind::Extension { plugin: PackageId(plugin_id.to_string()), extension_id: extension.extension_id.clone() };
            let activation_budget = match owner.activation_budget().await {
                Ok(budget) => budget,
                Err(kind) => {
                    crate::log_debug(&format!("kernel: original activation budget refused for extension {}: {kind:?}", extension.extension_id));
                    continue;
                }
            };
            if let (Some(lease), Some((_, digest))) = (generation, leased_source.as_ref()) { if !lease.is_active_for(&extension.extension_id, extension_path, digest) { continue; } }
            match self.runtime.activate(extension.package.clone(), extension_ordinal, extension_kind, Lane::Background, None, ActivationEvent::Manual, &extension_compiled, &[] as &[BrokerCapabilityGrant], &activation_budget).await {
                Ok(extension_actor) => {
                    if let (Some(lease), Some((_, digest))) = (generation, leased_source.as_ref()) {
                        if !lease.is_active_for(&extension.extension_id, extension_path, digest) { if let Err(error) = self.runtime.unregister(extension_actor).await { crate::log_debug(&format!("kernel: extension cleanup failed: {error}")); } continue; }
                    }
                    self.replay_routes[replay_route_index] =
                        Some(MountedReplayRouteSeed { actor: extension_actor, plugin: JobReplayRequest::from_spawn(&extension.extension_id, &[]).tool, package: extension_hash.0, window: parent_route.window, artifact: parent_route.artifact });
                    let scoped_grants = intersect_capabilities(&parent_grants, &extension.capability_requests).await;
                    if let Err(error) = self.runtime.kernel_mut().set_capabilities(extension_actor, scoped_grants).await {
                        crate::log_debug(&format!("kernel: set_capabilities({extension_actor:?}) failed: {error}"));
                    }
                    if let Err(error) = self.runtime.kernel_mut().link_extension(parent, extension_actor).await {
                        crate::log_debug(&format!("kernel: link_extension({parent:?}, {extension_actor:?}) failed: {error}"));
                    }
                }
                Err(error) => crate::log_debug(&format!("kernel: activate failed for extension {}: {error}", extension.extension_id)),
            }
        }
    }

    /// 🧩️ LIVE extension activation: the runtime counterpart of [`Self::activate_extensions_of`] for an extension installed after its parent was created. Compiles the extension's wasm through the request's own bounded intake, activates it as `ActorKind::Extension` on the background lane with capabilities scoped to the live parent's grants, links it to the parent (closing the parent still cascades). Like the web registry's `activateExtensionsOf` and the startup cascade it sends NO `InstanceOpen` (an extension declares no app, so it never gets a `createApp` instance; `Event::Request` needs none); the returned id only addresses the actor for its close. The parent must be an instance of the declared host plugin. A second activation of an already-live extension id is refused; retiring is the ordinary `DestroyApp` of the returned instance.
    pub(super) async fn activate_extension_live(&mut self, owner: CreateAppRequestOwner, activation: ExtensionActivation, component_sha256: Option<[u8; 32]>, generation: Option<Arc<semio_renderer_wgpu_host_base::native_generation_channel::NativeModelLease>>) -> Result<u32, ProgramFault> {
        let ExtensionActivation { parent_instance, parent_plugin, extension } = activation;
        let parent = *self.instances.get(&parent_instance).ok_or_else(|| format!("kernel: extension {} has no live parent instance {parent_instance}", extension.extension_id))?;
        let declared_host = self.runtime.kernel().actor_record(parent).await.map(|record| matches!(&record.kind, ActorKind::PluginApp { plugin, .. } if plugin.0 == parent_plugin)).unwrap_or(false);
        if !declared_host {
            return Err(format!("kernel: instance {parent_instance} is no instance of {parent_plugin}, the declared host of extension {}", extension.extension_id).into());
        }
        if self.live_extensions.contains_key(&extension.extension_id) {
            return Err(format!("kernel: extension {} is already active", extension.extension_id).into());
        }
        let replay_route_index = self.replay_routes.iter().position(Option::is_none).ok_or_else(|| "kernel: fixed replay route registry is full".to_string())?;
        let parent_route = self.replay_routes.iter().flatten().find(|route| route.actor == parent).copied().ok_or_else(|| "kernel: parent replay route disappeared before extension activation".to_string())?;
        let wasm_path = owner.path();
        if generation.as_ref().is_some_and(|lease| component_sha256.is_none_or(|digest| !lease.is_active_for(&extension.extension_id, wasm_path, &digest))) { return Err("kernel: native generation authority unavailable".into()); }
        let component = read_native_component(&wasm_path).await.map_err(|error| error.to_string())?;
        if component_sha256.is_some_and(|digest| semio_framework_hash::Sha256::digest(component.bytes()) != digest) || generation.as_ref().is_some_and(|lease| component_sha256.is_none_or(|digest| !lease.is_active_for(&extension.extension_id, wasm_path, &digest))) { return Err("kernel: native extension generation mismatch or unavailable".into()); }
        let hash = PackageHash(*semio_framework_hash::hash(component.bytes()).as_bytes());
        let compiled = match self.compile_serving_others(&owner, hash, component).await {
            Ok(compiled) => compiled,
            Err(kind) => return Err(owner.into_failure(kind).into()),
        };
        let activation_budget = match owner.activation_budget().await {
            Ok(budget) => budget,
            Err(kind) => return Err(owner.into_failure(kind).into()),
        };
        if generation.as_ref().is_some_and(|lease| component_sha256.is_none_or(|digest| !lease.is_active_for(&extension.extension_id, wasm_path, &digest))) { return Err("kernel: native generation authority unavailable".into()); }
        let instance_id = self.next_instance_id;
        super::activation_generation::take_mounted_instance(&mut self.next_instance_id).ok_or_else(|| ProgramFault::from("kernel: mounted instance identity exhausted"))?;
        let ordinal = self.plugin_ordinal(&extension.extension_id);
        let kind = ActorKind::Extension { plugin: PackageId(parent_plugin.clone()), extension_id: extension.extension_id.clone() };
        let actor = self
            .runtime
            .activate(extension.package.clone(), ordinal, kind, Lane::Background, None, ActivationEvent::Manual, &compiled, &[] as &[BrokerCapabilityGrant], &activation_budget)
            .await
            .map_err(|refusal| refusal.reason)?;
        if generation.as_ref().is_some_and(|lease| component_sha256.is_none_or(|digest| !lease.is_active_for(&extension.extension_id, wasm_path, &digest))) {
            self.runtime.unregister(actor).await.map_err(|error| error.to_string())?;
            return Err("kernel: native generation authority unavailable".into());
        }
        self.replay_routes[replay_route_index] = Some(MountedReplayRouteSeed { actor, plugin: JobReplayRequest::from_spawn(&extension.extension_id, &[]).tool, package: hash.0, window: u64::from(instance_id), artifact: parent_route.artifact });
        self.instances.insert(instance_id, actor);
        self.live_extensions.insert(extension.extension_id.clone(), instance_id);
        let parent_grants = self.runtime.kernel().actor_record(parent).await.map(|record| record.capabilities).unwrap_or_default();
        let scoped_grants = intersect_capabilities(&parent_grants, &extension.capability_requests).await;
        if let Err(error) = self.runtime.kernel_mut().set_capabilities(actor, scoped_grants).await {
            crate::log_debug(&format!("kernel: set_capabilities({actor:?}) failed: {error}"));
        }
        if let Err(error) = self.runtime.kernel_mut().link_extension(parent, actor).await {
            crate::log_debug(&format!("kernel: link_extension({parent:?}, {actor:?}) failed: {error}"));
        }
        Ok(instance_id)
    }

    pub(super) async fn destroy_app_step(&mut self, instance: u32) -> bool {
        if let Some(index) = self.product_replay_claims.iter().position(|claim| claim.as_ref().is_some_and(|claim| claim.instance() == instance)) {
            self.product_replay_claims[index].take().expect("destroyed app product replay claim remains exact").retire();
            return false;
        }
        if let Some(index) = self.product_replay_authorities.iter().position(|authority| authority.as_ref().is_some_and(|authority| authority.instance() == instance)) {
            self.product_replay_authorities[index].take().expect("destroyed app product replay authority remains exact").retire();
            return false;
        }
        if mounted_product_replay_refusal_registry().lock().expect("product replay refusal lock").has_instance(instance) {
            let _ = mounted_product_replay_refusal_registry().lock().expect("product replay refusal lock").close_instance_one(instance);
            return false;
        }
        if mounted_product_replay_recovery_registry().lock().expect("product replay recovery lock").has_instance(instance) {
            let _ = mounted_product_replay_recovery_registry().lock().expect("product replay recovery lock").close_instance_one(instance);
            return false;
        }
        let _ = self.retained_command_closes.begin_close_key(u64::from(instance));
        let _ = self.queued_command_closes.begin_close_key(u64::from(instance));
        self.command_document_closes.begin_close_instance(u64::from(instance));
        let close_index = self.closing_apps.iter().position(|slot| slot.as_ref().is_some_and(|close| close.instance == instance));
        let close_index = match close_index {
            Some(index) => index,
            None => {
                let (actor, index) = match take_close_slot(&mut self.instances, &self.closing_apps, instance) {
                    Ok(Some(value)) => value,
                    Ok(None) => return true,
                    Err(()) => return false,
                };
                self.live_extensions.retain(|_, live| *live != instance);
                let removed = self.runtime.kernel_mut().deactivate(actor).await.unwrap_or_else(|_| vec![actor]);
                self.instances.retain(|_, live| !removed.contains(live));
                let instances = &self.instances;
                self.live_extensions.retain(|_, live| instances.contains_key(live));
                for slot in &mut self.reserved_jobs {
                    if slot.as_ref().is_some_and(|job| removed.contains(&job.actor)) {
                        *slot = None;
                    }
                }
                if removed.len() > JOB_PROGRESS_ACTIVE_CAPACITY {
                    let _ = self.job_progress.begin_close_all();
                    return false;
                }
                let mut actors = [ActorId(0); JOB_PROGRESS_ACTIVE_CAPACITY];
                let actor_count = removed.len();
                actors[..actor_count].copy_from_slice(&removed);
                self.closing_apps[index] = Some(ClosingKernelApp { instance, actors, actor_count, replay_begin_cursor: 0, begin_cursor: 0, unregister_cursor: 0, unregister_refusal: None, route_cursor: 0 });
                return false;
            }
        };
        let mut closing = self.closing_apps[close_index].take().expect("closing app slot");
        if let Some(index) = self.pending_job_progress_presentations.iter().position(|pending| pending.as_ref().is_some_and(|pending| closing.contains(pending.receipt.identity().actor))) {
            let token = self.pending_job_progress_presentations[index].as_ref().expect("pending presentation").token;
            if !job_progress_presentation_bridge().lock().expect("job progress presentation bridge lock").cancel(token) {
                self.closing_apps[close_index] = Some(closing);
                return false;
            }
            let pending = self.pending_job_progress_presentations[index].take().expect("cancelled pending presentation");
            let actor = pending.receipt.identity().actor;
            if self.job_progress.abort(pending.receipt).is_err() {
                let _ = self.job_progress.begin_close_actor(actor);
            }
            self.closing_apps[close_index] = Some(closing);
            return false;
        }
        if closing.replay_begin_cursor < closing.actor_count {
            let actor = closing.actors[closing.replay_begin_cursor];
            if let Some(entry) = self.job_replays.iter_mut().flatten().find(|entry| entry.actor == actor && !entry.log.close_started()) {
                entry.log.begin_close();
            } else {
                closing.replay_begin_cursor += 1;
            }
            self.closing_apps[close_index] = Some(closing);
            return false;
        }
        if closing.begin_cursor < closing.actor_count {
            let actor = closing.actors[closing.begin_cursor];
            if self.job_progress.begin_close_actor(actor).is_ok() {
                closing.begin_cursor += 1;
            }
            self.closing_apps[close_index] = Some(closing);
            return false;
        }
        if closing.unregister_cursor < closing.actor_count {
            if let Err(error) = self.runtime.unregister(closing.actors[closing.unregister_cursor]).await {
                closing.unregister_refusal = Some(error);
                self.closing_apps[close_index] = Some(closing);
                return false;
            }
            closing.unregister_cursor += 1;
            self.closing_apps[close_index] = Some(closing);
            return false;
        }
        if closing.actors[..closing.actor_count].iter().any(|actor| !self.job_progress.actor_terminal_is_empty(*actor)) {
            let _ = self.command_maintenance_step();
            self.closing_apps[close_index] = Some(closing);
            return false;
        }
        if closing.actors[..closing.actor_count].iter().any(|actor| self.job_replays.iter().flatten().any(|entry| entry.actor == *actor)) {
            let _ = self.command_maintenance_step();
            self.closing_apps[close_index] = Some(closing);
            return false;
        }
        if !self.command_document_closes.instance_is_empty(u64::from(instance)) {
            let _ = self.command_maintenance_step();
            self.closing_apps[close_index] = Some(closing);
            return false;
        }
        if !self.retained.advance_instance_close_one(instance) {
            self.closing_apps[close_index] = Some(closing);
            return false;
        }
        if self.pending_rejections.take_instance_one(instance).is_some() {
            self.closing_apps[close_index] = Some(closing);
            return false;
        }
        if closing.route_cursor < closing.actor_count {
            let actor = closing.actors[closing.route_cursor];
            if let Some(index) = self.replay_routes.iter().position(|seed| seed.is_some_and(|seed| seed.actor == actor)) {
                self.replay_routes[index] = None;
            }
            closing.route_cursor += 1;
            self.closing_apps[close_index] = Some(closing);
            return false;
        }
        self.pending_rejections.instance_is_empty(instance)
    }

}
//#endregion
//#endregion 🎠️KernelRuntime
