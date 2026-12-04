//! 🪡 Reversible bounded physical edits of one staged OPC content-type row.
use super::{OpcContentTypeEdit,OpcContentTypeList,OpcContentTypes,content_type_post::OpcContentTypePostCheck,content_type_projection::AuthoredContentTypeText,content_type_row::OpcStagedContentTypeRow,retained_content_type::{OpcContentTypeIndexEdit,OpcContentTypePreflight,OpcContentTypePreflightSource}};
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,RetainedCloneStep,RetirementDemand,ValueError,retained_clone::{OriginalSourceTurnIssuerIdentity,RetainedCloneRef,retained_clone_grant_admits}};
use std::mem::{ManuallyDrop,size_of};

type Row=(String,String);type RowIdentity=(usize,usize,usize,usize);
/// 🪡 Holds the authored tuple and any exact displaced row until its tracked Post settles.
pub struct OpcContentTypePhysicalEdit{list:OpcContentTypeList,edit:OpcContentTypeIndexEdit,issuer:OriginalSourceTurnIssuerIdentity,backing:usize,len:usize,current:usize,authored:RowIdentity,staged:ManuallyDrop<Option<Row>>,displaced:ManuallyDrop<Option<Row>>,applied:bool,reversing:bool}
impl OpcContentTypePhysicalEdit{
    /// 📏 Quotes movement of the funded authored row into its physical edit owner.
    pub fn birth_demand()->RetirementDemand{fixed(2*size_of::<Option<Self>>()+2*size_of::<Option<OpcStagedContentTypeRow>>())}
    /// 📥 Binds the exact verified original Post and issued staged row; insertion needs spare row capacity.
    pub fn begin<D:OpcContentTypePreflightSource>(check:&OpcContentTypePostCheck,proof:&OpcContentTypePreflight,diff:RetainedCloneRef<'_,D>,base:RetainedCloneRef<'_,D::Base>,source:&AuthoredContentTypeText<'_>,post:&OpcContentTypes,staged:&mut Option<OpcStagedContentTypeRow>,output:&mut Option<Self>,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>{
        if output.is_some(){return Err(fault())}let(list,edit)=check.check_candidate(proof,diff,base,post,effect)?;if source.list!=list||source.edit!=edit||!staged.as_ref().is_some_and(|row|row.matches(source,effect)){return Err(fault())}let(_,actual)=diff.get().content_type_diff().and_then(|d|d.single_content_type_edit()).ok_or_else(fault)?;let equal=match(actual,edit){(OpcContentTypeEdit::Insert(row),OpcContentTypeIndexEdit::Insert(_))=>std::ptr::eq(&row.row.name,source.name.get())&&std::ptr::eq(&row.row.content_type,source.value.get()),(OpcContentTypeEdit::Modify(row),OpcContentTypeIndexEdit::Modify(_))=>std::ptr::eq(&row.id,source.name.get())&&row.patch.content_type.as_ref().is_some_and(|v|std::ptr::eq(v,source.value.get())),_=>false};if !equal{return Err(fault())}let rows=entries(post,list);let index=match edit{OpcContentTypeIndexEdit::Insert(index) if index<=rows.len()&&rows.len()<rows.capacity()=>index,OpcContentTypeIndexEdit::Modify(index) if index<rows.len()=>index,_=>return Err(fault())};let d=Self::birth_demand();if !funded(effect,d,1)?||!effect.performed(1)?{return Ok(pending())}let receipt=progress(d);let issuer=effect.work_source_turn().map(|t|t.issuer()).ok_or_else(||fault().with_retained_progress(receipt))?;let mut staged=staged.take().expect("checked staged content type row");let row=staged.take_prepaid();let authored=identity(&row);*output=Some(Self{list,edit,issuer,backing:rows.as_ptr() as usize,len:rows.len(),current:index,authored,staged:ManuallyDrop::new(Some(row)),displaced:ManuallyDrop::new(None),applied:false,reversing:false});Ok(RetainedCloneStep::Complete(receipt))
    }
    /// 📏 Reports whether a verified insertion needs additional private row capacity.
    pub fn insertion_needs_capacity(post:&OpcContentTypes,list:OpcContentTypeList)->bool{let rows=entries(post,list);rows.len()==rows.capacity()}
    /// 📬 Reports the next physical write whose receipt must be tracked by the caller.
    pub fn final_step(&self)->bool{if self.reversing||self.applied{return false}match self.edit{OpcContentTypeIndexEdit::Modify(_)=>true,OpcContentTypeIndexEdit::Insert(index)=>if self.staged.is_some(){index==self.len}else{self.current==index+1},_=>false}}
    /// ✅ Reports that the exact authored edit occupies its final position.
    pub fn complete(&self)->bool{self.applied&&!self.reversing}
    /// ↩️ Reports restoration of the original candidate after a refused Post.
    pub fn restored(&self)->bool{self.reversing&&!self.applied&&self.staged.is_some()&&self.displaced.is_none()}
    /// 📏 Quotes one adjacent swap, insertion/removal or tuple exchange.
    pub fn quote(&self)->(RetirementDemand,u64){(fixed(3*size_of::<Row>()+size_of::<usize>()+2*size_of::<bool>()),2)}
    pub(crate) fn check(&self,post:&OpcContentTypes,effect:&RetainedAllocationEffect<'_>)->Result<(),ValueError>{let rows=entries(post,self.list);let len=if matches!(self.edit,OpcContentTypeIndexEdit::Insert(_))&&self.staged.is_none(){self.len+1}else{self.len};if effect.work_source_turn().map(|t|t.issuer())!=Some(self.issuer)||rows.as_ptr() as usize!=self.backing||rows.len()!=len{return Err(fault())}if self.staged.is_none()&&rows.get(self.current).map(identity)!=Some(self.authored){return Err(fault())}Ok(())}
    /// ⏭ Executes one paid forward physical write or compensating write after refusal.
    pub fn advance(&mut self,post:&mut OpcContentTypes,reverse:bool,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>{if !reverse&&(self.reversing||self.applied)||reverse&&self.reversing&&!self.applied&&self.staged.is_some(){return Err(fault())}self.check(post,effect)?;let(d,w)=self.quote();if !funded(effect,d,w)?||!effect.performed(w)?{return Ok(pending())}if reverse&&!self.applied&&self.staged.is_some(){self.reversing=true;return Ok(RetainedCloneStep::Complete(progress(d)))}let rows=entries_mut(post,self.list);if reverse{self.reversing=true}match self.edit{
        OpcContentTypeIndexEdit::Modify(index)=>if reverse{let old=self.displaced.take().ok_or_else(fault)?;let staged=std::mem::replace(&mut rows[index],old);*self.staged=Some(staged);self.applied=false}else{let staged=self.staged.take().ok_or_else(fault)?;*self.displaced=Some(std::mem::replace(&mut rows[index],staged));self.current=index;self.applied=true},
        OpcContentTypeIndexEdit::Insert(index)=>if reverse{if self.current<self.len{rows.swap(self.current,self.current+1);self.current+=1}else{*self.staged=rows.pop();self.applied=false}}else if self.staged.is_some(){let row=self.staged.take().ok_or_else(fault)?;rows.push(row);self.current=self.len;if self.current==index{self.applied=true}}else{rows.swap(self.current,self.current-1);self.current-=1;if self.current==index{self.applied=true}},
        _=>return Err(fault()),}
        Ok(if self.complete()||self.restored(){RetainedCloneStep::Complete(progress(d))}else{RetainedCloneStep::Progress(progress(d))})
    }
    /// 📏 Quotes source-free disposal of one staged or displaced row.
    pub fn release_demand(&self)->Result<(RetirementDemand,u64),ValueError>{
        let Some(row)=self.staged.as_ref().or(self.displaced.as_ref()) else{return Ok((RetirementDemand::default(),0))};
        let release_bytes=row.0.capacity().checked_add(row.1.capacity()).ok_or_else(fault)?;
        Ok((RetirementDemand{release_bytes,..fixed(size_of::<Option<Row>>()+2*size_of::<Row>())},1))
    }
    /// ♻ Retires an owned row without borrowing the independently retired private Post.
    pub fn release(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>{
        if effect.work_source_turn().map(|t|t.issuer())!=Some(self.issuer){return Err(fault())}
        let(d,w)=self.release_demand()?;if w==0{return Ok(RetainedCloneStep::Complete(Default::default()))}
        if !funded(effect,d,w)?||!effect.performed(w)?{return Ok(pending())}
        if self.staged.is_some(){drop(self.staged.take())}else{drop(self.displaced.take())}
        let mark=RetainedCloneProgress{released_bytes:d.release_bytes,..progress(d)};
        Ok(if self.staged.is_none()&&self.displaced.is_none(){RetainedCloneStep::Complete(mark)}else{RetainedCloneStep::Progress(mark)})
    }
    /// 📏 Quotes final owner and displaced tuple handback after accepted or reverted Post.
    pub fn finish_demand()->RetirementDemand{fixed(2*size_of::<Option<Self>>()+2*size_of::<Option<Row>>())}
    /// 📤 Returns the exact displaced row, or the restored staged row after refusal, for paid retirement.
    pub fn finish(owner:&mut Option<Self>,post:&OpcContentTypes,accepted:bool,output:&mut Option<Row>,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>{let held=owner.as_ref().ok_or_else(fault)?;held.check(post,effect)?;if output.is_some()||accepted&&!held.complete()||!accepted&&!held.restored(){return Err(fault())}let d=Self::finish_demand();if !funded(effect,d,1)?||!effect.performed(1)?{return Ok(pending())}let mut held=owner.take().expect("checked content type physical edit");*output=if accepted{held.displaced.take()}else{held.staged.take()};Ok(RetainedCloneStep::Complete(progress(d)))}
}
impl Drop for OpcContentTypePhysicalEdit{fn drop(&mut self){assert!(std::thread::panicking()||self.staged.is_none()&&self.displaced.is_none(),"content type physical edit requires paid return");if self.staged.is_none()&&self.displaced.is_none(){unsafe{ManuallyDrop::drop(&mut self.staged);ManuallyDrop::drop(&mut self.displaced)}}}}
fn identity(row:&Row)->RowIdentity{(row.0.as_ptr() as usize,row.0.len(),row.1.as_ptr() as usize,row.1.len())}
fn entries(post:&OpcContentTypes,list:OpcContentTypeList)->&Vec<Row>{match list{OpcContentTypeList::Defaults=>&post.defaults,OpcContentTypeList::Overrides=>&post.overrides}}
fn entries_mut(post:&mut OpcContentTypes,list:OpcContentTypeList)->&mut Vec<Row>{match list{OpcContentTypeList::Defaults=>&mut post.defaults,OpcContentTypeList::Overrides=>&mut post.overrides}}
fn fixed(copy_bytes:usize)->RetirementDemand{RetirementDemand{copy_bytes,depth:1,..Default::default()}}fn funded(effect:&RetainedAllocationEffect<'_>,d:RetirementDemand,w:u64)->Result<bool,ValueError>{Ok(retained_clone_grant_admits(effect.grant(),d)&&effect.remaining_work_units()?>=w)}fn progress(d:RetirementDemand)->RetainedCloneProgress{RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}}fn pending()->RetainedCloneStep{RetainedCloneStep::Progress(Default::default())}fn fault()->ValueError{ValueError::invariant("content type physical edit changed its original Post")}
