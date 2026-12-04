//! 🧾 Binds an array inverse to the authenticated staged worksheet revision.
use super::{effect::run_work,insertion_revision::{InsertionRevisionOutput,staged_formula},inverse_address::InverseAddressCheck};
use semio_framework_value::{RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetirementDemand,ValueError};
use semio_plugin::retained_command::__job::{OriginalTurnFailure,StepContext};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{
    snapshot::XlsxSnapshot,
};
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::{
    XlsxMutation,recalculation::ArrayCreationPreview,set_array_anchor::{SetArrayAnchor,inverse_transfer::ArrayAnchorInverseOwners},
};
use std::{mem::size_of,sync::Arc};

type Witness=(usize,u64,usize,usize);

/// 🔒 Verifies the exact staged insertion before transferring a sparse inverse.
#[derive(Default)]
pub struct ProvedArrayInverse {
    witness:Option<Witness>,
    offset:usize,
    settled:bool,
}

impl ProvedArrayInverse {
    /// 📏 Quotes copying one byte of proof position or retaining its original witness.
    pub fn demand()->RetirementDemand {
        RetirementDemand{copy_bytes:size_of::<Option<Witness>>()+size_of::<usize>()+size_of::<bool>(),depth:1,..Default::default()}
    }

    /// 🧭 Checks original addresses while the revision proof still retains its Store read.
    pub fn advance_addresses(addresses:&mut Option<InverseAddressCheck>,proof:&InsertionRevisionOutput,preview:&ArrayCreationPreview,owners:&ArrayAnchorInverseOwners,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        let (read,_,_,_,_)=proof.inverse_source(generation,revision,owner,cx)?;
        if let Some(addresses)=addresses.as_mut(){addresses.advance(read,preview,owners,cx)}
        else{InverseAddressCheck::receive(read,preview,owners,addresses,cx)?;Ok(false)}
    }

    /// 🔎 Checks the next canonical revision or formula byte under the original Store issuer.
    pub fn advance(&mut self,addresses:&InverseAddressCheck,proof:&InsertionRevisionOutput,preview:&ArrayCreationPreview,owners:&ArrayAnchorInverseOwners,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        let (witness,post,staged,authored)=Self::check(addresses,proof,preview,owners,generation,revision,owner,cx)?;
        if self.witness.is_some_and(|expected|expected!=witness)||self.witness.is_some()&&!self.settled {
            return Err(ValueError::invariant("array inverse proof changed or has an unsettled receipt").into());
        }
        let total=16+staged.len();
        if self.offset==total{return Ok(true);}
        let demand=Self::demand();
        let done=run_work(cx,demand,|effect|{
            let result=(||->Result<RetainedCloneStep,ValueError>{
                if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()));}
                self.witness=Some(witness);self.settled=false;
                let progress=RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()};
                if !matches_byte(witness.1,post,staged,authored,self.offset){
                    return Err(ValueError::invariant("array inverse does not match the computed staged worksheet revision").with_retained_progress(progress));
                }
                self.offset+=1;
                Ok(RetainedCloneStep::Complete(progress))
            })();
            RetainedWorkOutcome{result,work:effect.performed_work()}
        })?;
        if done{self.settled=true;}
        Ok(self.settled&&self.offset==total)
    }

    /// 🔐 Rechecks the complete byte-compared staged formula and original inverse owners.
    pub fn authenticate(&self,addresses:&InverseAddressCheck,proof:&InsertionRevisionOutput,preview:&ArrayCreationPreview,owners:&ArrayAnchorInverseOwners,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,cx:&StepContext<'_>)->Result<bool,ValueError>{
        let (witness,_,staged,_)=Self::check(addresses,proof,preview,owners,generation,revision,owner,cx)?;
        Ok(self.settled&&self.witness==Some(witness)&&staged.len().checked_add(16)==Some(self.offset))
    }

    /// 📏 Quotes the original typed inverse transfer and its two work units.
    pub fn finish_demand()->(RetirementDemand,u64){
        let mut demand=ArrayAnchorInverseOwners::finish_demand();
        demand.copy_bytes+=size_of::<bool>();
        (demand,2)
    }

    /// 🫴 Emits the inverse only while the matching original proof and owned inputs are held.
    pub fn finish(&mut self,addresses:&InverseAddressCheck,proof:&InsertionRevisionOutput,preview:&ArrayCreationPreview,owners:&mut Option<ArrayAnchorInverseOwners>,residual:&mut Option<SetArrayAnchor>,inverse:&mut Option<XlsxMutation>,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
        let held=owners.as_ref().ok_or_else(||ValueError::invariant("array inverse owners absent"))?;
        let (witness,_,staged,_)=Self::check(addresses,proof,preview,held,generation,revision,owner,cx)?;
        if !self.settled||self.witness!=Some(witness)||self.offset!=16+staged.len(){
            return Err(ValueError::invariant("array inverse requires a settled original staged revision").into());
        }
        let (demand,_)=Self::finish_demand();
        let done=run_work(cx,demand,|effect|{
            let turn=ArrayAnchorInverseOwners::finish(owners,residual,inverse,effect);
            let result=turn.result.map(|progress|match progress {
                Some(mut progress)=>{self.settled=false;progress.copied_bytes+=size_of::<bool>();RetainedCloneStep::Complete(progress)},
                None=>RetainedCloneStep::Progress(Default::default()),
            });
            RetainedWorkOutcome{result,work:turn.work}
        })?;
        Ok(done)
    }

    fn check<'a>(addresses:&InverseAddressCheck,proof:&'a InsertionRevisionOutput,preview:&ArrayCreationPreview,owners:&'a ArrayAnchorInverseOwners,generation:u64,revision:[u8;32],owner:&Arc<XlsxSnapshot>,cx:&StepContext<'_>)->Result<(Witness,&'a [u8],&'a [u8],&'a [u8]),ValueError>{
        let (read,stream,node,site,part)=proof.inverse_source(generation,revision,owner,cx)?;
        addresses.check(read,preview,owners,cx)?;
        if !addresses.complete(){return Err(ValueError::invariant("array inverse addresses have not been verified"));}
        let (original_part,_,original_site)=preview.revision_target(read.snapshot()).map_err(ValueError::invariant)?;
        if (part,site)!=(original_part,original_site){return Err(ValueError::invariant("array inverse staged insertion site changed"));}
        let Some(formula)=staged_formula(node,site) else{return Err(ValueError::invariant("array inverse staged formula is absent"));};
        if !preview.matches_transferred_anchor_formula(formula){
            return Err(ValueError::invariant("array inverse staged formula allocation changed"));
        }
        let (forward,post)=owners.inputs().ok_or_else(||ValueError::invariant("array inverse inputs moved"))?;
        let authored=forward.formula.as_ref().ok_or_else(||ValueError::invariant("array inverse original formula absent"))?;
        if authored.len()!=formula.len()||post.revision.len()!=16{
            return Err(ValueError::invariant("array inverse staged formula or revision length changed"));
        }
        let witness=(std::ptr::from_ref(node) as usize,stream.hash_value(),authored.as_ptr() as usize,post.revision.as_ptr() as usize);
        Ok((witness,post.revision.as_bytes(),formula.as_bytes(),authored.as_bytes()))
    }
}

fn matches_byte(hash:u64,post:&[u8],staged:&[u8],authored:&[u8],offset:usize)->bool{
    if offset<16 {
        let digit=(hash>>((15-offset)*4))&15;
        return post[offset]==b"0123456789abcdef"[digit as usize];
    }
    let byte=offset-16;
    staged[byte]==authored[byte]
}
