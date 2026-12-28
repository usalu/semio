//! 🫴️ Receives a saved map window from its original Pack bytes: the record is read through a twin that holds the two layer
//! maps as natively receivable ordered maps, then moved into the window's retained maps.

use super::{LayerMap, MapWindowConfig};
use semio_framework_value::{NativeDecodeControl, OriginalReceivingPrimary, OriginalRetirementPoll, RetainedAllocationEffect, RetainedCloneGrant, RetainedCloneProgress, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError};
use semio_framework_value_native_decoding_loan::NativeRetirementDecodeControl;
use semio_framework_value_ordered::ordered::OrderedMap;
use store::os_store::codec_registry::native_snapshot::{OriginalArtifactPackReceiving, OriginalArtifactSnapshotReceiving, OriginalSnapshotRecordReceiving};

/// 🪞️ The record of [`MapWindowConfig`], field for field.
#[derive(semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslReceiving, semio_framework_value::RetireOwned)]
#[dsl(layout = "lines")]
pub struct MapWindowRecord {
    #[dsl(block)]
    pub layer_visibility: OrderedMap<bool>,
    pub camera_json: String,
    pub render_mode: String,
    pub vector_style: String,
    pub lod_mode: String,
    #[dsl(block)]
    pub layer_stroke_scale: OrderedMap<f64>,
    pub layer_order: Vec<String>,
    pub free_placement: bool,
    pub table_view: String,
}

/// 📤️ Moves a received map into the window's retained form and retires the original.
fn retained<V: Clone>(received: OrderedMap<V>) -> LayerMap<V> {
    let map = received.iter().map(|(key, value)| (key.clone(), value.clone())).collect();
    received.retire_cold();
    map
}

impl From<MapWindowRecord> for MapWindowConfig {
    fn from(record: MapWindowRecord) -> Self {
        let MapWindowRecord { layer_visibility, camera_json, render_mode, vector_style, lod_mode, layer_stroke_scale, layer_order, free_placement, table_view } = record;
        Self { layer_visibility: retained(layer_visibility), camera_json, render_mode, vector_style, lod_mode, layer_stroke_scale: retained(layer_stroke_scale), layer_order, free_placement, table_view }
    }
}

/// 📸️ The record receiver of one saved map window.
pub struct MapWindowReceiving(OriginalSnapshotRecordReceiving<MapWindowRecord>);

impl OriginalArtifactSnapshotReceiving<MapWindowConfig> for MapWindowReceiving {
    fn demands(&self, source: &[u8], body: usize) -> Result<RetirementDemand, ValueError> {
        OriginalArtifactSnapshotReceiving::demands(&self.0, source, body)
    }
    fn step(&mut self, source: &[u8], native: &mut NativeDecodeControl<'_>, body: usize, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneProgress, OriginalReceivingPrimary> {
        OriginalArtifactSnapshotReceiving::step(&mut self.0, source, native, body, effect)
    }
    fn nested_work(&self, source: &[u8], body: usize, maximum_work_units: u64) -> Result<Option<(u64, usize)>, ValueError> {
        OriginalArtifactSnapshotReceiving::nested_work(&self.0, source, body, maximum_work_units)
    }
    fn step_nested(&mut self, source: &[u8], native: &mut NativeDecodeControl<'_>, body: usize, maximum_work_units: u64, grant: RetainedCloneGrant) -> RetainedWorkPoll<RetainedCloneProgress, OriginalReceivingPrimary> {
        OriginalArtifactSnapshotReceiving::step_nested(&mut self.0, source, native, body, maximum_work_units, grant)
    }
    fn recovery_pending(&self) -> bool {
        OriginalArtifactSnapshotReceiving::recovery_pending(&self.0)
    }
    fn recover_pending(&mut self, control: &mut NativeRetirementDecodeControl<'_, '_>) -> RetainedWorkPoll<RetainedCloneProgress, OriginalReceivingPrimary> {
        OriginalArtifactSnapshotReceiving::recover_pending(&mut self.0, control)
    }
    fn is_ready(&self) -> bool {
        OriginalArtifactSnapshotReceiving::is_ready(&self.0)
    }
    fn take_demand(&self) -> Result<RetirementDemand, ValueError> {
        OriginalArtifactSnapshotReceiving::take_demand(&self.0)
    }
    fn take_into(&mut self, output: &mut Option<MapWindowConfig>, grant: RetainedCloneGrant) -> Result<RetainedCloneProgress, ValueError> {
        if output.is_some() {
            return Ok(Default::default());
        }
        let mut record = None;
        let progress = OriginalArtifactSnapshotReceiving::take_into(&mut self.0, &mut record, grant)?;
        *output = record.map(MapWindowConfig::from);
        Ok(progress)
    }
    fn close_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        OriginalArtifactSnapshotReceiving::close_demands(&self.0, body)
    }
    fn close_step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> OriginalRetirementPoll {
        OriginalArtifactSnapshotReceiving::close_step(&mut self.0, effect)
    }
    fn terminal_is_empty(&self) -> bool {
        OriginalArtifactSnapshotReceiving::terminal_is_empty(&self.0)
    }
}

impl OriginalArtifactPackReceiving for MapWindowConfig {
    type Receiving = MapWindowReceiving;

    fn original_pack_birth_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: std::mem::size_of::<MapWindowReceiving>(), depth: 1, ..Default::default() }
    }

    fn admit_original_pack(source: &[u8], limits: protocol::PackLimits, native: &NativeDecodeControl<'_>, grant: RetainedCloneGrant) -> Result<Option<(MapWindowReceiving, RetainedCloneProgress)>, ValueError> {
        Ok(OriginalSnapshotRecordReceiving::<MapWindowRecord>::admit(source, Self::__DSL_ENVELOPE_ID, limits, native, grant)?.map(|(record, progress)| (MapWindowReceiving(record), progress)))
    }
}
