//! 🪡 Source-bound fixed-depth worksheet child-vector commit.
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,RetainedWorkOutcome,RetirementDemand,ValueError,retained_clone::{OriginalSourceTurnIssuerIdentity,RetainedCloneRef,retained_clone_grant_admits}};
use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;
use std::mem::{ManuallyDrop,size_of};

/// 📖 Exposes only the XML root at an already selected physical worksheet part.
pub trait WorksheetChildrenStorage {
    fn worksheet_root(&self, part: usize) -> Option<&XmlNode>;
    fn worksheet_root_mut(&mut self, part: usize) -> Option<&mut XmlNode>;
}

/// 📍 Selects sheetData children or one existing row's children by physical position.
#[derive(Clone,Copy)]
pub enum WorksheetChildrenTarget{Root{part:usize},SheetData{part:usize,sheet_data:usize},Row{part:usize,sheet_data:usize,row:usize}}
fn element(root:&XmlNode,target:WorksheetChildrenTarget)->Option<&XmlNode>{
    let XmlNode::Element{children,..}=root else{return None};
    match target{
        WorksheetChildrenTarget::Root{..}=>Some(root),
        WorksheetChildrenTarget::SheetData{sheet_data,..}=>children.get(sheet_data),
        WorksheetChildrenTarget::Row{sheet_data,row,..}=>{let XmlNode::Element{children,..}=children.get(sheet_data)? else{return None};children.get(row)}
    }
}
fn part(target:WorksheetChildrenTarget)->usize{match target{WorksheetChildrenTarget::Root{part}|WorksheetChildrenTarget::SheetData{part,..}|WorksheetChildrenTarget::Row{part,..}=>part}}
fn parent<S:WorksheetChildrenStorage>(snapshot:&S,target:WorksheetChildrenTarget)->Option<&XmlNode>{element(snapshot.worksheet_root(part(target))?,target)}
fn children_mut<S:WorksheetChildrenStorage>(snapshot:&mut S,target:WorksheetChildrenTarget)->Option<&mut Vec<XmlNode>>{
    let root=snapshot.worksheet_root_mut(part(target))?;
    let XmlNode::Element{children,..}=root else{return None};
    match target{
        WorksheetChildrenTarget::Root{..}=>Some(children),
        WorksheetChildrenTarget::SheetData{sheet_data,..}=>{let XmlNode::Element{children,..}=children.get_mut(sheet_data)? else{return None};Some(children)},
        WorksheetChildrenTarget::Row{sheet_data,row,..}=>{let XmlNode::Element{children,..}=children.get_mut(sheet_data)? else{return None};let XmlNode::Element{children,..}=children.get_mut(row)? else{return None};Some(children)}
    }
}

/// 📏 Quotes the borrowed worksheet parent projection from an issued snapshot.
pub fn worksheet_parent_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<RetainedCloneRef<'static,XmlNode>>(),depth:1,..Default::default()}}
/// ⛽ Quotes both bounded path walks and the issued projection coordinates.
pub fn worksheet_parent_work_demand()->u64{11}
/// 🧭 Projects the actual worksheet parent under the original snapshot lease.
pub fn project_worksheet_parent<'a,S:WorksheetChildrenStorage>(original:RetainedCloneRef<'a,S>,target:WorksheetChildrenTarget,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneRef<'a,XmlNode>>>{
    let before=effect.performed_work();let result=(||{
        effect.work_source_turn().ok_or_else(||ValueError::invariant("worksheet projection requires original Source"))?;
        if !retained_clone_grant_admits(effect.grant(),worksheet_parent_demand())||effect.remaining_work_units()?<worksheet_parent_work_demand(){return Ok(None);}
        if !effect.performed(3)?{return Ok(None);}
        if !matches!(parent(original.get(),target),Some(XmlNode::Element{..})){return Err(ValueError::invariant("worksheet original parent missing"));}
        if !effect.performed(8)?{return Err(ValueError::invariant("worksheet projection exceeded Work"));}
        let projected=original.try_project(0,|snapshot|parent(snapshot,target).ok_or_else(||ValueError::invariant("worksheet original parent changed")))?;
        Ok(Some(projected))
    })();RetainedWorkOutcome{result,work:effect.performed_work()-before}
}

/// 📦 Retains the staged or displaced vector until commit or rollback handback.
pub struct WorksheetChildrenSwap{issuer:OriginalSourceTurnIssuerIdentity,original:(u64,usize,usize,usize),parent:(u64,usize,usize,usize),post:usize,target:WorksheetChildrenTarget,slot:usize,backing:usize,len:usize,capacity:usize,applied:bool,held:ManuallyDrop<Option<Vec<XmlNode>>>}
impl Drop for WorksheetChildrenSwap{fn drop(&mut self){assert!(std::thread::panicking()||self.held.is_none(),"worksheet swap requires paid vector handback");if self.held.is_none(){unsafe{ManuallyDrop::drop(&mut self.held);}}}}
impl WorksheetChildrenSwap{
    /// 📏 Quotes fixed source metadata and movement of the staged vector header.
    pub fn birth_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Option<Self>>()+size_of::<Option<Vec<XmlNode>>>(),depth:1,..Default::default()}}
    /// 🎟️ Binds a caller-preflighted private post and its actual original worksheet element.
    pub fn receive<S:WorksheetChildrenStorage>(original:RetainedCloneRef<'_,S>,source:RetainedCloneRef<'_,XmlNode>,post:&mut S,target:WorksheetChildrenTarget,staged:&mut Option<Vec<XmlNode>>,output:&mut Option<Self>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{
        let before=effect.performed_work();let result=(||{
            if staged.is_none()||output.is_some(){return Err(ValueError::invariant("worksheet swap inputs unavailable"));}
            let issuer=effect.work_source_turn().ok_or_else(||ValueError::invariant("worksheet swap requires original Source"))?.issuer();let demand=Self::birth_demand();
            if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<2{return Ok(None);}if !effect.performed(1)?{return Ok(None);}
            let expected=parent(original.get(),target).ok_or_else(||ValueError::invariant("worksheet original target missing"))?;
            if original.source_identity()!=source.source_identity()||!std::ptr::eq(expected,source.get()){return Err(ValueError::invariant("worksheet original element changed"));}
            let XmlNode::Element{children:original_children,..}=expected else{return Err(ValueError::invariant("worksheet original target is not an element"));};
            let post_id=std::ptr::from_ref(&*post) as usize;let target_children=children_mut(post,target).ok_or_else(||ValueError::invariant("worksheet private target missing"))?;
            if original_children.len()!=target_children.len(){return Err(ValueError::invariant("worksheet private target length changed"));}
            let slot=std::ptr::from_ref(&*target_children) as usize;let backing=target_children.as_ptr() as usize;let len=target_children.len();let capacity=target_children.capacity();
            if !effect.performed(1)?{return Ok(None);}*output=Some(Self{issuer,original:original.reference_identity(),parent:source.reference_identity(),post:post_id,target,slot,backing,len,capacity,applied:false,held:ManuallyDrop::new(staged.take())});
            Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
        })();RetainedWorkOutcome{result,work:effect.performed_work()-before}
    }
    pub(crate) fn check<S:WorksheetChildrenStorage>(&self,original:RetainedCloneRef<'_,S>,source:RetainedCloneRef<'_,XmlNode>,post:&mut S,effect:&RetainedAllocationEffect<'_>)->Result<(),ValueError>{
        let turn=effect.work_source_turn().ok_or_else(||ValueError::invariant("worksheet swap requires original Source"))?;
        if turn.issuer()!=self.issuer||original.reference_identity()!=self.original||source.reference_identity()!=self.parent||std::ptr::from_ref(&*post) as usize!=self.post||!parent(original.get(),self.target).is_some_and(|node|std::ptr::eq(node,source.get())){return Err(ValueError::invariant("worksheet swap original source changed"));}
        let children=children_mut(post,self.target).ok_or_else(||ValueError::invariant("worksheet private target missing"))?;
        if std::ptr::from_ref(&*children) as usize!=self.slot||children.as_ptr() as usize!=self.backing||children.len()!=self.len||children.capacity()!=self.capacity{return Err(ValueError::invariant("worksheet private target changed"));}Ok(())
    }
    /// 📏 Quotes a vector-header swap and fixed metadata update.
    pub fn swap_demand()->RetirementDemand{RetirementDemand{copy_bytes:3*size_of::<Vec<XmlNode>>()+size_of::<usize>()*3+size_of::<bool>(),depth:1,..Default::default()}}
    /// 📏 Quotes either a vector exchange or only validation of an already settled state.
    pub fn application_demand(&self, applied: bool) -> RetirementDemand {
        if self.applied == applied { RetirementDemand { depth: 1, ..Default::default() } } else { Self::swap_demand() }
    }

    /// ⏭️ Sets the requested ownership state after checking the original private target.
    pub fn set_applied<S: WorksheetChildrenStorage>(
        &mut self, applied: bool, original: RetainedCloneRef<'_, S>, source: RetainedCloneRef<'_, XmlNode>,
        post: &mut S, effect: &mut RetainedAllocationEffect<'_>,
    ) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        let before = effect.performed_work();
        let result = (|| {
            let demand = self.application_demand(applied);
            let work = if self.applied == applied { 1 } else { 2 };
            if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < work || !effect.performed(1)? {
                return Ok(None);
            }
            self.check(original, source, post, effect)?;
            if self.applied == applied { return Ok(Some(Default::default())); }
            if !effect.performed(1)? { return Ok(None); }
            let target = children_mut(post, self.target).expect("checked worksheet target");
            std::mem::swap(target, self.held.as_mut().expect("retained worksheet vector"));
            self.backing = target.as_ptr() as usize;
            self.len = target.len();
            self.capacity = target.capacity();
            self.applied = applied;
            Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }

    /// ✅ Reports whether the private post currently contains the staged vector.
    pub fn applied(&self)->bool{self.applied}
    /// 📏 Quotes returning either displaced or restored staged ownership.
    pub fn handback_demand()->RetirementDemand{Self::birth_demand()}
    /// 📤 Returns the held vector after the caller has settled the swap receipt.
    pub fn handback<S: WorksheetChildrenStorage>(
        owner: &mut Option<Self>, original: RetainedCloneRef<'_, S>, source: RetainedCloneRef<'_, XmlNode>,
        post: &mut S, held: &mut Option<Vec<XmlNode>>, effect: &mut RetainedAllocationEffect<'_>,
    ) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        Self::handback_checked(owner, held, effect, |current, effect| current.check(original, source, post, effect))
    }

    pub(crate) fn handback_for_close(
        owner: &mut Option<Self>, held: &mut Option<Vec<XmlNode>>, effect: &mut RetainedAllocationEffect<'_>,
    ) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        Self::handback_checked(owner, held, effect, |current, effect| {
            let turn = effect.work_source_turn().ok_or_else(|| ValueError::invariant("worksheet swap closure requires original Source"))?;
            if turn.issuer() != current.issuer { return Err(ValueError::invariant("worksheet swap closure Source changed")); }
            Ok(())
        })
    }

    fn handback_checked(
        owner: &mut Option<Self>, held: &mut Option<Vec<XmlNode>>, effect: &mut RetainedAllocationEffect<'_>,
        check: impl FnOnce(&Self, &RetainedAllocationEffect<'_>) -> Result<(), ValueError>,
    ) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        let before = effect.performed_work();
        let result = (|| {
            let Some(current) = owner.as_ref() else { return Ok(None); };
            if held.is_some() { return Err(ValueError::invariant("worksheet swap handback occupied")); }
            let demand = Self::handback_demand();
            if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 2 || !effect.performed(1)? {
                return Ok(None);
            }
            check(current, effect)?;
            if !effect.performed(1)? { return Ok(None); }
            let mut current = owner.take().expect("checked worksheet swap");
            *held = current.held.take();
            Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }
}
