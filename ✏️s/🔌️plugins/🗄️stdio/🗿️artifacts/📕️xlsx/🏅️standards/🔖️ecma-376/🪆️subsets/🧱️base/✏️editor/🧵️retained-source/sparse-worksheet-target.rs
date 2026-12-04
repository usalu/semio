//! 🎯 Original worksheet and authored sparse insertion correspondence.
use super::{OriginalWorksheetRead,insertion_revision::InsertionRevisionTarget,sparse_diff_plan::NestedAdditionPath};
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,RetainedWorkOutcome,RetirementDemand,ValueError,retained_clone::{OriginalConstructionAcceptStatus,OriginalConstructionActionIdentity,OriginalConstructionCompletion,OriginalConstructionLoan,OriginalSourceTurnIssuerIdentity,OriginalWorkActionIdentity,OriginalWorkActionProof,OriginalWorkBindingIdentity,OriginalWorkBorrow,RetainedCloneRef,retained_clone_grant_admits}};
use semio_plugin::retained_command::__job::StepContext;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{diff::{XlsxDiff,worksheet_insertion},snapshot::XlsxSnapshot,vocabulary::revision::WorksheetChildInsertion};
use std::mem::size_of;

enum TargetAdvance{Phase(u8),Byte(usize),Complete((u64,usize,usize,usize))}
struct Receipt{construction:OriginalConstructionActionIdentity,work:OriginalWorkActionIdentity,binding:OriginalWorkBindingIdentity}
/// 🧷 Retains a checked original preview target and one authored diff path across paid turns.
pub struct WorksheetArrayTargetCheck{snapshot:(u64,usize,usize,usize),diff:(u64,usize,usize,usize),issuer:OriginalSourceTurnIssuerIdentity,target:InsertionRevisionTarget,part:usize,modification:usize,path:NestedAdditionPath,addition:usize,site:WorksheetChildInsertion,phase:u8,byte:usize,document:Option<(u64,usize,usize,usize)>,receipt:Option<Receipt>}
impl WorksheetArrayTargetCheck{
    /// 📏 Quotes fixed source, coordinate and cursor placement.
    pub fn birth_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Option<Self>>(),depth:1,..Default::default()}}
    /// 🎟️ Binds only a real preview-issued target to the exact Store snapshot and diff leases.
    pub fn receive(snapshot:RetainedCloneRef<'_,XlsxSnapshot>,diff:RetainedCloneRef<'_,XlsxDiff>,target:&InsertionRevisionTarget,read:&OriginalWorksheetRead,path:NestedAdditionPath,modification:usize,addition:usize,output:&mut Option<Self>,cx:&StepContext<'_>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{
        let before=effect.performed_work();let result=(||{if output.is_some(){return Err(ValueError::invariant("worksheet target check output occupied"));}let issuer=effect.work_source_turn().ok_or_else(||ValueError::invariant("worksheet target check requires original Source"))?.issuer();let demand=Self::birth_demand();if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<2{return Ok(None);}if !effect.performed(1)?{return Ok(None);}
            if effect.work_source_turn()!=cx.original_source_turn_identity()||!target.assembly_issuer(read,cx)||!read.current()||!std::ptr::eq(read.snapshot(),snapshot.get()){return Err(ValueError::invariant("worksheet target check original changed"));}
            let (part,site)=target.assembly_location();let valid=match site{WorksheetChildInsertion::Row{sheet_data,..}=>path.sheet_data.index==sheet_data&&path.row.is_none(),WorksheetChildInsertion::Cell{sheet_data,row,..}=>path.sheet_data.index==sheet_data&&path.row.is_some_and(|step|step.index==row)};if !valid{return Err(ValueError::invariant("worksheet target coordinates differ"));}
            let construction=effect.construction_action().ok_or_else(||ValueError::invariant("worksheet target birth requires original construction"))?;let action=effect.work_identity().action_identity();let binding=OriginalWorkBindingIdentity::from_effect(effect);if !effect.performed(1)?{return Err(ValueError::invariant("worksheet target birth exceeded Work"));}*output=Some(Self{snapshot:snapshot.reference_identity(),diff:diff.reference_identity(),issuer,target:*target,part,modification,path,addition,site,phase:0,byte:0,document:None,receipt:Some(Receipt{construction,work:action,binding})});Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
        })();RetainedWorkOutcome{result,work:effect.performed_work()-before}
    }
    fn original(&self,snapshot:RetainedCloneRef<'_,XlsxSnapshot>,diff:RetainedCloneRef<'_,XlsxDiff>,read:&OriginalWorksheetRead,cx:&StepContext<'_>,effect:&RetainedAllocationEffect<'_>)->Result<(),ValueError>{if effect.work_source_turn()!=cx.original_source_turn_identity()||effect.work_source_turn().ok_or_else(||ValueError::invariant("worksheet target requires original Source"))?.issuer()!=self.issuer||snapshot.reference_identity()!=self.snapshot||diff.reference_identity()!=self.diff||!self.target.assembly_issuer(read,cx)||!read.current()||!std::ptr::eq(read.snapshot(),snapshot.get()){return Err(ValueError::invariant("worksheet target original source changed"));}Ok(())}
    /// 📏 Quotes the current bounded byte or fixed-shape check and its retained metadata.
    pub fn demand(&self,snapshot:RetainedCloneRef<'_,XlsxSnapshot>)->Result<RetirementDemand,ValueError>{let copy_bytes=match self.phase{0=>size_of::<u8>()+2*size_of::<Option<Receipt>>(),1=>{let part=snapshot.get().xml_parts.get(self.part).ok_or_else(||ValueError::invariant("worksheet target part absent"))?;if self.byte<part.path.len(){size_of::<usize>()+2*size_of::<Option<Receipt>>()}else{size_of::<u8>()+2*size_of::<Option<Receipt>>()}},2=>size_of::<u8>()+size_of::<Option<(u64,usize,usize,usize)>>() + 2*size_of::<Option<Receipt>>(),_=>0};Ok(RetirementDemand{copy_bytes,depth:usize::from(self.phase<3),..Default::default()})}
    /// ⛽ Quotes original-source validation and one bounded check or proof placement.
    pub fn work_demand(&self) -> u64 {
        match self.phase { 2 => 3 + worksheet_insertion::validation_work(), 0 | 1 => 3, _ => 0 }
    }

    /// ⏭️ Checks one part-path byte or the fixed physical and authored insertion shape.
    pub fn advance(&mut self,snapshot:RetainedCloneRef<'_,XlsxSnapshot>,diff:RetainedCloneRef<'_,XlsxDiff>,read:&OriginalWorksheetRead,cx:&StepContext<'_>,loan:&OriginalConstructionLoan<'_>,completion:&OriginalConstructionCompletion,work:&OriginalWorkBorrow<'_>,proof:&OriginalWorkActionProof,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{
        let before=effect.performed_work();let result=(||{if self.phase>=3{return Ok(None);}let demand=self.demand(snapshot)?;if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<self.work_demand(){return Ok(None);}if !effect.performed(1)?{return Ok(None);}self.original(snapshot,diff,read,cx,effect)?;if self.receipt_status(loan,completion,work,proof)?!=OriginalConstructionAcceptStatus::Accepted{return Err(ValueError::invariant("worksheet target previous Post refused"));}let construction=effect.construction_action().ok_or_else(||ValueError::invariant("worksheet target check requires original construction"))?;let action=effect.work_identity().action_identity();let binding=OriginalWorkBindingIdentity::from_effect(effect);if !effect.performed(1)?{return Ok(None);}
            let part=snapshot.get().xml_parts.get(self.part).ok_or_else(||ValueError::invariant("worksheet target part absent"))?;let row=diff.get().xml_parts.as_ref().and_then(|parts|parts.modified.get(self.modification)).ok_or_else(||ValueError::invariant("worksheet diff modification absent"))?;
            let next=match self.phase{
                0 | 1 => {
                    use worksheet_insertion::PartPathPosition::{Byte, Length, Matched};
                    let position = if self.phase == 0 { Length } else { Byte(self.byte) };
                    match position.next(&part.path, &row.id)? {
                        Byte(0) if self.phase == 0 => TargetAdvance::Phase(1),
                        Byte(index) => TargetAdvance::Byte(index),
                        Matched => TargetAdvance::Phase(2),
                        Length => unreachable!("path comparison consumes its length check"),
                    }
                }
                2 => {
                    if !effect.performed(worksheet_insertion::validation_work())? { return Ok(None); }
                    if row.patch.content_type.is_some() || self.addition != 0 || self.path.sheet_data.ordinal != 0
                        || self.path.row.is_some_and(|step| step.ordinal != 0)
                    {
                        return Err(ValueError::invariant("worksheet patch changed outside its authenticated insertion"));
                    }
                    let document = row.patch.document.as_ref().ok_or_else(|| ValueError::invariant("worksheet document patch absent"))?;
                    worksheet_insertion::validate(part.document.root.as_ref(), document, self.site)?;
                    let identity=diff.reference_identity();TargetAdvance::Complete((identity.0,std::ptr::from_ref(row) as usize,std::ptr::from_ref(document) as usize,0))
                },_=>unreachable!("checked worksheet target phase"),
            };
            if !effect.performed(1)?{return Err(ValueError::invariant("worksheet target receipt placement exceeded Work"));}match next{TargetAdvance::Phase(phase)=>self.phase=phase,TargetAdvance::Byte(byte)=>self.byte=byte,TargetAdvance::Complete(document)=>{self.document=Some(document);self.phase=3;}}self.receipt=Some(Receipt{construction,work:action,binding});Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
        })();RetainedWorkOutcome{result,work:effect.performed_work()-before}
    }
    fn receipt_status(&self,loan:&OriginalConstructionLoan<'_>,completion:&OriginalConstructionCompletion,work:&OriginalWorkBorrow<'_>,proof:&OriginalWorkActionProof)->Result<OriginalConstructionAcceptStatus,ValueError>{let pending=self.receipt.as_ref().ok_or_else(||ValueError::invariant("worksheet target proof receipt absent"))?;let status=completion.status().ok_or_else(||ValueError::invariant("worksheet target proof not settled"))?;if !completion.is_published()||completion.action_identity()!=Some(pending.construction)||completion.work_binding()!=Some(pending.binding)||!loan.validates_completion(completion)?||!proof.is_finished()||proof.action_identity()!=pending.work||work.binding_identity()?!=pending.binding||!work.validates_finished(proof,proof.actual_work())?{return Err(ValueError::invariant("worksheet target proof receipt changed"));}Ok(status)}
    /// 🛡️ Checks the exact completed source and document before native frame activation.
    pub fn authorizes(&self,snapshot:RetainedCloneRef<'_,XlsxSnapshot>,diff:RetainedCloneRef<'_,XlsxDiff>,document:RetainedCloneRef<'_,semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::diff::retained_parts::RetainedXmlDiff>,path:NestedAdditionPath,addition:usize,loan:&OriginalConstructionLoan<'_>,completion:&OriginalConstructionCompletion,work:&OriginalWorkBorrow<'_>,proof:&OriginalWorkActionProof,effect:&RetainedAllocationEffect<'_>)->Result<bool,ValueError>{
        if self.phase!=3||self.snapshot!=snapshot.reference_identity()||self.diff!=diff.reference_identity()||self.document!=Some(document.reference_identity())||self.path!=path||self.addition!=addition||effect.work_source_turn().ok_or_else(||ValueError::invariant("worksheet target requires original Source"))?.issuer()!=self.issuer{return Ok(false);}
        Ok(self.receipt_status(loan,completion,work,proof)?==OriginalConstructionAcceptStatus::Accepted)
    }
    /// 🧭 Returns the stored physical edit site for an authenticated authored-node projection.
    pub(super) fn insertion_location(&self) -> (usize, WorksheetChildInsertion) { (self.part, self.site) }
    /// ♻️ Returns the fixed proof metadata on its original Work issuer.
    pub fn retire(output:&mut Option<Self>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{let before=effect.performed_work();let result=(||{let Some(current)=output.as_ref() else{return Ok(None);};let demand=Self::birth_demand();if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<2{return Ok(None);}if !effect.performed(1)?{return Ok(None);}if effect.work_source_turn().ok_or_else(||ValueError::invariant("worksheet target retirement requires original Source"))?.issuer()!=current.issuer{return Err(ValueError::invariant("worksheet target retirement issuer changed"));}if !effect.performed(1)?{return Err(ValueError::invariant("worksheet target retirement exceeded Work"));}*output=None;Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))})();RetainedWorkOutcome{result,work:effect.performed_work()-before}}
}
