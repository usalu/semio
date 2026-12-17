//! 📐 Source-bound singleton and range destination authorities.
use semio_framework_value::{RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetirementDemand,ValueError};
use semio_plugin::retained_command::__job::{receive_original_retained_work,OriginalTurnFailure,StepContext};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot;
use semio_s_artifact_stdio_xlsx_base_commands::array_preview::{NumericPreview,numeric_evaluator::NumericEvaluationStatus};
use semio_s_artifact_stdio_xlsx_base_worksheet_source::OriginalWorksheetRead;
use semio_s_artifact_stdio_xlsx_base_direct_work::DirectReferenceWork;
use std::{mem::size_of,sync::Arc};

#[path = "singleton.rs"]
pub mod singleton;
#[path = "range-destination.rs"]
pub mod range_destination;

/// 🧷 Holds either authenticated destination without permitting new witness fabrication.
pub enum DestinationProof {
    Singleton(singleton::SingletonDestination),
    Range(range_destination::RangePlacement),
}


/// 📍 Immutable location metadata from an already-issued destination witness.
#[derive(Clone,Copy)]
pub struct DestinationFacts {
    pub binding:semio_plugin::retained_command::__job::OriginalSourceBinding,
    pub lease:(usize,u16,u64),pub snapshot:usize,pub preview:usize,pub worksheet:usize,
    pub formula:(usize,usize),pub sheet_data:usize,pub row:Option<usize>,pub child:usize,
}
impl DestinationProof {
    /// 🔐 Rechecks the original read and stable preview before reporting authority.
    pub fn matches(&self,read:&OriginalWorksheetRead,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,preview:&NumericPreview,cx:&StepContext<'_>)->bool {
        match self {Self::Singleton(value)=>value.matches(read,generation,revision,owner,preview,cx),Self::Range(value)=>value.matches(read,generation,revision,owner,preview,cx)}
    }
    /// 📍 Borrows immutable placement identity for insertion-site authentication.
    pub fn facts(&self)->DestinationFacts {
        match self {
            Self::Singleton(v)=>v.facts(),
            Self::Range(v)=>DestinationFacts{binding:v.binding,lease:v.lease,snapshot:v.snapshot,preview:v.preview,worksheet:v.worksheet,formula:v.formula,sheet_data:v.sheet_data,row:v.row,child:v.child},
        }
    }
    /// 🔠 Borrows the original canonical anchor coordinate.
    pub fn reference(&self)->&str { match self {Self::Singleton(v)=>v.coordinates.reference(),Self::Range(v)=>v.coordinates.reference()} }
    /// 📉 Quotes returning either original destination witness.
    pub fn close_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: size_of::<Option<Self>>() + size_of::<bool>(), depth: 1, ..Default::default() }
    }

    /// ♻️ Returns the destination on its exact original retirement Source.
    pub fn close(output: &mut Option<Self>, read: &OriginalWorksheetRead, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        let Some(value) = output.as_ref() else { return Ok(true); };
        let original = value.facts();
        if !cx.original_retirement_active() || !original.binding.matches(cx) || !read.matches_turn(cx) || !read.has_read()
            || read.lease() != Some(original.lease) || std::ptr::from_ref(read.snapshot()) as usize != original.snapshot
        {
            return Err(ValueError::invariant("array destination retirement source changed").into());
        }
        let demand = Self::close_demand();
        if cx.retirement_should_yield() || !cx.admit_work_step(demand)? { return Ok(false); }
        let Some((result, work)) = cx.with_original_source_effect(cx.retained_grant(), |_, effect| -> Result<RetainedCloneStep, ValueError> {
            if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            let mut value = output.take().expect("authenticated array destination");
            match &mut value {
                Self::Singleton(singleton) => singleton.closed = true,
                Self::Range(placement) => placement.closed = true,
            }
            drop(value);
            Ok(RetainedCloneStep::Complete(RetainedCloneProgress {
                copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default()
            }))
        })? else { return Ok(false); };
        receive_original_retained_work(cx, RetainedWorkOutcome { result, work })?;
        Ok(output.is_none())
    }

    /// 🔢 Reports the singleton answer only for a singular destination.
    pub fn singleton_answer(&self)->Option<NumericEvaluationStatus> { match self {Self::Singleton(v)=>Some(v.answer),Self::Range(_)=>None} }
}
