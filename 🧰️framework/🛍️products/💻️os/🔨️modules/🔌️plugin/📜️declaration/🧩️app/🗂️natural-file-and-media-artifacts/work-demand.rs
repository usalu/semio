//! 🚦️ Original-source admission of one controlled natural-file decode step.

use super::{NaturalFileDecodeCursor, NaturalFileDecodeFailure, NaturalFileDecodeStep};

pub(super) fn advance_demanded<T, C: NaturalFileDecodeCursor<T> + ?Sized>(cursor: &mut C, context: &mut semio_framework_job::StepContext<'_>) -> Result<NaturalFileDecodeStep<T>, NaturalFileDecodeFailure> {
    if context.is_cancelled() || context.should_yield() { return Ok(NaturalFileDecodeStep::Yield); }
    if let Some(demand) = cursor.next_work_demand().map_err(|error| NaturalFileDecodeFailure::Original(error.into()))? {
        context.admit_supply(demand).map_err(|error| NaturalFileDecodeFailure::Original(error.into()))?;
        if !context.admit_work_step(demand).map_err(|error| NaturalFileDecodeFailure::Original(error.into()))? { return Ok(NaturalFileDecodeStep::Yield); }
    }
    cursor.advance(context)
}
