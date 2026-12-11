//! 📬 Transfers the validated worksheet address and original formula into an authored mutation.
use super::{OriginalWorksheetRead,effect::run_work,insertion_revision::{InsertionRevisionOutput,InsertionRevisionTarget,staged_formula}};
use semio_framework_value::{RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetirementDemand,ValueError};
use semio_plugin::retained_command::__job::{OriginalTurnFailure,StepContext};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot;
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::{XlsxMutation,recalculation::ArrayCreationPreview};
use std::{mem::size_of,sync::Arc};

/// 🧷 Holds the original insertion proof until the creation formula is returned to its preview.
pub struct ArrayCreationTransfer {
    target:InsertionRevisionTarget,
    formula:(usize,usize,usize),
    hash:u64,
    settled:bool,
    moved:bool,
}

/// 🪪 Identifies the exact captured insertion and formula across a paid owner transfer.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct ArrayCreationTransferIdentity {
    target: InsertionRevisionTarget,
    formula: (usize, usize, usize),
    hash: u64,
}

impl ArrayCreationTransfer {
    /// 🔐 Reports the identity of an unmoved, settled creation proof.
    pub fn identity(&self) -> Option<ArrayCreationTransferIdentity> {
        (self.settled && !self.moved).then_some(ArrayCreationTransferIdentity { target: self.target, formula: self.formula, hash: self.hash })
    }

    /// 🔐 Checks the original issuer without requiring the source to remain current.
    pub fn matches_source(&self, read: &OriginalWorksheetRead, cx: &StepContext<'_>) -> bool {
        self.identity().is_some() && self.target.assembly_issuer(read, cx)
    }

    /// 📏 Quotes retention of the original staged revision and formula identity.
    pub fn receive_demand()->RetirementDemand {
        RetirementDemand{copy_bytes:size_of::<Option<Self>>()+size_of::<bool>(),depth:1,..Default::default()}
    }

    /// 🔐 Captures the published revision while its exact worksheet and staged formula are held.
    pub fn receive(proof:&InsertionRevisionOutput,preview:&ArrayCreationPreview,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,output:&mut Option<Self>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        let (read,digest,node,site,part)=proof.inverse_source(generation,revision,owner,cx)?;
        let (original_part,_,original_site)=preview.revision_target(read.snapshot()).map_err(ValueError::invariant)?;
        let formula=staged_formula(node,site).ok_or_else(||ValueError::invariant("staged creation formula missing"))?;
        if output.is_some()||(part,site)!=(original_part,original_site)||!preview.matches_transferred_anchor_formula(formula){
            return Err(ValueError::invariant("array creation requires its original staged revision").into());
        }
        let demand=Self::receive_demand();
        let complete=run_work(cx,demand,|effect|{
            let result=(||->Result<RetainedCloneStep,ValueError>{
                if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()));}
                *output=Some(Self{
                    target:proof.original_target(),formula:(formula.as_ptr() as usize,formula.len(),formula.capacity()),
                    hash:digest.hash_value(),settled:false,moved:false,
                });
                Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
            })();
            RetainedWorkOutcome{result,work:effect.performed_work()}
        })?;
        if complete{output.as_mut().expect("retained creation proof").settled=true;}
        Ok(complete)
    }

    /// 🔐 Rechecks the same staged creation and original preview before dependent cache authoring.
    pub fn authenticate(&self, proof: &InsertionRevisionOutput, preview: &ArrayCreationPreview, generation: u64, revision: [u8; 32], owner: &Arc<XlsxSnapshot>, cx: &StepContext<'_>) -> Result<bool, ValueError> {
        if !self.settled || self.moved { return Ok(false); }
        let (read, digest, node, site, part) = proof.inverse_source(generation, revision, owner, cx)?;
        let (original_part, _, original_site) = preview.revision_target(read.snapshot()).map_err(ValueError::invariant)?;
        let formula = staged_formula(node, site).ok_or_else(|| ValueError::invariant("staged creation formula missing"))?;
        Ok(self.target.assembly_issuer(read, cx) && (part, site) == (original_part, original_site)
            && (part, site) == self.target.assembly_location() && digest.hash_value() == self.hash
            && (formula.as_ptr() as usize, formula.len(), formula.capacity()) == self.formula
            && preview.matches_transferred_anchor_formula(formula))
    }

    /// 🔢 Returns the staged hash from the accepted original proof.
    pub fn revision_hash(&self)->Option<u64>{self.settled.then_some(self.hash)}

    /// 📐 Quotes moving the typed creation and its shared workbook owner without allocating.
    pub fn finish_demand()->RetirementDemand{
        RetirementDemand{
            copy_bytes:size_of::<Option<ArrayCreationPreview>>()+size_of::<Option<XlsxMutation>>()+
                size_of::<Option<Arc<XlsxSnapshot>>>()+2*size_of::<bool>(),
            depth:1,..Default::default()
        }
    }

    /// 🫴 Transfers the original typed creation only after its exact formula has returned.
    pub fn finish(&mut self,read:&OriginalWorksheetRead,preview:&mut Option<ArrayCreationPreview>,mutation:&mut Option<XlsxMutation>,source_alias:&mut Option<Arc<XlsxSnapshot>>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        if !self.settled||self.moved||!self.target.assembly_issuer(read,cx)||!read.current()||mutation.is_some()||source_alias.is_some() {
            return Err(ValueError::invariant("array creation transfer requires the original vacant owner slots").into());
        }
        let original=preview.as_ref().ok_or_else(||ValueError::invariant("array creation preview missing"))?;
        let (part,_,site)=original.revision_target(read.snapshot()).map_err(ValueError::invariant)?;
        if !original.holds_anchor_formula_storage(self.formula)||(part,site)!=self.target.assembly_location(){
            return Err(ValueError::invariant("array creation transfer requires the returned original formula and worksheet").into());
        }
        let demand=Self::finish_demand();
        let complete=run_work(cx,demand,|effect|{
            let result=(||->Result<RetainedCloneStep,ValueError>{
                if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()));}
                self.settled=false;
                let progress=RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()};
                match preview.take().expect("checked creation preview").into_validated_creation(){
                    Ok((owner,creation))=>{*source_alias=Some(owner);*mutation=Some(XlsxMutation::CreateArrayFormula(creation));self.moved=true;}
                    Err(original)=>{*preview=Some(original);return Err(ValueError::invariant("validated array creation changed").with_retained_progress(progress));}
                }
                Ok(RetainedCloneStep::Complete(progress))
            })();
            RetainedWorkOutcome{result,work:effect.performed_work()}
        })?;
        if complete{self.settled=true;}
        Ok(complete)
    }
}
