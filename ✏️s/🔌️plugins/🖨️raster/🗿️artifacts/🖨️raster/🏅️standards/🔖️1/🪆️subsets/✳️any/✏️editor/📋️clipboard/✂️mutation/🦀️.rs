//! ✂️ Stages the one Cut mutation only after its layer and coverage owners are ready: a pixel selection is cleared, a whole
//! layer (no selection) is removed.
use semio_framework_job::{OriginalConstructionAdmission, OriginalConstructionDemand, OriginalTurnFailure, StepContext, admit_original_construction_settled};
use semio_framework_value::{RetainedCloneProgress, RetainedWorkOutcome, ValueError, ValueRefusalKind};
use semio_s_artifact_raster_raster_model::RasterSelectionSpans;
use semio_s_artifact_raster_raster_mutations::RasterMutation;
use semio_s_artifact_raster_raster_mutations_layers::delete_layer::mutation::DeleteLayer;
use semio_s_artifact_raster_raster_mutations_pixels::apply_filter::ApplyFilter;
use std::mem::size_of;

/// 🧱️ Allocates the one-row backing before moving any prepared Cut source.
pub fn assemble(
    layer_id: &mut Option<String>,
    filter: &mut Option<String>,
    selection: &mut Option<Option<RasterSelectionSpans>>,
    output: &mut Option<Vec<RasterMutation>>,
    admission: &mut OriginalConstructionAdmission,
    cx: &mut StepContext<'_>,
) -> Result<bool, OriginalTurnFailure> {
    if output.is_some() && admission.terminal_is_empty() { return Ok(true); }
    if output.is_none() && (layer_id.is_none() || filter.as_deref() != Some("clear") || selection.is_none()) {
        return Err(ValueError::invariant("cut mutation source is incomplete").into());
    }
    let demand = OriginalConstructionDemand {
        items: 1,
        copy_bytes: size_of::<Vec<RasterMutation>>() + size_of::<RasterMutation>()
            + 2 * size_of::<Option<String>>() + size_of::<Option<Option<RasterSelectionSpans>>>(),
        capacity_bytes: size_of::<RasterMutation>(),
        release_bytes: 0,
        depth: 1,
    };
    admit_original_construction_settled(cx, admission, output, demand, 1, |_, actual| {
        let mut rows = Vec::new();
        let result = rows.try_reserve_exact(1)
            .map_err(|_| ValueError::literal(ValueRefusalKind::AllocationFailed, "cut mutation allocation refused"))
            .map(|()| {
                let capacity = rows.capacity() * size_of::<RasterMutation>();
                *actual = Some(capacity);
                let layer_id = layer_id.take().expect("cut layer was checked");
                rows.push(match selection.take().expect("cut selection was checked") {
                    Some(spans) => RasterMutation::ApplyFilter(ApplyFilter {
                        layer_id,
                        filter: filter.take().expect("cut filter was checked"),
                        params: semio_s_artifact_raster_raster_mutations_pixels::apply_filter::no_params(),
                        selection: Some(spans),
                    }),
                    None => RasterMutation::DeleteLayer(DeleteLayer { layer_id }),
                });
                (rows, RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, retained_capacity_bytes: capacity, ..Default::default() })
            });
        RetainedWorkOutcome { result, work: 1 }
    })
}
