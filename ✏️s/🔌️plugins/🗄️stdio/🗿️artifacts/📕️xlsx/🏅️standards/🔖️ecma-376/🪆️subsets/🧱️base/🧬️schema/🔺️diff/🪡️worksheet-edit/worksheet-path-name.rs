//! 🪜 Bounded SpreadsheetML name and namespace proof for the complete selected worksheet edit path.
use super::authored_insertion::{WorksheetEditShape,WorksheetPartBinding,WorksheetPartStorage,WorksheetPatchStorage,compound_anchor::BoundCompoundWorksheetCell};
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,RetainedWorkOutcome,RetirementDemand,ValueError,retained_clone::{OriginalSourceTurnIssuerIdentity,RetainedCloneRef,retained_clone_grant_admits}};
use semio_s_artifact_stdio_xlsx_base_vocabulary::{WorksheetNamespaceCursor,WorksheetQualifiedNameCursor,SML_NS,SML_NS_STRICT,revision::{WorksheetChildInsertion,WorksheetChildRemoval}};
use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;
use semio_framework_value_edit::IndexedEditKind;
use super::sparse_swap::WorksheetChildrenTarget;
use std::mem::size_of;

#[derive(Clone,Copy,PartialEq,Eq)]
struct PathSite{sheet_data:usize,row:Option<usize>,child:usize}
fn path<'a>(root:&'a XmlNode,site:PathSite,edited:&'a XmlNode)->Result<([Option<&'a XmlNode>;4],usize),ValueError>{
    let XmlNode::Element{children,..}=root else{return Err(fault())};
    let sheet=children.get(site.sheet_data).ok_or_else(fault)?;
    let Some(row)=site.row else{return Ok(([Some(root),Some(sheet),Some(edited),None],3))};
    let XmlNode::Element{children,..}=sheet else{return Err(fault())};
    Ok(([Some(root),Some(sheet),Some(children.get(row).ok_or_else(fault)?),Some(edited)],4))
}

fn project_node<'a,S:WorksheetPartStorage,D:WorksheetPatchStorage>(
    shape:WorksheetEditShape,successor:bool,binding:&WorksheetPartBinding,snapshot:RetainedCloneRef<'a,S>,diff:RetainedCloneRef<'a,D>,effect:&mut RetainedAllocationEffect<'_>,
)->Result<Option<(RetainedCloneRef<'a,XmlNode>,PathSite,RetainedCloneProgress)>,ValueError>{
    if shape.successor_anchor {
        return binding.project_compound_anchor(snapshot,diff,effect).result.map(|value|value.map(|(bound,progress)|{
            let (node,child)=if successor {(bound.successor,bound.successor_index)}else{
                let node=match bound.structural{BoundCompoundWorksheetCell::Insert(node)|BoundCompoundWorksheetCell::Remove(node)=>node};
                (node,bound.structural_index)
            };
            (node,PathSite{sheet_data:bound.sheet_data_index,row:Some(bound.row_index),child},progress)
        }));
    }
    if shape.kind==IndexedEditKind::Modified {
        return binding.project_cell_replacement(snapshot,diff,effect).result.map(|value|value.map(|bound|{
            let WorksheetChildrenTarget::Row{sheet_data,row,..}=bound.edit.target else{unreachable!("proved cell replacement row")};
            let node=if successor{bound.original}else{bound.edit.node};
            (node,PathSite{sheet_data,row:Some(row),child:bound.edit.index},bound.edit.progress)
        }));
    }
    match shape.kind{
        IndexedEditKind::Added=>binding.project_insertion(snapshot,diff,effect).result.map(|value|value.map(|(node,site,progress)|{
            let site=match site{
                WorksheetChildInsertion::Row{sheet_data,row}=>PathSite{sheet_data,row:None,child:row},
                WorksheetChildInsertion::Cell{sheet_data,row,cell}=>PathSite{sheet_data,row:Some(row),child:cell},
            };
            (node,site,progress)
        })),
        IndexedEditKind::Removed=>binding.project_removal(snapshot,diff,effect).result.map(|value|value.map(|(node,site,progress)|{
            let site=match site{
                WorksheetChildRemoval::Row{sheet_data,row}=>PathSite{sheet_data,row:None,child:row},
                WorksheetChildRemoval::Cell{sheet_data,row,cell}=>PathSite{sheet_data,row:Some(row),child:cell},
            };
            (node,site,progress)
        })),
        IndexedEditKind::Modified=>Err(fault()),
    }
}

fn fault()->ValueError{ValueError::invariant("worksheet edit path name or namespace changed")}
/// 🪜 Keeps bounded name and namespace cursors for the exact original path and authored node.
#[derive(Default)]
pub struct WorksheetPathNameProof{snapshot:(u64,usize,usize,usize),diff:(u64,usize,usize,usize),issuer:Option<OriginalSourceTurnIssuerIdentity>,site:Option<PathSite>,shape:Option<WorksheetEditShape>,successor:bool,part:usize,level:u8,dialect:u8,name:WorksheetQualifiedNameCursor,namespace:WorksheetNamespaceCursor,phase:u8}
impl WorksheetPathNameProof{
    /// 📏 Quotes the binding projections and resident path proof.
    pub fn birth_demand<S,D>()->RetirementDemand{
        let mut demand=WorksheetPartBinding::insertion_demand::<S,D>();
        let removal=WorksheetPartBinding::removal_demand::<S,D>();
        let compound=WorksheetPartBinding::compound_anchor_demand();
        let replacement=WorksheetPartBinding::cell_replacement_demand();
        demand.copy_bytes=demand.copy_bytes.max(removal.copy_bytes).max(compound.copy_bytes).max(replacement.copy_bytes)
            .saturating_add(size_of::<Option<Self>>())
            .saturating_add(WorksheetPartBinding::edit_shape_demand().copy_bytes);
        demand.depth=demand.depth.max(removal.depth).max(compound.depth).max(replacement.depth);
        demand
    }
    /// ⛽ Quotes the binding projections and proof transfer.
    pub fn birth_work<S,D>()->Result<u64,ValueError>{
        WorksheetPartBinding::insertion_work::<S,D>()?.max(WorksheetPartBinding::removal_work::<S,D>()?)
            .max(WorksheetPartBinding::compound_anchor_work::<S,D>()?)
            .max(WorksheetPartBinding::cell_replacement_work::<S,D>()?)
            .checked_add(1+WorksheetPartBinding::edit_shape_work()).ok_or_else(fault)
    }
    /// 🎟️ Binds the actual child edit site after the root and unique part were proved.
    pub fn receive<S:WorksheetPartStorage,D:WorksheetPatchStorage>(binding:&WorksheetPartBinding,snapshot:RetainedCloneRef<'_,S>,diff:RetainedCloneRef<'_,D>,output:&mut Option<Self>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{
        let before=effect.performed_work();let result=(||{if output.is_some(){return Err(fault())}let demand=Self::birth_demand::<S,D>();if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<Self::birth_work::<S,D>()?{return Ok(None)}let Some((shape,classified))=binding.project_edit_shape(snapshot,diff,effect).result? else{return Ok(None)};
        let Some((_,site,projected))=project_node(shape,false,binding,snapshot,diff,effect).map_err(|error|{let progress=classified.saturating_add(error.retained_progress());error.with_retained_progress(progress)})? else{return Err(fault().with_retained_progress(classified))};
        let mut progress=classified.checked_add(projected)?;if !effect.performed(1).map_err(|e|e.with_retained_progress(progress))?{return Err(fault().with_retained_progress(progress))}let issuer=effect.work_source_turn().ok_or_else(||fault().with_retained_progress(progress))?.issuer();let part=binding.part_index().ok_or_else(||fault().with_retained_progress(progress))?;*output=Some(Self{snapshot:snapshot.reference_identity(),diff:diff.reference_identity(),issuer:Some(issuer),site:Some(site),shape:Some(shape),part,..Default::default()});progress.copied_items=progress.copied_items.checked_add(1).ok_or_else(||fault().with_retained_progress(progress))?;progress.copied_bytes=progress.copied_bytes.checked_add(size_of::<Option<Self>>()).ok_or_else(||fault().with_retained_progress(progress))?;Ok(Some(progress))})();RetainedWorkOutcome{result,work:effect.performed_work()-before}
    }
    /// 📏 Quotes the original child projection and one cursor transition.
    pub fn demand<S,D>(&self)->RetirementDemand{
        if self.phase==2{return RetirementDemand::default();}
        let mut demand=match self.shape {
            Some(shape) if shape.successor_anchor=>WorksheetPartBinding::compound_anchor_demand(),
            Some(shape) if shape.kind==IndexedEditKind::Modified=>WorksheetPartBinding::cell_replacement_demand(),
            Some(shape) if shape.kind==IndexedEditKind::Removed=>WorksheetPartBinding::removal_demand::<S,D>(),
            _=>WorksheetPartBinding::insertion_demand::<S,D>(),
        };
        demand.copy_bytes=demand.copy_bytes.saturating_add(size_of::<Self>());
        demand
    }
    /// ⛽ Quotes one bounded re-projection and name or namespace scan.
    pub fn work<S,D>(&self)->Result<u64,ValueError>{
        let work=match self.shape{
            _ if self.phase==2=>return Ok(0),
            Some(shape) if shape.successor_anchor=>WorksheetPartBinding::compound_anchor_work::<S,D>()?,
            Some(shape) if shape.kind==IndexedEditKind::Added=>WorksheetPartBinding::insertion_work::<S,D>()?,
            Some(shape) if shape.kind==IndexedEditKind::Modified=>WorksheetPartBinding::cell_replacement_work::<S,D>()?,
            Some(shape) if shape.kind==IndexedEditKind::Removed=>WorksheetPartBinding::removal_work::<S,D>()?,
            _=>return Err(fault()),
        };
        work.checked_add(1).ok_or_else(fault)
    }
    /// ⏭️ Checks one byte or declaration over the fixed original ancestor path.
    pub fn advance<S:WorksheetPartStorage,D:WorksheetPatchStorage>(&mut self,binding:&WorksheetPartBinding,snapshot:RetainedCloneRef<'_,S>,diff:RetainedCloneRef<'_,D>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{
        let before=effect.performed_work();let result=(||{if self.phase==2{return Ok(None)}let demand=self.demand::<S,D>();if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<self.work::<S,D>()?{return Ok(None)}if self.snapshot!=snapshot.reference_identity()||self.diff!=diff.reference_identity()||effect.work_source_turn().ok_or_else(fault)?.issuer()!=self.issuer.ok_or_else(fault)?||binding.part_index()!=Some(self.part){return Err(fault())}let shape=self.shape.ok_or_else(fault)?;let Some((edited,site,mut progress))=project_node(shape,self.successor,binding,snapshot,diff,effect)? else{return Ok(None)};let checked=(||{let original=self.site.ok_or_else(fault)?;if original.sheet_data!=site.sheet_data||original.row!=site.row||(!self.successor&&original.child!=site.child){return Err(fault())}if !effect.performed(1)?{return Err(fault())}let root=snapshot.get().worksheet_root(self.part).ok_or_else(fault)?;let(nodes,count)=path(root,site,edited.get())?;let level=usize::from(self.level);let node=nodes.get(level).copied().flatten().ok_or_else(fault)?;let XmlNode::Element{name,..}=node else{return Err(fault())};let expected=match(level,count){(0,_)=>"worksheet",(1,_)=>"sheetData",(2,_)=>"row",(3,4)=>"c",_=>return Err(fault())};if self.phase==0{let(_,done)=self.name.advance(name,1);if done{let(prefix,local)=self.name.parts(name).ok_or_else(fault)?;if local!=expected||(!self.name.is_unprefixed()&&prefix.is_empty()){return Err(fault())}self.phase=1}}else{let(prefix,_)=self.name.parts(name).ok_or_else(fault)?;let(_,done)=self.namespace.advance_in(level+1,|i|nodes.get(i).copied().flatten(),prefix,1);if done{let uri=self.namespace.namespace_in(|i|nodes.get(i).copied().flatten()).ok_or_else(fault)?;let dialect=if uri==SML_NS{1}else if uri==SML_NS_STRICT{2}else{return Err(fault())};if level>0&&self.dialect!=dialect{return Err(fault())}self.dialect=dialect;self.level+=1;if usize::from(self.level)==count&&(!(shape.successor_anchor||shape.kind==IndexedEditKind::Modified)||self.successor){self.phase=2}else{if usize::from(self.level)==count{self.level=3;self.successor=true;}self.name=Default::default();self.namespace=Default::default();self.phase=0}}}Ok(())})();checked.map_err(|e:ValueError|e.with_retained_progress(progress))?;progress.copied_items=progress.copied_items.checked_add(1).ok_or_else(||fault().with_retained_progress(progress))?;progress.copied_bytes=progress.copied_bytes.checked_add(size_of::<Self>()).ok_or_else(||fault().with_retained_progress(progress))?;Ok(Some(progress))})();RetainedWorkOutcome{result,work:effect.performed_work()-before}
    }
    /// ✅ Reports proof of every selected original ancestor and edited element.
    pub fn is_proved(&self)->bool{self.phase==2}
    pub fn proved_shape(&self)->Option<WorksheetEditShape>{self.shape.filter(|_|self.is_proved())}
    /// ♻️ Returns the metadata proof under its original issuer.
    pub fn retire(output:&mut Option<Self>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{
        let before=effect.performed_work();let result=(||{let Some(proof)=output.as_ref() else{return Ok(None)};let demand=RetirementDemand{copy_bytes:size_of::<Option<Self>>(),depth:1,..Default::default()};if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<1{return Ok(None)}if !effect.performed(1)?{return Ok(None)}if effect.work_source_turn().ok_or_else(fault)?.issuer()!=proof.issuer.ok_or_else(fault)?{return Err(fault())}*output=None;Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))})();RetainedWorkOutcome{result,work:effect.performed_work()-before}
    }
}
