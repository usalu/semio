//! 🛡 Bounded original/Post workbook part identity and path proof.
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,RetainedWorkOutcome,RetirementDemand,ValueError,retained_clone::{OriginalSourceTurnIssuerIdentity,RetainedCloneRef,retained_clone_grant_admits}};
use semio_s_artifact_stdio_xlsx_base_workbook_selection::workbook_source::{WorkbookPart,WorkbookPartStorage,WorkbookXmlPart,projection_quote,project_store_field};
use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;
use std::mem::size_of;

type Identity=(u64,usize,usize,usize);

/// 🧭 Holds exact original/Post identities while checking the selected workbook part key.
pub struct WorkbookPostPathProof {
    original:Identity,post:Identity,part:Identity,root:Identity,index:usize,issuer:OriginalSourceTurnIssuerIdentity,
    post_part:Option<usize>,post_root:Option<usize>,offset:usize,result:Option<bool>,
}
impl WorkbookPostPathProof {
    /// 📏 Quotes fixed original/Post witness admission.
    pub fn birth_demand()->RetirementDemand { fixed(size_of::<Option<Self>>()) }

    /// 📥 Binds the independent immutable Post and the original issued workbook part.
    pub fn receive<S:WorkbookPartStorage>(original:RetainedCloneRef<'_,S>,post:RetainedCloneRef<'_,S>,workbook:&WorkbookPart<'_,S::Part>,output:&mut Option<Self>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        let start=effect.performed_work();let result=(||{
            if output.is_some(){return Err(changed())}let demand=Self::birth_demand();if !funded(effect,demand,2)?||!effect.performed(1)?{return Ok(None)}
            let issuer=effect.work_source_turn().ok_or_else(changed)?.issuer();validate(original,workbook,issuer)?;
            let post_part=post.get().xml_part_at(workbook.index());
            let part=post_part.map(|value|value as *const S::Part as usize);
            let root=post_part.and_then(WorkbookXmlPart::root_element).map(|value|value as *const _ as usize);
            if !effect.performed(1)?{return Ok(None)}
            *output=Some(Self{original:original.reference_identity(),post:post.reference_identity(),part:workbook.part().reference_identity(),root:workbook.root().reference_identity(),index:workbook.index(),issuer,post_part:part,post_root:root,offset:0,result:None});
            Ok(Some(mark(demand)))
        })();RetainedWorkOutcome{result,work:effect.performed_work()-start}
    }

    /// 📏 Quotes one bounded path byte and result checkpoint.
    pub fn advance_demand()->RetirementDemand { fixed(size_of::<usize>()+size_of::<Option<bool>>()) }

    /// ⏭ Compares one byte and reports an authentic missing or different Post as false.
    pub fn advance<S:WorkbookPartStorage>(&mut self,original:RetainedCloneRef<'_,S>,post:RetainedCloneRef<'_,S>,workbook:&WorkbookPart<'_,S::Part>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        let start=effect.performed_work();let result=(||{
            if self.result.is_some(){return Err(changed())}
            let demand=Self::advance_demand();if !funded(effect,demand,2)?||!effect.performed(2)?{return Ok(None)}
            self.check(original,post,workbook,effect)?;
            let Some(part)=post.get().xml_part_at(self.index) else{self.result=Some(false);return Ok(Some(mark(demand)))};
            if part.root_element().is_none(){self.result=Some(false);return Ok(Some(mark(demand)))}
            let left=workbook.part().get().part_path().as_bytes();let right=part.part_path().as_bytes();
            if left.len()!=right.len()||self.offset<left.len()&&left[self.offset]!=right[self.offset]{self.result=Some(false)}
            else{if self.offset<left.len(){self.offset+=1}if self.offset==left.len(){self.result=Some(true)}}
            Ok(Some(mark(demand)))
        })();RetainedWorkOutcome{result,work:effect.performed_work()-start}
    }

    /// 🪪 Checks the stable original issuer during source-free retirement.
    pub fn issued_by(&self,issuer:OriginalSourceTurnIssuerIdentity)->bool{self.issuer==issuer}

    /// 👁 Returns the path result after revalidating both original sources.
    pub fn result<S:WorkbookPartStorage>(&self,original:RetainedCloneRef<'_,S>,post:RetainedCloneRef<'_,S>,workbook:&WorkbookPart<'_,S::Part>,effect:&RetainedAllocationEffect<'_>)->Result<Option<bool>,ValueError>{
        self.check(original,post,workbook,effect)?;Ok(self.result)
    }

    /// 📏 Quotes both paid Post projections and their source validation.
    pub fn roots_quote<S:WorkbookPartStorage>()->Result<(RetirementDemand,u64),ValueError>{
        let (mut demand,work)=projection_quote::<S,S::Part>()?;let (root,units)=projection_quote::<S::Part,XmlNode>()?;
        demand.copy_bytes=demand.copy_bytes.checked_add(root.copy_bytes).ok_or_else(changed)?;demand.depth=demand.depth.max(root.depth);
        Ok((demand,work.checked_add(units).and_then(|n|n.checked_add(1)).ok_or_else(changed)?))
    }

    /// 👁 Borrows equivalent projections only for an immutable equality quote.
    pub fn with_quote_roots<S:WorkbookPartStorage,R>(&self,original:RetainedCloneRef<'_,S>,post:RetainedCloneRef<'_,S>,workbook:&WorkbookPart<'_,S::Part>,quote:impl FnOnce(RetainedCloneRef<'_,XmlNode>,RetainedCloneRef<'_,XmlNode>)->Result<R,ValueError>)->Result<R,ValueError>{
        let (left,right)=self.borrow_roots(original,post,workbook)?;quote(left,right)
    }

    pub(crate) fn borrow_roots<'a,S:WorkbookPartStorage>(&self,original:RetainedCloneRef<'_,S>,post:RetainedCloneRef<'a,S>,workbook:&WorkbookPart<'a,S::Part>)->Result<(RetainedCloneRef<'a,XmlNode>,RetainedCloneRef<'a,XmlNode>),ValueError>{
        if self.result!=Some(true)||self.original!=original.reference_identity()||self.post!=post.reference_identity()||self.part!=workbook.part().reference_identity()||self.root!=workbook.root().reference_identity()||self.index!=workbook.index(){return Err(changed())}
        validate(original,workbook,self.issuer)?;
        let part=post.try_project(self.index,|source|source.xml_part_at(self.index).ok_or_else(changed))?;
        let root=part.try_project(1,|source|source.root_element().ok_or_else(changed))?;
        if self.post_part!=Some(part.get() as *const S::Part as usize)||self.post_root!=Some(root.get() as *const XmlNode as usize){return Err(changed())}
        Ok((workbook.root(),root))
    }

    /// 🪢 Projects the exact Post root after a successful original/Post part-key proof.
    pub fn project_roots<'a,S:WorkbookPartStorage>(&self,original:RetainedCloneRef<'_,S>,post:RetainedCloneRef<'a,S>,workbook:&WorkbookPart<'a,S::Part>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<(RetainedCloneRef<'a,XmlNode>,RetainedCloneRef<'a,XmlNode>,RetainedCloneProgress)>>{
        let start=effect.performed_work();let result=(||{
            let (demand,work)=Self::roots_quote::<S>()?;
            if !funded(effect,demand,work)?||!effect.performed(1)?{return Ok(None)}
            if self.result(original,post,workbook,effect)?!=Some(true){return Err(changed())}
            let (part,first)=project_store_field(post,self.index,effect,|source|source.xml_part_at(self.index).ok_or_else(changed))?.ok_or_else(changed)?;
            let (root,second)=project_store_field(part,1,effect,|source|source.root_element().ok_or_else(changed))
                .and_then(|value|value.ok_or_else(changed)).map_err(|error|{let progress=error.retained_progress().saturating_add(first);error.with_retained_progress(progress)})?;
            Ok(Some((workbook.root(),root,first.saturating_add(second))))
        })();RetainedWorkOutcome{result,work:effect.performed_work()-start}
    }

    /// 📏 Quotes source-free fixed witness retirement.
    pub fn close_demand()->RetirementDemand { fixed(2*size_of::<Option<Self>>()) }

    /// ♻ Closes the fixed witness under its original Work issuer.
    pub fn close(output:&mut Option<Self>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        let start=effect.performed_work();let result=(||{let Some(owner)=output.as_ref() else{return Ok(None)};
            if effect.work_source_turn().map(|turn|turn.issuer())!=Some(owner.issuer){return Err(changed())}
            let demand=Self::close_demand();if !funded(effect,demand,1)?||!effect.performed(1)?{return Ok(None)}
            *output=None;Ok(Some(mark(demand)))
        })();RetainedWorkOutcome{result,work:effect.performed_work()-start}
    }

    fn check<S:WorkbookPartStorage>(&self,original:RetainedCloneRef<'_,S>,post:RetainedCloneRef<'_,S>,workbook:&WorkbookPart<'_,S::Part>,effect:&RetainedAllocationEffect<'_>)->Result<(),ValueError>{
        if self.original!=original.reference_identity()||self.post!=post.reference_identity()||self.part!=workbook.part().reference_identity()||self.root!=workbook.root().reference_identity()||self.index!=workbook.index()||effect.work_source_turn().map(|turn|turn.issuer())!=Some(self.issuer){return Err(changed())}
        validate(original,workbook,self.issuer)?;
        let part=post.get().xml_part_at(self.index);let part_identity=part.map(|value|value as *const S::Part as usize);
        let root_identity=part.and_then(WorkbookXmlPart::root_element).map(|value|value as *const _ as usize);
        if part_identity!=self.post_part||root_identity!=self.post_root{return Err(changed())}Ok(())
    }
}
fn validate<S:WorkbookPartStorage>(original:RetainedCloneRef<'_,S>,workbook:&WorkbookPart<'_,S::Part>,issuer:OriginalSourceTurnIssuerIdentity)->Result<(),ValueError>{
    let part=original.get().xml_part_at(workbook.index()).ok_or_else(changed)?;
    if !workbook.issued_by(issuer)||original.source_identity()!=workbook.part().source_identity()||!std::ptr::eq(part,workbook.part().get())||!part.root_element().is_some_and(|root|std::ptr::eq(root,workbook.root().get())){return Err(changed())}Ok(())
}
fn fixed(copy_bytes:usize)->RetirementDemand{RetirementDemand{copy_bytes,depth:1,..Default::default()}}
fn funded(effect:&RetainedAllocationEffect<'_>,demand:RetirementDemand,work:u64)->Result<bool,ValueError>{Ok(retained_clone_grant_admits(effect.grant(),demand)&&effect.remaining_work_units()?>=work)}
fn mark(d:RetirementDemand)->RetainedCloneProgress{RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}}
fn changed()->ValueError{ValueError::invariant("workbook post source or physical part changed")}
