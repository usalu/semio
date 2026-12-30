//! 🔍️ Classifies the elected archive member from its bounded original magic prefix.
use super::{Files, SourcePackage, StableSource, invalid, perform};
use super::super::super::PackageSnapshotInput;
use crate::standards::v2_0::subsets::any::schema::snapshot::GltfSourceForm;
use semio_framework_job::{OriginalTurnFailure, StepContext};
use semio_framework_pack_json::JsonReadSource;
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetirementDemand, ValueError};
use std::mem::size_of;

#[derive(Default)]
pub(super) struct RootFormat {
    page: Option<(usize, u64)>,
    result: Option<GltfSourceForm>,
}

impl RootFormat {
    fn advance(
        &mut self, snapshot: &PackageSnapshotInput, ordinal: usize, effect: &mut RetainedAllocationEffect<'_>,
    ) -> Result<Option<RetainedCloneProgress>, ValueError> {
        let (lookup, traverse) = snapshot.member_demand(ordinal)?;
        let (depth, scan) = self.page.unwrap_or_default();
        let metadata = size_of::<Self>();
        let demand = RetirementDemand { copy_bytes: lookup.copy_bytes + metadata, depth: lookup.depth.max(depth), ..lookup };
        if effect.grant().maximum_items < 2 || !effect.funds(demand, traverse + scan + 1)? { return Ok(None); }
        let Some((progress, member)) = snapshot.member(ordinal, effect)? else { return Ok(None); };
        let pay = |effect: &mut RetainedAllocationEffect<'_>, units| -> Result<(), ValueError> {
            if effect.performed(units).map_err(|error| error.with_retained_progress(progress))? { return Ok(()); }
            Err(invalid("package root format exceeded Work").with_retained_progress(progress))
        };
        if member.len() < 4 {
            pay(effect, 1)?;
            self.result = Some(GltfSourceForm::Json);
        } else {
            let pages = member.retained_bytes();
            if self.page.is_none() {
                let depth = pages.next_get_depth_demand(0).map_err(ValueError::from)
                    .map_err(|error| error.with_retained_progress(progress))?;
                let work = JsonReadSource::byte_span_work_demand(pages, 0).map_err(|error| error.with_retained_progress(progress))?
                    .ok_or_else(|| invalid("package root header has no page quote").with_retained_progress(progress))?;
                pay(effect, 1)?;
                self.page = Some((depth, work));
            } else {
                let turn = pages.byte_span_source_step(0, 4, scan);
                let actual = u64::try_from(turn.work)
                    .map_err(|_| invalid("package root header Work overflow").with_retained_progress(progress))?;
                pay(effect, actual + 1)?;
                let prefix = turn.result.map_err(|error| ValueError::from(error).with_retained_progress(progress))?
                    .filter(|prefix| prefix.len() == 4)
                    .ok_or_else(|| invalid("package root header changed extent").with_retained_progress(progress))?;
                self.result = Some(if prefix == b"glTF" { GltfSourceForm::Glb } else { GltfSourceForm::Json });
            }
        }
        progress.checked_add(RetainedCloneProgress { copied_items: 1, copied_bytes: metadata, ..Default::default() }).map(Some)
    }
}

impl SourcePackage {
    /// 🔬️ Advances one original-member prefix action and returns its storage form when settled.
    pub(in super::super) fn selected_root_format(
        &mut self, source: &StableSource<Files>, archive: usize, cx: &mut StepContext<'_>,
    ) -> Result<Option<GltfSourceForm>, OriginalTurnFailure> {
        if !self.wire_source_ready(source, archive, cx)? { return Ok(None); }
        let epoch = cx.original_source_epoch().ok_or_else(|| invalid("package source epoch is absent"))?;
        if self.wire.epoch != Some(epoch) { self.wire.bind_epoch(epoch, cx)?; return Ok(None); }
        if let Some(result) = self.wire.format.result { return Ok(Some(result)); }
        let ordinal = self.root.released_winner().flatten().ok_or_else(|| invalid("package root was not selected"))?;
        let snapshot = self.retirement.original().ok_or_else(|| invalid("snapshot source is absent"))?;
        let format = &mut self.wire.format;
        perform(cx, |effect| format.advance(snapshot, ordinal, effect))?;
        Ok(format.result)
    }
}
