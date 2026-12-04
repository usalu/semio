//! 📚 Authenticates one calculation child edit against an issued workbook part.
use super::workbook_child_diff::{single_workbook_child,WorkbookChildDiff};
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,RetainedWorkOutcome,RetirementDemand,ValueError,retained_clone::{OriginalSourceTurnIssuerIdentity,RetainedCloneRef,retained_clone_grant_admits}};
use semio_s_artifact_stdio_xlsx_base_workbook_selection::{workbook_children::{CalculationAuthoredNameCursor,CalculationChildrenCursor},workbook_source::{WorkbookPart,WorkbookPartStorage,WorkbookXmlPart,projection_quote,project_store_field}};
use semio_s_artifact_stdio_xml::schema::{diff::XmlDiff,snapshot::XmlNode};
use std::mem::size_of;

/// 🧮 Lends the sole pure XML-part document patch from the original typed diff.
pub trait WorkbookPhysicalDiff {
    fn single_workbook_document(&self) -> Option<(&str,&XmlDiff)>;
}

/// 🎯 Identifies the proven original workbook child edit.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum WorkbookPhysicalEdit { Insert(usize), Replace(usize), Remove(usize) }

type Identity=(u64,usize,usize,usize);

/// 🧭 Retains bounded path, namespace and original-source proof state.
pub struct WorkbookPhysicalProof {
    snapshot:Identity,diff:Identity,document:Identity,part:Identity,root:Identity,index:usize,
    issuer:OriginalSourceTurnIssuerIdentity,offset:usize,phase:u8,
    children:CalculationChildrenCursor,authored:Option<CalculationAuthoredNameCursor>,edit:Option<WorkbookPhysicalEdit>,
}

impl WorkbookPhysicalProof {
    /// 📏 Quotes fixed source proof admission.
    pub fn birth_demand()->RetirementDemand { RetirementDemand { copy_bytes:size_of::<Option<Self>>(),depth:1,..Default::default() } }

    /// 📥 Binds the exact Store snapshot, diff, admitted document and issued workbook.
    pub fn receive<S:WorkbookPartStorage,D:WorkbookPhysicalDiff>(snapshot:RetainedCloneRef<'_,S>,diff:RetainedCloneRef<'_,D>,document:RetainedCloneRef<'_,XmlDiff>,workbook:&WorkbookPart<'_,S::Part>,output:&mut Option<Self>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        let start=effect.performed_work();
        let result=(||{
            if output.is_some(){return Err(changed())}
            let demand=Self::birth_demand();
            if !funded(effect,demand,2)?||!effect.performed(1)?{return Ok(None)}
            let issuer=effect.work_source_turn().ok_or_else(changed)?.issuer();
            validate(snapshot,diff,document,workbook,issuer)?;
            if !effect.performed(1)?{return Ok(None)}
            *output=Some(Self{snapshot:snapshot.reference_identity(),diff:diff.reference_identity(),document:document.reference_identity(),part:workbook.part().reference_identity(),root:workbook.root().reference_identity(),index:workbook.index(),issuer,offset:0,phase:0,children:Default::default(),authored:None,edit:None});
            Ok(Some(progress(demand)))
        })();RetainedWorkOutcome{result,work:effect.performed_work()-start}
    }

    /// 📏 Quotes one fixed cursor update and one bounded source comparison.
    pub fn advance_demand()->RetirementDemand { RetirementDemand{copy_bytes:size_of::<Self>(),depth:1,..Default::default()} }

    /// ⏭ Advances one path byte or one namespace cursor step under the original issuer.
    pub fn advance<S:WorkbookPartStorage,D:WorkbookPhysicalDiff>(&mut self,snapshot:RetainedCloneRef<'_,S>,diff:RetainedCloneRef<'_,D>,document:RetainedCloneRef<'_,XmlDiff>,workbook:&WorkbookPart<'_,S::Part>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        let start=effect.performed_work();let result=(||{
            let demand=Self::advance_demand();
            if !funded(effect,demand,2)?||!effect.performed(2)?{return Ok(None)}
            if snapshot.reference_identity()!=self.snapshot||diff.reference_identity()!=self.diff||document.reference_identity()!=self.document||workbook.part().reference_identity()!=self.part||workbook.root().reference_identity()!=self.root||workbook.index()!=self.index||effect.work_source_turn().map(|turn|turn.issuer())!=Some(self.issuer){return Err(changed())}
            validate(snapshot,diff,document,workbook,self.issuer)?;
            let (path,doc)=diff.get().single_workbook_document().ok_or_else(changed)?;
            let child=single_workbook_child(doc).ok_or_else(changed)?;
            match self.phase {
                0=>{
                    let expected=workbook.part().get().part_path().as_bytes();let actual=path.as_bytes();
                    if actual.len()!=expected.len()||self.offset<actual.len()&&actual[self.offset]!=expected[self.offset]{return Err(changed())}
                    if self.offset<actual.len(){self.offset+=1}
                    if self.offset==actual.len(){self.phase=1}
                },
                1=>{
                    let root=workbook.root().get();
                    let (_,found)=self.children.advance(root,1).map_err(|_|changed())?;
                    if let Some(found)=found {
                        self.edit=Some(match child {
                            WorkbookChildDiff::Insert{index,..} if found.existing.is_none()&&index<=found.count=>WorkbookPhysicalEdit::Insert(index),
                            WorkbookChildDiff::Replace{index,..} if found.existing==Some(index)=>WorkbookPhysicalEdit::Replace(index),
                            WorkbookChildDiff::Remove{index} if found.existing==Some(index)=>WorkbookPhysicalEdit::Remove(index),
                            _=>return Err(changed()),
                        });
                        if let WorkbookChildDiff::Insert{node,..}|WorkbookChildDiff::Replace{node,..}=child {
                            let ns=self.children.spreadsheet_namespace().ok_or_else(changed)?;
                            self.authored=Some(CalculationAuthoredNameCursor::new(root,node,ns).map_err(|_|changed())?);self.phase=2;
                        }else{self.phase=3}
                    }
                },
                2=>{
                    let node=match child{WorkbookChildDiff::Insert{node,..}|WorkbookChildDiff::Replace{node,..}=>node,_=>return Err(changed())};
                    let (_,done)=self.authored.as_mut().ok_or_else(changed)?.advance(workbook.root().get(),node,1).map_err(|_|changed())?;
                    if done{self.phase=3}
                },
                3=>{},
                _=>return Err(changed()),
            }
            Ok(Some(progress(demand)))
        })();RetainedWorkOutcome{result,work:effect.performed_work()-start}
    }

    /// 🪪 Checks the stable original issuer for a native control turn.
    pub fn issued_by(&self,issuer:OriginalSourceTurnIssuerIdentity)->bool { self.phase==3&&self.issuer==issuer }

    /// 👁 Checks the original diff identity for an immutable demand.
    pub fn matches_diff_for_quote<D>(&self,diff:RetainedCloneRef<'_,D>)->bool { self.phase==3&&self.diff==diff.reference_identity() }

    /// 🪪 Checks the exact original diff and stable Work issuer after proof.
    pub fn matches_diff<D>(&self,diff:RetainedCloneRef<'_,D>,effect:&RetainedAllocationEffect<'_>)->bool {
        self.phase==3&&self.diff==diff.reference_identity()&&effect.work_source_turn().map(|turn|turn.issuer())==Some(self.issuer)
    }

    /// ✅ Revalidates the original sources before exposing the completed selection.
    pub fn ready_for<S:WorkbookPartStorage,D:WorkbookPhysicalDiff>(&self,snapshot:RetainedCloneRef<'_,S>,diff:RetainedCloneRef<'_,D>,document:RetainedCloneRef<'_,XmlDiff>,workbook:&WorkbookPart<'_,S::Part>,effect:&RetainedAllocationEffect<'_>)->Result<Option<(usize,WorkbookPhysicalEdit)>,ValueError> {
        if snapshot.reference_identity()!=self.snapshot||diff.reference_identity()!=self.diff||document.reference_identity()!=self.document||workbook.part().reference_identity()!=self.part||workbook.root().reference_identity()!=self.root||workbook.index()!=self.index||effect.work_source_turn().map(|turn|turn.issuer())!=Some(self.issuer){return Err(changed())}
        validate(snapshot,diff,document,workbook,self.issuer)?;
        Ok(if self.phase==3 {Some((self.index,self.edit.ok_or_else(changed)?))}else{None})
    }

    /// 📏 Quotes both original child projections and their source validation.
    pub fn children_projection_quote(&self)->Result<(RetirementDemand,u64),ValueError> {
        let edit=self.edit.filter(|_|self.phase==3).ok_or_else(changed)?;
        let mut demand=RetirementDemand::default();let mut work=1u64;
        if !matches!(edit,WorkbookPhysicalEdit::Insert(_)){let (part,units)=projection_quote::<XmlNode,XmlNode>()?;demand.copy_bytes=demand.copy_bytes.checked_add(part.copy_bytes).ok_or_else(changed)?;demand.depth=demand.depth.max(part.depth);work=work.checked_add(units).ok_or_else(changed)?;}
        if !matches!(edit,WorkbookPhysicalEdit::Remove(_)){let (part,units)=projection_quote::<XmlDiff,XmlNode>()?;demand.copy_bytes=demand.copy_bytes.checked_add(part.copy_bytes).ok_or_else(changed)?;demand.depth=demand.depth.max(part.depth);work=work.checked_add(units).ok_or_else(changed)?;}
        Ok((demand,work))
    }

    /// 🪢 Projects the exact previous and authored child from their original owners.
    pub fn project_children<'a,S:WorkbookPartStorage,D:WorkbookPhysicalDiff>(&self,snapshot:RetainedCloneRef<'_,S>,diff:RetainedCloneRef<'_,D>,document:RetainedCloneRef<'a,XmlDiff>,workbook:&WorkbookPart<'a,S::Part>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<(Option<RetainedCloneRef<'a,XmlNode>>,Option<RetainedCloneRef<'a,XmlNode>>,RetainedCloneProgress)>> {
        let start=effect.performed_work();let result=(||{
            let (demand,work)=self.children_projection_quote()?;
            if !funded(effect,demand,work)?||!effect.performed(1)?{return Ok(None)}
            let (_,edit)=self.ready_for(snapshot,diff,document,workbook,effect)?.ok_or_else(changed)?;
            let index=match edit{WorkbookPhysicalEdit::Insert(i)|WorkbookPhysicalEdit::Replace(i)|WorkbookPhysicalEdit::Remove(i)=>i};
            let mut receipt=RetainedCloneProgress::default();let mut previous=None;let mut authored=None;
            if !matches!(edit,WorkbookPhysicalEdit::Insert(_)){
                let (node,moved)=project_store_field(workbook.root(),index,effect,|root|{let XmlNode::Element{children,..}=root else{return Err(changed())};children.get(index).ok_or_else(changed)})?.ok_or_else(changed)?;
                previous=Some(node);receipt=receipt.saturating_add(moved);
            }
            if !matches!(edit,WorkbookPhysicalEdit::Remove(_)){
                let (node,moved)=project_store_field(document,index,effect,|doc|match single_workbook_child(doc){Some(WorkbookChildDiff::Insert{node,..}|WorkbookChildDiff::Replace{node,..})=>Ok(node),_=>Err(changed())})
                    .and_then(|value|value.ok_or_else(changed)).map_err(|error|{let progress=error.retained_progress().saturating_add(receipt);error.with_retained_progress(progress)})?;
                authored=Some(node);receipt=receipt.saturating_add(moved);
            }
            Ok(Some((previous,authored,receipt)))
        })();RetainedWorkOutcome{result,work:effect.performed_work()-start}
    }

    /// 📏 Quotes both original projections and the shared candidate binding.
    pub fn bind_demand(&self)->Result<(RetirementDemand,u64),ValueError> {
        let (mut demand,work)=self.children_projection_quote()?;
        demand.copy_bytes=demand.copy_bytes.checked_add(size_of::<super::authored_insertion::BoundWorksheetEdit<'_, '_>>()).ok_or_else(changed)?;
        Ok((demand,work.checked_add(1).ok_or_else(changed)?))
    }

    /// 🪢 Makes the shared worksheet candidate source from the proven workbook edit.
    pub fn bind<'a,S:WorkbookPartStorage,D:WorkbookPhysicalDiff>(&self,snapshot:RetainedCloneRef<'_,S>,diff:RetainedCloneRef<'_,D>,document:RetainedCloneRef<'a,XmlDiff>,workbook:&WorkbookPart<'a,S::Part>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<super::authored_insertion::BoundWorksheetEdit<'a,'a>>> {
        let start=effect.performed_work();let result=(||{
            let (demand,work)=self.bind_demand()?;
            if !funded(effect,demand,work)?||!effect.performed(1)?{return Ok(None)}
            let (part,edit)=self.ready_for(snapshot,diff,document,workbook,effect)?.ok_or_else(changed)?;
            let (previous,authored,mut progress)=self.project_children(snapshot,diff,document,workbook,effect).result?.ok_or_else(changed)?;
            let (index,kind,node)=match edit{
                WorkbookPhysicalEdit::Insert(index)=>(index,semio_framework_value_edit::IndexedEditKind::Added,authored.ok_or_else(changed)?),
                WorkbookPhysicalEdit::Replace(index)=>(index,semio_framework_value_edit::IndexedEditKind::Modified,authored.ok_or_else(changed)?),
                WorkbookPhysicalEdit::Remove(index)=>(index,semio_framework_value_edit::IndexedEditKind::Removed,previous.ok_or_else(changed)?),
            };
            progress.copied_bytes=demand.copy_bytes;
            Ok(Some(super::authored_insertion::BoundWorksheetEdit{parent:workbook.root(),node,kind,target:super::sparse_swap::WorksheetChildrenTarget::Root{part},index,issuer:self.issuer,progress}))
        })();RetainedWorkOutcome{result,work:effect.performed_work()-start}
    }

    /// 👁 Borrows the exact selected aliases only for an immutable child demand.
    pub fn with_quote_bound<S:WorkbookPartStorage,D:WorkbookPhysicalDiff,R>(&self,snapshot:RetainedCloneRef<'_,S>,diff:RetainedCloneRef<'_,D>,document:RetainedCloneRef<'_,XmlDiff>,workbook:&WorkbookPart<'_,S::Part>,quote:impl FnOnce(&super::authored_insertion::BoundWorksheetEdit<'_, '_>)->Result<R,ValueError>)->Result<R,ValueError> {
        if self.phase!=3||snapshot.reference_identity()!=self.snapshot||diff.reference_identity()!=self.diff||document.reference_identity()!=self.document||workbook.part().reference_identity()!=self.part||workbook.root().reference_identity()!=self.root||workbook.index()!=self.index{return Err(changed())}
        validate(snapshot,diff,document,workbook,self.issuer)?;
        let edit=self.edit.ok_or_else(changed)?;
        let (index,kind)=match edit{WorkbookPhysicalEdit::Insert(i)=>(i,semio_framework_value_edit::IndexedEditKind::Added),WorkbookPhysicalEdit::Replace(i)=>(i,semio_framework_value_edit::IndexedEditKind::Modified),WorkbookPhysicalEdit::Remove(i)=>(i,semio_framework_value_edit::IndexedEditKind::Removed)};
        let node=if matches!(edit,WorkbookPhysicalEdit::Remove(_)){
            workbook.root().try_project(index,|root|{let XmlNode::Element{children,..}=root else{return Err(changed())};children.get(index).ok_or_else(changed)})?
        }else{
            document.try_project(index,|doc|match single_workbook_child(doc){Some(WorkbookChildDiff::Insert{node,..}|WorkbookChildDiff::Replace{node,..})=>Ok(node),_=>Err(changed())})?
        };
        quote(&super::authored_insertion::BoundWorksheetEdit{parent:workbook.root(),node,kind,target:super::sparse_swap::WorksheetChildrenTarget::Root{part:self.index},index,issuer:self.issuer,progress:Default::default()})
    }

    /// 📏 Quotes source-free fixed-header retirement.
    pub fn close_demand()->RetirementDemand { RetirementDemand{copy_bytes:2*size_of::<Option<Self>>(),depth:1,..Default::default()} }

    /// 🧹 Releases cursor state under the same Work issuer.
    pub fn close(owner:&mut Option<Self>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        let start=effect.performed_work();let result=(||{
            let Some(current)=owner.as_ref() else{return Ok(Some(RetainedCloneProgress::default()))};
            if effect.work_source_turn().map(|turn|turn.issuer())!=Some(current.issuer){return Err(changed())}
            let demand=Self::close_demand();if !funded(effect,demand,1)?||!effect.performed(1)?{return Ok(None)}
            *owner=None;Ok(Some(progress(demand)))
        })();RetainedWorkOutcome{result,work:effect.performed_work()-start}
    }
}

fn validate<S:WorkbookPartStorage,D:WorkbookPhysicalDiff>(snapshot:RetainedCloneRef<'_,S>,diff:RetainedCloneRef<'_,D>,document:RetainedCloneRef<'_,XmlDiff>,workbook:&WorkbookPart<'_,S::Part>,issuer:OriginalSourceTurnIssuerIdentity)->Result<(),ValueError>{
    let (_,expected)=diff.get().single_workbook_document().ok_or_else(changed)?;
    let part=snapshot.get().xml_part_at(workbook.index()).ok_or_else(changed)?;
    let root=part.root_element().ok_or_else(changed)?;
    if !workbook.issued_by(issuer)||snapshot.source_identity()!=workbook.part().source_identity()||snapshot.source_identity()!=workbook.root().source_identity()||diff.source_identity()!=document.source_identity()||!std::ptr::eq(part,workbook.part().get())||!std::ptr::eq(root,workbook.root().get())||!std::ptr::eq(expected,document.get())||single_workbook_child(expected).is_none(){return Err(changed())}
    Ok(())
}
fn funded(effect:&RetainedAllocationEffect<'_>,demand:RetirementDemand,work:u64)->Result<bool,ValueError>{Ok(retained_clone_grant_admits(effect.grant(),demand)&&effect.remaining_work_units()?>=work)}
fn progress(demand:RetirementDemand)->RetainedCloneProgress{RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}}
fn changed()->ValueError{ValueError::invariant("workbook physical source or calculation edit changed")}
