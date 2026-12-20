//! 🎟️ The previously issued currencies one genuine Source carries into a claimed Job return.
use semio_framework_value_retained_clone::{RetainedCloneGrant,RetainedCloneProgress as P};
use semio_framework_trace::{Generation,OperationId};

#[derive(Clone,Copy)]
pub struct OriginalReturnSourceInput{pub source:usize,pub turn:semio_framework_value_control_contract::OriginalSourceTurnIdentity,pub clock:u64,pub now:fn()->Option<u64>,pub deadline:u64,pub recipient:usize,pub operation:OperationId,pub generation:Generation,pub granted:RetainedCloneGrant,pub fuel:u64,pub spent:P,pub work:u128}
impl semio_framework_job_return_budget::OriginalReturnOrigin for OriginalReturnSourceInput{
 fn same_origin(&self,other:&Self)->bool{self.source==other.source&&self.clock==other.clock&&std::ptr::fn_addr_eq(self.now,other.now)&&self.deadline==other.deadline&&self.recipient==other.recipient&&self.operation==other.operation&&self.generation==other.generation}
 fn recipient(&self)->usize{self.recipient}
 fn source_identity(&self)->usize{self.source}
 fn source_turn(&self)->Option<semio_framework_value_control_contract::OriginalSourceTurnIdentity>{Some(self.turn)}
 fn granted(&self)->RetainedCloneGrant{self.granted}
 fn fuel(&self)->u64{self.fuel}
 fn spent(&self)->P{self.spent}
 fn work(&self)->u128{self.work}
 fn succeeded(self,granted:RetainedCloneGrant,fuel:u64)->Self{Self{granted,fuel,spent:P::default(),work:0,..self}}
}
pub type OriginalReturnBudget=semio_framework_job_return_budget::OriginalReturnBudget<OriginalReturnSourceInput>;
pub type OriginalSourceStockSlot=semio_framework_job_return_budget::OriginalStockSlot<OriginalReturnSourceInput>;
pub type OriginalSourceStockSlotBirth=semio_framework_job_return_budget::OriginalStockSlotBirth<OriginalReturnSourceInput>;
/// 📏️ Quotes the decoder slot moved while settling a returned stock loan.
pub fn original_scope_return_finish_demand()->semio_framework_value_retained_clone::RetirementDemand{
 semio_framework_value_retained_clone::RetirementDemand{copy_bytes:std::mem::size_of::<Option<semio_framework_job_return_budget::OriginalReturnScopeLoan<OriginalReturnSourceInput>>>(),depth:1,..Default::default()}
}
pub type OriginalReturnBudgetReference<'a>=semio_framework_job_return_budget::OriginalReturnBudgetReference<'a,OriginalReturnSourceInput>;
/// 🔒️ Only context can capture this origin or mint a genuine claimed return.
pub struct OriginalReturnSource{core:semio_framework_job_return_budget::OriginalReturnSource<OriginalReturnSourceInput>}
impl OriginalReturnSource{pub const fn empty(birth:u64)->Self{Self{core:semio_framework_job_return_budget::OriginalReturnSource::empty(birth)}}}
impl std::ops::Deref for OriginalReturnSource{type Target=semio_framework_job_return_budget::OriginalReturnSource<OriginalReturnSourceInput>;fn deref(&self)->&Self::Target{&self.core}}
impl std::ops::DerefMut for OriginalReturnSource{fn deref_mut(&mut self)->&mut Self::Target{&mut self.core}}
pub use semio_framework_job_return_budget::OriginalReturnPhase;
pub type OriginalReturnClaimCredit=semio_framework_job_return_budget::OriginalReturnClaimCredit<OriginalReturnSourceInput>;
pub fn original_return_claim_copy_bytes()->usize{semio_framework_job_return_budget::original_return_claim_copy_bytes::<OriginalReturnSourceInput>()}
pub use semio_framework_job_return_budget::OriginalReturnBudgetSnapshot;
pub type OriginalReturnWitness=semio_framework_job_return_budget::OriginalReturnWitness<OriginalReturnSourceInput>;
