//! 🔎 Original Store turns for worksheet discovery before and after revision hashing.
use crate::{array_input::lifecycle::RetainedArrayInput, retained_source::OriginalWorksheetRead};
use semio_framework_value::{RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, ValueError};
use semio_plugin::retained_command::__job::{OriginalTurnFailure, StepContext, receive_original_retained_work};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot;
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::cell_address::{WorksheetAddressCursor, WorksheetDiscoveryStatus};
use std::{mem::size_of, sync::Arc};

#[path = "📦️cursor/🦀️.rs"]
pub mod cursor;

#[path = "ingress.rs"]
pub mod ingress;

#[path = "scratch.rs"]
pub mod scratch;

#[path = "authority.rs"]
pub mod authority;

#[path = "discovery.rs"]
pub mod discovery;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorksheetLookupOutcome {
    Step(WorksheetDiscoveryStatus),
    Refused(&'static str),
}

const METADATA_COPY: usize = size_of::<WorksheetAddressCursor>() + size_of::<Option<WorksheetLookupOutcome>>();
const OUTPUT_COPY: usize = if size_of::<usize>() > 4 { size_of::<usize>() } else { 4 };

/// 📏 Quotes fixed cursor metadata, the outcome slot and the largest single address value.
pub fn worksheet_lookup_demand() -> RetirementDemand {
    RetirementDemand { copy_bytes: METADATA_COPY + OUTPUT_COPY, depth: 1, ..Default::default() }
}

/// 🧭 Advances the genuine Store-backed cursor once, preserving its bounded outcome on settlement refusal.
pub fn advance_worksheet_lookup(
    cursor: &mut WorksheetAddressCursor, read: &OriginalWorksheetRead, owner: &Arc<XlsxSnapshot>,
    input: &RetainedArrayInput, output: &mut Option<WorksheetLookupOutcome>, cx: &mut StepContext<'_>,
) -> Result<bool, OriginalTurnFailure> {
    cx.original_source_parent()?.validate_borrowed_context(cx)?;
    if output.is_some() || !read.matches_turn(cx) || !read.current() || !std::ptr::eq(read.snapshot(), owner.as_ref()) {
        return Err(ValueError::invariant("worksheet lookup requires the current original Store read and an empty outcome slot").into());
    }
    let sheet = input.sheet_name_for(cx).ok_or_else(|| ValueError::invariant("worksheet lookup requires the original retained worksheet name"))?;
    let demand = worksheet_lookup_demand();
    if cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() == 0 || !cx.retained_work_can_enter(demand) {
        return Ok(false);
    }
    let grant = cx.retained_grant();
    let Some((result, work)) = cx.with_original_source_effect(grant, |_, effect| -> Result<RetainedCloneStep, ValueError> {
        if effect.remaining_work_units()? == 0 || !effect.performed(1)? {
            return Ok(RetainedCloneStep::Progress(Default::default()));
        }
        let copied = match cursor.discover(owner, sheet, OUTPUT_COPY) {
            Ok((used, copied, status)) => {
                if used > 1 || copied > OUTPUT_COPY {
                    return Err(ValueError::invariant("worksheet lookup cursor exceeded its bounded quote"));
                }
                *output = Some(WorksheetLookupOutcome::Step(status));
                copied
            }
            Err(reason) => {
                *output = Some(WorksheetLookupOutcome::Refused(reason));
                0
            }
        };
        Ok(RetainedCloneStep::Complete(RetainedCloneProgress {
            copied_items: 1, copied_bytes: METADATA_COPY + copied, ..Default::default()
        }))
    })? else { return Ok(false); };
    receive_original_retained_work(cx, RetainedWorkOutcome { result, work })?;
    Ok(output.is_some())
}
