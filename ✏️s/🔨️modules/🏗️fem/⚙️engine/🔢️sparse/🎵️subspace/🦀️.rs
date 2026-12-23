//! 🎵️ Subspace-iteration eigensolver for the generalized problem `Kφ=λBφ` (modal and buckling), with the modal
//! input construction that feeds it and the dense cyclic-Jacobi oracle of its tests.

use semio_s_fem_sparse::{reserve_funded_page, NUMERICAL_CHECKPOINT_HEADER_BYTES, NumericalMatrixRestore, SPARSE_INDEX_SPACE, SparseColumns, advance_paged_pair_owner, close_paged_owner_step, numerical_restore_admit, numerical_restore_control, paged_owner_retirement_demand, restore_paged_pair_entry, restore_paged_usize_entry};
use semio_s_fem_payload_turns::{numerical_grant_covers};
use semio_framework_job::OriginalTurnFailure;
use semio_framework_value::ValueRefusalKind;
use semio_framework_value_persistent::list::PagedList;
use semio_framework_job::InteractiveJob;
use semio_framework_job::InteractiveJobStep;
use semio_s_fem_payload_turns::NumericalStep;
use semio_framework_job::OriginalJobReturnClaim;
use semio_framework_job::InteractiveJobCloseStep;
use semio_framework_job::JobOutcomeBorrow;
use semio_framework_job::JobOutcomeDescriptor;
use semio_framework_job::JobOutcomeView;
use semio_framework_job_payload::JobPayloadStream;
use semio_framework_job::Operation;
use semio_framework_job::RetainedCloneGrant;
use semio_framework_job::RetainedCloneProgress;
use semio_framework_job_payload::RetainedJobPayload;
use semio_framework_job_payload::RetainedPayloadBuilder;
use semio_framework_job::StepContext;
use semio_framework_value::RetirementDemand;
use semio_framework_value::ValueError;
use semio_s_fem_sparse::numerical_close_original;
use semio_s_fem_sparse::numerical_close_effect;
use semio_framework_value::RetainedAllocationEffect;
use semio_s_fem_sparse::write_numerical_entry;
use semio_s_fem_payload_turns::NumericalPayloadSlot;
use semio_s_fem_payload_turns::numerical_open_writer;
use semio_s_fem_payload_turns::numerical_finish_writer;
use semio_s_fem_payload_turns::numerical_begin_page;
use semio_s_fem_payload_turns::numerical_commit_page;
use semio_s_fem_payload_turns::numerical_post;
use semio_s_fem_sparse::CscSym;
use semio_s_fem_sparse::Csr;
use semio_s_fem_sparse::MountedScalarSlots;
use semio_s_fem_sparse::NUMERICAL_OWNER_PAGE_BYTES;
use semio_s_fem_sparse::NumericalCheckpointFault;
use semio_s_fem_sparse::NumericalCheckpointIdentity;
use semio_s_fem_sparse::NumericalOutcomeDesk;
use semio_s_fem_sparse::NumericalOwnerRestoreCursor;
use semio_s_fem_sparse::NumericalPageCursor;
use semio_s_fem_sparse::NumericalPageView;
use semio_s_fem_sparse::NumericalRun;
use semio_s_fem_sparse::run_turn;
use semio_s_fem_sparse::advance_f64_owner;
use semio_s_fem_sparse::advance_matrix_owner;
use semio_s_fem_sparse::advance_numerical_page_header;
use semio_s_fem_sparse::advance_owner_length;
use semio_s_fem_sparse::advance_paged_f64_owner;
use semio_s_fem_sparse::advance_paged_u32_owner;
use semio_s_fem_sparse::advance_pair_owner;
use semio_s_fem_sparse::advance_u64_owner;
use semio_s_fem_sparse::advance_u64_values;
use semio_s_fem_sparse::close_nested_vec_owner_step;
use semio_s_fem_sparse::close_vec_owner_step;
use semio_s_fem_sparse::declared_owner_length;
use semio_s_fem_sparse::numerical_close_gate;
use semio_s_fem_sparse::numerical_ladder_turn;
use semio_s_fem_sparse::numerical_restore_close_due;
use semio_s_fem_sparse::numerical_restore_frontier;
use semio_s_fem_sparse::numerical_restore_payload_close;
use semio_s_fem_sparse::numerical_rung_demand;
use semio_s_fem_payload_turns::numerical_writer_close;
use semio_s_fem_payload_turns::numerical_writer_demand;
use semio_s_fem_sparse::parse_numerical_page;
use semio_s_fem_sparse::read_checkpoint_u64;
use semio_s_fem_sparse::read_checkpoint_usize;
use semio_s_fem_sparse::restore_f64_entry;
use semio_s_fem_sparse::restore_numerical_owner;
use semio_s_fem_sparse::restore_paged_f64_entry;
use semio_s_fem_sparse::restore_paged_u32_entry;
use semio_s_fem_sparse::restore_pair_entry;
use semio_s_fem_sparse::restore_usize_entry;
use semio_s_fem_sparse::validate_restored_owner;
use semio_s_fem_sparse_ldlt::LdltFactor;
use semio_s_fem_algebra::MatD;
use semio_s_fem_algebra::VecD;

#[path = "🎼️modal-input/🦀️.rs"]
mod modal_input;
pub use modal_input::*;


#[path = "🌀️job-core/🦀️.rs"]
mod job_core;
pub use job_core::*;

#[path = "🚶️iteration-steps/🦀️.rs"]
mod iteration_steps;

#[path = "♻️restore-cursor/🦀️.rs"]
mod restore_cursor;
pub use restore_cursor::*;

#[path = "🏃️run-and-publish/🦀️.rs"]
mod run_and_publish;
pub use run_and_publish::*;

#[path = "🌬️block-shift-invert/🦀️.rs"]
mod block_shift_invert;
pub use block_shift_invert::*;

#[path = "❄️cold-solve/🦀️.rs"]
mod cold_solve;
pub use cold_solve::*;

// #region 🔖️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
#[cfg(test)]
#[path="🧪️tests/🎯️positive-spectrum/🦀️.rs"]
mod positive_spectrum_tests;
#[cfg(test)]
#[path="🧪️tests/🔄️shift-operator/🦀️.rs"]
mod shift_operator_tests;
#[cfg(test)]
#[path="🧪️tests/🧭️eigen-outcome/🦀️.rs"]
mod eigen_outcome_tests;
#[cfg(test)]
#[path="🧪️tests/🌬️block-shift-invert/🦀️.rs"]
mod block_shift_invert_tests;
// #endregion 🔖️Tests

fn subspace_checkpoint_retirement_demands(state:&SubspaceCheckpoint)->Result<RetirementDemand,ValueError>{

        if !state.k_factor.terminal_is_empty(){return state.k_factor.retirement_demands()}
        for owner in [&state.prev_theta,&state.final_theta,&state.residuals]{if !owner.terminal_is_empty(){return paged_owner_retirement_demand(owner)}}
        if !state.x.data.terminal_is_empty(){return paged_owner_retirement_demand(&state.x.data)}
        if !state.b.vals.terminal_is_empty(){return paged_owner_retirement_demand(&state.b.vals)}
        for owner in [&state.b.indices,&state.b.indptr]{if !owner.terminal_is_empty(){return paged_owner_retirement_demand(owner)}}
        if !state.work.terminal_is_empty(){return state.work.retirement_demands()}
        if let Some(work)=state.retiring_work.as_ref(){return work.retirement_demands()}
        Ok(RetirementDemand{depth:1,..Default::default()})
}

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum SubspaceSpectrum{Unresolved,Positive{available:usize},NoPositive}

/// 🧭️ How a finished eigen solve answers one requested index, as a typed result the UI turns into a localized caption: a solved mode, or exactly one of the four reasons there is none. The reasons are told apart deterministically from the job's own state, never from a missing number.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum EigenOutcome{
    /// 🟢️ The index has a converged positive eigenvalue.
    Solved,
    /// ⚪️ The geometric stiffness is exactly zero: nothing is compressed, nothing can buckle.
    NoLoad,
    /// 🔻️ The geometric stiffness is not zero but the pencil has no positive eigenvalue: every member is in tension.
    TensionDominated,
    /// 🔁️ The iteration bound or the subspace ceiling was reached before the residual tolerance.
    NotConverged,
    /// 🔢️ The index is past the `available` positive eigenvalues of the model.
    BeyondAvailable{available:usize},
}

/// 🗣️ The localized terms one result caption of an unsolved eigen outcome is composed from; `beyond_available` carries the `{count}` placeholder.
#[derive(Clone,Copy,Debug)]
pub struct EigenCaptionTerms<'a>{
    pub analysis:&'a str,
    pub mode:&'a str,
    pub no_load:&'a str,
    pub tension_dominated:&'a str,
    pub not_converged:&'a str,
    pub beyond_available:&'a str,
}

impl EigenOutcome{
    /// 🗣️ Composes the caption `<mode> <number>: <reason> [<code>]` of an unsolved outcome (empty for a solved one); the typed code at the end is what a support request or a test quotes.
    pub fn caption(self,index:usize,terms:&EigenCaptionTerms<'_>)->String{
        let reason=match self{
            Self::Solved=>return String::new(),
            Self::NoLoad=>terms.no_load.to_owned(),
            Self::TensionDominated=>terms.tension_dominated.to_owned(),
            Self::NotConverged=>format!("{} {}",terms.analysis,terms.not_converged),
            Self::BeyondAvailable{available}=>terms.beyond_available.replace("{count}",&available.to_string()),
        };
        format!("{} {}: {reason} [{}]",terms.mode,index+1,self.code())
    }

    /// 🏷️ The stable typed code of the outcome, shared by every UI and by the language-agnostic vector.
    pub const fn code(self)->&'static str{match self{Self::Solved=>"eigen.solved",Self::NoLoad=>"eigen.no-load",Self::TensionDominated=>"eigen.tension-dominated",Self::NotConverged=>"eigen.not-converged",Self::BeyondAvailable{..}=>"eigen.index-beyond-available"}}

    /// 🔢️ The count of positive eigenvalues the model has, when the outcome states it.
    pub const fn available(self)->Option<usize>{match self{Self::BeyondAvailable{available}=>Some(available),Self::NoLoad|Self::TensionDominated=>Some(0),_=>None}}

    /// 📦️ The eigenvalue slot carrier of an unsolved outcome (a solved eigenvalue is positive): `0` no load, `-1` tension dominated, `-2` not converged, `-(3+available)` beyond the available modes.
    pub fn carrier(self)->f64{match self{Self::Solved=>f64::NAN,Self::NoLoad=>0.0,Self::TensionDominated=>-1.0,Self::NotConverged=>-2.0,Self::BeyondAvailable{available}=>-3.0-available as f64}}

    /// 📦️ Reads a carrier back: a positive value is a solved eigenvalue.
    pub fn from_carrier(value:f64)->Self{
        if value>0.0{Self::Solved}else if value==0.0||value.is_nan(){Self::NoLoad}else if value==-1.0{Self::TensionDominated}else if value==-2.0{Self::NotConverged}else{Self::BeyondAvailable{available:(-value-3.0).max(0.0) as usize}}
    }
}
