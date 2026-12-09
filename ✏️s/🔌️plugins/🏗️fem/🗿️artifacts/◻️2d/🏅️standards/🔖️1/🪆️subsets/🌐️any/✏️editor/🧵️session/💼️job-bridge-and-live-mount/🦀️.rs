//! 💼️ Job bridge and live mount: the bounded job bridge with the input codec and the live mount entries that initialize, prepare, reconcile, retire and close the session. See [`super`].

use super::*;

//#region 💼️JobBridge
pub(super) struct MountedBoundedJob {
    pub(super) shell: Rc<RefCell<Option<MountedState>>>,
    pub(super) identity: MountedIdentity,
    input: Option<Vec<u8>>,
    restored: Option<Vec<u8>>,
    reported_at: Option<Option<u64>>,
}

impl MountedBoundedJob {
    /// 🧪️ A job over `shell` without replay input, the handle a law drives step by step.
    #[cfg(test)]
    pub(super) fn detached(shell: Rc<RefCell<Option<MountedState>>>, identity: MountedIdentity) -> Self {
        Self { shell, identity, input: None, restored: None, reported_at: None }
    }

    /// ⏱️ Drives exact session units back to back until the step ceiling elapses, a unit publishes output, the unit stock of one step is spent, a child job reports the turn blocked ([`StepContext::note_blocked`]), the session leaves `Running` or [`SESSION_IDLE_UNITS_PER_STEP`] units in a row spent nothing and wait for the next turn: the host owes the job one round trip per ceiling, never one per unit. The ceiling is read through the step's own strided clock, so a unit costs a host clock call only once per calibrated stride, never one per unit. A step that ends still running reports its [`progress frame`](MountedState::progress_frame) to the host at most once per [`SESSION_PROGRESS_INTERVAL_US`].
    pub(super) fn drive(&mut self, cx: &mut StepContext<'_>) -> Result<JobStep, semio_framework_job::OriginalTurnFailure> {
        let Ok(mut shell) = self.shell.try_borrow_mut() else { return Ok(JobStep::Running(None)); };
        let Some(state) = shell.as_mut() else { return Ok(JobStep::Failed(b"fem2d.session-owner-missing".to_vec())); };
        if state.identity != self.identity { return Ok(JobStep::Failed(b"fem2d.session-aba".to_vec())); }
        let Some(ceiling) = cx.now_us().map(|now| now.saturating_add(SESSION_STEP_CEILING_MS.saturating_mul(1_000)).min(cx.deadline_us())) else { return state.step(cx); };
        let mut idle = 0;
        for _ in 0..SESSION_UNITS_PER_STEP {
            if cx.fuel_exhausted() || cx.now_us().is_none_or(|now| now >= ceiling) || idle == SESSION_IDLE_UNITS_PER_STEP { break; }
            let (fuel, retained) = (cx.fuel_remaining(), cx.retained_progress());
            let step = state.step(cx)?;
            if !matches!(step, JobStep::Running(None)) { return Ok(step); }
            if cx.is_blocked() { break; }
            idle = if cx.fuel_remaining() == fuel && cx.retained_progress() == retained { idle + 1 } else { 0 };
        }
        let now = cx.latest_us();
        let due = self.reported_at.is_none_or(|at| now.zip(at).is_some_and(|(now, at)| now.saturating_sub(at) >= SESSION_PROGRESS_INTERVAL_US));
        Ok(if due {
            self.reported_at = Some(now);
            JobStep::Running(Some(state.progress_frame()))
        } else {
            JobStep::Running(None)
        })
    }
}

impl BoundedJob for MountedBoundedJob {
    /// ⏱️ One host step of the session: see [`MountedBoundedJob::drive`].
    fn step(&mut self, _original: &mut IoRunControl<'_, '_>, _snapshot: &mut SqliteSnapshotControl<'_>, cx: &mut StepContext<'_>) -> Result<JobStep, semio_framework_job::OriginalTurnFailure> {
        let step = self.drive(cx)?;
        match &step { JobStep::Done(_) => record_terminal(self.identity, semio_framework_value_registry::fixed_request_owners::RequestTerminalKind::Validated), JobStep::Failed(_) => record_terminal(self.identity, semio_framework_value_registry::fixed_request_owners::RequestTerminalKind::Faulted), _ => {} }
        Ok(step)
    }

    /// 🧹️ The heavy session owner is retired by the registry's own close ladder; this handle releases its two original input buffers and itself.
    fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        let grant = cx.retained_grant();
        let demand = self.retirement_demands(0)?;
        if grant.maximum_items == 0 || grant.maximum_depth < demand.depth || grant.maximum_release_bytes < demand.release_bytes {
            return Ok(false);
        }
        if let Some(input) = self.input.take() {
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, released_bytes: input.capacity(), ..Default::default() })?;
            return Ok(false);
        }
        if let Some(restored) = self.restored.take() {
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, released_bytes: restored.capacity(), ..Default::default() })?;
            return Ok(false);
        }
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, ..Default::default() })?;
        Ok(true)
    }

    fn retirement_demands(&self, _copy: usize) -> Result<RetirementDemand, ValueError> {
        Ok(RetirementDemand { release_bytes: self.input.as_ref().map_or_else(|| self.restored.as_ref().map_or(0, Vec::capacity), Vec::capacity), depth: 1, ..Default::default() })
    }

    fn cancel(&mut self) {
        record_terminal(self.identity, semio_framework_value_registry::fixed_request_owners::RequestTerminalKind::Cancelled);
        if let Ok(shell) = self.shell.try_borrow() {
            if let Some(state) = shell.as_ref().filter(|state| state.identity == self.identity) {
                state.cancel.cancel_now();
            }
        }
    }

    fn checkpoint(&self) -> Option<Vec<u8>> {
        let shell = self.shell.try_borrow().ok()?;
        let state = shell.as_ref()?;
        let mut bytes = Vec::with_capacity(24);
        bytes.extend_from_slice(&state.identity.operation.0.to_le_bytes());
        bytes.extend_from_slice(&state.identity.base_revision.0.to_le_bytes());
        bytes.extend_from_slice(&state.identity.generation.0.to_le_bytes());
        Some(bytes)
    }

    fn replay_input(&self) -> Option<&[u8]> {
        self.input.as_deref()
    }

    fn terminal_drop_is_shallow(&self) -> bool {
        self.input.is_none() && self.restored.is_none()
    }
}

pub(super) fn encode_input(shell: u16, identity: MountedIdentity) -> Vec<u8> {
    let mut input = Vec::with_capacity(INPUT_BYTES);
    input.push(1);
    input.extend_from_slice(&shell.to_le_bytes());
    input.extend_from_slice(&identity.app_instance_id.to_le_bytes());
    input.extend_from_slice(&identity.base_revision.0.to_le_bytes());
    input.extend_from_slice(&identity.generation.0.to_le_bytes());
    input.extend_from_slice(&identity.canonical_base_revision);
    input.extend_from_slice(&identity.operation.0.to_le_bytes());
    input
}

pub(super) fn decode_input(job: u64, input: &[u8]) -> Option<(u16, MountedIdentity)> {
    if input.len() != INPUT_BYTES || input[0] != 1 {
        return None;
    }
    let shell = u16::from_le_bytes(input[1..3].try_into().ok()?);
    let app_instance_id = u32::from_le_bytes(input[3..7].try_into().ok()?);
    let base_revision = semio_framework_job::RevisionId(u64::from_le_bytes(input[7..15].try_into().ok()?));
    let generation = semio_framework_job::Generation(u64::from_le_bytes(input[15..23].try_into().ok()?));
    let canonical_base_revision = input[23..55].try_into().ok()?;
    let operation = OperationId(u64::from_le_bytes(input[55..63].try_into().ok()?));
    if operation.0 != job || job & !FEM2D_JOB_COUNTER_MAXIMUM != FEM2D_JOB_TAG {
        return None;
    }
    Some((shell, MountedIdentity { app_instance_id, base_revision, generation, canonical_base_revision, operation, job }))
}

/// 📐️ The original request transfers its two handles into the boxed job under the framework's own original-job admission quote.
fn mounted_job_demands(_job: u64, input: &Option<Vec<u8>>, restored: &Option<Vec<u8>>, _cx: &StepContext<'_>) -> Result<RetainedCloneGrant, ValueError> {
    semio_plugin::reactor::jobs::original_job_admission_demands::<MountedBoundedJob>(input, restored)
}

fn mounted_job_admit(job: u64, input: &mut Option<Vec<u8>>, restored: &mut Option<Vec<u8>>, cx: &mut StepContext<'_>) -> Result<Option<Box<dyn BoundedJob>>, ValueError> {
    let bytes = input.as_deref().ok_or_else(|| ValueError::literal(ValueRefusalKind::InvariantViolated, "fem2d.session-input"))?;
    let (shell, identity) = decode_input(job, bytes).ok_or_else(|| ValueError::literal(ValueRefusalKind::InvalidValue, "fem2d.session-input"))?;
    let shell_owner = MOUNTED.with(|registry| {
        let registry = registry.borrow();
        let shell_owner = registry.shells.get(shell as usize).ok_or_else(|| ValueError::literal(ValueRefusalKind::InvalidValue, "fem2d.session-shell"))?.clone();
        let matches = shell_owner.try_borrow().is_ok_and(|owner| owner.as_ref().is_some_and(|state| state.identity == identity));
        if !matches {
            return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "fem2d.session-stale-factory"));
        }
        Ok(shell_owner)
    })?;
    let admitted = semio_plugin::reactor::jobs::admit_original_job(input, restored, cx, move |input, restored| MountedBoundedJob { shell: shell_owner, identity, input: Some(input), restored, reported_at: None })?;
    if admitted.is_some() { acknowledge_spawn(identity); }
    Ok(admitted)
}

/// 🚫️ The host's refusal event of a spawn: the unacknowledged current of that job repeats it once per refusal and ends in the coded, visible fault when the bound is spent.
fn spawn_refused(job: u64, _reason: &[u8]) {
    MOUNTED.with(|registry| {
        let mut registry = registry.borrow_mut();
        let Some(current) = registry.current.iter_mut().flatten().find(|current| current.identity.job == job) else { return };
        let index = current.shell as usize;
        if current.spawn.refuse() != semio_plugin::SpawnRefusal::Exhausted { return }
        let shell = registry.shells[index].clone();
        let Ok(mut owner) = shell.try_borrow_mut() else { return };
        if let Some(state) = owner.as_mut() { let _ = state.fail(semio_plugin::SPAWN_REFUSED_CODE.as_bytes().to_vec()); }
    });
}

/// 📮️ The host admitted the job of this identity: its spawn is no longer owed a repeat.
fn acknowledge_spawn(identity: MountedIdentity) {
    MOUNTED.with(|registry| {
        if let Some(current) = registry.borrow_mut().current.iter_mut().flatten().find(|current| current.identity == identity) {
            current.spawn.acknowledge();
        }
    });
}

/// 🏭️ Preallocates the fixed arena at plugin installation and registers the explicit job factory.
pub fn initialize() {
    MOUNTED.with(|registry| {
        let _ = registry.borrow().free_len;
    });
    semio_plugin::reactor::jobs::register_bounded_job_kind(FEM2D_MOUNTED_JOB_KIND, BoundedJobFactory { admit: mounted_job_admit, demands: mounted_job_demands });
    semio_plugin::register_spawn_refusal_observer(spawn_refused);
}

/// 🔔️ Takes the retry owed when retirement released a selected request key.
pub fn take_pending_effects_retry(app: u32) -> bool {
    MOUNTED.with(|registry| { let mut registry = registry.borrow_mut(); registry.app_slots.lookup(app).is_some_and(|slot| std::mem::take(&mut registry.retry_pending_effects[slot.index()])) })
}

/// ⏳️ Whether a current result request awaits retirement of its exact owner.
/// 🪟️ Requests a redraw when a Results window selects a published analysis.
pub fn mounted_ui_refresh_pending(app: u32) -> bool {
    MOUNTED.with(|registry| { let registry = registry.borrow(); registry.app_slots.lookup(app).is_some_and(|slot| registry.ui_refresh_pending[slot.index()]) })
}

/// 📬️ Clears the redraw request after the host admits its UI scope.
pub fn take_mounted_ui_refresh(app: u32) -> bool {
    MOUNTED.with(|registry| { let mut registry = registry.borrow_mut(); registry.app_slots.lookup(app).is_some_and(|slot| std::mem::take(&mut registry.ui_refresh_pending[slot.index()])) })
}

pub fn deferred_retirement_pending(app: u32) -> bool { MOUNTED.with(|registry| registry.borrow().requests.has_closing_selector(app)) }
//#endregion 💼️JobBridge

//#region 🎛️LiveMount
pub fn source_version(render:AppRenderOperationContext)->semio_framework_value_registry::fixed_request_owners::RequestSourceVersion{semio_framework_value_registry::fixed_request_owners::RequestSourceVersion{base_revision:render.base_revision.0,generation:render.generation.0,canonical_revision:render.canonical_base_revision}}
fn identity_version(identity:MountedIdentity)->semio_framework_value_registry::fixed_request_owners::RequestSourceVersion{semio_framework_value_registry::fixed_request_owners::RequestSourceVersion{base_revision:identity.base_revision.0,generation:identity.generation.0,canonical_revision:identity.canonical_base_revision}}
fn record_terminal(identity:MountedIdentity,kind:semio_framework_value_registry::fixed_request_owners::RequestTerminalKind){MOUNTED.with(|registry|{let mut registry=registry.borrow_mut();for current in registry.current.iter_mut().flatten(){current.spawn.forget_replaced(identity.job);}if let Some(index)=registry.current.iter().position(|current|current.is_some_and(|current|current.identity==identity)){if let Some((owner,_,_))=registry.requests.at(index){registry.requests.record_terminal(owner,identity_version(identity),identity.job,kind);}}});}
pub(super) fn current_identity(identity: MountedIdentity) -> Option<MountedIdentity> {
    MOUNTED.with(|registry| {
        let registry = registry.borrow();
        registry.current.iter().enumerate().find_map(|(index, current)| { let current = current.filter(|current| current.identity == identity)?; let (owner, _, _) = registry.requests.at(index)?; (registry.requests.references(owner) != 0).then_some(current.identity) })
    })
}

/// 🔏️ Re-binds every finished generation whose physics fingerprint equals the render's to the render's revision, so a display-only edit neither spawns a solve nor marks the fields stale.
fn rebind_display_only(registry: &mut MountedRegistry, render: AppRenderOperationContext, snapshot: &Fem2dSnapshot) {
    let mut fingerprint = registry.fingerprint_memo.filter(|(revision, _)| *revision == render.canonical_base_revision).map(|(_, fingerprint)| fingerprint);
    for index in 0..SESSION_ACTIVE_CAPACITY {
        let Some(current) = registry.current[index].filter(|current| current.app_instance_id == render.app_instance_id && !current.matches(render)) else { continue };
        let finished = registry.shells[current.shell as usize].try_borrow().is_ok_and(|owner| owner.as_ref().is_some_and(|state| state.visual.validated_final && state.stage == MountedStage::Complete));
        if !finished { continue }
        let fingerprint = *fingerprint.get_or_insert_with(|| snapshot.physics_fingerprint());
        registry.fingerprint_memo = Some((render.canonical_base_revision, fingerprint));
        if !rebinds_generation(finished, current.fingerprint, fingerprint) { continue }
        if let Some(pending) = registry.pending[index].take() {
            registry.release_credit(pending.shell);
            registry.release(pending.shell);
        }
        registry.preflight[index] = None;
        registry.current[index] = Some(CurrentSession { bound: RevisionBinding::of_render(render), ..current });
    }
}

/// 🔍️ Advances exactly one schema owner/scalar census before the shared application may
/// request an opaque snapshot lease. The fixed shell and exact process credit are reserved only
/// after the census reaches its complete witness.
fn prepare_snapshot_admission(render: AppRenderOperationContext, snapshot: &Fem2dSnapshot,grant:RetainedCloneGrant) -> semio_plugin::MountedSnapshotReadPreparation {
    if render.app_instance_id == 0 {
        return Default::default();
    }
    let mut progress=RetainedCloneProgress::default();
    let ready = MOUNTED.with(|registry| {
        let mut registry = registry.borrow_mut();
        let Some(app_slot) = registry.app_slots.lookup(render.app_instance_id).map(|slot| slot.index()) else { return false };
        rebind_display_only(&mut registry, render, snapshot);
        let candidate = (0..SESSION_ACTIVE_CAPACITY).find_map(|offset| {
            let index = (registry.request_cursor + offset) % SESSION_ACTIVE_CAPACITY;
            let (owner, scope, _) = registry.requests.at(index)?;
            if scope != render.app_instance_id || !registry.requests.ready(owner) || registry.requests.terminal(owner,source_version(render)).is_some() { return None; }
            if registry.current[index].is_some_and(|current| current.matches(render)) { return None; }
            Some(owner)
        });
        let Some(owner) = candidate else { return false };
        let current_slot = owner.index();
        if registry.source_kinds[current_slot]!=2 {
            let version=source_version(render);let lookup=registry.requests.source_lookup(owner,version);
            if let Some((position,semio_framework_value_registry::fixed_request_owners::RequestLookupOutcome::Matched))=lookup{registry.sources[current_slot]=Some(if registry.source_kinds[current_slot]==0{ResolvedResultSource::LoadCase(position)}else{ResolvedResultSource::Combination(position)});}
            else if lookup.is_some_and(|(_,outcome)|outcome==semio_framework_value_registry::fixed_request_owners::RequestLookupOutcome::Missing){return false;}
            else{if grant.maximum_copy_bytes<8{return false;}let position=lookup.map_or(0,|(position,_)|position);let candidate=if registry.source_kinds[current_slot]==0{snapshot.load_cases.get(position).map(|case|case.id.as_str())}else{snapshot.combinations.get(position).map(|combination|combination.id.as_str())};let lookup_grant=RetainedCloneGrant{maximum_copy_bytes:grant.maximum_copy_bytes-8,..grant};if let Ok(step)=registry.requests.source_lookup_step(owner,version,candidate,lookup_grant){progress=step.progress;if progress!=Default::default(){registry.request_cursor=(current_slot+1)%SESSION_ACTIVE_CAPACITY;progress.copied_bytes+=8;}}return false;}
        }else{registry.sources[current_slot]=None;}
        registry.request_cursor = (current_slot + 1) % SESSION_ACTIVE_CAPACITY;
        registry.snapshot_owners[app_slot] = Some(owner);
        if registry.source_apps[current_slot].is_some_and(|app| app != render.app_instance_id) { return false; }
        if let Some(current) = registry.current[current_slot].filter(|current| current.matches(render)) {
            let Ok(owner) = registry.shells[current.shell as usize].try_borrow() else { return false };
            if owner.as_ref().is_some_and(|state| state.source == registry.sources[current_slot]) { return false }
        }
        let previous = match registry.current[current_slot] {
            Some(current) if current.app_instance_id != render.app_instance_id => return false,
            Some(current) => Some(current),
            None => None,
        };
        if let Some(pending) = registry.pending[current_slot] {
            if pending.app_instance_id != render.app_instance_id {
                return false;
            }
            if pending.identity.base_revision == render.base_revision && pending.identity.generation == render.generation && pending.identity.canonical_base_revision == render.canonical_base_revision {
                return true;
            }
            registry.pending[current_slot] = None;
            registry.release_credit(pending.shell);
            registry.release(pending.shell);
        }
        if previous.is_some() && !registry.retiring.iter().any(Option::is_none) {
            return false;
        }
        let matches_render = |pending: PendingSnapshotAdmission| {
            pending.app_instance_id == render.app_instance_id && pending.render.base_revision == render.base_revision && pending.render.generation == render.generation && pending.render.canonical_base_revision == render.canonical_base_revision
        };
        if let Some(fault) = registry.preflight_fault[current_slot] {
            if fault.app_instance_id == render.app_instance_id && fault.render.base_revision == render.base_revision && fault.render.generation == render.generation && fault.render.canonical_base_revision == render.canonical_base_revision {
                return false;
            }
            registry.preflight_fault[current_slot] = None;
        }
        if !registry.preflight[current_slot].is_some_and(matches_render) {
            registry.preflight[current_slot] = Some(PendingSnapshotAdmission { app_instance_id: render.app_instance_id, render, cursor: SnapshotAdmissionCursor::new() });
        }
        let completed = {
            let preflight = registry.preflight[current_slot].as_mut().expect("matching FEM preflight retained");
            let mut outcome = Ok(false);
            for _ in 0..SESSION_PREFLIGHT_UNITS_PER_OPPORTUNITY.min(grant.maximum_items).min(grant.maximum_copy_bytes/64) {
                progress.copied_items+=1;progress.copied_bytes+=64;
                outcome = preflight.cursor.step_one(snapshot);
                if outcome != Ok(false) {
                    break;
                }
            }
            match outcome {
                Ok(completed) => completed,
                Err(detail) => {
                    registry.preflight[current_slot] = None;
                    registry.preflight_fault[current_slot] = Some(PendingSnapshotFault { app_instance_id: render.app_instance_id, render, detail: std::str::from_utf8(detail).unwrap_or("fem2d.session-preflight-fault"), emitted: false });
                    return false;
                }
            }
        };
        if !completed {
            return false;
        }
        let preflight = registry.preflight[current_slot].take().expect("completed FEM preflight retained");
        let (process_items, process_bytes) = match preflight.cursor.process_credit() {
            Ok(credit) => credit,
            Err(detail) => {
                registry.preflight_fault[current_slot] = Some(PendingSnapshotFault { app_instance_id: render.app_instance_id, render, detail: std::str::from_utf8(detail).unwrap_or("fem2d.session-process-credit-fault"), emitted: false });
                return false;
            }
        };
        let Some(shell) = registry.allocate() else { return false };
        if !registry.reserve_credit(shell, process_items, process_bytes) {
            registry.release(shell);
            return false;
        }
        let Some(counter) = registry.next_job.checked_add(1).filter(|counter| *counter <= FEM2D_JOB_COUNTER_MAXIMUM) else {
            registry.release_credit(shell);
            registry.release(shell);
            return false;
        };
        registry.next_job = counter;
        let job = FEM2D_JOB_TAG | counter;
        let identity = MountedIdentity { app_instance_id: render.app_instance_id, base_revision: render.base_revision, generation: render.generation, canonical_base_revision: render.canonical_base_revision, operation: OperationId(job), job };
        registry.pending[current_slot] = Some(PendingAdmission { app_instance_id: render.app_instance_id, shell, identity, admitted_items: process_items });
        registry.shell_requests[shell as usize] = Some(owner);
        true
    });
    semio_plugin::MountedSnapshotReadPreparation{ready,progress}
}

/// 🪪️ Physical namespace, complete id, family and mode index own the scheduler identity.
#[cfg(test)]
pub fn result_request_key(source: Option<semio_s_fem_analyses_model::ResultSourceIdentity<'_>>, family: semio_s_fem_app_surface::ResultMode, index: usize) -> Option<RequestKey> {
    let source = if family == semio_s_fem_app_surface::ResultMode::Modal { None } else { source };
    let family = match family { semio_s_fem_app_surface::ResultMode::Static => "static", semio_s_fem_app_surface::ResultMode::Modal => "modal", semio_s_fem_app_surface::ResultMode::Buckling => "buckling" };
    let index = if family == "static" { 0 } else { index };
    if let Some(source)=source { semio_s_fem_analyses_model::validate_result_source_parts(source.kind,source.id).ok()?; }
    RequestKey::from_segments(&[family.as_bytes(), &(index as u64).to_le_bytes(), source.map_or("none", |source|source.kind).as_bytes(), source.map_or("none", |source|source.id).as_bytes()])
}

#[cfg(test)]
pub(super) fn resolved_source(snapshot:&Fem2dSnapshot,source:Option<semio_s_fem_analyses_model::ResultSourceIdentity<'_>>)->Option<Option<ResolvedResultSource>>{match source{None=>Some(None),Some(source)if source.kind=="loadCase"=>snapshot.load_cases.iter().position(|case|case.id==source.id).map(|index|Some(ResolvedResultSource::LoadCase(index))),Some(source)if source.kind=="combination"=>snapshot.combinations.iter().position(|case|case.id==source.id).map(|index|Some(ResolvedResultSource::Combination(index))),Some(_)=>None}}

pub(super) fn prepare_result_demand(registry:&mut MountedRegistry,render:AppRenderOperationContext,consumer:ConsumerKey,window:&str,source:Option<semio_s_fem_analyses_model::ResultSourceIdentity<'_>>,family:semio_s_fem_app_surface::ResultMode,index:usize,version:semio_framework_value_registry::fixed_request_owners::RequestCandidateVersion,grant:RetainedCloneGrant)->RetainedCloneProgress{
 let source=if family==semio_s_fem_app_surface::ResultMode::Modal{None}else{source};let index=if family==semio_s_fem_app_surface::ResultMode::Static{0}else{index};
 let Some(app)=registry.app_slots.lookup(render.app_instance_id)else{let bytes=size_of::<u32>()+size_of::<semio_framework_value_registry::fixed_key_slots::FixedKeySlot>();if grant.maximum_items==0||grant.maximum_copy_bytes<bytes||grant.maximum_depth==0{return Default::default();}if registry.app_slots.claim(render.app_instance_id).is_none(){return Default::default();}return RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()};};
 let consumer_index=registry.requests.consumer_index(render.app_instance_id,consumer);
 if consumer==ConsumerKey::Model&&consumer_index.is_none(){return registry.requests.claim_consumer_controlled(render.app_instance_id,consumer,grant).map_or(Default::default(),|step|step.progress);}
 if consumer!=ConsumerKey::Model&&consumer_index.is_none_or(|index|registry.requests.consumer_name(index).is_none()){return registry.requests.prepare_consumer(render.app_instance_id,consumer,window,grant).map_or(Default::default(),|step|step.progress);}
 let family_name=match family{semio_s_fem_app_surface::ResultMode::Static=>"static",semio_s_fem_app_surface::ResultMode::Modal=>"modal",semio_s_fem_app_surface::ResultMode::Buckling=>"buckling"};let index_bytes=(index as u64).to_le_bytes();let segments=[family_name.as_bytes(),index_bytes.as_slice(),source.map_or("none",|source|source.kind).as_bytes(),source.map_or("none",|source|source.id).as_bytes()];
 let Some(key)=registry.requests.selector(render.app_instance_id,consumer,version)else{return registry.requests.prepare_selector(render.app_instance_id,consumer,version,&segments,grant).map_or(Default::default(),|step|step.progress);};
 let candidate=registry.requests.binding(render.app_instance_id,consumer);if candidate.is_none_or(|owner|registry.requests.key(owner).is_none_or(|(_,current)|current!=key)){
  let Some(step)=registry.requests.stage_controlled(render.app_instance_id,consumer,key,grant)else{return Default::default();};if step.admission.fresh{let slot=step.admission.owner.index();registry.source_apps[slot]=Some(render.app_instance_id);registry.source_kinds[slot]=source.map_or(2,|source|if source.kind=="loadCase"{0}else{1});registry.families[slot]=family;registry.mode_indices[slot]=index;registry.request_cancelled[slot]=false;}if consumer==ConsumerKey::Model{registry.model_requests[app.index()]=Some(key);}return step.progress;
 }
 let consumer_index=consumer_index.unwrap();if registry.verified_sources[consumer_index]!=Some((version,key)){if source.is_none(){registry.verified_sources[consumer_index]=Some((version,key));}else{match registry.requests.prepare_request(render.app_instance_id,key,source.map_or("none",|source|source.id),grant){Ok(step)=>{if step.ready{registry.verified_sources[consumer_index]=Some((version,key));}return step.progress;},Err(_)=>return Default::default()}}}
    let owner = candidate.unwrap();
    if registry.requests.live_binding(render.app_instance_id, consumer) != Some(owner) {
        let app_slot = app.index();
        let refresh = matches!(consumer, ConsumerKey::Window(_)) && !registry.ui_refresh_pending[app_slot]
            && (registry.current[owner.index()].is_some_and(|current| current.matches(render))
                || registry.requests.terminal(owner, source_version(render)).is_some());
        let bytes = if refresh { size_of::<bool>() } else { 0 };
        let Some(maximum_copy_bytes) = grant.maximum_copy_bytes.checked_sub(bytes) else { return Default::default() };
        let control = RetainedCloneGrant { maximum_copy_bytes, ..grant };
        let Some(mut step) = registry.requests.admit_controlled(render.app_instance_id, consumer, key, control) else { return Default::default() };
        if refresh {
            registry.ui_refresh_pending[app_slot] = true;
            step.progress.copied_bytes += bytes;
        }
        return step.progress;
    }
    Default::default()
}

/// 🧭️ Committed window partitions and source revisions admit one fair original preparation frontier.
pub fn prepare_snapshot_read(render:AppRenderOperationContext,snapshot:&Fem2dSnapshot,windows:&semio_plugin::WindowConfigOwnerRegistry,view:Option<&semio_plugin::ViewModel>,grant:RetainedCloneGrant)->semio_plugin::MountedSnapshotReadPreparation{
 if render.app_instance_id==0||grant.maximum_items==0||grant.maximum_depth==0{return Default::default();}
 let departure=retain_result_windows(render,windows,view,grant);if departure!=Default::default(){return semio_plugin::MountedSnapshotReadPreparation{ready:false,progress:departure};}
 let progress=MOUNTED.with(|registry|{let mut registry=registry.borrow_mut();let count=view.map_or(1,|view|view.window_instances.len()+1);for _ in 0..count{let index=registry.consumer_cursor%count;registry.consumer_cursor=(index+1)%count;if index==0{let progress=prepare_result_demand(&mut registry,render,ConsumerKey::Model,"model",snapshot.load_cases.first().map(|case|semio_s_fem_analyses_model::ResultSourceIdentity{kind:"loadCase",id:&case.id}),semio_s_fem_app_surface::ResultMode::Static,0,semio_framework_value_registry::fixed_request_owners::RequestCandidateVersion{source:source_version(render),consumer_generation:0,consumer_revision:[0;32]},grant);if progress!=Default::default(){return progress;}}else{let Some(window)=view.and_then(|view|view.window_instances.get(index-1))else{continue;};let Some(authority)=windows.borrow(&window.window_kind_id,&window.id)else{continue;};let Some(config)=authority.get::<semio_s_artifact_fem_2d_results_state::config::Fem2dResultsWindowConfigOwner>()else{continue;};let source=match config.result_source_id.as_deref(){Some(id)=>match semio_s_fem_analyses_model::borrow_result_source_identity(id){Ok(source)=>Some(source),Err(_)=>continue},None=>snapshot.load_cases.first().map(|case|semio_s_fem_analyses_model::ResultSourceIdentity{kind:"loadCase",id:&case.id})};let progress=prepare_result_demand(&mut registry,render,ConsumerKey::Window(authority.authority),window.id.as_str(),source,config.result_mode,semio_s_fem_app_surface::supported_mode_index(config.result_mode,config.result_mode_index,snapshot.analysis.modal_count,snapshot.analysis.buckling_count) as usize,semio_framework_value_registry::fixed_request_owners::RequestCandidateVersion{source:source_version(render),consumer_generation:authority.generation,consumer_revision:authority.revision},grant);if progress!=Default::default(){return progress;}}}Default::default()});
 if progress!=Default::default(){return semio_plugin::MountedSnapshotReadPreparation{ready:false,progress};}prepare_snapshot_admission(render,snapshot,grant)
}

/// 🪟️ Original committed partition identities prune departed consumers before request retirement.
pub fn retain_result_windows(render:AppRenderOperationContext,windows:&semio_plugin::WindowConfigOwnerRegistry,view:Option<&semio_plugin::ViewModel>,grant:RetainedCloneGrant)->RetainedCloneProgress{MOUNTED.with(|registry|{let mut registry=registry.borrow_mut();for index in 0..SESSION_CONSUMER_CAPACITY{let Some((scope,consumer))=registry.requests.consumer_at(index)else{continue;};let ConsumerKey::Window(identity)=consumer else{continue;};if scope!=render.app_instance_id{continue;}let live=view.is_some_and(|view|view.window_instances.iter().any(|window|windows.borrow(&window.window_kind_id,&window.id).is_some_and(|authority|authority.authority==identity)));if !live{if let Some(step)=registry.requests.remove_consumer_controlled(scope,consumer,grant){registry.verified_sources[index]=None;return step.progress;}}}Default::default()})}

pub(super) fn reconcile_effects(registry: &mut MountedRegistry, app: u32, continuation: impl FnOnce(&mut MountedRegistry) -> Vec<Effect>) -> Vec<Effect> {
    let mut cancellations = Vec::new();
    for index in 0..SESSION_ACTIVE_CAPACITY {
        let Some((owner, scope, _)) = registry.requests.at(index) else { continue };
        if scope != app || registry.requests.references(owner) != 0 || registry.request_cancelled[index] { continue; }
        if let Some(current) = registry.current[index] {
            registry.requests.record_terminal(owner, identity_version(current.identity), current.identity.job, semio_framework_value_registry::fixed_request_owners::RequestTerminalKind::Cancelled);
            registry.request_cancelled[index] = true;
            cancellations.push(Effect::CancelJob { job: current.identity.job });
        }
    }
    cancellations.extend(continuation(registry));
    cancellations
}

/// 🔁️ Reconciles one live store revision and returns the exact retained job effects.
pub fn reconcile(doc: &semio_plugin::ArtifactPendingView<'_, Fem2dSnapshot>) -> Vec<Effect> {
    let render = doc.render_operation();
    if render.app_instance_id == 0 {
        return Vec::new();
    }
    MOUNTED.with(|registry| {
        let mut registry = registry.borrow_mut();
        reconcile_effects(&mut registry, render.app_instance_id, |registry| {
        let Some(app_slot) = registry.app_slots.lookup(render.app_instance_id).map(|slot| slot.index()) else { return Vec::new() };
        let Some(owner) = registry.snapshot_owners[app_slot].filter(|owner| registry.requests.key(*owner).is_some_and(|(scope, _)| scope == render.app_instance_id) && registry.requests.ready(*owner)) else { return Vec::new() };
        let current_slot = owner.index();
        if let Some(fault) = registry.preflight_fault[current_slot].as_mut().filter(|fault| {
            fault.app_instance_id == render.app_instance_id && fault.render.base_revision == render.base_revision && fault.render.generation == render.generation && fault.render.canonical_base_revision == render.canonical_base_revision
        }) {
            if !fault.emitted {
                fault.emitted = true;
                return vec![Effect::Notify { message: fault.detail.to_string() }];
            }
            return Vec::new();
        }
        if let Some(current) = registry.current[current_slot].as_mut().filter(|current| current.app_instance_id == render.app_instance_id && current.matches(render)) {
            if current.spawn.take_repeat() {
                let mut effects: Vec<Effect> = current.spawn.replaces().map(|job| Effect::CancelJob { job }).into_iter().collect();
                effects.push(Effect::SpawnJob { job: current.identity.job, kind: FEM2D_MOUNTED_JOB_KIND.to_string(), input: encode_input(current.shell, current.identity), placement: JobPlacement::Isolated });
                return effects;
            }
            if current.spawn.take_exhausted_notice() {
                return vec![Effect::Notify { message: semio_plugin::SPAWN_REFUSED_CODE.to_string() }];
            }
        }
        let previous = if let Some(current) = registry.current[current_slot] {
            if current.app_instance_id != render.app_instance_id {
                return Vec::new();
            }
            if current.matches(render) {
                let Ok(owner) = registry.shells[current.shell as usize].try_borrow() else { return Vec::new() };
                if owner.as_ref().is_some_and(|state| state.source == registry.sources[current_slot]) { return Vec::new() }
            }
            if !registry.retiring.iter().any(Option::is_none) {
                return Vec::new();
            }
            Some(current)
        } else {
            None
        };
        let Some(pending) = registry.pending[current_slot].filter(|pending| {
            pending.app_instance_id == render.app_instance_id && pending.identity.base_revision == render.base_revision && pending.identity.generation == render.generation && pending.identity.canonical_base_revision == render.canonical_base_revision
        }) else {
            return Vec::new();
        };
        let shell = pending.shell;
        let snapshot = match doc.take_snapshot_read() {
            Ok(snapshot) => snapshot,
            Err(_) => return Vec::new(),
        };
        let snapshot_fingerprint = registry.fingerprint_memo.filter(|(revision, _)| *revision == render.canonical_base_revision).map_or_else(|| snapshot.physics_fingerprint(), |(_, fingerprint)| fingerprint);
        registry.pending[current_slot] = None;
        let previous_valid = previous.and_then(|previous| {
            let owner = registry.shells[previous.shell as usize].try_borrow().ok()?;
            if owner.as_ref().is_some_and(|state| state.visual.validated_final) { Some(previous.shell) } else { previous.previous_valid }
        });
        if let Some(previous) = previous {
            assert!(registry.retain_retirement(previous.shell, previous.app_instance_id), "retirement slot was preflighted under the registry owner");
            if let Ok(shell) = registry.shells[previous.shell as usize].try_borrow() {
                if let Some(state) = shell.as_ref() {
                    state.cancel.cancel_now();
                }
            }
            registry.requests.record_terminal(owner,identity_version(previous.identity),previous.identity.job,semio_framework_value_registry::fixed_request_owners::RequestTerminalKind::Cancelled);
            registry.current[current_slot] = None;
        }
        let identity = pending.identity;
        let job = identity.job;
        assert!(registry.requests.begin_execution(owner,identity_version(identity),job), "only the original verified request admits one current job");
        let mut state = MountedState::new(identity, snapshot, pending.admitted_items);
        state.source = registry.sources[current_slot];
        state.family = registry.families[current_slot];
        state.mode_index = registry.mode_indices[current_slot];
        *registry.shells[shell as usize].borrow_mut() = Some(state);
        registry.current[current_slot] = Some(CurrentSession { app_instance_id: render.app_instance_id, shell, identity, previous_valid, bound: RevisionBinding::of_identity(identity), fingerprint: snapshot_fingerprint, spawn: semio_plugin::SpawnAck::emitted_replacing(previous.map(|previous| previous.identity.job)) });
        let mut effects = Vec::with_capacity(2);
        if let Some(previous) = previous {
            effects.push(Effect::CancelJob { job: previous.identity.job });
        }
        effects.push(Effect::SpawnJob { job, kind: FEM2D_MOUNTED_JOB_KIND.to_string(), input: encode_input(shell, identity), placement: JobPlacement::Isolated });
        effects
        })
    })
}

/// 📊️ Borrows physical fields from the addressed source and generation without running a solver in render.
pub struct MountedFieldsView<'a> {
    pub progress: &'a Fem2dLiveVisual,
    pub fields: &'a semio_s_fem_analyses_model::AssemblyOrder<NodeLiveField>,
    assembly: Option<&'a AssemblyCsrBuild>,
    pub retained: bool,
    pub stale: bool,
    pub eigenvalue: Option<f64>,
    pub mode_shape_peak: f64,
    pub eigen_outcome: semio_s_fem_analyses::EigenOutcome,
    family: semio_s_fem_app_surface::ResultMode,
    mode_index: usize,
    source: Option<ResolvedResultSource>,
}

impl MountedFieldsView<'_> {
    /// 📍️ Walks the retained analysis positions and the matching prefix of published fields.
    pub fn model_nodes(&self) -> impl Iterator<Item = (&str, [f64; 2], Option<&NodeLiveField>)> + '_ {
        let mut fields = self.fields.iter().fuse();
        (0..).map_while(move |index| {
            let node = self.assembly?.model_node(index)?;
            let field = fields.next().filter(|field| field.node_id == node.id);
            Some((node.id.as_str(), [node.pos[0], node.pos[1]], field))
        })
    }

    /// 🔺️ Walks only the plane triangles in the same retained analysis model as the fields.
    pub fn model_triangles(&self) -> impl Iterator<Item = [&str; 3]> + '_ {
        (0..)
            .map_while(move |index| self.assembly?.model_element(index))
            .filter_map(|element| match element {
                semio_s_fem_static::Elements::Tri3Cst(triangle) => Some(triangle.nodes.each_ref().map(String::as_str)),
                _ => None,
            })
    }

    /// 🧭️ Checks the live binding against the selected analysis while a replacement request is prepared.
    pub fn matches_selection(&self, snapshot: &Fem2dSnapshot, family: semio_s_fem_app_surface::ResultMode, mode_index: usize, source: Option<&str>) -> bool {
        if self.family != family || self.mode_index != mode_index {
            return false;
        }
        if family == semio_s_fem_app_surface::ResultMode::Modal {
            return true;
        }
        if let Some(source) = source {
            let Ok(source) = semio_s_fem_analyses_model::borrow_result_source_identity(source) else { return false; };
            match self.source {
                Some(ResolvedResultSource::LoadCase(index)) => source.kind == "loadCase" && snapshot.load_cases.get(index).is_some_and(|case| case.id.as_str() == source.id),
                Some(ResolvedResultSource::Combination(index)) => source.kind == "combination" && snapshot.combinations.get(index).is_some_and(|combination| combination.id.as_str() == source.id),
                None => false,
            }
        } else {
            self.source == snapshot.load_cases.first().map(|_| ResolvedResultSource::LoadCase(0))
        }
    }
}

/// 🧊️ Which retained generation a results frame draws and whether it still awaits the bound revision's solve.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FieldsGeneration {
    pub previous: bool,
    pub stale: bool,
}

/// 🧊️ A revision change never blanks the view: the last bound generation stays drawn, marked stale, until the new one binds.
pub fn fields_generation(matches_revision: bool, current_final: bool, previous_final: bool) -> FieldsGeneration {
    FieldsGeneration { previous: previous_final && !current_final, stale: !matches_revision }
}

/// 👁️ Lends the live fields of the window's binding, keeping the previous revision's generation visible (stale) until the new solve binds.
pub fn with_live_fields<R>(render: AppRenderOperationContext, authority: Option<semio_plugin::WindowConfigAuthorityIdentity>, read: impl FnOnce(Option<MountedFieldsView<'_>>) -> R) -> R {
    let shells = MOUNTED.with(|registry| {
        let registry = registry.borrow();
        let owner = registry.requests.live_binding(render.app_instance_id, ConsumerKey::Window(authority?))?;
        let current = registry.current[owner.index()]?;
        if current.app_instance_id != render.app_instance_id { return None; }
        let matches = current.matches(render);
        Some((registry.shells[current.shell as usize].clone(), current.previous_valid.map(|shell| registry.shells[shell as usize].clone()), matches))
    });
    let Some((shell, previous, matches)) = shells else { return read(None); };
    let Ok(owner) = shell.try_borrow() else { return read(None); };
    let Some(current) = owner.as_ref() else { return read(None); };
    let previous = previous.as_ref().and_then(|owner| owner.try_borrow().ok());
    let previous = previous.as_ref().and_then(|owner| owner.as_ref());
    let generation = fields_generation(matches, current.visual.validated_final, previous.is_some_and(|state| state.visual.validated_final));
    let fields = previous.filter(|_| generation.previous).unwrap_or(current);
    read(Some(MountedFieldsView {
        progress: &current.visual,
        fields: &fields.visual.fields,
        assembly: fields.csr_build.as_ref(),
        retained: generation.previous,
        stale: generation.stale,
        eigenvalue: fields.visual.validated_final.then_some(fields.eigenvalue).flatten(),
        mode_shape_peak: fields.mode_shape_peak,
        eigen_outcome: fields.eigen_outcome,
        family: current.family,
        mode_index: current.mode_index,
        source: current.source,
    }))
}

/// 👁️ Borrows the immutable generation-exact mounted visual lease only while the renderer adopts it.
pub fn with_live_visual<R>(render: Option<AppRenderOperationContext>, build: impl FnOnce(Option<&Fem2dMountedVisualLease>) -> R) -> R {
    let Some(render) = render else { return build(None) };
    let shell = MOUNTED.with(|registry| {
        let registry = registry.borrow();
        let app = registry.app_slots.lookup(render.app_instance_id)?.index();
        let key = registry.model_requests[app]?;
        let current = registry.current[registry.requests.lookup(render.app_instance_id, key)?.index()]?;
        if !current.matches(render) {
            return None;
        }
        Some((registry.shells[current.shell as usize].clone(), current.identity))
    });
    let Some((shell, identity)) = shell else { return build(None) };
    let Ok(owner) = shell.try_borrow() else { return build(None) };
    build(owner.as_ref().and_then(|state| state.visual_current.as_ref()).filter(|lease| lease.matches(identity.app_instance_id, identity.base_revision.0, identity.generation.0)))
}

fn retirable_shell(registry: &MountedRegistry, index: usize, app: u32) -> bool {
    registry.retiring[index].is_some_and(|entry| {
        entry.app_instance_id == app && !registry.current.iter().flatten().any(|current| current.previous_valid == Some(entry.shell))
    })
}

fn next_retirement(registry: &MountedRegistry, app: u32) -> Option<usize> {
    (0..registry.retiring.len()).find(|&index| retirable_shell(registry, index, app))
}

/// ⏳️ Whether this app has an unretained shell whose shared visual slots can be returned.
pub(super) fn visual_slot_retirement_pending(registry: &MountedRegistry, app: u32) -> bool {
    next_retirement(registry, app).is_some()
}

pub(super) fn advance_visual_slot_retirement(app: u32, cx: &mut StepContext<'_>) -> Option<Result<PluginLifecycleStep, PluginLifecycleFailure>> {
    if !MOUNTED.with(|registry| visual_slot_retirement_pending(&registry.borrow(), app)) { return None; }
    let grant = cx.retained_grant();
    let grant = RetainedCloneGrant { maximum_items: grant.maximum_items.min(1), ..grant };
    Some(maintenance_step(app, cx, grant))
}

fn detached_request(registry: &MountedRegistry, app: u32) -> Option<semio_framework_value_registry::fixed_key_slots::FixedKeySlot> {
    (0..SESSION_ACTIVE_CAPACITY).find_map(|index| {
        let (owner, scope, _) = registry.requests.at(index)?;
        (scope == app && registry.requests.references(owner) == 0).then_some(owner)
    })
}

fn retire_one(app_instance_id: u32, cx: &mut StepContext<'_>, grant: RetainedCloneGrant) -> Result<PluginLifecycleStep, PluginLifecycleFailure> {
    MOUNTED.with(|registry| {
        let mut registry = registry.borrow_mut();
        let Some(index) = next_retirement(&registry, app_instance_id)
        else {
            return Ok(PluginLifecycleStep::Complete(RetainedCloneProgress::default()));
        };
        let shell = registry.retiring[index].expect("matched retirement shell").shell;
        let step = {
            let mut owner = match registry.shells[shell as usize].try_borrow_mut() {
                Ok(owner) => owner,
                Err(_) => return Ok(PluginLifecycleStep::Blocked { reason: "mounted FEM job owner is checked out by its worker turn" }),
            };
            let Some(state) = owner.as_mut() else { return Ok(PluginLifecycleStep::Blocked { reason: "mounted FEM retirement lost its original child owner" })};
            if state.identity.app_instance_id != app_instance_id { return Ok(PluginLifecycleStep::Blocked { reason: "mounted FEM retirement child app affinity changed" })}
            state.close_step(cx, grant)?
        };
        if matches!(step, PluginLifecycleStep::Complete(_)) {
            let terminal = registry.shells[shell as usize].try_borrow().is_ok_and(|owner| owner.as_ref().is_some_and(MountedState::terminal_is_empty));
            if !terminal {
                return Ok(PluginLifecycleStep::Blocked { reason: "mounted FEM job reported a false terminal shell" });
            }
            *registry.shells[shell as usize].borrow_mut() = None;
            registry.retiring[index] = None;
            registry.release_credit(shell);
            registry.release(shell);
            return Ok(session_pending(1, 0));
        }
        Ok(step)
    })
}

/// 🛠 Reports retirement work while the live app and its current result remain mounted.
pub fn maintenance_pending(app_instance_id: u32) -> bool {
    MOUNTED.with(|registry| {
        let registry = registry.borrow();
        detached_request(&registry, app_instance_id).is_some()
            || next_retirement(&registry, app_instance_id).is_some()
            || (0..SESSION_CONSUMER_CAPACITY).any(|index| {
                registry.requests.consumer_retiring(index) && registry.requests.consumer_at(index).is_some_and(|(scope, _)| scope == app_instance_id)
            })
    })
}

pub fn maintenance_step(app_instance_id: u32, cx: &mut StepContext<'_>, grant: RetainedCloneGrant) -> Result<PluginLifecycleStep, PluginLifecycleFailure> {
    if !maintenance_pending(app_instance_id) { return Ok(PluginLifecycleStep::Complete(RetainedCloneProgress::default())); }
    semio_plugin::app::original_lifecycle_step(cx, grant, owner_demands(app_instance_id, true)?, |cx, grant| {
        let step = if let Some(progress) = MOUNTED.with(|registry| registry.borrow_mut().requests.retire_consumer_step(app_instance_id, grant)) {
            PluginLifecycleStep::Progress(progress)
        } else {
            let owner = MOUNTED.with(|registry| detached_request(&registry.borrow(), app_instance_id));
            if let Some(owner) = owner { close_request_step(app_instance_id, owner, cx, grant)? } else { retire_one(app_instance_id, cx, grant)? }
        };
        Ok((step, !maintenance_pending(app_instance_id)))
    })
}

/// 📏️ Quotes the next close or maintenance turn: one owner release bounded by the largest session owner.
pub fn close_demands(app_instance_id: u32) -> Result<RetirementDemand, ValueError> {
    owner_demands(app_instance_id, false)
}

/// 📑 Quotes the mounted owners that are eligible to retire during live maintenance.
pub fn maintenance_demands(app_instance_id: u32) -> Result<RetirementDemand, ValueError> {
    if maintenance_pending(app_instance_id) { owner_demands(app_instance_id, true) } else { Ok(RetirementDemand::default()) }
}

fn owner_demands(app_instance_id: u32, maintenance: bool) -> Result<RetirementDemand, ValueError> {
    MOUNTED.with(|registry| {
        let registry = registry.borrow();
        let mut demand = RetirementDemand { copy_bytes: SESSION_CLOSE_COPY_BYTES, release_bytes: SESSION_CLOSE_RELEASE_BYTES, depth: SESSION_CLOSE_DEPTH, ..Default::default() };
        let retiring_shell = next_retirement(&registry, app_instance_id)
            .and_then(|index| registry.retiring[index]).map(|entry| usize::from(entry.shell));
        for (index, shell) in registry.shells.iter().enumerate() {
            if maintenance && retiring_shell != Some(index) { continue; }
            if let Ok(owner) = shell.try_borrow() {
                if let Some(state) = owner.as_ref().filter(|state| state.identity.app_instance_id == app_instance_id) { state.child_close_demands(&mut demand)?; }
            }
        }
        Ok(demand)
    })
}

pub(super) fn merge_close_demand(total: &mut RetirementDemand, child: RetirementDemand) {
    total.copy_bytes = total.copy_bytes.max(child.copy_bytes);
    total.capacity_bytes = total.capacity_bytes.max(child.capacity_bytes);
    total.release_bytes = total.release_bytes.max(child.release_bytes);
    total.depth = total.depth.max(child.depth);
}

fn close_request_step(app_instance_id: u32, lease: semio_framework_value_registry::fixed_key_slots::FixedKeySlot, cx: &mut StepContext<'_>, grant: RetainedCloneGrant) -> Result<PluginLifecycleStep, PluginLifecycleFailure> {
    if grant.maximum_items == 0 { return Ok(session_pending(0, 0)); }
    MOUNTED.with(|registry| {
        let mut registry = registry.borrow_mut();
        if registry.requests.key(lease).is_none_or(|(scope, _)| scope != app_instance_id) || registry.requests.references(lease) != 0 { return Ok(PluginLifecycleStep::Blocked { reason: "mounted FEM request is still referenced or its original lease changed" }); }
        let slot = lease.index();
        if registry.source_apps[slot] == Some(app_instance_id) {
            let bytes = size_of::<Option<ResolvedResultSource>>();
            if bytes > grant.maximum_release_bytes { return Ok(session_pending(0, 0)); }
            registry.sources[slot] = None;
            registry.source_apps[slot] = None;
            return Ok(session_pending(1, bytes));
        }
        if registry.preflight_fault[slot].is_some_and(|fault| fault.app_instance_id == app_instance_id) {
            registry.preflight_fault[slot] = None;
            return Ok(session_pending(1, size_of::<PendingSnapshotFault>()));
        }
        if registry.preflight[slot].is_some_and(|preflight| preflight.app_instance_id == app_instance_id) {
            registry.preflight[slot] = None;
            return Ok(session_pending(1, size_of::<PendingSnapshotAdmission>()));
        }
        if let Some(pending) = registry.pending[slot].filter(|pending| pending.app_instance_id == app_instance_id) {
            registry.pending[slot] = None;
            registry.release_credit(pending.shell);
            registry.release(pending.shell);
            return Ok(session_pending(1, INPUT_BYTES));
        }
        if let Some(current) = registry.current[slot].filter(|current| current.app_instance_id == app_instance_id) {
            if !registry.retain_retirement(current.shell, current.app_instance_id) {
                return Ok(PluginLifecycleStep::Blocked { reason: "mounted FEM retirement arena is saturated" });
            }
            if let Ok(owner) = registry.shells[current.shell as usize].try_borrow() {
                if let Some(state) = owner.as_ref() {
                    state.cancel.cancel_now();
                }
            }
            registry.current[slot] = None;
            return Ok(session_pending(1, 0));
        }
        drop(registry);
        let step = retire_one(app_instance_id, cx, grant)?;
        if !matches!(step, PluginLifecycleStep::Complete(_)) { return Ok(step)}
        let children_remain = MOUNTED.with(|registry| registry.borrow().shell_requests.iter().any(|owner| *owner == Some(lease)));
        if children_remain { return Ok(PluginLifecycleStep::Blocked { reason: "mounted FEM request still owns its original child shell" }); }
        let copy_bytes = size_of::<RequestKey>() * 2 + size_of::<semio_framework_value_registry::fixed_key_slots::FixedKeySlot>() * 2 + size_of::<Option<u32>>() + size_of::<usize>() * 2 + size_of::<bool>();
        if grant.maximum_copy_bytes < copy_bytes || grant.maximum_depth == 0 { return Ok(session_pending(0, 0))}
        if let Some(progress)=MOUNTED.with(|registry|registry.borrow_mut().requests.retire_request_step(lease,grant)){return Ok(PluginLifecycleStep::Progress(progress));}
        MOUNTED.with(|registry| {
            let mut registry = registry.borrow_mut();
            let retry = registry.requests.key(lease).is_some_and(|(scope, key)| scope == app_instance_id && registry.requests.has_selector(scope, key));
            assert!(registry.requests.release(lease), "the original request claim remains live through child retirement");
            if retry { if let Some(app) = registry.app_slots.lookup(app_instance_id) { registry.retry_pending_effects[app.index()] = true; } }
            for selected in &mut registry.snapshot_owners { if *selected == Some(lease) { *selected = None; } }
        });
        Ok(PluginLifecycleStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: copy_bytes, ..Default::default() }))
    })
}

/// 🪦️ App close removes consumers before independently retiring their request children.
pub fn close_step(app_instance_id: u32, cx: &mut StepContext<'_>, grant: RetainedCloneGrant) -> Result<PluginLifecycleStep, PluginLifecycleFailure> {
    semio_plugin::app::original_lifecycle_step(cx, grant, close_demands(app_instance_id)?, |cx, grant| {
        let step = close_turn(app_instance_id, cx, grant)?;
        Ok((step, terminal_is_empty(app_instance_id)))
    })
}

fn close_turn(app_instance_id: u32, cx: &mut StepContext<'_>, grant: RetainedCloneGrant) -> Result<PluginLifecycleStep, PluginLifecycleFailure> {
    if grant.maximum_items == 0 { return Ok(session_pending(0, 0)); }
    if let Some(step)=MOUNTED.with(|registry|registry.borrow_mut().requests.remove_one_scoped_consumer_controlled(app_instance_id,grant)){return Ok(PluginLifecycleStep::Progress(step.progress));}
    if let Some(progress)=MOUNTED.with(|registry|registry.borrow_mut().requests.retire_consumer_step(app_instance_id,grant)){return Ok(PluginLifecycleStep::Progress(progress));}
    let owner = MOUNTED.with(|registry| { let registry = registry.borrow(); (0..SESSION_ACTIVE_CAPACITY).find_map(|index| { let (owner, scope, _) = registry.requests.at(index)?; (scope == app_instance_id).then_some(owner) }) });
    if let Some(owner) = owner { return Ok(close_request_step(app_instance_id, owner, cx, grant)?); }
    let step = retire_one(app_instance_id, cx, grant)?;
    if !matches!(step, PluginLifecycleStep::Complete(_)) { return Ok(step); }
    let copy_bytes = size_of::<RequestKey>() + size_of::<semio_framework_value_registry::fixed_key_slots::FixedKeySlot>() * 2 + size_of::<Option<u32>>() + size_of::<usize>() * 2 + size_of::<bool>() * 2;
    if grant.maximum_copy_bytes < copy_bytes || grant.maximum_depth == 0 { return Ok(session_pending(0, 0)); }
    MOUNTED.with(|registry| { let mut registry = registry.borrow_mut(); let Some(app) = registry.app_slots.lookup(app_instance_id) else { return Ok(PluginLifecycleStep::Complete(Default::default())); }; registry.model_requests[app.index()] = None; registry.snapshot_owners[app.index()] = None; registry.retry_pending_effects[app.index()] = false; registry.ui_refresh_pending[app.index()] = false; assert!(registry.app_slots.release(app_instance_id, app)); Ok(PluginLifecycleStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: copy_bytes, ..Default::default() })) })
}

pub fn terminal_is_empty(app_instance_id: u32) -> bool {
    MOUNTED.with(|registry| {
        let registry = registry.borrow();
        registry.app_slots.lookup(app_instance_id).is_none()
            && !registry.requests.has_consumer(app_instance_id)
            && (0..SESSION_ACTIVE_CAPACITY).all(|index|registry.requests.at(index).is_none_or(|(_,scope,_)|scope!=app_instance_id))
            && registry.retiring.iter().all(|entry| entry.is_none_or(|entry| entry.app_instance_id != app_instance_id))
    })
}
//#endregion 🎛️LiveMount
