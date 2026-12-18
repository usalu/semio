//! 🚀️ Session API of the FEM 3D session: the initialization, snapshot read, reconcile and the live visual and solver publication. See [`super`].

use super::*;
pub use semio_s_artifact_fem_3d_editor_visual_job::editor::fem3d::session::visual_job::{fem3d_snapshot_bundle, Fem3dFundedSnapshotWork, Fem3dSurfaceAdvance, Fem3dSurfaceDraw, Fem3dSurfaceDrawOrder, Fem3dSurfaceDrawPage, Fem3dSurfaceMeshAdvance, Fem3dSurfaceMeshBuild, Fem3dSurfaceSnapshotPlan, Fem3dSurfaceSnapshotPreflight, Fem3dSymbolPagesCopy};

use semio_s_artifact_fem_3d_editor_results_window::editor::fem3d::modes::edit::windows::results::{Fem3dLiveSession, Fem3dResultFields, Fem3dResultRequest, Fem3dResultSource};

//#region 💼️MountedSession
pub fn initialize() {
    MOUNTED.with(|registry| {
        let _ = registry.borrow().free_len;
    });
    semio_plugin::reactor::jobs::register_bounded_job_kind(FEM3D_MOUNTED_VISUAL_JOB_KIND, BoundedJobFactory { admit: job_admit, demands: job_demands });
    semio_plugin::register_spawn_refusal_observer(spawn_refused);
}

/// 🔔️ Takes the retry owed when retirement released a selected request key.
pub fn take_pending_effects_retry(app: u32) -> bool {
    MOUNTED.with(|registry| { let mut registry = registry.borrow_mut(); registry.app_slots.lookup(app).is_some_and(|slot| std::mem::take(&mut registry.retry_pending_effects[slot.index()])) })
}

/// 🖼️ Whether a completed rebind still owes an owned UI refresh.
pub fn mounted_ui_refresh_pending(app: u32) -> bool {
    MOUNTED.with(|registry| { let registry = registry.borrow(); registry.app_slots.lookup(app).is_some_and(|slot| registry.ui_refresh_pending[slot.index()]) })
}

/// 🔔️ Asks the host to render the app again: the finished pass of the adaptive loop is in the history the mesh panel reads.
pub(super) fn request_ui_refresh(app: u32) {
    MOUNTED.with(|registry| { let mut registry = registry.borrow_mut(); if let Some(slot) = registry.app_slots.lookup(app) { registry.ui_refresh_pending[slot.index()] = true; } })
}

/// 📬️ Acknowledges a rebind refresh only after the host has admitted its UI scope.
pub fn take_mounted_ui_refresh(app: u32) -> bool {
    MOUNTED.with(|registry| { let mut registry = registry.borrow_mut(); registry.app_slots.lookup(app).is_some_and(|slot| std::mem::take(&mut registry.ui_refresh_pending[slot.index()])) })
}

/// ⏳️ Whether a current result request awaits retirement of its exact owner.
pub fn deferred_retirement_pending(app: u32) -> bool { MOUNTED.with(|registry| registry.borrow().requests.has_closing_selector(app)) }

#[cfg(test)]
pub(super) fn current_identity(app_instance_id: u32) -> Option<Identity> {
    MOUNTED.with(|registry| {
        let registry = registry.borrow();
        registry.current.iter().flatten().find(|current| current.app_instance_id == app_instance_id).map(|current| current.identity)
    })
}

pub(super) fn identity_live(identity: Identity) -> bool { MOUNTED.with(|registry| registry.borrow().current.iter().flatten().any(|current| current.identity == identity)) }

pub(super) fn source_version(render: AppRenderOperationContext) -> semio_framework_value_registry::fixed_request_owners::RequestSourceVersion { semio_framework_value_registry::fixed_request_owners::RequestSourceVersion { base_revision: render.base_revision.0, generation: render.generation.0, canonical_revision: render.canonical_base_revision } }
pub(super) fn identity_version(identity: Identity) -> semio_framework_value_registry::fixed_request_owners::RequestSourceVersion { semio_framework_value_registry::fixed_request_owners::RequestSourceVersion { base_revision: identity.base_revision.0, generation: identity.generation.0, canonical_revision: identity.canonical_base_revision } }
pub(super) fn record_terminal(identity: Identity, kind: semio_framework_value_registry::fixed_request_owners::RequestTerminalKind) {
    MOUNTED.with(|registry| { let mut registry = registry.borrow_mut(); if let Some(slot) = registry.current.iter().position(|current| current.is_some_and(|current| current.identity == identity)) { if let Some((owner, _, _)) = registry.requests.at(slot) { registry.requests.record_terminal(owner, identity_version(identity), identity.job, kind); } } });
}

pub(super) type RequestKey = semio_framework_value_registry::fixed_request_owners::ContentRequestKey;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConsumerKey { Model, Window(semio_plugin::WindowConfigAuthorityIdentity), ToolRun { run: u64, generation: u32 } }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct PhysicalRequestSpec { pub(super) family: u8, pub(super) namespace: u8, pub(super) index: usize }
pub(super) fn physical_parts(snapshot: &Fem3dSnapshot, request: Fem3dResultRequest) -> Option<(PhysicalRequestSpec, &str)> {
    let family = if request.mode.is_some() { 1 } else if request.buckling.is_some() { 2 } else { 0 };
    let index = request.mode.or(request.buckling).unwrap_or(0);
    let (namespace, source) = if family == 1 { (2, "none") } else { match request.source { Fem3dResultSource::FirstCase => snapshot.load_cases.first().map_or((2, "none"), |case| (0, case.id.as_str())), Fem3dResultSource::Case(index) => (0, snapshot.load_cases.get(index)?.id.as_str()), Fem3dResultSource::Combination(index) => (1, snapshot.combinations.get(index)?.id.as_str()) } };
    let spec = PhysicalRequestSpec { family, namespace, index };
    Some((spec, source))
}
#[cfg(test)]
pub(super) fn request_key(snapshot: &Fem3dSnapshot, request: Fem3dResultRequest) -> Option<RequestKey> { let (spec, source) = physical_parts(snapshot, request)?; RequestKey::from_segments(&[&[spec.family], &[spec.namespace], &(spec.index as u64).to_le_bytes(), source.as_bytes()]) }
#[cfg(test)]
pub(super) fn resolve_physical_request(snapshot: &Fem3dSnapshot, spec: PhysicalRequestSpec, id: &str) -> Option<Fem3dResultRequest> {
    let source = if spec.namespace == 2 { Fem3dResultSource::FirstCase } else if spec.namespace == 0 { Fem3dResultSource::Case(snapshot.load_cases.iter().position(|case| case.id == id)?) } else { Fem3dResultSource::Combination(snapshot.combinations.iter().position(|case| case.id == id)?) };
    Some(Fem3dResultRequest { source, mode: (spec.family == 1).then_some(spec.index), buckling: (spec.family == 2).then_some(spec.index) })
}
#[cfg(test)]
pub(super) fn resolve_request(registry: &Registry, snapshot: &Fem3dSnapshot, owner: semio_framework_value_registry::fixed_key_slots::FixedKeySlot) -> Option<Fem3dResultRequest> { resolve_physical_request(snapshot, registry.request_specs[owner.index()]?, registry.requests.request_name(owner)?) }
pub(super) fn prepare_result_demand(registry: &mut Registry, render: AppRenderOperationContext, consumer: ConsumerKey, window: &str, spec: PhysicalRequestSpec, source: &str, version: semio_framework_value_registry::fixed_request_owners::RequestCandidateVersion, grant: RetainedCloneGrant) -> RetainedCloneProgress {
    if registry.app_slots.lookup(render.app_instance_id).is_none() { let bytes = size_of::<u32>() + size_of::<semio_framework_value_registry::fixed_key_slots::FixedKeySlot>(); if grant.maximum_items == 0 || grant.maximum_copy_bytes < bytes || grant.maximum_depth == 0 || registry.app_slots.claim(render.app_instance_id).is_none() { return Default::default(); } return RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() }; }
    let consumer_index = registry.requests.consumer_index(render.app_instance_id, consumer);
    if consumer == ConsumerKey::Model && consumer_index.is_none() { let progress = registry.requests.claim_consumer_controlled(render.app_instance_id, consumer, grant).map_or(Default::default(), |step| step.progress); if let Some(index) = registry.requests.consumer_index(render.app_instance_id, consumer) { registry.verified_sources[index] = None; } return progress; }
    if consumer != ConsumerKey::Model && consumer_index.is_none_or(|index| registry.requests.consumer_name(index).is_none()) { let progress = registry.requests.prepare_consumer(render.app_instance_id, consumer, window, grant).map_or(Default::default(), |step| step.progress); if consumer_index.is_none() { if let Some(index) = registry.requests.consumer_index(render.app_instance_id, consumer) { registry.verified_sources[index] = None; } } return progress; }
    let mode = (spec.index as u64).to_le_bytes(); let family = [spec.family]; let namespace = [spec.namespace]; let segments = [family.as_slice(), namespace.as_slice(), mode.as_slice(), source.as_bytes()];
    let Some(key) = registry.requests.selector(render.app_instance_id, consumer, version) else { return registry.requests.prepare_selector(render.app_instance_id, consumer, version, &segments, grant).map_or(Default::default(), |step| step.progress); };
    let candidate = registry.requests.binding(render.app_instance_id, consumer);
    if candidate.is_none_or(|owner| registry.requests.key(owner).is_none_or(|(_, current)| current != key)) { let Some(step) = registry.requests.stage_controlled(render.app_instance_id, consumer, key, grant) else { return Default::default(); }; return step.progress; }
    let owner = candidate.unwrap();
    if registry.request_specs[owner.index()].is_none() { let bytes = size_of::<PhysicalRequestSpec>(); if grant.maximum_items == 0 || grant.maximum_copy_bytes < bytes || grant.maximum_depth == 0 { return Default::default(); } registry.request_specs[owner.index()] = Some(spec); return RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() }; }
    if registry.request_specs[owner.index()] != Some(spec) { return Default::default(); }
    let consumer_index = consumer_index.unwrap();
    if registry.verified_sources[consumer_index] != Some((version, key)) {
        let bytes = size_of::<Option<(semio_framework_value_registry::fixed_request_owners::RequestCandidateVersion, RequestKey)>>(); if grant.maximum_items == 0 || grant.maximum_copy_bytes < bytes || grant.maximum_depth == 0 { return Default::default(); }
        if spec.namespace == 2 { registry.verified_sources[consumer_index] = Some((version, key)); return RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() }; }
        let child = RetainedCloneGrant { maximum_copy_bytes: grant.maximum_copy_bytes - bytes, ..grant };
        return match registry.requests.prepare_request(render.app_instance_id, key, source, child) { Ok(mut step) => { if step.ready && step.fault.is_none() { registry.verified_sources[consumer_index] = Some((version, key)); step.progress.copied_items = step.progress.copied_items.max(1); step.progress.copied_bytes += bytes; } step.progress }, Err(_) => Default::default() };
    }
    if registry.requests.live_binding(render.app_instance_id, consumer) != Some(owner) {
        let app_slot = registry.app_slots.lookup(render.app_instance_id).unwrap().index();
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

/// 🧭️ Admits physical demands from original committed window partitions under one caller turn.
pub fn prepare_snapshot_read(render: AppRenderOperationContext, snapshot: &Fem3dSnapshot, windows: &semio_plugin::WindowConfigOwnerRegistry, view: Option<&semio_plugin::ViewModel>, grant: RetainedCloneGrant) -> semio_plugin::MountedSnapshotReadPreparation {
    if render.app_instance_id == 0 || grant.maximum_items == 0 || grant.maximum_depth == 0 { return Default::default(); }
    let progress = MOUNTED.with(|registry| {
        let mut registry = registry.borrow_mut();
        if let Some(view) = view { for index in 0..64 { let Some((scope, consumer)) = registry.requests.consumer_at(index) else { continue }; let ConsumerKey::Window(authority) = consumer else { continue }; if scope != render.app_instance_id || registry.requests.consumer_retiring(index) { continue; } if !view.window_instances.iter().any(|window| windows.borrow(&window.window_kind_id, &window.id).is_some_and(|window| window.authority == authority)) { if let Some(step) = registry.requests.remove_consumer_controlled(scope, consumer, grant) { registry.verified_sources[index] = None; return step.progress; } return Default::default(); } } }
        let count = view.map_or(1, |view| view.window_instances.len().saturating_add(1));
        for _ in 0..count { let index = registry.consumer_cursor % count; registry.consumer_cursor = (index + 1) % count;
            let held;
            let (consumer, window, spec, source, version) = if index == 0 { let Some((spec, source)) = physical_parts(snapshot, Fem3dResultRequest::default()) else { continue }; (ConsumerKey::Model, "model", spec, source, semio_framework_value_registry::fixed_request_owners::RequestCandidateVersion { source: source_version(render), consumer_generation: 0, consumer_revision: [0;32] }) } else {
                let Some(window) = view.and_then(|view| view.window_instances.get(index - 1)) else { continue }; held = windows.borrow(&window.window_kind_id, &window.id); let Some(authority) = held.as_ref() else { continue }; let Some(config) = authority.get::<semio_s_artifact_fem_3d_editor_results_window::editor::fem3d::modes::edit::windows::results::config::Fem3dResultsWindowConfigOwner>() else { continue };
                let family = match config.result_mode { semio_s_fem_app_surface::ResultMode::Static => 0, semio_s_fem_app_surface::ResultMode::Modal => 1, semio_s_fem_app_surface::ResultMode::Buckling => 2 }; let index = if family == 0 { 0 } else { semio_s_fem_app_surface::supported_mode_index(config.result_mode, config.result_mode_index, snapshot.analysis.modal_count, snapshot.analysis.buckling_count) as usize };
                let (namespace, source) = if family == 1 { (2, "none") } else if let Some(id) = config.result_source_id.as_deref() { let Ok(source) = semio_s_fem_analyses_model::borrow_result_source_identity(id) else { continue }; (if source.kind == "loadCase" { 0 } else { 1 }, source.id) } else { snapshot.load_cases.first().map_or((2, "none"), |case| (0, case.id.as_str())) };
                (ConsumerKey::Window(authority.authority), window.id.as_str(), PhysicalRequestSpec { family, namespace, index }, source, semio_framework_value_registry::fixed_request_owners::RequestCandidateVersion { source: source_version(render), consumer_generation: authority.generation, consumer_revision: authority.revision })
            };
            let progress = prepare_result_demand(&mut registry, render, consumer, window, spec, source, version, grant); if progress != Default::default() { return progress; }
        }
        Default::default()
    });
    if progress != Default::default() { return semio_plugin::MountedSnapshotReadPreparation { ready: false, progress }; }
    prepare_snapshot_admission(render, snapshot, grant)
}

fn rebind_demand() -> semio_framework_value::RetirementDemand {
    semio_framework_value::RetirementDemand { copy_bytes: size_of::<Current>() + size_of::<Option<PendingSnapshot>>() + size_of::<Option<([u8; 32], u64)>>() + size_of::<bool>(), depth: 1, ..Default::default() }
}

fn rebind_candidate(registry: &Registry, render: AppRenderOperationContext, snapshot: &Fem3dSnapshot) -> Option<(usize, Current, u64)> {
    let mut fingerprint = registry.fingerprint_memo.filter(|(revision, _)| *revision == render.canonical_base_revision).map(|(_, fingerprint)| fingerprint);
    for index in 0..ACTIVE_CAPACITY {
        let Some(current) = registry.current[index].filter(|current| current.app_instance_id == render.app_instance_id && !current.matches(render)) else { continue };
        let validated = registry.requests.at(index).is_some_and(|(owner, _, _)| registry.requests.terminal(owner, identity_version(current.identity)).is_none_or(|receipt| receipt.job == current.identity.job && receipt.kind == semio_framework_value_registry::fixed_request_owners::RequestTerminalKind::Validated));
        let finished = validated && registry.shells[current.shell as usize].try_borrow().is_ok_and(|owner| owner.as_ref().is_some_and(|state| state.done && state.numerical_done && state.solver.as_ref().is_some_and(Fem3dSolverView::ready)));
        if !finished { continue }
        let fingerprint = *fingerprint.get_or_insert_with(|| snapshot.physics_fingerprint());
        if !rebinds_generation(finished, current.fingerprint, fingerprint) { continue }
        return Some((index, current, fingerprint));
    }
    None
}

/// 📏️ Quotes the unchanged completed generation when a later preparation turn must fund its rebind.
pub fn mounted_rebind_preparation_demand(render: AppRenderOperationContext, snapshot: &Fem3dSnapshot) -> Option<semio_framework_value::RetirementDemand> {
    if render.app_instance_id == 0 || snapshot.solids.len() > MAXIMUM_REGIONS || snapshot.nodes.len() > MAXIMUM_NODES || snapshot.elements.len() > MAXIMUM_ELEMENTS || snapshot.supports.len() > MAXIMUM_SUPPORTS { return None; }
    MOUNTED.with(|registry| rebind_candidate(&registry.borrow(), render, snapshot).map(|_| rebind_demand()))
}

/// 🔏️ Re-binds one finished generation whose physics remains unchanged, charging its original turn.
fn rebind_display_only(registry: &mut Registry, render: AppRenderOperationContext, snapshot: &Fem3dSnapshot, grant: RetainedCloneGrant) -> Result<Option<RetainedCloneProgress>, ()> {
    let Some(app_slot) = registry.app_slots.lookup(render.app_instance_id).map(|slot| slot.index()) else { return Ok(None) };
    let Some((index, current, fingerprint)) = rebind_candidate(registry, render, snapshot) else { return Ok(None) };
    let demand = rebind_demand();
    if grant.maximum_items == 0 || grant.maximum_copy_bytes < demand.copy_bytes || grant.maximum_depth < demand.depth { return Err(()); }
    registry.fingerprint_memo = Some((render.canonical_base_revision, fingerprint));
    registry.pending[index] = None;
    registry.current[index] = Some(Current { bound: RevisionBinding::of_render(render), ..current });
    registry.ui_refresh_pending[app_slot] = true;
    Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
}

pub(super) fn prepare_snapshot_admission(render: AppRenderOperationContext, snapshot: &Fem3dSnapshot, grant: RetainedCloneGrant) -> semio_plugin::MountedSnapshotReadPreparation {
    let mut progress = RetainedCloneProgress::default();
    if render.app_instance_id == 0 || snapshot.solids.len() > MAXIMUM_REGIONS || snapshot.nodes.len() > MAXIMUM_NODES || snapshot.elements.len() > MAXIMUM_ELEMENTS || snapshot.supports.len() > MAXIMUM_SUPPORTS {
        return Default::default();
    }
    let ready = MOUNTED.with(|registry| {
        let mut registry = registry.borrow_mut();
        match rebind_display_only(&mut registry, render, snapshot, grant) { Ok(Some(rebound)) => { progress = rebound; return false; }, Err(()) => return false, Ok(None) => {} }
        let mut selected = None;
        for _ in 0..ACTIVE_CAPACITY {
            let index = registry.request_cursor; registry.request_cursor = (index + 1) % ACTIVE_CAPACITY;
            let Some((owner, scope, key)) = registry.requests.at(index) else { continue };
            if scope != render.app_instance_id || registry.requests.references(owner) == 0 { continue; }
            if !registry.requests.ready(owner) { continue; }
            if registry.requests.terminal(owner, source_version(render)).is_some() { continue; }
            let Some(spec) = registry.request_specs[index] else { continue };
            let source = if spec.namespace == 2 { Fem3dResultSource::FirstCase } else {
                let (position, outcome) = registry.requests.source_lookup(owner, source_version(render)).unwrap_or((0, semio_framework_value_registry::fixed_request_owners::RequestLookupOutcome::Searching));
                use semio_framework_value_registry::fixed_request_owners::RequestLookupOutcome;
                match outcome {
                    RequestLookupOutcome::Missing => Fem3dResultSource::FirstCase,
                    RequestLookupOutcome::Searching => {
                        let candidate = if spec.namespace == 0 { snapshot.load_cases.get(position).map(|case| case.id.as_str()) } else { snapshot.combinations.get(position).map(|case| case.id.as_str()) };
                        progress = registry.requests.source_lookup_step(owner, source_version(render), candidate, grant).map_or(Default::default(), |step| step.progress);
                        return false;
                    }
                    RequestLookupOutcome::Matched if spec.namespace == 0 => Fem3dResultSource::Case(position),
                    RequestLookupOutcome::Matched => Fem3dResultSource::Combination(position),
                }
            };
            let request = Fem3dResultRequest { source, mode: (spec.family == 1).then_some(spec.index), buckling: (spec.family == 2).then_some(spec.index) };
            if registry.requested[index] != Some((scope, request)) { let bytes = size_of::<Option<(u32, Fem3dResultRequest)>>(); if grant.maximum_items == 0 || grant.maximum_copy_bytes < bytes || grant.maximum_depth == 0 { return false; } registry.requested[index] = Some((scope, request)); progress = RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() }; return false; }
            let settled = registry.current[index].is_some_and(|current| current.matches(render));
            if !settled { selected = Some(index); break; }
        }
        let Some(slot) = selected else { return false };
        if registry.current[slot].is_some_and(|current| current.app_instance_id != render.app_instance_id) || registry.retained_results[slot].is_some_and(|retained| retained.app_instance_id != render.app_instance_id) {
            return false;
        }
        let request = registry.requested[slot].filter(|(instance, _)| *instance == render.app_instance_id).map_or(Fem3dResultRequest::default(), |(_, request)| request);
        let source_current = registry.current[slot].and_then(|current| registry.shells[current.shell as usize].try_borrow().ok().map(|state| state.as_ref().and_then(|state| state.numerical.as_ref()).is_some_and(|child| child.request == request))).unwrap_or(false);
        if source_current && registry.current[slot].is_some_and(|current| current.matches(render)) {
            return false;
        }
        let matches = |pending: PendingSnapshot| {
            pending.render.app_instance_id == render.app_instance_id && pending.render.base_revision == render.base_revision && pending.render.generation == render.generation && pending.render.canonical_base_revision == render.canonical_base_revision
        };
        let bytes = size_of::<PendingSnapshot>() * 2;
        if grant.maximum_items == 0 || grant.maximum_copy_bytes < bytes || grant.maximum_depth == 0 { return false; }
        if !registry.pending[slot].is_some_and(matches) {
            registry.pending[slot] = Some(PendingSnapshot { render, preflight: SnapshotPreflight::new() });
            progress = RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() }; return false;
        }
        let Some(pending) = registry.pending[slot].as_mut() else { return false };
        let mut outcome = Ok(false);
        for _ in 0..PREFLIGHT_UNITS_PER_OPPORTUNITY.min(grant.maximum_items).min(grant.maximum_copy_bytes / bytes) {
            progress.copied_items += 1; progress.copied_bytes += bytes;
            let mut next = *pending;
            outcome = next.preflight.step_one(snapshot);
            *pending = next;
            if outcome != Ok(false) {
                break;
            }
        }
        match outcome {
            Ok(complete) => complete,
            Err(()) => {
                registry.pending[slot] = None;
                false
            }
        }
    });
    semio_plugin::MountedSnapshotReadPreparation { ready, progress }
}

pub fn reconcile(doc: &semio_plugin::ArtifactPendingView<'_, Fem3dSnapshot>) -> Vec<Effect> {
    let render = doc.render_operation();
    MOUNTED.with(|registry| {
        let mut registry = registry.borrow_mut();
        let Some(app_slot) = registry.app_slots.lookup(render.app_instance_id).map(|slot| slot.index()) else { return Vec::new() };
        for current in registry.current.iter_mut().flatten().filter(|current| current.app_instance_id == render.app_instance_id && current.matches(render)) {
            if current.spawn.take_repeat() {
                let mut effects: Vec<Effect> = current.spawn.replaces().map(|job| Effect::CancelJob { job }).into_iter().collect();
                effects.push(Effect::SpawnJob { job: current.identity.job, kind: FEM3D_MOUNTED_VISUAL_JOB_KIND.to_string(), input: encode_input(current.shell, current.identity), placement: JobPlacement::Isolated });
                return effects;
            }
            if current.spawn.take_exhausted_notice() {
                return vec![Effect::Notify { message: semio_plugin::SPAWN_REFUSED_CODE.to_string() }];
            }
        }
        let Some(slot) = registry.pending.iter().position(|pending| pending.is_some_and(|pending| pending.render.app_instance_id == render.app_instance_id && pending.render.canonical_base_revision == render.canonical_base_revision && pending.preflight.stage == SnapshotPreflightStage::Complete)) else { return Vec::new() };
        let Some((request_owner, _, _)) = registry.requests.at(slot) else { return Vec::new() };
        if !registry.requests.ready(request_owner) || registry.requested[slot].is_none_or(|(scope, _)| scope != render.app_instance_id) { return Vec::new(); }
        if registry.requests.terminal(request_owner, source_version(render)).is_some() { return Vec::new(); }
        let Some(pending) = registry.pending[slot].filter(|pending| {
            pending.render.app_instance_id == render.app_instance_id
                && pending.render.base_revision == render.base_revision
                && pending.render.generation == render.generation
                && pending.render.canonical_base_revision == render.canonical_base_revision
                && pending.preflight.stage == SnapshotPreflightStage::Complete
        }) else {
            return Vec::new();
        };
        let Ok(credit) = pending.preflight.credit() else { return Vec::new() };
        let previous = registry.current[slot];
        if let Some(previous) = previous {
            if registry.retiring[previous.shell as usize] || (registry.retiring_count[app_slot] != 0 && registry.retiring_owner[app_slot] != render.app_instance_id) {
                return Vec::new();
            }
        }
        let Some(shell) = registry.allocate() else { return Vec::new() };
        if !registry.reserve_credit(shell) {
            registry.release(shell);
            return Vec::new();
        }
        let Some(counter) = registry.next_job.checked_add(1).filter(|counter| *counter <= JOB_COUNTER_MAXIMUM) else {
            registry.release_credit(shell);
            registry.release(shell);
            return Vec::new();
        };
        let snapshot = match doc.take_snapshot_read() {
            Ok(snapshot) => snapshot,
            Err(_) => {
                registry.release_credit(shell);
                registry.release(shell);
                return Vec::new();
            }
        };
        let fingerprint = registry.fingerprint_memo.filter(|(revision, _)| *revision == render.canonical_base_revision).map_or_else(|| snapshot.physics_fingerprint(), |(_, fingerprint)| fingerprint);
        registry.next_job = counter;
        registry.pending[slot] = None;
        let job = JOB_TAG | counter;
        let identity = Identity { app_instance_id: render.app_instance_id, base_revision: render.base_revision, generation: render.generation, canonical_base_revision: render.canonical_base_revision, operation: OperationId(job), job };
        if let Some(previous) = previous { if identity_version(previous.identity) != source_version(render) { let cancelled = registry.shells[previous.shell as usize].try_borrow().is_ok_and(|child| child.as_ref().is_some_and(|state| { state.cancel.cancel_now(); true })); if cancelled { registry.requests.record_terminal(request_owner, identity_version(previous.identity), previous.identity.job, semio_framework_value_registry::fixed_request_owners::RequestTerminalKind::Cancelled); } } }
        if !registry.requests.begin_execution(request_owner, source_version(render), job) {
            registry.release_credit(shell); registry.release(shell); return Vec::new();
        }
        let recovery = registry.recoveries[shell as usize].clone();
        if !recovery.reserve(identity) {
            registry.release_credit(shell);
            registry.release(shell);
            return Vec::new();
        }
        let superseded = registry.results_superseded(render.app_instance_id, slot, previous);
        let retain_results = !superseded && previous.is_some_and(|previous| registry.shells[previous.shell as usize].try_borrow().is_ok_and(|owner| owner.as_ref().is_some_and(|state| state.done && state.solver.as_ref().is_some_and(Fem3dSolverView::ready))));
        if let Some(previous) = previous {
            let retained = if retain_results {
                registry.retire_retained_results(render.app_instance_id, slot)
            } else {
                (!superseded || registry.retire_retained_results(render.app_instance_id, slot)) && registry.retain_retiring(render.app_instance_id, previous.shell)
            };
            if !retained {
                assert!(recovery.release(identity));
                registry.release_credit(shell);
                registry.release(shell);
                return Vec::new();
            }
            if retain_results { registry.retained_results[slot] = Some(previous); }
        }
        let former = previous.filter(|_| !superseded).and_then(|previous| registry.shells[previous.shell as usize].try_borrow_mut().ok()?.as_mut()?.current.take());
        if let Some(previous) = previous {
            if let Ok(owner) = registry.shells[previous.shell as usize].try_borrow() {
                if let Some(state) = owner.as_ref() {
                    state.cancel.cancel_now();
                }
            }
        }
        let request = registry.requested[slot].filter(|(instance, _)| *instance == render.app_instance_id).map_or(Fem3dResultRequest::default(), |(_, request)| request);
        let mut state = MountedState::new(identity, snapshot, former, credit, recovery);
        if let Some(child) = state.numerical.as_mut() { child.request = request; }
        *registry.shells[shell as usize].borrow_mut() = Some(state);
        registry.shell_request[shell as usize] = Some(request_owner);
        registry.current[slot] = Some(Current { app_instance_id: render.app_instance_id, shell, identity, bound: RevisionBinding::of_identity(identity), fingerprint, spawn: semio_plugin::SpawnAck::emitted_replacing(previous.map(|previous| previous.identity.job)) });
        let mut effects = Vec::with_capacity(2);
        if let Some(previous) = previous {
            effects.push(Effect::CancelJob { job: previous.identity.job });
        }
        effects.push(Effect::SpawnJob { job, kind: FEM3D_MOUNTED_VISUAL_JOB_KIND.to_string(), input: encode_input(shell, identity), placement: JobPlacement::Isolated });
        effects
    })
}

pub fn with_live_visual<R>(render: Option<AppRenderOperationContext>, build: impl FnOnce(Option<&Fem3dPageVisualLease>) -> R) -> R {
    let Some(render) = render else { return build(None) };
    let shell = MOUNTED.with(|registry| {
        let registry = registry.borrow();
        let current = registry.current.iter().flatten().find(|current| current.matches(render))?;
        if !current.matches(render) {
            return None;
        }
        Some(registry.shells[current.shell as usize].clone())
    });
    let Some(shell) = shell else { return build(None) };
    let Ok(owner) = shell.try_borrow() else { return build(None) };
    build(owner.as_ref().and_then(|state| state.current.as_ref()))
}

/// 📊️ One solid's mesh report as the mesh panel's plain view.
fn mesh_report_view(entry: &Fem3dSolidMeshReport) -> semio_s_fem_app_surface::MeshReportView {
    let quality = &entry.quality;
    semio_s_fem_app_surface::MeshReportView {
        owner_id: entry.solid_id.clone(),
        elements: quality.element_count,
        nodes: quality.node_count,
        min_angle_deg: quality.min_angle_deg,
        max_angle_deg: quality.max_angle_deg,
        max_aspect_ratio: quality.max_aspect_ratio,
        min_edge: quality.min_edge,
        max_edge: quality.max_edge,
        angle_histogram: quality.angle_histogram.to_vec(),
        bucket_deg: semio_s_fem_mesh::ANGLE_BUCKET_DEG,
        singularities: entry.singularities.iter().map(|singularity| semio_s_fem_app_surface::SingularityView { at: singularity.at, size: singularity.size, kind: match singularity.kind {
            semio_s_fem_mesh::SingularityKind::ReentrantCorner { angle_deg } => semio_s_fem_app_surface::SingularityKindView::ReentrantCorner { angle_deg },
            semio_s_fem_mesh::SingularityKind::PointLoad => semio_s_fem_app_surface::SingularityKindView::PointLoad,
            semio_s_fem_mesh::SingularityKind::PointSupport => semio_s_fem_app_surface::SingularityKindView::PointSupport,
        } }).collect(),
        truncated: entry.truncated,
        error_estimate: None,
    }
}

/// 📊️ The mesh reports of the mounted build that belongs to this render, one per meshed solid, as plain views for the mesh panel; empty while no build matches.
pub fn mesh_report_views(render: Option<AppRenderOperationContext>) -> Vec<semio_s_fem_app_surface::MeshReportView> {
    let Some(render) = render else { return Vec::new() };
    let shell = MOUNTED.with(|registry| {
        let registry = registry.borrow();
        let current = registry.current.iter().flatten().find(|current| current.matches(render))?;
        Some(registry.shells[current.shell as usize].clone())
    });
    let Some(shell) = shell else { return Vec::new() };
    let Ok(owner) = shell.try_borrow() else { return Vec::new() };
    owner.as_ref().and_then(|state| state.numerical.as_ref()).map(|child| child.mesh_reports().iter().map(mesh_report_view).collect()).unwrap_or_default()
}

/// 🪜️ The error history of the adaptive loop for the readout: the mounted session's own passes while it runs (or after it ended), else the report of the cold loop of this document; `None` when `mesh.adaptive` is off or nothing has run.
pub fn adaptive_history_view(render: Option<AppRenderOperationContext>, doc: &Fem3dSnapshot) -> Option<semio_s_fem_app_surface::AdaptiveHistoryView> {
    let mounted = render.and_then(|render| {
        let shell = MOUNTED.with(|registry| {
            let registry = registry.borrow();
            let current = registry.current.iter().flatten().find(|current| current.matches(render))?;
            Some(registry.shells[current.shell as usize].clone())
        })?;
        let owner = shell.try_borrow().ok()?;
        let status = &owner.as_ref()?.passes.status;
        (status.enabled && !status.history.is_empty()).then(|| semio_s_fem_app_surface::AdaptiveHistoryView::new(&status.history, status.target_percent, status.iteration_limit, status.stop))
    });
    mounted.or_else(|| {
        let report = semio_s_artifact_fem_3d_engine::fem3d_engine::fem3d_adaptive_report(doc)?;
        let limit = doc.mesh.as_ref().map_or(0, |mesh| mesh.adaptive.max_iterations as usize);
        Some(semio_s_fem_app_surface::AdaptiveHistoryView::new(&report.history, report.target_percent, limit, Some(report.stop)))
    })
}

/// 🎯️ Configuration changes request a bounded source generation from the snapshot owner.

/// 📊️ Lends validated fields and their original admitted node identities.
pub struct Fem3dResultBorrow<'a> {
    solver: &'a Fem3dSolverView,
    child: &'a Fem3dNumericalChild,
    snapshot: &'a Fem3dSnapshot,
    current_revision: bool,
}

impl Fem3dResultBorrow<'_> {
    pub fn snapshot(&self) -> &Fem3dSnapshot { self.snapshot }
    pub fn len(&self) -> usize { self.solver.len }
    pub fn node_id(&self, index: usize) -> Option<&str> { self.child.analysis_node_ids.get(index).map(String::as_str) }
    pub fn scalar(&self, index: usize) -> Option<Fem3dSolverScalar> { self.solver.scalar(index) }
    pub fn current_revision(&self) -> bool { self.current_revision }
    pub fn static_values(&self, index: usize) -> Option<[f64; 6]> {
        let equations = self.child.equations(index)?;
        Some(std::array::from_fn(|axis| equations[axis].and_then(|equation| self.child.solved_scalar(equation)).map_or(0.0, |scalar| scalar.displacement)))
    }
    pub fn mode_values(&self, index: usize) -> Option<([f64; 6], f64)> {
        let equations = self.child.equations(index)?;
        let mode = self.child.request.mode.or(self.child.request.buckling)?;
        let mut eigenvalue = 0.0;
        let values = std::array::from_fn(|axis| equations[axis].and_then(|equation| self.child.subspace.as_ref()?.visual_mode_scalar(mode, equation)).map_or(0.0, |(value, eigen)| { eigenvalue = eigen; value }));
        Some((values, eigenvalue))
    }
    pub fn stress(&self, index: usize) -> Option<f64> {
        self.child.stress(index)
    }
    pub fn reaction_values(&self, index: usize) -> Option<[f64; 6]> { self.child.reactions(index) }
}

pub(super) fn select_result_shell(current: Option<u16>, retained: Option<u16>) -> Option<u16> { current.or(retained) }

pub(super) fn surface_source_matches(current: Current, render: AppRenderOperationContext, ready: bool) -> bool {
    ready && current.matches(render) && render.matches_revision(current.identity.app_instance_id, current.identity.base_revision, current.identity.generation, &current.identity.canonical_base_revision)
}

pub(super) fn surface_frame_matches(current: Current, render: AppRenderOperationContext, ready: bool, done: bool, visual_matches: bool) -> bool {
    done && visual_matches && surface_source_matches(current, render, ready)
}

/// 🧱️ One bounded borrow of the exact source mesh, authored snapshot and published symbol pages.
pub struct Fem3dSurfaceFrame<'a> {
    pub child: &'a Fem3dNumericalChild,
    pub snapshot: &'a Fem3dSnapshot,
    pub visual: &'a Fem3dPageVisualLease,
}

/// 🪢️ Lends all three owners only while their original document generation remains live.
pub fn with_mounted_surface_frame<R>(render: AppRenderOperationContext, read: impl FnOnce(Option<Fem3dSurfaceFrame<'_>>) -> R) -> R {
    MOUNTED.with(|registry| {
        let Ok(registry) = registry.try_borrow() else { return read(None) };
        let Some(owner) = registry.requests.live_binding(render.app_instance_id, ConsumerKey::Model) else { return read(None) };
        let Some(current) = registry.current[owner.index()] else { return read(None) };
        if registry.shell_request[current.shell as usize] != Some(owner) || registry.retiring[current.shell as usize] { return read(None) }
        let Ok(shell) = registry.shells[current.shell as usize].try_borrow() else { return read(None) };
        let Some(state) = shell.as_ref() else { return read(None) };
        let Some(visual) = state.current.as_ref() else { return read(None) };
        if state.identity != current.identity || !surface_frame_matches(current, render, state.numerical_done, state.done, visual.matches(current.identity.freshness(0))) { return read(None) }
        match (state.numerical.as_deref(), state.snapshot.as_deref()) {
            (Some(child), Some(snapshot)) => read(Some(Fem3dSurfaceFrame { child, snapshot, visual })),
            _ => read(None),
        }
    })
}

/// 🎟️ Admits exact mounted snapshot credits into the original render turn.
pub fn begin_mounted_surface_preflight(render: AppRenderOperationContext, cx: &mut StepContext<'_>) -> Result<Option<semio_s_artifact_fem_3d_editor_visual_job::editor::fem3d::session::visual_job::Fem3dSurfaceSnapshotPreflight>, semio_framework_job::OriginalTurnFailure> {
    use semio_s_artifact_fem_3d_editor_visual_job::editor::fem3d::session::visual_job::Fem3dSurfaceSnapshotPreflight;
    let bytes = size_of::<Fem3dSurfaceSnapshotPreflight>();
    let grant = cx.retained_grant();
    if cx.should_yield() || cx.is_cancelled() || grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < bytes { return Ok(None); }
    let preflight = with_mounted_surface_frame(render, |frame| frame.map(|frame| Fem3dSurfaceSnapshotPreflight::new(frame.child, frame.snapshot, frame.visual.snapshot(), frame.visual.snapshot().revision, cx.operation().0, cx.generation().0).ok_or_else(|| ValueError::invariant("mounted surface frame is incomplete"))).transpose())?;
    if preflight.is_some() { cx.consume_fuel(1); cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })?; }
    Ok(preflight)
}

/// ⏭️ Advances the same preflight while its exact mounted frame is borrowed.
pub fn advance_mounted_surface_preflight(render: AppRenderOperationContext, preflight: &mut semio_s_artifact_fem_3d_editor_visual_job::editor::fem3d::session::visual_job::Fem3dSurfaceSnapshotPreflight, cx: &mut StepContext<'_>) -> Result<Option<bool>, semio_framework_job::OriginalTurnFailure> {
    with_mounted_surface_frame(render, |frame| frame.map(|frame| {
        if preflight.source() != frame.visual.snapshot() { return Err(ValueError::invariant("mounted surface pages changed").into()); }
        preflight.advance(frame.child, frame.snapshot, cx)
    }).transpose())
}

/// 🧱️ Lends the exact current model mesh and its snapshot for one bounded render operation.
pub fn with_mounted_surface_source<R>(render: AppRenderOperationContext, read: impl FnOnce(Option<(&Fem3dNumericalChild, &Fem3dSnapshot)>) -> R) -> R {
    MOUNTED.with(|registry| {
        let Ok(registry) = registry.try_borrow() else { return read(None) };
        let Some(owner) = registry.requests.live_binding(render.app_instance_id, ConsumerKey::Model) else { return read(None) };
        let Some(current) = registry.current[owner.index()] else { return read(None) };
        if registry.shell_request[current.shell as usize] != Some(owner) || registry.retiring[current.shell as usize] { return read(None) }
        let Ok(shell) = registry.shells[current.shell as usize].try_borrow() else { return read(None) };
        let Some(state) = shell.as_ref() else { return read(None) };
        if state.identity != current.identity || !surface_source_matches(current, render, state.numerical_done) { return read(None) }
        match (state.numerical.as_deref(), state.snapshot.as_deref()) {
            (Some(child), Some(snapshot)) => read(Some((child, snapshot))),
            _ => read(None),
        }
    })
}

/// 🪜️ Advances a render-owned surface build while its exact mounted source is borrowed.
pub fn advance_mounted_surface_mesh(render: AppRenderOperationContext, build: &mut semio_s_artifact_fem_3d_editor_visual_job::editor::fem3d::session::visual_job::Fem3dSurfaceMeshBuild, cx: &mut StepContext<'_>) -> Result<Option<semio_s_artifact_fem_3d_editor_visual_job::editor::fem3d::session::visual_job::Fem3dSurfaceMeshAdvance>, semio_framework_job::OriginalTurnFailure> {
    with_mounted_surface_source(render, |source| source.map(|(child, snapshot)| build.advance(child, snapshot, cx)).transpose())
}

pub(super) fn same_result_source(old: &Fem3dSnapshot, old_request: Fem3dResultRequest, new: &Fem3dSnapshot, new_request: Fem3dResultRequest) -> bool {
    old_request.mode == new_request.mode && old_request.buckling == new_request.buckling
        && physical_parts(old, old_request).is_some_and(|source| Some(source) == physical_parts(new, new_request))
}

/// 🧵️ Rendering borrows completed pages; pending or stale generations never trigger a solver.
pub fn with_result_fields<R>(render: Option<AppRenderOperationContext>, snapshot: &Fem3dSnapshot, authority: Option<semio_plugin::WindowConfigAuthorityIdentity>, request: Fem3dResultRequest, read: impl FnOnce(Option<Fem3dResultBorrow<'_>>) -> R) -> R {
    let Some(render) = render else { return read(None) };
    let shell = MOUNTED.with(|registry| {
        let registry = registry.borrow();
        let request_owner = registry.requests.live_binding(render.app_instance_id, authority.map_or(ConsumerKey::Model, ConsumerKey::Window))?;
        let slot = request_owner.index();
        let ready = |current: Current, require_revision: bool| {
            if current.app_instance_id != render.app_instance_id || (require_revision && !current.matches(render)) { return None; }
            let owner = registry.shells[current.shell as usize].try_borrow().ok()?;
            let state = owner.as_ref()?;
            let child = state.numerical.as_ref()?;
            let original = state.snapshot.as_ref()?;
            if !same_result_source(original, child.request, snapshot, request) { return None; }
            (state.numerical_done && (require_revision || state.done) && state.solver.as_ref().is_some_and(Fem3dSolverView::ready) && registry.shell_request[current.shell as usize] == Some(request_owner)).then_some(current.shell)
        };
        let current = registry.current[slot].and_then(|current| ready(current, true));
        let retained = registry.current[slot].and_then(|current| ready(current, false)).or_else(|| registry.retained_results[slot].and_then(|retained| ready(retained, false)));
        select_result_shell(current, retained).map(|shell| (registry.shells[shell as usize].clone(), current.is_some()))
    });
    let Some((shell, current_revision)) = shell else { return read(None) };
    let Ok(owner) = shell.try_borrow() else { return read(None) };
    let Some(state) = owner.as_ref() else { return read(None) };
    let (Some(solver), Some(child), Some(snapshot)) = (state.solver.as_ref(), state.numerical.as_ref(), state.snapshot.as_ref()) else { return read(None) };
    read(Some(Fem3dResultBorrow { solver, child, snapshot, current_revision }))
}

/// 🏷️ Lends the addressed original numerical stage also published through StepContext's shared trace port.
pub fn result_stage(render: Option<AppRenderOperationContext>, snapshot: &Fem3dSnapshot, authority: Option<semio_plugin::WindowConfigAuthorityIdentity>, request: Fem3dResultRequest) -> Option<&'static str> {
    let render = render?;
    let (spec, source) = physical_parts(snapshot, request)?;
    MOUNTED.with(|registry| {
        let registry = registry.borrow();
        let request_owner = registry.requests.live_binding(render.app_instance_id, authority.map_or(ConsumerKey::Model, ConsumerKey::Window))?;
        let slot = request_owner.index();
        let expected = registry.request_specs[slot]?;
        let source_matches = expected == spec && (spec.namespace == 2 || registry.requests.request_name(request_owner) == Some(source));
        let fallback_matches = matches!(request.source, Fem3dResultSource::FirstCase)
            && expected.family == spec.family && expected.index == spec.index
            && registry.requests.source_lookup(request_owner, source_version(render)).is_some_and(|(_, outcome)| {
                outcome == semio_framework_value_registry::fixed_request_owners::RequestLookupOutcome::Missing
            });
        if !source_matches && !fallback_matches { return None; }
        if let Some((owner, _, _)) = registry.requests.at(slot) { if let Some(terminal) = registry.requests.terminal(owner, source_version(render)) { match terminal.kind { semio_framework_value_registry::fixed_request_owners::RequestTerminalKind::Faulted => return Some("fem3d.failed"), semio_framework_value_registry::fixed_request_owners::RequestTerminalKind::Cancelled => return Some("fem3d.cancelled"), _ => {} } } }
        let current = registry.current[slot]?;
        if !current.matches(render) { return None; }
        let owner = registry.shells[current.shell as usize].try_borrow().ok()?;
        let state = owner.as_ref()?;
        Some(if state.cancel.is_cancelled_now() { "fem3d.cancelled" } else if state.done { "fem3d.validated" } else if state.numerical_done { "fem3d.visual" } else { state.numerical.as_ref()?.stage.progress_stage() })
    })
}

#[cfg(test)]
pub fn publish_solver_scalar(render: AppRenderOperationContext, index: usize, scalar: Fem3dSolverScalar) -> Result<(), Fem3dSolverScalar> {
    let shell = MOUNTED.with(|registry| {
        let registry = registry.borrow();
        let current = registry.current.iter().flatten().find(|current| current.matches(render))?;
        current.matches(render).then(|| registry.shells[current.shell as usize].clone())
    });
    let Some(shell) = shell else { return Err(scalar) };
    let Ok(mut owner) = shell.try_borrow_mut() else { return Err(scalar) };
    let Some(state) = owner.as_mut() else { return Err(scalar) };
    let freshness = state.identity.freshness(state.preview_sequence);
    state.solver.as_mut().ok_or(scalar)?.publish_scalar(freshness, index, scalar)
}

#[cfg(test)]
pub fn publish_solver_progress(render: AppRenderOperationContext, state_value: Fem3dVisualState, residual_norm: f64, tolerance: f64, completed: usize, total: usize) -> bool {
    let shell = MOUNTED.with(|registry| {
        let registry = registry.borrow();
        let current = registry.current.iter().flatten().find(|current| current.matches(render))?;
        current.matches(render).then(|| registry.shells[current.shell as usize].clone())
    });
    let Some(shell) = shell else { return false };
    let Ok(mut owner) = shell.try_borrow_mut() else { return false };
    let Some(state) = owner.as_mut() else { return false };
    let freshness = state.identity.freshness(state.preview_sequence);
    state.solver.as_mut().is_some_and(|solver| solver.publish_progress(freshness, state_value, residual_norm, tolerance, completed, total))
}

/// 🧵️ The mounted session registry as the results window's live session contract.
pub struct Fem3dMountedLive;

impl Fem3dResultFields for Fem3dResultBorrow<'_> {
    fn snapshot(&self) -> &Fem3dSnapshot { Fem3dResultBorrow::snapshot(self) }
    fn len(&self) -> usize { Fem3dResultBorrow::len(self) }
    fn node_id(&self, index: usize) -> Option<&str> { Fem3dResultBorrow::node_id(self, index) }
    fn current_revision(&self) -> bool { Fem3dResultBorrow::current_revision(self) }
    fn static_values(&self, index: usize) -> Option<[f64; 6]> { Fem3dResultBorrow::static_values(self, index) }
    fn mode_values(&self, index: usize) -> Option<([f64; 6], f64)> { Fem3dResultBorrow::mode_values(self, index) }
    fn stress(&self, index: usize) -> Option<f64> { Fem3dResultBorrow::stress(self, index) }
}

impl Fem3dLiveSession for Fem3dMountedLive {
    fn result_stage(&self, operation: Option<AppRenderOperationContext>, doc: &Fem3dSnapshot, authority: Option<semio_plugin::WindowConfigAuthorityIdentity>, request: Fem3dResultRequest) -> Option<&'static str> { result_stage(operation, doc, authority, request) }
    fn with_result_fields(&self, operation: Option<AppRenderOperationContext>, doc: &Fem3dSnapshot, authority: Option<semio_plugin::WindowConfigAuthorityIdentity>, request: Fem3dResultRequest, read: &mut dyn FnMut(Option<&dyn Fem3dResultFields>) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode>) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
        with_result_fields(operation, doc, authority, request, |fields| read(fields.as_ref().map(|fields| fields as &dyn Fem3dResultFields)))
    }
    fn with_live_visual(&self, operation: Option<AppRenderOperationContext>, build: &mut dyn FnMut(Option<&Fem3dPageVisualLease>) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode>) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
        with_live_visual(operation, |visual| build(visual))
    }
}
//#endregion 💼️MountedSession
