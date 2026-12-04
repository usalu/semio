//! 🔐 Paid custody of a projected original workbook root.
use super::workbook_children::{CalculationAuthoredNameCursor,CalculationChildren,CalculationChildrenCursor};
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetirementDemand,ValueError,retained_clone::{OriginalSourceTurnIssuerIdentity,RetainedCloneRef,retained_clone_grant_admits}};
use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;
use std::mem::size_of;

/// 🚦 Reports one paid discovery turn or its exact child coordinates.
pub enum CalculationSelectionStep{Progress(RetainedCloneProgress),Ready(RetainedCloneProgress,CalculationChildren)}
/// 🧳 Retains a projected workbook root identity and its Source issuer while scanning.
pub struct StoreCalculationChildren{root:(u64,usize,usize,usize),issuer:OriginalSourceTurnIssuerIdentity,cursor:CalculationChildrenCursor,result:Option<CalculationChildren>,authored:Option<((u64,usize,usize,usize),CalculationAuthoredNameCursor)>,authored_ready:bool}
impl StoreCalculationChildren{
    /// 📏 Quotes custody and retirement of the fixed owner.
    pub fn custody_demand()->RetirementDemand{fixed(size_of::<Option<Self>>())}
    /// 📥 Admits the exact original-issued workbook-root projection.
    pub fn receive(root:RetainedCloneRef<'_,XmlNode>,output:&mut Option<Self>,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>{
        if output.is_some(){return Err(fault())}let q=Self::custody_demand();if !granted(effect,q,1)?||!effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}
        let mark=progress(q);let issuer=effect.work_source_turn().map(|t|t.issuer()).ok_or_else(||fault().with_retained_progress(mark))?;
        *output=Some(Self{root:root.reference_identity(),issuer,cursor:Default::default(),result:None,authored:None,authored_ready:false});Ok(RetainedCloneStep::Complete(mark))
    }
    /// 📏 Quotes a bounded cursor turn without reading the original.
    pub fn next_demand(&self,maximum:usize)->(RetirementDemand,u64){if self.result.is_some()||maximum==0{return (RetirementDemand::default(),0)}(fixed(size_of::<Self>()),maximum.min(128) as u64+1)}
    /// ⏭ Pays and scans against the same issued root and stable Source issuer.
    pub fn advance(&mut self,root:RetainedCloneRef<'_,XmlNode>,maximum:usize,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<CalculationSelectionStep>{
        let before=effect.performed_work();let result=(||{self.check(root,effect)?;if let Some(value)=self.result{return Ok(CalculationSelectionStep::Ready(Default::default(),value))}let(q,w)=self.next_demand(maximum);if w==0||!granted(effect,q,w)?||!effect.performed(w)?{return Ok(CalculationSelectionStep::Progress(Default::default()))}let mark=progress(q);let(_,result)=self.cursor.advance(root.get(),maximum.min(128)).map_err(|message|ValueError::invariant(message).with_retained_progress(mark))?;self.result=result;Ok(match result{Some(value)=>CalculationSelectionStep::Ready(mark,value),None=>CalculationSelectionStep::Progress(mark)})})();RetainedWorkOutcome{result,work:effect.performed_work()-before}
    }
    /// ⏳ Reports whether an authored-name proof has been admitted.
    pub(crate) fn authored_started(&self)->bool{self.authored.is_some()}
    /// ✅ Reports whether the exact authored-name proof completed.
    pub(crate) fn authored_ready(&self)->bool{self.authored_ready}
    /// 📏 Quotes fixed authored-name proof admission.
    pub(crate) fn authored_birth_demand()->RetirementDemand{fixed(size_of::<Self>())}
    /// 📥 Admits the exact authored node against this completed workbook proof.
    pub fn receive_authored(&mut self,root:RetainedCloneRef<'_,XmlNode>,authored:RetainedCloneRef<'_,XmlNode>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{let before=effect.performed_work();let result=(||{self.check(root,effect)?;if self.result.is_none()||self.authored.is_some(){return Err(fault())}let dialect=self.cursor.spreadsheet_namespace().ok_or_else(fault)?;let q=Self::authored_birth_demand();if !granted(effect,q,1)?||!effect.performed(1)?{return Ok(None)}let mark=progress(q);let cursor=CalculationAuthoredNameCursor::new(root.get(),authored.get(),dialect).map_err(|message|ValueError::invariant(message).with_retained_progress(mark))?;self.authored=Some((authored.reference_identity(),cursor));Ok(Some(mark))})();RetainedWorkOutcome{result,work:effect.performed_work()-before}}
    /// 📏 Quotes one bounded authored-name validation turn.
    pub fn authored_demand(&self,maximum:usize)->(RetirementDemand,u64){if self.authored_ready||maximum==0{return (RetirementDemand::default(),0)}(fixed(size_of::<Self>()),maximum.min(128) as u64+1)}
    /// ⏭ Validates the same authored source against the original workbook dialect.
    pub fn advance_authored(&mut self,root:RetainedCloneRef<'_,XmlNode>,authored:RetainedCloneRef<'_,XmlNode>,maximum:usize,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<(RetainedCloneProgress,bool)>>{let before=effect.performed_work();let result=(||{self.check(root,effect)?;if self.authored.as_ref().map(|(identity,_)|*identity)!=Some(authored.reference_identity()){return Err(fault())}if self.authored_ready{return Ok(Some((Default::default(),true)))}let(q,w)=self.authored_demand(maximum);if w==0||!granted(effect,q,w)?||!effect.performed(w)?{return Ok(None)}let mark=progress(q);let(_,done)=self.authored.as_mut().ok_or_else(fault)?.1.advance(root.get(),authored.get(),maximum.min(128)).map_err(|message|ValueError::invariant(message).with_retained_progress(mark))?;self.authored_ready=done;Ok(Some((mark,done)))})();RetainedWorkOutcome{result,work:effect.performed_work()-before}}
    /// 📍 Reports the child whose namespace resolution just refused.
    pub(crate) fn failure_child_index(&self)->Option<usize>{self.cursor.current_child_index()}
    /// 📏 Reads completed coordinates for a non-escaping child quote.
    pub(crate) fn selected_quote(&self,root:RetainedCloneRef<'_,XmlNode>)->Result<Option<CalculationChildren>,ValueError>{if self.root!=root.reference_identity(){return Err(fault())}Ok(self.result)}
    /// 🔎 Reads completed coordinates while retaining the exact original root and issuer.
    pub(crate) fn selected_for_binding(&self,root:RetainedCloneRef<'_,XmlNode>,effect:&RetainedAllocationEffect<'_>)->Result<Option<CalculationChildren>,ValueError>{self.check(root,effect)?;Ok(self.result)}
    /// 🔐 Checks that this exact authored node completed validation against this root.
    pub fn authorizes_authored(&self,root:RetainedCloneRef<'_,XmlNode>,authored:RetainedCloneRef<'_,XmlNode>,effect:&RetainedAllocationEffect<'_>)->Result<bool,ValueError>{self.check(root,effect)?;Ok(self.authored_ready&&self.authored.as_ref().map(|(identity,_)|*identity)==Some(authored.reference_identity()))}
    /// 📏 Quotes the two original projections needed to retain a prior calculation node.
    pub fn previous_quote()->Result<(RetirementDemand,u64),ValueError>{let a=RetainedCloneRef::<XmlNode>::projection_demand::<Vec<XmlNode>>();let b=RetainedCloneRef::<Vec<XmlNode>>::projection_demand::<XmlNode>();let wa=RetainedCloneRef::<XmlNode>::projection_work_demand(1)?;let wb=RetainedCloneRef::<Vec<XmlNode>>::projection_work_demand(1)?;Ok((RetirementDemand{copy_bytes:a.copy_bytes.checked_add(b.copy_bytes).ok_or_else(fault)?,depth:a.depth.max(b.depth),..Default::default()},wa.checked_add(wb).ok_or_else(fault)?))}
    /// 📤 Projects the exact existing original node for an inverse, when one exists.
    pub fn previous<'a>(&self,root:RetainedCloneRef<'a,XmlNode>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<(RetainedCloneRef<'a,XmlNode>,RetainedCloneProgress)>>{
        let before=effect.performed_work();let result=(||{self.check(root,effect)?;let Some(index)=self.result.ok_or_else(fault)?.existing else{return Ok(None)};let(q,w)=Self::previous_quote()?;if !granted(effect,q,w)?{return Ok(None)}let wa=RetainedCloneRef::<XmlNode>::projection_work_demand(1)?;if !effect.performed(wa)?{return Ok(None)}let first=root.project_paid(2,1,wa,effect.grant(),|node|RetainedWorkOutcome{result:match node{XmlNode::Element{children,..}=>Ok(children),_=>Err(fault())},work:1});if first.work!=u128::from(wa){return Err(first.result.err().unwrap_or_else(fault))}let(children,a)=first.result?.ok_or_else(fault)?;let wb=RetainedCloneRef::<Vec<XmlNode>>::projection_work_demand(1)?;if !effect.performed(wb)?{return Err(fault().with_retained_progress(a))}let second=children.project_paid(index,1,wb,effect.grant(),|nodes|RetainedWorkOutcome{result:nodes.get(index).ok_or_else(fault),work:1});if second.work!=u128::from(wb){return Err(second.result.err().unwrap_or_else(fault).with_retained_progress(a))}let(node,b)=second.result.map_err(|e|e.with_retained_progress(a))?.ok_or_else(||fault().with_retained_progress(a))?;Ok(Some((node,a.saturating_add(b))))})();RetainedWorkOutcome{result,work:effect.performed_work()-before}
    }
    /// ♻️ Returns the resident cursor under the same issuer without borrowing the original.
    pub fn retire(output:&mut Option<Self>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{
        let before=effect.performed_work();let result=(||{let Some(value)=output.as_ref() else{return Ok(None)};if effect.work_source_turn().map(|t|t.issuer())!=Some(value.issuer){return Err(fault())}let q=Self::custody_demand();if !granted(effect,q,1)?||!effect.performed(1)?{return Ok(None)}*output=None;Ok(Some(progress(q)))})();RetainedWorkOutcome{result,work:effect.performed_work()-before}
    }
    fn check(&self,root:RetainedCloneRef<'_,XmlNode>,effect:&RetainedAllocationEffect<'_>)->Result<(),ValueError>{if self.root!=root.reference_identity()||effect.work_source_turn().map(|t|t.issuer())!=Some(self.issuer){return Err(fault())}Ok(())}
}
fn fixed(copy_bytes:usize)->RetirementDemand{RetirementDemand{copy_bytes,depth:1,..Default::default()}}
fn granted(effect:&RetainedAllocationEffect<'_>,q:RetirementDemand,w:u64)->Result<bool,ValueError>{Ok(retained_clone_grant_admits(effect.grant(),q)&&effect.remaining_work_units()?>=w)}
fn progress(q:RetirementDemand)->RetainedCloneProgress{RetainedCloneProgress{copied_items:1,copied_bytes:q.copy_bytes,..Default::default()}}
fn fault()->ValueError{ValueError::invariant("calculation workbook original source changed")}
