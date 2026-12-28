//! 📤️ Pages a frozen component sample in vertex order for the retained presenter.

use semio_ui_prepared::{PreparedMeshPreviewPage, PreparedMeshPreviewPatch};

pub(super) fn build_page(count: usize, page_index: u64, mut patch: impl FnMut(usize) -> Option<PreparedMeshPreviewPatch>) -> Option<(PreparedMeshPreviewPage, bool)> {
    let start = usize::try_from(page_index).ok()?.checked_mul(PreparedMeshPreviewPage::CAPACITY)?;
    if start >= count {
        return None;
    }
    let end = start.saturating_add(PreparedMeshPreviewPage::CAPACITY).min(count);
    let mut page = PreparedMeshPreviewPage::new();
    for index in start..end {
        page.try_push(patch(index)?).ok()?;
    }
    Some((page, end == count))
}

#[cfg(test)]
#[path = "🧪️mesh-pages.rs"]
mod tests;

use semio_framework_job::{close_original_retained_effect_step, OriginalTurnFailure, StepContext};
use semio_framework_value::{RetainedCloneStep, RetirementDemand, ValueError};
use semio_os_infinite_world_model::World3dBuildContext;
use semio_ui_prepared::{PreparedMeshPreviewFrameMarker, PreparedMeshPreviewIdentity, PreparedMeshPreviewReceipt, PreparedMeshPreviewStatus, PreparedRenderUpload};

use super::WorldComponentPreviewMesh;

pub(super) struct SampleUpload {
    receipt: PreparedMeshPreviewReceipt,
    page: Option<PreparedRenderUpload>,
    marker: Option<PreparedMeshPreviewFrameMarker>,
    alias_pending: bool,
    bounds: ([f32; 3], [f32; 3]),
}

impl SampleUpload {
    pub(super) fn admit(
        identity: PreparedMeshPreviewIdentity,
        mesh: &WorldComponentPreviewMesh,
        context: &mut StepContext<'_>,
    ) -> Result<Option<Self>, OriginalTurnFailure> {
        if mesh.ready_revision() != Some(identity.version()) { return Ok(None); }
        let Some(bounds) = mesh.bounds() else { return Ok(None); };
        let Some(count) = mesh.patch_count().filter(|count| *count != 0) else { return Ok(None); };
        let (mut demand, work) = PreparedMeshPreviewReceipt::admission_demand()?;
        demand.copy_bytes += page_bytes();
        let mut sample = None;
        close_original_retained_effect_step(context, demand, |effect| {
            let rows = count.min(PreparedMeshPreviewPage::CAPACITY) as u64;
            if !effect.funds(demand, work + rows)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            if !effect.performed(rows)? { return Err(ValueError::invariant("funded component page exceeded its work grant")); }
            let Some((patches, final_page)) = build_mesh_page(mesh, count, 0) else {
                return Err(ValueError::invariant("ready component sample has an invalid first page"));
            };
            let Some((receipt, acknowledger, mut progress)) = PreparedMeshPreviewReceipt::new_funded(identity, || {}, effect)? else {
                return Err(ValueError::invariant("funded component receipt failed admission"));
            };
            progress.copied_bytes += page_bytes();
            sample = Some(Self { receipt, bounds, marker: None, alias_pending: true, page: Some(PreparedRenderUpload::MeshPreview { identity, page_index: 0, final_page, patches, acknowledger: Some(acknowledger) }) });
            Ok(RetainedCloneStep::Progress(progress))
        })?;
        Ok(sample)
    }

    pub(super) fn progress(&self, vertices: usize) -> Option<(u64, u64)> {
        let PreparedMeshPreviewStatus::Pending { next_page } = self.status() else { return None; };
        let pages = vertices.div_ceil(PreparedMeshPreviewPage::CAPACITY) as u64;
        Some((next_page.min(pages), pages))
    }

    pub(super) fn status(&self) -> PreparedMeshPreviewStatus {
        self.receipt.status()
    }

    pub(super) fn presented(&self) -> bool {
        self.receipt.presented()
    }

    pub(super) fn sealed(&self) -> Option<(PreparedMeshPreviewIdentity, ([f32; 3], [f32; 3]))> {
        matches!(self.status(), PreparedMeshPreviewStatus::Sealed { .. }).then(|| self.receipt.identity().map(|identity| (identity, self.bounds))).flatten()
    }

    pub(super) fn cancel(&self) {
        self.receipt.cancel();
    }

    pub(super) fn needs_draw(&self) -> bool {
        self.alias_pending && self.sealed().is_some()
    }

    pub(super) fn marker_ready(&self) -> bool {
        self.marker.as_ref().and_then(PreparedMeshPreviewFrameMarker::identity).is_some()
    }

    pub(super) fn prepare_marker(&mut self, context: &mut StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        if self.marker.is_some() || self.sealed().is_none() {
            return Ok(());
        }
        let demand = self.receipt.frame_observer_demand();
        close_original_retained_effect_step(context, demand, |effect| {
            let Some((marker, progress)) = PreparedMeshPreviewFrameMarker::new_funded(&self.receipt, effect)? else {
                return Ok(RetainedCloneStep::Progress(Default::default()));
            };
            self.marker = Some(marker);
            Ok::<_, ValueError>(RetainedCloneStep::Progress(progress))
        })?;
        Ok(())
    }

    pub(super) fn use_alias(&mut self, context: &mut World3dBuildContext) -> Option<(PreparedMeshPreviewIdentity, ([f32; 3], [f32; 3]))> {
        self.alias_pending = true;
        let identity = self.marker.as_ref()?.identity()?;
        let marker = self.marker.take()?;
        match context.try_use_mesh_preview(marker) {
            Ok(()) => { self.alias_pending = false; Some((identity, self.bounds)) }
            Err(marker) => { self.marker = Some(marker); None }
        }
    }

    pub(super) fn prepare_page(&mut self, mesh: &WorldComponentPreviewMesh, context: &mut StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        let PreparedMeshPreviewStatus::Pending { next_page } = self.status() else { return Ok(()); };
        if self.page.is_some() { return Ok(()); }
        let Some(identity) = self.receipt.identity() else { return Ok(()); };
        if mesh.ready_revision() != Some(identity.version()) {
            self.cancel();
            return Ok(());
        }
        let Some(count) = mesh.patch_count() else { return Ok(()); };
        let Some(page_index) = u32::try_from(next_page).ok() else { return Ok(()); };
        let mut demand = self.receipt.fork_demand();
        demand.copy_bytes += page_bytes();
        close_original_retained_effect_step(context, demand, |effect| {
            let Some(start) = (page_index as usize).checked_mul(PreparedMeshPreviewPage::CAPACITY).filter(|start| *start < count) else {
                return Err(ValueError::invariant("component presenter advanced beyond its frozen sample"));
            };
            let rows = (count - start).min(PreparedMeshPreviewPage::CAPACITY) as u64;
            if !effect.funds(demand, rows + 1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            if !effect.performed(rows)? { return Err(ValueError::invariant("funded component page exceeded its work grant")); }
            let Some((patches, final_page)) = build_mesh_page(mesh, count, next_page) else {
                return Err(ValueError::invariant("ready component sample has an invalid page"));
            };
            let Some((acknowledger, mut progress)) = self.receipt.fork_funded(effect)? else {
                return Ok(RetainedCloneStep::Progress(Default::default()));
            };
            progress.copied_bytes += page_bytes();
            self.page = Some(PreparedRenderUpload::MeshPreview { identity, page_index, final_page, patches, acknowledger: Some(acknowledger) });
            Ok(RetainedCloneStep::Progress(progress))
        })?;
        Ok(())
    }

    pub(super) fn submit(&mut self, context: &mut World3dBuildContext) {
        if !matches!(self.status(), PreparedMeshPreviewStatus::Pending { .. }) { return; }
        if let Some(page) = self.page.take() {
            self.page = context.try_push_mesh_preview(page).err();
        }
    }

    pub(super) fn close_step(&mut self, context: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if let Some(marker) = self.marker.as_mut() {
            if super::component_retained_effect(context, |effect| marker.close_step(effect))?.is_none() { return Ok(false); }
            self.marker = None;
        }
        if let Some(page) = self.page.as_mut() {
            let PreparedRenderUpload::MeshPreview { acknowledger, .. } = page else {
                return Err(ValueError::invariant("component preview holds an unrelated render upload").into());
            };
            if let Some(owner) = acknowledger.as_mut() {
                if super::component_retained_effect(context, |effect| owner.close_step(effect))?.is_none() { return Ok(false); }
                *acknowledger = None;
            }
            self.page = None;
        }
        if self.receipt.identity().is_some() && super::component_retained_effect(context, |effect| self.receipt.close_step(effect))?.is_none() {
            return Ok(false);
        }
        Ok(self.receipt.identity().is_none())
    }
}

fn page_bytes() -> usize {
    std::mem::size_of::<PreparedRenderUpload>()
}

fn build_mesh_page(mesh: &WorldComponentPreviewMesh, count: usize, page: u64) -> Option<(PreparedMeshPreviewPage, bool)> {
    build_page(count, page, |index| {
        let patch = mesh.patch(index)?;
        Some(PreparedMeshPreviewPatch { vertex: patch.vertex, position: patch.position, normal: patch.normal })
    })
}
