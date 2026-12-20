//! 🧮️ Quota arithmetic of native receiving scopes: the headroom a first claim needs, the share an unquoted scope may take and the work a Source offers one receiving step.
use semio_framework_job_return_budget as stock;
use semio_framework_job_receiving::OriginalNativeReceivingOutcome as Outcome;
use semio_framework_value_retained_clone::{RetainedCloneGrant as G,RetainedCloneProgress as P};
use crate::origin::{OriginalReturnSourceInput as Input};
type ScopeLoan=stock::OriginalReturnScopeLoan<Input>;
/// 🧺️ The largest receiving outcome the resident birth service provisions its scope claim for.
pub const RESERVED_OUTCOME_BYTES: usize = 256;
/// 🔢️ The body items the resident birth service reserves for the first receiving call of a quantum-one callback.
pub const RESERVED_BODY_ITEMS: usize = 32;
/// 📏️ Larger atomic native copies must quote their work.
const UNQUOTED_RECEIVING_COPY_BYTES: usize = 16 * 1024 * 1024;
/// 🔢️ An unquoted scope receives at most the item stock issued to a self-issued document operation.
const UNQUOTED_RECEIVING_ITEMS: usize = 1 << 20;
/// 🧹️ An unquoted scope receives at most the release span of a self-issued job crossing.
const UNQUOTED_RECEIVING_RELEASE_BYTES: usize = 64 << 20;
/// ⚙️ Bounds the work held by one unquoted scope across source turns.
const UNQUOTED_RECEIVING_WORK: u64 = 1 << 20;

pub fn unquoted_receiving_grant(whole: G) -> G {
    G {
        maximum_items: whole.maximum_items.div_ceil(2).min(UNQUOTED_RECEIVING_ITEMS),
        maximum_copy_bytes: whole.maximum_copy_bytes.div_ceil(2).min(UNQUOTED_RECEIVING_COPY_BYTES),
        maximum_capacity_bytes: whole.maximum_capacity_bytes.div_ceil(2),
        maximum_release_bytes: whole.maximum_release_bytes.div_ceil(2).min(UNQUOTED_RECEIVING_RELEASE_BYTES),
        maximum_depth: whole.maximum_depth,
    }
}

/// ⛽️ Shares the bounded automatic Work quote with callers that price their physical axes.
pub fn unquoted_receiving_work(fuel: u64) -> u64 {
    fuel.div_ceil(2).min(UNQUOTED_RECEIVING_WORK)
}

/// 🪙️ Quotes what a first receiving scope claim needs beyond its quoted body once the return table exists: its setup and twice its control, as items, copy bytes and fuel.
pub fn original_receiving_scope_headroom()->(usize,usize,u64){scope_headroom(Outcome::<()>::placement())}
/// 🪙️ The retained items a turn must still own for ONE receiving step to be funded: the scope headroom plus the one item the step itself posts, i.e. the least phase grant [`original_receiving_scope_headroom`] leaves positive.
pub fn original_receiving_step_items()->usize{original_receiving_scope_headroom().0+1}
/// 🏛️ Quotes what the resident birth service's reserved first scope claim needs beyond the turn's business grant: the same headroom priced for the largest provisioned outcome.
pub fn original_receiving_service_scope_headroom()->(usize,usize,u64){let(items,copy,work)=scope_headroom(Outcome::<[u8;RESERVED_OUTCOME_BYTES]>::placement());(items+RESERVED_BODY_ITEMS,copy,work)}
fn scope_headroom(outcome:P)->(usize,usize,u64){
 let control=(outcome.copied_items+2,outcome.copied_bytes+stock::original_return_scope_completion_copy_bytes::<Input>(true,true)+std::mem::size_of::<Option<ScopeLoan>>(),stock::ORIGINAL_RETURN_SCOPE_CONTROL_WORK);
 (2+2*control.0,stock::original_return_scope_admission_copy_bytes::<Input>().max(stock::original_return_stock_top_up_copy_bytes()).max(semio_framework_job_payload::ORIGINAL_RETURN_ESCROW_RECLAIM_COPY_BYTES)+2*control.1,2+2*control.2)
}
pub fn adaptive_receiving_work(maximum:u64,turn:u64,free:u64,held:Option<u64>)->u64{
 let control=stock::ORIGINAL_RETURN_SCOPE_CONTROL_WORK;
 match held{
  Some(held)=>{let resident=maximum.min(turn).min(held.saturating_sub(control));if resident==maximum||turn==0{return resident}let topped=maximum.min(turn.saturating_sub(1)).min(free.saturating_add(held).saturating_sub(control+1));resident.max(topped)},
  None=>maximum.min(turn.saturating_sub(2*control+2)).min(free.saturating_sub(2*control+2)),
 }
}
