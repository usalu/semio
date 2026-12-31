//! 📂️ Documents and backbone of the plugin artifact channel: construction, backbone egress, the session document load, reseed and the receive path. See [`super`].

use super::*;

#[cfg(all(test, not(target_arch = "wasm32")))]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

#[cfg(not(target_arch = "wasm32"))]
fn archive_load_ready(stopped: Option<Fault>, retire: impl FnOnce(Fault) -> Fault) -> Result<(), Fault> {
    match stopped { Some(fault) => Err(retire(fault)), None => Ok(()) }
}

/// 🔢️ The generation of the document backbone binding every session document load names.
#[cfg(not(target_arch = "wasm32"))]
const DOCUMENT_BACKBONE_BINDING_GENERATION: u64 = 1;

#[cfg(not(target_arch = "wasm32"))]
struct ArchiveLoadPolicy {
    hard_wall: std::time::Duration,
    progress_grace: std::time::Duration,
}

/// ⏳️ The wall budget of one archive load: it stops after [`DOCUMENT_LOAD_WALL_BUDGET`] unless the guest keeps completing
/// work, never outlives the policy's hard wall and always leaves the caller time to settle a cancel.
#[cfg(not(target_arch = "wasm32"))]
struct ArchiveLoadBudget {
    stop: std::time::Instant,
    hard_stop: std::time::Instant,
    progress_grace: std::time::Duration,
    completed: u64,
}

#[cfg(not(target_arch = "wasm32"))]
impl ArchiveLoadBudget {
    fn new(started: std::time::Instant, scope: &ActivationScope) -> Self {
        static POLICY: std::sync::LazyLock<ArchiveLoadPolicy> = std::sync::LazyLock::new(|| {
            let policy: serde_json::Value = serde_json::from_str(include_str!("archive-load-budget.json")).expect("archive load budget policy");
            let duration = |key: &str| std::time::Duration::from_millis(policy[key].as_u64().expect("archive load budget duration"));
            ArchiveLoadPolicy { hard_wall: duration("maximumWallMilliseconds"), progress_grace: duration("progressGraceMilliseconds") }
        });
        let hard_wall = POLICY.hard_wall;
        let available = scope.deadline.map_or(hard_wall, |deadline| deadline.saturating_duration_since(started).saturating_sub(COMMAND_RESUME_WALL_BUDGET).min(hard_wall));
        let hard_stop = scope.load_deadline(started + available);
        Self { stop: (started + DOCUMENT_LOAD_WALL_BUDGET).min(hard_stop), hard_stop, progress_grace: POLICY.progress_grace, completed: 0 }
    }

    fn observe(&mut self, now: std::time::Instant, status: &store::DocumentArchiveLoadStatus) {
        if now < self.stop && status.state == store::DocumentArchiveLoadState::Running && status.completed > self.completed {
            self.completed = status.completed;
            self.stop = self.stop.max(now + self.progress_grace).min(self.hard_stop);
        }
    }

    fn settle_by(&self, at: std::time::Instant, scope: &ActivationScope) -> std::time::Instant {
        scope.clamp_before(at.min(self.hard_stop) + COMMAND_RESUME_WALL_BUDGET, std::time::Duration::ZERO)
    }
}

//#region 🔖️ArtifactChannel
#[cfg(not(target_arch = "wasm32"))]
impl PluginArtifactChannel {
    /// 🪆️ Checks whether a sealed archive for the selected pair contains owned members.
    pub fn archive_has_owned_members(bytes: &[u8], pack: &[u8], spr: &[u8]) -> Result<bool, Fault> {
        Ok(!checked_archive_carrier(bytes, pack, spr)?.members.is_empty())
    }

    fn command_closes_terminal_is_empty(&self) -> bool {
        self.pending_command_closes.terminal_is_empty()
    }

    pub fn new(repo_root: PathBuf, entry: PluginRegistryEntry, descriptor: semio_framework::PackageDescriptor, app_ref: semio_framework::AppRef, actor_label: String, host_driver_policy:semio_plugin_host::GuestRelayDriverPolicy, operation_policy:semio_os_mcp_port::channel_port::HostOperationPolicy) -> Result<Self, GatewayError> {
        let wasm_path = resolve_plugin_wasm_path(&repo_root, &entry)?;
        let runtime = shared_plugin_runtime()?;
        let compiled = scoped_compiled_component(runtime.as_ref(), &entry.plugin_id, ComponentBytes::File(&wasm_path), &ActivationScope::detached())?;
        Ok(Self::from_compiled(runtime, compiled, entry.plugin_id, descriptor, app_ref, actor_label, host_driver_policy, operation_policy))
    }

    /// 🧩️ Opens a channel over component bytes the caller already holds, whatever their provenance —
    /// a repo build read from disk, or the execution-target component a Hub authorized and served.
    /// Everything past the bytes is identical, which is exactly the point: a hub-bound agent's guest
    /// is the SAME guest a local one gets, not a second code path with its own behaviour.
    pub fn from_component(bytes: &[u8], plugin_id: String, descriptor: semio_framework::PackageDescriptor, app_ref: semio_framework::AppRef, actor_label: String, host_driver_policy:semio_plugin_host::GuestRelayDriverPolicy, operation_policy:semio_os_mcp_port::channel_port::HostOperationPolicy) -> Result<Self, GatewayError> {
        let runtime = shared_plugin_runtime()?;
        let compiled = shared_compiled_component(runtime.as_ref(), &plugin_id, bytes)?;
        Ok(Self::from_compiled(runtime, compiled, plugin_id, descriptor, app_ref, actor_label, host_driver_policy, operation_policy))
    }

    /// 🧩️ A channel over a component this process already compiled — see [`scoped_compiled_component`].
    pub fn from_compiled(runtime: Arc<GuestRuntimes>, compiled: semio_plugin_host::CompiledHandle, plugin_id: String, descriptor: semio_framework::PackageDescriptor, app_ref: semio_framework::AppRef, actor_label: String, host_driver_policy:semio_plugin_host::GuestRelayDriverPolicy, operation_policy:semio_os_mcp_port::channel_port::HostOperationPolicy) -> Self {
        Self {
            runtime,
            compiled,
            plugin_id,
            descriptor,
            app_ref,
            actor_label,
            host_driver_policy,
            operation_policy,
            inference_origin_driver: None,
            instances: HashMap::new(),
            closing_instances: std::collections::BTreeSet::new(),
            pending_exchanges: PendingExchangeRegistry::new(),
            pending_command_closes: semio_framework::kernel::CommandDriverRegistry::new(),
            rejected_command_builds: semio_framework::kernel::RejectedCommandBuildRegistry::new(),
            next_seq: 1,
            session_artifact_id: None,
            local_inbox: None,
            held_view_lanes: std::collections::BTreeMap::new(),
            previewed_tickets: std::collections::VecDeque::new(),
            session_documents: HashMap::new(),
            backbone_egress: Vec::new(),
            backbone_bindings: std::collections::BTreeSet::new(),
            deferred_effects: Vec::new(),
            spawned_jobs: Default::default(),
            unapplied_load: false,
            extension_actors: None,
        }
    }

    /// 🧵️ Takes every document-backbone message this guest has published since the last drain. The
    /// caller owns the relay: this channel knows the plugin, not the document actor.
    pub fn drain_backbone_egress(&mut self) -> Vec<Vec<u8>> {
        std::mem::take(&mut self.backbone_egress)
    }

    /// 🧵️ Binds this guest instance's DOCUMENT BACKBONE to this channel's own actor uri, once. [Design notes](README.md#source-notes-65).
    pub fn ensure_document_backbone(&mut self, instance: u32, scope: &ActivationScope) -> Result<(), Fault> {
        if self.backbone_bindings.contains(&instance) {
            return Ok(());
        }
        self.ensure_instance(instance)?;
        let command = semio_plugin::document_backbone_binding::DocumentBackboneBindingCommandV1 {
            operation: semio_plugin::document_backbone_binding::DocumentBackboneBindingOperationV1::Bind,
            instance_id: instance,
            binding_generation: DOCUMENT_BACKBONE_BINDING_GENERATION,
            uri: self.actor_label.clone(),
        };
        let payload = command.encode().map_err(|error| Self::not_wired("document-backbone bind", error))?;
        let instance_name = instance.to_string();
        let event = semio_framework::kernel::Event::Message { source: semio_framework::kernel::MessageEndpoint::Shell { instance: semio_framework::kernel::PluginInstanceId(instance_name.clone()) }, payload };
        let deadline = std::time::Instant::now() + COMMAND_RESUME_WALL_BUDGET;
        loop {
            let (receipt, admitted) = self.with_native_turn_scoped_disposition(instance, std::slice::from_ref(&event), scope, |channel, turn| {
                let mut receipts = turn.effects.iter().filter_map(|effect| match effect {
                    semio_framework::kernel::Effect::SendMessage { target: semio_framework::kernel::MessageEndpoint::Shell { instance: target }, payload , .. } if target.0 == instance_name => Some(payload),
                    _ => None,
                });
                let receipt = receipts.next();
                if receipts.next().is_some() { return Err(Self::not_wired("document-backbone bind", "the guest returned multiple shell receipts")); }
                for effect in &turn.effects {
                    if let Some(egress) = document_backbone_payload(&channel.actor_label, effect) { channel.backbone_egress.push(egress.to_vec()); }
                }
                Ok(receipt.cloned())
            })?;
            if admitted {
                let receipt = receipt.ok_or_else(|| Self::not_wired("document-backbone bind", "the guest returned no shell receipt"))?;
                semio_plugin::document_backbone_binding::require_document_backbone_binding_receipt_v1(&receipt, &command).map_err(|error| Self::not_wired("document-backbone bind", error))?;
                break;
            }
            if std::time::Instant::now() >= deadline { return Err(Self::budget_fault("document-backbone bind")); }
        }
        self.backbone_bindings.insert(instance);
        Ok(())
    }

    /// 🗿️ Names the artifact this channel's guest session document is, for the stamps it answers.
    /// `None` means the owning workspace has bound no artifact to this plugin, or more than one —
    /// see [`Self::session_artifact_id`].
    pub fn bind_session_artifact(&mut self, artifact_id: Option<String>) {
        self.session_artifact_id = artifact_id;
    }

    /// 🔎️ Whether `instance`'s guest currently holds `artifact_id`'s document: only then can it answer for it.
    pub fn holds_session_document(&self, instance: u32, artifact_id: &str) -> bool {
        self.session_documents.get(&instance).is_some_and(|loaded| loaded == artifact_id)
    }

    /// 📥️ Makes `artifact_id`'s canonical pair this guest's session document — one stepped archive [Design notes](README.md#source-notes-132).
    pub fn load_session_document(&mut self, instance: u32, artifact_id: &str, pack: &[u8], spr: &[u8], archive: Option<&[u8]>, scope: &ActivationScope) -> Result<(), Fault> {
        scope.checkpoint()?;
        match self.session_documents.get(&instance) {
            Some(loaded) if loaded == artifact_id => return Ok(()),
            Some(_) => self.discard_instance(instance),
            None => {}
        }
        self.ensure_instance_scoped(instance, scope)?;
        let carrier = match archive {
            Some(bytes) => checked_archive_carrier(bytes, pack, spr),
            None => Ok(store::DocumentArchivePack { parent_pack: pack.to_vec(), parent_spr: spr.to_vec(), members: Vec::new() }),
        };
        let loaded = carrier.and_then(|carrier| self.load_carrier(instance, carrier, scope, true));
        if let Err(fault) = loaded {
            self.discard_instance(instance);
            return Err(fault);
        }
        self.session_documents.insert(instance, artifact_id.to_string());
        Ok(())
    }

    /// 🗃️ Makes `pack`/`spr` `instance`'s whole document through the stepped, ACK-owned archive load [Design notes](README.md#source-notes-166).
    pub(crate) fn load_document_archive(&mut self, instance: u32, pack: &[u8], spr: &[u8], scope: &ActivationScope) -> Result<(), Fault> {
        self.load_archive_carrier(instance, store::DocumentArchivePack { parent_pack: pack.to_vec(), parent_spr: spr.to_vec(), members: Vec::new() }, scope)
    }

    pub(crate) fn load_archive_carrier(&mut self, instance: u32, carrier: store::DocumentArchivePack, scope: &ActivationScope) -> Result<(), Fault> {
        self.load_carrier(instance, carrier, scope, false)
    }

    /// 🚚️ The stepped archive load. A `disposable` guest holds nothing yet: a cancelled or spent call discards it at its next turn
    /// instead of settling the load in it, and the call's cancel reaches into the running turn.
    fn load_carrier(&mut self, instance: u32, carrier: store::DocumentArchivePack, scope: &ActivationScope, disposable: bool) -> Result<(), Fault> {
        let mut load = store::DocumentArchiveLoadHost::new(carrier);
        let started = std::time::Instant::now();
        let mut budget = ArchiveLoadBudget::new(started, scope);
        let archive_cancel = semio_framework_async::CancelToken::root_now();
        let mut stopped: Option<Fault> = None;
        let mut settle_by = None;
        let (mut polls, mut last) = (0_u64, None);
        loop {
            let now = std::time::Instant::now();
            if stopped.is_none() {
                stopped = scope.checkpoint().err().or_else(|| (now >= budget.stop).then(|| Fault { code: "budget.exceeded".to_string(), message: format!("the document load reached its wall budget before it settled{}", load_progress_note(polls, now - started, last)) }));
            }
            if let Some(fault) = stopped.clone().filter(|_| disposable) {
                self.discard_instance(instance);
                return Err(fault);
            }
            if stopped.is_some() {
                let deadline = *settle_by.get_or_insert_with(|| {
                    load.request_cancel();
                    budget.settle_by(now, scope)
                });
                if now >= deadline {
                    self.discard_instance(instance);
                    return Err(Fault { code: "budget.exceeded".to_string(), message: format!("the document load did not settle its cancel within its wall budget{}; the instance was discarded and the next command starts on a fresh one", load_progress_note(polls, now - started, last)) });
                }
            }
            let (seq, command) = match load.step(|| self.take_seq()) {
                store::DocumentArchiveLoadStep::Send { seq, command } => (seq, command),
                store::DocumentArchiveLoadStep::Finished(store::DocumentArchiveLoadOutcome::Ready) => return archive_load_ready(stopped, |fault| self.settle_instance_cancellation(instance, fault)),
                store::DocumentArchiveLoadStep::Finished(store::DocumentArchiveLoadOutcome::Cancelled) => {
                    return Err(stopped.unwrap_or_else(|| Fault { code: ACTIVATION_CANCELLED_FAULT_CODE.to_string(), message: "the guest cancelled the document load; its previous document is unchanged".to_string() }));
                }
                store::DocumentArchiveLoadStep::Finished(store::DocumentArchiveLoadOutcome::Fault(fault)) => return Err(decode_guest_fault(&fault)),
            };
            let archive_scope = ActivationScope::new(if disposable { scope.cancel().clone() } else { archive_cancel.clone() }, |_, _| {}).with_deadline(settle_by.unwrap_or_else(|| budget.settle_by(budget.stop, scope)));
            let frame = self.exchange_sequenced_scoped(instance, &command, seq, &archive_scope)?;
            match load.answer(seq, &frame) {
                Ok(Some(status)) => {
                    polls += 1;
                    last = Some((status.state, status.completed, status.total));
                    if std::env::var_os("SEMIO_LOAD_TRACE").is_some() { eprintln!("[load-trace] poll {polls} at {:.1}s: {:?} {}/{} {}", started.elapsed().as_secs_f64(), status.state, status.completed, status.total, self.instances.get(&instance).map_or_else(String::new, |poll| poll.pending_diagnostic())); }
                    let fraction = if status.total == 0 { 0.0 } else { status.completed as f64 / status.total as f64 };
                    if stopped.is_none() {
                        match scope.advance(ActivationPhase::LoadingDocument, fraction) {
                            Ok(()) => budget.observe(std::time::Instant::now(), &status),
                            Err(cancelled) => stopped = Some(cancelled),
                        }
                    }
                }
                Ok(None) => {}
                Err(store::DocumentArchiveLoadRefusal::Refused(fault)) => return Err(decode_guest_fault(&fault)),
                Err(store::DocumentArchiveLoadRefusal::Unanswered) => return Err(Self::not_wired("document archive load", format!("the guest answered seq {seq} with {}", app_frame_tag(&frame)))),
            }
        }
    }

    /// 📄️ Loads `pack`/`spr` in place of the document and its history: a guest holding a session document is seeded anew,
    /// so a refused load leaves the stored document as it was.
    pub fn replace_document(&mut self, instance: u32, pack: &[u8], spr: &[u8], scope: &ActivationScope) -> Result<(), Fault> {
        let Some(artifact_id) = self.session_documents.get(&instance).cloned() else { return self.load_document_archive(instance, pack, spr, scope) };
        self.discard_instance(instance);
        self.load_session_document(instance, &artifact_id, pack, spr, None, scope)?;
        self.ensure_document_backbone(instance, scope)
    }

    /// 🔁️ Throws this guest's session document away so the next [`Self::load_session_document`] seeds
    /// it from a new baseline — a guest can only be reseeded fresh, never while its backbone is bound.
    pub fn reseed_session_document(&mut self, instance: u32) {
        self.discard_instance(instance);
    }

    /// 🪪️ Makes `actor_label` the author of every guest this channel opens from now on — the actor a hub assigned this session — closing the guests opened under another.
    pub fn rebind_actor(&mut self, actor_label: &str) {
        if self.actor_label == actor_label {
            return;
        }
        for instance in self.instances.keys().copied().collect::<Vec<_>>() {
            self.discard_instance(instance);
        }
        self.actor_label = actor_label.to_string();
    }

    /// 📥️ Hands one mutation batch the hub document's actor delivered to this guest's bound document
    /// backbone — the same `Event::Message { source: Backbone }` turn the wgpu and React shells drive
    /// (`ProgramBridge::receive_document_backbone`) — and drives the guest until it is idle. Whatever it
    /// publishes back onto the backbone is kept for the relay, and an `AppFrame::Error` it answers on
    /// its shell lane is the refusal it is.
    pub fn receive_document_backbone(&mut self, instance: u32, message: Vec<u8>) -> Result<(), Fault> {
        store::os_store::backbone::decode_hot_backbone_message_exact(&message).map_err(|error| Self::not_wired("document-backbone ingress", error))?;
        self.ensure_instance(instance)?;
        let mut owed = vec![semio_framework::kernel::Event::Message { source: semio_framework::kernel::MessageEndpoint::Backbone { uri: self.actor_label.clone() }, payload: message }];
        let deadline = std::time::Instant::now() + COMMAND_RESUME_WALL_BUDGET;
        loop {
            let outcome = self.with_native_turn_scoped_disposition(instance, &owed[..1], &ActivationScope::detached(), |channel, turn| {
                for effect in &turn.effects {
                    if let Some(egress) = document_backbone_payload(&channel.actor_label, effect) { channel.backbone_egress.push(egress.to_vec()); }
                    if let Some(fault) = shell_lane_fault(instance, effect) { return Err(fault); }
                }
                Ok((turn.lifecycle_receipt, matches!(turn.status, semio_framework::kernel::TurnStatus::Idle)))
            });
            if outcome.is_err() { self.discard_instance(instance); }
            let ((receipt, idle), admitted) = outcome?;
            if admitted { owed.remove(0); }
            if let Some(receipt) = receipt {
                owed.push(semio_framework::kernel::Event::InstanceLifecycleAck(semio_framework::kernel::ActorInstanceLifecycleAck { receipt }));
            }
            if owed.is_empty() {
                if idle { return Ok(()); }
                owed.push(semio_framework::kernel::Event::Wake);
            }
            if std::time::Instant::now() >= deadline {
                return Err(Self::budget_fault("document-backbone ingress"));
            }
        }
    }

    /// 🗿️ What a `RevisionStamp` from this channel names. A channel with no bound artifact answers
    /// the plugin-scoped session pseudo-id `plugin:<id>` — which is what the document IS in that
    /// case, a plugin's genesis session no client can address — never the bare plugin id, which a
    /// client would read as an artifact id and pass straight back into `artifact_snapshot`.
    pub(crate) fn stamped_artifact_id(&self) -> String {
        self.session_artifact_id.clone().unwrap_or_else(|| format!("plugin:{}", self.plugin_id))
    }
}
//#endregion 🔖️ArtifactChannel

/// 📊️ What a stopped document load had reached, so a budget fault names how far the guest got instead of only that it stopped.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn load_progress_note(polls: u64, elapsed: std::time::Duration, last: Option<(store::DocumentArchiveLoadState, u64, u64)>) -> String {
    match last {
        Some((state, completed, total)) => format!(" ({polls} polls in {} s, last status {state:?} {completed}/{total})", elapsed.as_secs()),
        None => format!(" ({polls} polls in {} s, no status polled)", elapsed.as_secs()),
    }
}

pub(crate) fn checked_archive_carrier(bytes: &[u8], pack: &[u8], spr: &[u8]) -> Result<store::DocumentArchivePack, Fault> {
    let carrier = semio_framework_async::block_on(store::decode_document_archive_bytes(bytes)).map_err(|error| Fault { code: "document.loading".into(), message: error.to_string() })?;
    if carrier.parent_pack != pack || carrier.parent_spr != spr { return Err(Fault { code: "document.loading".into(), message: "archive root differs from the selected canonical pair".into() }); }
    Ok(carrier)
}
