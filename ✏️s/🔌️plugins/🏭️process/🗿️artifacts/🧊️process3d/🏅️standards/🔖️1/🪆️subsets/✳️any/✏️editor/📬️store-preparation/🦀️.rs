//! 📬️ Process3d config and artifact store preparation: retained byte measures, grants and the one-item factories.

use super::*;
use semio_framework_value::{OriginalReceivingPrimary, RetainedAllocationEffect, RetainedCloneStep, RetirementDemand, RetirementPollExit, SharedUtf8, ValueError, ValueRefusalKind};
use semio_framework_value::retained_clone::{RetainedCloneProgress, retained_clone_grant_admits};
use semio_framework_value_native_owned::native_decoding::NativeDecodeControl;
use std::mem::size_of;
use std::sync::Arc;
use store::os_store::one_item::{ArtifactStoreOneItemGrant, ArtifactStoreOneItemPreparationStep};
use store::os_store::one_item_publication::lifted_canonical_edit::ArtifactStoreOneItemSealer;
use semio_s_artifact_process_process3d_config::{Process3dConfigSetWorkshopCatalog, workshop_catalog_bytes, workshop_text_unit};

//#region 📬️ConfigStorePreparation
/// 📏️ Raw byte bound of one retained gesture command; the bounded first step and the config mutation extents price against it.
pub const PROCESS3D_RETAINED_RAW_BYTES: usize = 8_192;
/// 📏️ Everything the retained config holds APART from the contributions pack: engagement text and the sun colour. The contributions lane is priced separately.
pub const PROCESS3D_CONFIG_FILTER_STORE_BYTES: usize = 16_384;
/// 📏️ Maximum retained config bytes: the filter lane plus the contributions lane.
pub const PROCESS3D_CONFIG_STORE_MAXIMUM_BYTES: usize = PROCESS3D_CONFIG_FILTER_STORE_BYTES + PROCESS3D_CONFIG_CONTRIBUTIONS_BYTES;

#[derive(semio_framework_value::FactoryPayloadRetirement)]
pub struct Process3dConfigStorePreparationFactory;

type ConfigSealer = ArtifactStoreOneItemSealer<Process3dConfig, Process3dConfigMutation>;

struct Process3dConfigStorePreparation {
    owners: store::OneItemOwners<Process3dConfig, Process3dConfigMutation>,
    sealer: Option<ConfigSealer>,
    pub(super) checkpoint: store::os_store::one_item::ArtifactStoreOneItemCheckpoint,
    cancelled: bool,
    last_work: u64,
}

fn process3d_config_retained_bytes(config: &Process3dConfig) -> Option<usize> {
    workshop_catalog_bytes(&config.workshop_catalog)?;
    let index_bytes = config.workshop_catalog.capacity().checked_mul(size_of::<SharedUtf8>())?;
    [config.engagement_input.capacity(), config.sun_color.capacity(), index_bytes, config.utility_request_window_id.capacity(), config.utility_request.capacity(), config.isolated_piece.as_ref().map_or(0, String::capacity)].into_iter().try_fold(0usize, usize::checked_add)
}

fn process3d_config_mutation_retained_bytes(mutation: &Process3dConfigMutation) -> usize {
    match mutation {
        Process3dConfigMutation::SetEngagementInput(Process3dConfigSetEngagementInput{ value }) => value.len(),
        Process3dConfigMutation::SetSun(Process3dConfigSetSun{ color, .. }) => color.len(),
        Process3dConfigMutation::SetContributions(Process3dConfigSetContributions{ json }) => json.len(),
        Process3dConfigMutation::AddContributions(value) => value.json.len(),
        Process3dConfigMutation::SetWorkshopCatalog(update) => update.entries.capacity().saturating_mul(std::mem::size_of::<SharedUtf8>()),
        Process3dConfigMutation::SetIsolated(value) => value.value.as_ref().map_or(0, String::len),
        Process3dConfigMutation::SetUtilityRequest(Process3dConfigSetUtilityRequest{ window_id, utility, .. }) => window_id.len() + utility.len(),
        Process3dConfigMutation::SetCamera(Process3dConfigSetCamera{ .. }) | Process3dConfigMutation::SetCursor(Process3dConfigSetCursor{ .. }) => 0,
    }
}

pub fn admit_process3d_config_mutation(mutation: &Process3dConfigMutation) -> Result<store::os_store::one_item::ArtifactStoreOneItemFootprint, String> {
    if let Process3dConfigMutation::SetWorkshopCatalog(update) = mutation {
        workshop_catalog_bytes(&update.entries).ok_or("Process3d Workshop catalog exceeds its retained extent")?;
    }
    let retained_bytes = process3d_config_mutation_retained_bytes(mutation);
    let envelope = match mutation {
        Process3dConfigMutation::SetContributions(Process3dConfigSetContributions{ .. }) | Process3dConfigMutation::AddContributions(_) => PROCESS3D_CONFIG_CONTRIBUTIONS_BYTES,
        _ => PROCESS3D_RETAINED_RAW_BYTES,
    };
    if retained_bytes > envelope {
        return Err("Process3d config mutation exceeds its fixed retained preparation envelope".into());
    }
    Ok(store::os_store::one_item::ArtifactStoreOneItemFootprint::for_leaf(mutation, retained_bytes))
}

pub fn prepare_process3d_config(base: &Process3dConfig, mutation: &Process3dConfigMutation) -> Result<(Process3dConfig, Vec<Process3dConfigMutation>), String> {
    admit_process3d_config_mutation(mutation)?;
    if process3d_config_retained_bytes(base).is_none_or(|bytes| bytes > PROCESS3D_CONFIG_STORE_MAXIMUM_BYTES) {
        return Err("Process3d config base exceeds its fixed retained preparation envelope".into());
    }
    let inverse = match mutation {
        Process3dConfigMutation::SetEngagementInput(Process3dConfigSetEngagementInput{ .. }) => Process3dConfigMutation::SetEngagementInput(Process3dConfigSetEngagementInput{ value: base.engagement_input.clone() }),
        Process3dConfigMutation::SetCamera(Process3dConfigSetCamera{ .. }) => Process3dConfigMutation::SetCamera(Process3dConfigSetCamera{ position: base.camera_position, target: base.camera_target, fov: base.camera_fov }),
        Process3dConfigMutation::SetSun(Process3dConfigSetSun{ .. }) => Process3dConfigMutation::SetSun(Process3dConfigSetSun{ enabled: base.sun_enabled, azimuth: base.sun_azimuth, elevation: base.sun_elevation, intensity: base.sun_intensity, color: base.sun_color.clone() }),
        Process3dConfigMutation::SetContributions(_) | Process3dConfigMutation::AddContributions(_) | Process3dConfigMutation::SetWorkshopCatalog(_) =>
            Process3dConfigMutation::SetWorkshopCatalog(Process3dConfigSetWorkshopCatalog { entries: base.workshop_catalog.clone() }),
        Process3dConfigMutation::SetIsolated(_) => Process3dConfigMutation::SetIsolated(semio_s_artifact_process_process3d_config::Process3dConfigSetIsolated { value: base.isolated_piece.clone() }),
        Process3dConfigMutation::SetCursor(Process3dConfigSetCursor{ .. }) => Process3dConfigMutation::SetCursor(Process3dConfigSetCursor{ value: base.resolved_up_to }),
        Process3dConfigMutation::SetUtilityRequest(Process3dConfigSetUtilityRequest{ .. }) => Process3dConfigMutation::SetUtilityRequest(Process3dConfigSetUtilityRequest{ window_id: base.utility_request_window_id.clone(), utility: base.utility_request.clone(), revision: base.utility_request_revision }),
    };
    let workshop_catalog = match mutation {
        Process3dConfigMutation::SetContributions(update) => workshop_text_unit(&update.json).into_iter().collect(),
        Process3dConfigMutation::AddContributions(update) => {
            let unit = workshop_text_unit(&update.json);
            let mut entries = Vec::with_capacity(base.workshop_catalog.len() + usize::from(unit.is_some()));
            entries.extend(base.workshop_catalog.iter().cloned());
            entries.extend(unit);
            entries
        }
        Process3dConfigMutation::SetWorkshopCatalog(update) => update.entries.clone(),
        _ => base.workshop_catalog.clone(),
    };
    let mut post = Process3dConfig {
        workshop_catalog,
        engagement_input: match mutation {
            Process3dConfigMutation::SetEngagementInput(update) => update.value.clone(),
            _ => base.engagement_input.clone(),
        },
        sun_color: match mutation {
            Process3dConfigMutation::SetSun(update) => update.color.clone(),
            _ => base.sun_color.clone(),
        },
        isolated_piece: match mutation {
            Process3dConfigMutation::SetIsolated(update) => update.value.clone(),
            _ => base.isolated_piece.clone(),
        },
        utility_request_window_id: match mutation {
            Process3dConfigMutation::SetUtilityRequest(update) => update.window_id.clone(),
            _ => base.utility_request_window_id.clone(),
        },
        utility_request: match mutation {
            Process3dConfigMutation::SetUtilityRequest(update) => update.utility.clone(),
            _ => base.utility_request.clone(),
        },
        camera_position: base.camera_position,
        camera_target: base.camera_target,
        camera_fov: base.camera_fov,
        sun_enabled: base.sun_enabled,
        sun_azimuth: base.sun_azimuth,
        sun_elevation: base.sun_elevation,
        sun_intensity: base.sun_intensity,
        resolved_up_to: base.resolved_up_to,
        utility_request_revision: base.utility_request_revision,
    };
    match mutation {
        Process3dConfigMutation::SetCamera(update) => {
            post.camera_position = update.position;
            post.camera_target = update.target;
            post.camera_fov = update.fov;
        }
        Process3dConfigMutation::SetSun(update) => {
            post.sun_enabled = update.enabled;
            post.sun_azimuth = update.azimuth;
            post.sun_elevation = update.elevation;
            post.sun_intensity = update.intensity;
        }
        Process3dConfigMutation::SetCursor(update) => post.resolved_up_to = update.value,
        Process3dConfigMutation::SetUtilityRequest(update) => post.utility_request_revision = update.revision,
        _ => {}
    }
    if matches!(mutation, Process3dConfigMutation::AddContributions(_))
        && workshop_catalog_bytes(&post.workshop_catalog).is_none_or(|bytes| bytes > PROCESS3D_CONFIG_CONTRIBUTIONS_BYTES)
    {
        return Err("Process3d contributions exceed their fixed retained preparation envelope".into());
    }
    if process3d_config_retained_bytes(&post).is_none_or(|bytes| bytes > PROCESS3D_CONFIG_STORE_MAXIMUM_BYTES) {
        return Err("Process3d config post-state exceeds its fixed retained preparation envelope".into());
    }
    Ok((post, vec![inverse]))
}

impl store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<Process3dConfig, Process3dConfigMutation> for Process3dConfigStorePreparationFactory {
    fn begin_batch_digest(
        &self,
        edit: &mut Option<Box<protocol::Edit<Process3dConfigMutation>>>,
        grant: semio_framework_value::retained_clone::RetainedCloneGrant,
    ) -> Result<Option<(Box<dyn store::ArtifactStoreBatchDigest<Process3dConfigMutation>>, semio_framework_value::retained_clone::RetainedCloneProgress)>, semio_framework_value::ValueError> {
        store::admit_artifact_batch_digest(edit, grant)
    }

    fn preflight(&self, mutation: &Process3dConfigMutation, lane: store::os_store::store_schema::HistoryLane) -> Result<store::os_store::one_item::ArtifactStoreOneItemFootprint, String> {
        if lane != store::os_store::store_schema::HistoryLane::Document {
            return Err("Process3d config preparation rejected its lane".into());
        }
        admit_process3d_config_mutation(mutation)
    }

    fn begin_demand(&self, _mutation: &Process3dConfigMutation, _lane: store::os_store::store_schema::HistoryLane) -> Result<semio_framework_value::retained_clone::RetainedCloneBirthDemand, semio_framework_value::ValueError> {
        Ok(semio_framework_value::retained_clone::RetainedCloneBirthDemand { capacity_bytes: size_of::<Process3dConfigStorePreparation>(), depth: 1 })
    }

    fn begin_copy_byte_demand(&self, mutation: &Process3dConfigMutation, lane: store::os_store::store_schema::HistoryLane) -> Result<usize, semio_framework_value::ValueError> {
        self.begin_demand(mutation, lane)?;
        size_of::<store::os_store::one_item_publication::ArtifactStoreOneItemPreparationRequest<Process3dConfig, Process3dConfigMutation, Process3dConfigMutation>>().checked_add(size_of::<Process3dConfigStorePreparation>()).ok_or_else(|| semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::OwnershipLimit, "original preparation header quote overflow"))
    }

    fn begin(
        &self,
        request: store::os_store::one_item_publication::ArtifactStoreOneItemPreparationRequest<Process3dConfig, Process3dConfigMutation, Process3dConfigMutation>,
        grant: store::os_store::one_item::ArtifactStoreOneItemGrant,
    ) -> Result<
        (Box<dyn store::os_store::one_item_publication::ArtifactStoreOneItemPreparation<Process3dConfig, Process3dConfigMutation>>, semio_framework_value::retained_clone::RetainedCloneProgress),
        (semio_framework_value::ValueError, store::os_store::one_item_publication::ArtifactStoreOneItemPreparationRequest<Process3dConfig, Process3dConfigMutation, Process3dConfigMutation>),
    > {
        if request.lane != store::os_store::store_schema::HistoryLane::Document
            || request.operation != request.authority.operation()
            || request.generation != request.authority.generation()
            || request.base_revision != request.authority.base_revision()
            || request.authority.actor().len() > store::os_store::one_item::ARTIFACT_STORE_ONE_ITEM_ID_BYTES
        {
            return Err((semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "Process3d config preparation rejected its original publication authority"), request));
        }
        let demand = match self.begin_demand(&request.mutation, request.lane) {
            Ok(demand) => demand,
            Err(error) => return Err((error, request)),
        };
        let progress = match demand.admit(grant.retained_grant()) {
            Ok(progress) => progress,
            Err(error) => return Err((error, request)),
        };
        Ok((Box::new(Process3dConfigStorePreparation { owners: store::OneItemOwners::from_request(request),
                sealer: None, checkpoint: store::os_store::one_item::ArtifactStoreOneItemCheckpoint::default(), last_work: 0, cancelled: false }), progress))
    }
}

impl store::os_store::one_item_publication::ArtifactStoreOneItemPreparation<Process3dConfig, Process3dConfigMutation> for Process3dConfigStorePreparation {
    fn advance(&mut self, _body: usize, grant: ArtifactStoreOneItemGrant, receiving: &mut NativeDecodeControl<'_>) -> Result<ArtifactStoreOneItemPreparationStep, OriginalReceivingPrimary> {
        self.last_work = 0;
        if !grant.permits_one() || self.cancelled || self.owners.is_closing() {
            return Ok(ArtifactStoreOneItemPreparationStep::Blocked);
        }
        if let Some(sealer) = self.sealer.as_mut() {
            let step = sealer.advance(grant, receiving);
            self.last_work = sealer.last_turn_work();
            self.checkpoint = sealer.progress();
            if matches!(&step, Ok(ArtifactStoreOneItemPreparationStep::Prepared(..))) {
                sealer.record_foreign_step_presence(false);
            }
            return step.map_err(Into::into);
        }
        if self.owners.refused.is_some() {
            return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "Process3d config preparation retains its Store refusal").into());
        }
        if let Some(error) = self.owners.failure.as_ref() {
            return Err(error.clone().into());
        }
        if self.owners.candidate.is_some() {
            return self.begin_seal(grant, receiving);
        }
        self.prepare_candidate(grant, receiving)
    }
    fn last_turn_work(&self) -> u64 {
        self.last_work
    }

    fn checkpoint(&self) -> store::os_store::one_item::ArtifactStoreOneItemCheckpoint {
        self.checkpoint
    }

    fn prepared(&self) -> Option<&store::os_store::one_item_publication::ArtifactStoreOneItemPrepared<Process3dConfig, Process3dConfigMutation>> {
        self.sealer.as_ref().and_then(ConfigSealer::prepared)
    }

    fn take_prepared(&mut self) -> Option<store::os_store::one_item_publication::ArtifactStoreOneItemPrepared<Process3dConfig, Process3dConfigMutation>> {
        self.sealer.as_mut().and_then(ConfigSealer::take_prepared)
    }

    fn cancel(&mut self) {
        self.cancelled = true;
        if let Some(sealer) = self.sealer.as_mut() {
            sealer.cancel();
        }
    }

    fn has_pending_receiving_recovery(&self) -> bool {
        false
    }

    fn pending_receiving_demand(&self) -> Option<semio_framework_value::RetirementDemand> {
        None
    }

    fn pending_receiving_recovery(&mut self) -> Option<semio_framework_value::native_decoding::construction::NativeRecoveryLoan<'_>> {
        None
    }

    fn finish_receiving_recovery(&mut self, _body: usize, _: &mut semio_framework_value_native_owned::native_decoding::NativeRetirementDecodeControl<'_, '_>) -> semio_framework_value::RetainedWorkOutcome<semio_framework_value::retained_clone::RetainedCloneProgress, semio_framework_value::OriginalReceivingPrimary> {
        semio_framework_value::RetainedWorkOutcome { result: Ok(Default::default()), work: 0 }
    }

    fn begin_close(&mut self) {
        if let Some(sealer) = self.sealer.as_mut() {
            sealer.begin_close();
        }
        self.owners.begin_close();
    }

    fn close_step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> semio_framework_value::OriginalRetirementPoll {
        if let Some(sealer) = self.sealer.as_mut().filter(|sealer| !sealer.terminal_is_empty()) {
            let child = semio_framework_value::RetainedCloneGrant { maximum_depth: effect.grant().maximum_depth.saturating_sub(1), ..effect.grant() };
            let result = (|| {
                let step = RetirementPollExit::resume(sealer.close_step(&mut effect.nested(child)))?;
                Ok(RetainedCloneStep::Progress(step.progress()))
            })();
            return RetirementPollExit::settle(effect, result);
        }
        self.owners.close_step(effect)
    }

    fn next_close_work(&self, body: usize) -> Result<u64, ValueError> {
        if let Some(sealer) = self.sealer.as_ref().filter(|sealer| !sealer.terminal_is_empty()) {
            return sealer.retirement_work_demand(body)?.ok_or_else(|| ValueError::literal(ValueRefusalKind::UnsupportedOwner, "Process3d config sealer lacks its retirement Work quote"));
        }
        self.owners.next_close_work(body)
    }

    fn next_close_copy_byte_demand(&self) -> Result<usize, ValueError> {
        Ok(self.close_demands(0)?.copy_bytes)
    }

    fn next_close_capacity_byte_demand(&self, maximum_copy_bytes: usize) -> Result<usize, ValueError> {
        Ok(self.close_demands(maximum_copy_bytes)?.capacity_bytes)
    }

    fn next_close_release_byte_demand(&self) -> Result<usize, ValueError> {
        Ok(self.close_demands(0)?.release_bytes)
    }

    fn next_close_depth_demand(&self) -> Result<usize, ValueError> {
        Ok(self.close_demands(0)?.depth)
    }

    fn terminal_is_empty(&self) -> bool {
        self.sealer.as_ref().is_none_or(ConfigSealer::terminal_is_empty) && self.owners.terminal_is_empty()
    }
}

impl Process3dConfigStorePreparation {
    fn close_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if let Some(sealer) = self.sealer.as_ref().filter(|sealer| !sealer.terminal_is_empty()) {
            let mut demand = sealer.retirement_demands(body)?;
            demand.depth = demand.depth.checked_add(1).ok_or_else(|| ValueError::literal(ValueRefusalKind::DepthLimit, "Process3d config seal close depth overflow"))?;
            return Ok(demand);
        }
        self.owners.close_demands(body)
    }

    fn prepare_candidate(&mut self, grant: ArtifactStoreOneItemGrant, receiving: &mut NativeDecodeControl<'_>) -> Result<ArtifactStoreOneItemPreparationStep, OriginalReceivingPrimary> {
        let base = self.owners.base.as_ref().ok_or_else(|| ValueError::literal(ValueRefusalKind::InvariantViolated, "Process3d config preparation lost its exact base root"))?;
        let mutation = self.owners.mutation.as_ref().ok_or_else(|| ValueError::literal(ValueRefusalKind::InvariantViolated, "Process3d config preparation lost its mutation owner"))?;
        let state_bytes = process3d_config_retained_bytes(base.get()).ok_or_else(|| ValueError::literal(ValueRefusalKind::OwnershipLimit, "Process3d base catalog exceeds its retained extent"))?;
        let mutation_bytes = process3d_config_mutation_retained_bytes(mutation);
        let copy_bytes = 2 * state_bytes + 2 * mutation_bytes + size_of::<(Process3dConfig, Vec<Process3dConfigMutation>, Process3dConfigMutation)>();
        let demand = RetirementDemand { copy_bytes, capacity_bytes: copy_bytes, depth: 2, ..Default::default() };
        if !retained_clone_grant_admits(grant.retained_grant(), demand) || !receiving.prepare_work(1)? {
            return Ok(ArtifactStoreOneItemPreparationStep::Blocked);
        }
        self.last_work = 1;
        let (post, inverse) = match prepare_process3d_config(base.get(), mutation) {
            Ok(candidate) => candidate,
            Err(message) => {
                let error = ValueError::new(ValueRefusalKind::OwnershipLimit, message);
                *self.owners.failure = Some(error.clone());
                receiving.commit_work(1)?;
                return Err(error.into());
            }
        };
        let mut capacity = process3d_config_retained_bytes(&post).expect("prepared config extent was checked");
        capacity += inverse.capacity() * size_of::<Process3dConfigMutation>() + inverse.iter().map(process3d_config_mutation_retained_bytes).sum::<usize>();
        let text_created = match mutation {
            Process3dConfigMutation::SetContributions(_) => !post.workshop_catalog.is_empty(),
            Process3dConfigMutation::AddContributions(_) => post.workshop_catalog.len() > base.get().workshop_catalog.len(),
            _ => false,
        };
        if text_created {
            capacity += post.workshop_catalog.last().map_or(0, SharedUtf8::original_allocation_bytes);
        }
        let mutation = self.owners.mutation.take().expect("observed config mutation");
        *self.owners.candidate = Some((post, inverse, mutation));
        let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: copy_bytes, retained_capacity_bytes: capacity, ..Default::default() };
        receiving.commit_work(1).map_err(|error| error.with_retained_progress(progress))?;
        Ok(ArtifactStoreOneItemPreparationStep::Progress(self.checkpoint, progress))
    }

    fn begin_seal(&mut self, grant: ArtifactStoreOneItemGrant, receiving: &mut NativeDecodeControl<'_>) -> Result<ArtifactStoreOneItemPreparationStep, OriginalReceivingPrimary> {
        let constructor = ConfigSealer::constructor_demand();
        let authority = self.owners.authority.as_ref().expect("original config Store authority");
        let arc_bytes = semio_framework_value::retirement::arc_custody::shared_retirement_allocation_bytes::<Process3dConfig>();
        let metadata_quote = 4 * (authority.actor().len() + authority.line_id().map_or(0, str::len) + authority.group_id().map_or(0, str::len) + 256);
        let edit_quote = size_of::<Process3dConfigMutation>() + metadata_quote;
        let retained = grant.retained_grant();
        let demand = RetirementDemand {
            copy_bytes: ConfigSealer::constructor_copy_byte_demand(),
            capacity_bytes: constructor.capacity_bytes + arc_bytes + edit_quote,
            depth: constructor.depth,
            ..Default::default()
        };
        if !retained_clone_grant_admits(retained, demand) || !receiving.prepare_work(1)? {
            return Ok(ArtifactStoreOneItemPreparationStep::Blocked);
        }
        let (post, inverse, mutation) = self.owners.candidate.take().expect("observed config candidate");
        let authority = self.owners.authority.take().expect("original config Store authority");
        let mutations = self.owners.mutation_retirement.take().expect("original config mutation issuer");
        let snapshots = self.owners.snapshot_retirement.take().expect("original config snapshot issuer");
        let edit = authority.next_edit(mutation, inverse);
        let meta = &edit.mutation_meta[0];
        let edit_bytes = edit.forwards.capacity() * size_of::<Process3dConfigMutation>()
            + edit.mutation_meta.capacity() * std::mem::size_of_val(meta)
            + edit.id.capacity()
            + edit.actor.as_ref().map_or(0, String::capacity)
            + edit.line.as_ref().map_or(0, String::capacity)
            + meta.mutation_id.as_ref().map_or(0, |id| id.0.capacity())
            + meta.author_id.as_ref().map_or(0, |id| id.0.capacity())
            + meta.group_id.as_ref().map_or(0, String::capacity);
        let wrapper_progress = RetainedCloneProgress { copied_items: 1, retained_capacity_bytes: arc_bytes + edit_bytes, ..Default::default() };
        self.last_work = 1;
        match authority.begin_one_item_seal(edit, Arc::new(post), mutations, snapshots, retained) {
            Ok((sealer, progress)) => {
                self.sealer = Some(sealer);
                let progress = RetainedCloneProgress { retained_capacity_bytes: progress.retained_capacity_bytes + wrapper_progress.retained_capacity_bytes, ..progress };
                receiving.commit_work(1).map_err(|error| error.with_retained_progress(progress))?;
                Ok(ArtifactStoreOneItemPreparationStep::Progress(self.checkpoint, progress))
            }
            Err((error, authority, edit, post, mutations, snapshots)) => {
                *self.owners.authority = Some(authority);
                *self.owners.refused = Some((edit, post));
                *self.owners.mutation_retirement = Some(mutations);
                *self.owners.snapshot_retirement = Some(snapshots);
                receiving.commit_work(1).map_err(|error| error.with_retained_progress(wrapper_progress))?;
                Err(error.with_retained_progress(wrapper_progress).into())
            }
        }
    }
}
//#endregion 📬️ConfigStorePreparation

//#region 📬️ArtifactStorePreparation
pub use semio_s_artifact_process_process3d_host::{process3d_document_bytes, process3d_document_preparation_factory, process3d_mutation_retained_bytes, PROCESS3D_DOCUMENT_GRANT_BYTES, PROCESS3D_DOCUMENT_MAXIMUM_BYTES, PROCESS3D_DOCUMENT_TEXT_BYTES};

/// 🧮️ Runs the mutation's own semantic `diff`/`inverse` against `base` and applies the resulting diff,
/// so the retained lane and the batch lane can never diverge. An `Error`/`Fatal` outcome (a duplicate
/// step id, a missing target) is a REJECTION here, not a silent no-op: `MutationOutcome::error`/
/// `fatal` force an EMPTY diff, and publishing anyway would write a no-op edit into history.
pub fn prepare_process3d_document(base: &Process3dSnapshot, mutation: &Process3dMutation) -> Result<(Process3dSnapshot, Vec<Process3dMutation>), String> {
    process3d_mutation_retained_bytes(mutation).map_err(semio_framework_value::ValueError::into_message)?;
    process3d_document_bytes(base).map_err(semio_framework_value::ValueError::into_message)?;
    let outcome = <Process3dMutation as protocol::ColdMutation<Process3dSnapshot>>::diff(mutation, base);
    if let Some(message) = outcome.messages().iter().find(|message| matches!(message.level, semio_framework_diagnostic::Severity::Error | semio_framework_diagnostic::Severity::Fatal)) {
        return Err(format!("Process3d document mutation was refused by its own vocabulary: {}", message.message));
    }
    let inverse = <Process3dMutation as protocol::ColdMutation<Process3dSnapshot>>::inverse(mutation, base).map_err(semio_framework_value::ValueError::into_message)?;
    let post = protocol::apply_diff_cold(outcome.diff(), base).map_err(|error| format!("Process3d document mutation could not apply onto its exact base: {}", error.message))?;
    process3d_document_bytes(&post).map_err(semio_framework_value::ValueError::into_message)?;
    Ok((post, inverse))
}

//#endregion 📬️ArtifactStorePreparation

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
