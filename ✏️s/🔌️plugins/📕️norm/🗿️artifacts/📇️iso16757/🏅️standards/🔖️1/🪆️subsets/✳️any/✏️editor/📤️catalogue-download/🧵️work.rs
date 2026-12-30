//! 🧵️ Writes the IFC4 catalogue library from the borrowed snapshot into original download pages.

use super::{TOOL_ID, orders::Orders, refusal};
use crate::{Iso16757Command, Iso16757PlayApp, download_pages::DownloadPages};
use semio_framework_job::{InteractiveJobCloseStep, OriginalTurnFailure, StepContext};
use semio_framework_value::{RetirementDemand, ValueError, ValueRefusalKind};
use semio_plugin::{EditorApp, app::ArtifactOutputChunks, retained_command::{ArtifactCommandInputs, ArtifactCommandWork, ArtifactCommandWorkStep}};
use semio_s_artifact_norm_iso16757_checks_common::part_libraries::part_5::{IfcCatalogueWalk, IfcOrder};
use semio_s_artifact_norm_iso16757_model::{Iso16757Snapshot, part_1::Catalogue};
use std::mem::size_of;

type App = EditorApp<Iso16757PlayApp>;
const ACTIONS: usize = 512;
/// ⏱️ Paid operations of one turn.
pub(crate) const WORK_UNITS: u64 = 64;
pub(super) const NAME: &str = "catalogue.ifc";
pub(super) const MIME: &str = "application/x-step";
const INDEXING: (&str, &[u8]) = ("ifc-catalogue-index", r#"{"en":"Sorting and checking the catalogue","de":"Katalog wird sortiert und geprüft"}"#.as_bytes());
const WRITING: (&str, &[u8]) = ("ifc-catalogue-write", r#"{"en":"Writing the IFC file","de":"IFC-Datei wird geschrieben"}"#.as_bytes());

/// 🧵️ The catalogue export: paid indexes, a copyable position and the download pages.
pub struct CatalogueIfcWork {
    pages: DownloadPages,
    orders: Orders,
    walk: IfcCatalogueWalk,
    closing: bool,
}

impl Default for CatalogueIfcWork {
    fn default() -> Self {
        Self { pages: DownloadPages::new(NAME, MIME), orders: Default::default(), walk: Default::default(), closing: false }
    }
}

impl CatalogueIfcWork {
    fn stage(&self) -> (&'static str, &'static [u8]) { if self.orders.is_prepared() { WRITING } else { INDEXING } }

    fn advance(&mut self, catalogue: &Catalogue, cx: &mut StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        if !self.walk.is_checked() {
            if self.orders.sort(&IfcOrder::SOURCE, catalogue, cx)? && cx.charge_work_unit() {
                self.walk.write(catalogue, &self.orders, &mut [0], ACTIONS).map_err(refusal)?;
            }
            return Ok(());
        }
        if !self.orders.prepare(catalogue, cx)? { return Ok(()); }
        if let Some(note) = self.walk.note() {
            if self.orders.publish(note, cx)? { self.walk.accept_note(); }
            return Ok(());
        }
        self.pages.write(self.walk.is_complete(), cx, |page| self.walk.write_progress(catalogue, &self.orders, page, ACTIONS).map_err(|(error, written)| (refusal(error), written)))
    }

    fn close_demand(&self, bytes: usize) -> Result<RetirementDemand, ValueError> {
        if self.orders.terminal_is_empty() { self.pages.close_demand(bytes) } else { self.orders.close_demand(bytes) }
    }
}

impl ArtifactCommandWork<App> for CatalogueIfcWork {
    fn tool_id(&self) -> &'static str { TOOL_ID }

    fn extent(&self, command: &Iso16757Command, _: &Iso16757Snapshot, _: &protocol::InteractionState, _: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<App>>) -> Option<usize> {
        (!self.pages.is_complete() && matches!(command, Iso16757Command::ExportIfcCatalogue(_))).then_some(1)
    }

    fn receive_original_output_chunks(&mut self, original: &mut Option<ArtifactOutputChunks>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.pages.receive(original, cx)
    }

    fn work_demands(&self, _: &ArtifactCommandInputs<'_, App>, _: usize) -> Result<RetirementDemand, ValueError> {
        if self.pages.is_sealed() || self.orders.is_prepared() && self.walk.note().is_none() { return self.pages.demand(self.walk.is_complete()); }
        Ok(RetirementDemand { depth: 1, ..Default::default() })
    }

    fn step(&mut self, input: &ArtifactCommandInputs<'_, App>, cx: &mut StepContext<'_>) -> Result<ArtifactCommandWorkStep<App>, OriginalTurnFailure> {
        if cx.is_cancelled() { return Err(ValueError::literal(ValueRefusalKind::Canceled, "IFC catalogue export cancelled").into()); }
        crate::static_box::authority(input, cx)?;
        if self.pages.is_complete() || !matches!(input.command, Iso16757Command::ExportIfcCatalogue(_)) { return Err(ValueError::invariant("the IFC catalogue command changed or completed").into()); }
        let (before, (stage, preview)) = (cx.fuel_remaining(), self.stage());
        cx.set_stage(stage);
        if self.pages.is_sealed() {
            if let Some(download) = self.pages.publish(cx)? { return Ok(ArtifactCommandWorkStep::CompleteDownload { download, ephemeral: Default::default() }); }
        } else {
            for _ in 0..WORK_UNITS {
                let fuel = cx.fuel_remaining();
                self.advance(&input.snapshot.catalogue, cx)?;
                if self.pages.is_sealed() || cx.fuel_remaining() == fuel || cx.should_yield() || self.stage().0 != stage { break; }
            }
        }
        Ok(if cx.fuel_remaining() == before { ArtifactCommandWorkStep::Pending { stage, preview } } else { ArtifactCommandWorkStep::Progress { stage, preview } })
    }

    fn begin_close(&mut self) { self.closing = true; }
    fn terminal_is_empty(&self) -> bool { self.orders.terminal_is_empty() && self.pages.terminal_is_empty() }
    fn terminal_frame_release_bytes(&self) -> Option<usize> { self.terminal_is_empty().then_some(size_of::<Self>()) }
    fn next_close_copy_byte_demand(&self) -> Result<usize, ValueError> { Ok(self.close_demand(0)?.copy_bytes) }
    fn next_close_capacity_byte_demand(&self, bytes: usize) -> Result<usize, ValueError> { Ok(self.close_demand(bytes)?.capacity_bytes) }
    fn next_close_release_byte_demand(&self) -> Result<usize, ValueError> { Ok(self.close_demand(0)?.release_bytes) }
    fn next_close_depth_demand(&self) -> Result<usize, ValueError> { Ok(self.close_demand(0)?.depth) }

    fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        if !self.closing { return Ok(InteractiveJobCloseStep::Blocked); }
        if !self.orders.terminal_is_empty() {
            let (before, reserved) = (cx.retained_progress(), cx.reserved_return_progress());
            self.orders.close_step(cx)?;
            return Ok(InteractiveJobCloseStep::Pending { progress: cx.fresh_retained_progress_since(before, reserved)? });
        }
        self.pages.close_step(cx)
    }
}
