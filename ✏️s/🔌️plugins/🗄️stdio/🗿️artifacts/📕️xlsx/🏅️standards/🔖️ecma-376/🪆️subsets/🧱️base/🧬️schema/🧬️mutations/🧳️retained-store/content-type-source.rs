//! 📇 Bounded Store-source selection for one OPC content-type edit.
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, ValueError, retained_clone::{OriginalSourceTurnIssuerIdentity, RetainedCloneRef, retained_clone_grant_admits}};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot;
use std::mem::size_of;

type Identity = (u64,usize,usize,usize);
/// 📋 Borrows the exact authored operation and key.
pub struct ContentTypeFields<'a> { pub is_override: bool, pub name: &'a String, pub value: Option<&'a String>, pub index: Option<usize> }
/// 🔤 Identifies the authored string needed by a retained content-type decision.
#[derive(Clone, Copy)]
pub enum ContentTypeAuthoredText { Name, Value }
impl ContentTypeAuthoredText {
    fn select<'a>(self, fields: ContentTypeFields<'a>) -> Option<&'a String> {
        match self { Self::Name => Some(fields.name), Self::Value => fields.value }
    }
    fn discriminator(self) -> usize {
        match self { Self::Name => 0, Self::Value => 1 }
    }
}
/// 🪢 Selects only a supported authored content-type mutation.
pub trait ContentTypeMutationSource { fn content_type_fields(&self) -> Option<ContentTypeFields<'_>>; }
/// 🎯 Identifies the cold operation's exact row and insertion position.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ContentTypeSelection { Insert(usize), Update(usize), Same(usize), Remove(usize), Absent, CaseConflict }
/// 🚦 Reports a bounded scan or its complete selection.
pub enum ContentTypeSelectionStep { Progress(RetainedCloneProgress), NeedWork(usize), Ready(RetainedCloneProgress,ContentTypeSelection) }
#[derive(Clone,Copy,PartialEq,Eq)] enum Phase { Name, Value, Ready }
/// 🪢 Owns the exact original Store sources and paid scan cursor.
pub struct StoreContentTypeSelection {
    mutation:Identity, snapshot:Identity, issuer:OriginalSourceTurnIssuerIdentity,
    authored_value:bool, row:usize, offset:usize, exact:bool, folded:bool, matched:Option<usize>, same:bool, conflict:bool, phase:Phase,
}
impl StoreContentTypeSelection {
    /// 📏 Quotes fixed owner admission and return.
    pub fn custody_demand()->RetirementDemand { fixed(size_of::<Option<Self>>()) }
    /// 📥 Binds the exact Store snapshot, mutation and Source issuer.
    pub fn receive<M:ContentTypeMutationSource>(mutation:RetainedCloneRef<'_,M>,snapshot:RetainedCloneRef<'_,XlsxSnapshot>,output:&mut Option<Self>,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>{
        if output.is_some(){return Err(fault());} let q=Self::custody_demand();if !granted(effect,q,1)?||!effect.performed(1)?{return Ok(pending());}let mark=progress(q);
        let fields=mutation.get().content_type_fields().ok_or_else(||fault().with_retained_progress(mark))?;
        let issuer=effect.work_source_turn().map(|t|t.issuer()).ok_or_else(||fault().with_retained_progress(mark))?;
        *output=Some(Self{mutation:mutation.reference_identity(),snapshot:snapshot.reference_identity(),issuer,authored_value:fields.value.is_some(),row:0,offset:0,exact:true,folded:true,matched:None,same:false,conflict:false,phase:Phase::Name});Ok(RetainedCloneStep::Complete(mark))
    }
    /// 📏 Quotes fixed cursor state and at most 128 byte/row steps.
    pub fn next_demand(&self,maximum:usize)->Result<(RetirementDemand,u64),ValueError>{if self.phase==Phase::Ready{return Ok((RetirementDemand::default(),0));}Ok((fixed(size_of::<Self>()),u64::try_from(maximum.min(128)).map_err(|_|fault())?.checked_add(1).ok_or_else(fault)?))}
    /// ⏭ Scans original row names and prior content without cloning any strings.
    pub fn advance<M:ContentTypeMutationSource>(&mut self,mutation:RetainedCloneRef<'_,M>,snapshot:RetainedCloneRef<'_,XlsxSnapshot>,maximum:usize,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<ContentTypeSelectionStep>{
        let before=effect.performed_work();let result=(||{
            self.check(mutation,snapshot,effect)?;let fields=mutation.get().content_type_fields().ok_or_else(fault)?;
            if self.phase==Phase::Ready{return Ok(ContentTypeSelectionStep::Ready(Default::default(),self.selection(&fields,snapshot)));}
            if maximum==0{return Ok(ContentTypeSelectionStep::NeedWork(1));}let(q,w)=self.next_demand(maximum)?;if !granted(effect,q,w)?||!effect.performed(w)?{return Ok(ContentTypeSelectionStep::Progress(Default::default()));}let mark=progress(q);
            let list=if fields.is_override{&snapshot.get().opc.content_types.overrides}else{&snapshot.get().opc.content_types.defaults};
            for _ in 0..maximum.min(128){
                let Some((key,value))=list.get(self.row) else {self.phase=Phase::Ready;break;};
                match self.phase {
                    Phase::Name=>{
                        let left=key.as_bytes();let right=fields.name.as_bytes();
                        if self.offset<left.len().min(right.len()){let a=left[self.offset];let b=right[self.offset];self.exact &= a==b;self.folded &= a.eq_ignore_ascii_case(&b);self.offset+=1;}
                        else {self.exact &= left.len()==right.len();self.folded &= left.len()==right.len();
                            if self.exact&&self.matched.is_none(){self.matched=Some(self.row);if fields.value.is_some(){self.phase=Phase::Value;self.offset=0;self.same=true;continue;}}
                            if !fields.is_override&&fields.value.is_some()&&!self.exact&&self.folded{self.conflict=true;}
                            self.next_row();}
                    }
                    Phase::Value=>{let left=value.as_bytes();let right=fields.value.ok_or_else(fault)?.as_bytes();if self.offset<left.len().min(right.len()){self.same &= left[self.offset]==right[self.offset];self.offset+=1;}else{self.same &= left.len()==right.len();self.next_row();}}
                    Phase::Ready=>break,
                }
            }
            Ok(if self.phase==Phase::Ready{ContentTypeSelectionStep::Ready(mark,self.selection(&fields,snapshot))}else{ContentTypeSelectionStep::Progress(mark)})
        })();RetainedWorkOutcome{result,work:effect.performed_work()-before}
    }
    /// 🔒 Reads the result only against the exact original mutation and snapshot.
    pub fn selected<M:ContentTypeMutationSource>(&self,mutation:RetainedCloneRef<'_,M>,snapshot:RetainedCloneRef<'_,XlsxSnapshot>)->Option<ContentTypeSelection>{if self.phase!=Phase::Ready||self.mutation!=mutation.reference_identity()||self.snapshot!=snapshot.reference_identity(){return None;}Some(self.selection(&mutation.get().content_type_fields()?,snapshot))}
    /// 📏 Quotes reissuing one original name or new value from the mutation.
    pub fn authored_text_quote<M>() -> Result<(RetirementDemand, u64), ValueError> {
        Ok((RetainedCloneRef::<M>::projection_demand::<String>(), RetainedCloneRef::<M>::projection_work_demand(1)?))
    }

    /// 📤 Projects the exact authored name or value after selecting the package row.
    pub fn authored_text<'a, M: ContentTypeMutationSource>(
        &self, mutation: RetainedCloneRef<'a, M>, snapshot: RetainedCloneRef<'_, XlsxSnapshot>,
        role: ContentTypeAuthoredText, effect: &mut RetainedAllocationEffect<'_>,
    ) -> RetainedWorkOutcome<Option<(RetainedCloneRef<'a, String>, RetainedCloneProgress)>> {
        let before = effect.performed_work();
        let result = (|| {
            self.check(mutation, snapshot, effect)?;
            if self.phase != Phase::Ready || self.conflict { return Err(fault()); }
            if matches!(role, ContentTypeAuthoredText::Value) && !self.authored_value { return Ok(None); }
            let (demand, work) = Self::authored_text_quote::<M>()?;
            if !granted(effect, demand, work)? || !effect.performed(work)? { return Ok(None); }
            let turn = mutation.project_paid(role.discriminator(), 1, work, effect.grant(), |source| RetainedWorkOutcome {
                result: source.content_type_fields().and_then(|fields| role.select(fields)).ok_or_else(fault),
                work: 1,
            });
            if turn.work != u128::from(work) { return Err(turn.result.err().unwrap_or_else(fault)); }
            turn.result
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }

    /// 📏 Quotes reissuing the exact previous content-type value.
    pub fn previous_value_quote()->Result<(RetirementDemand,u64),ValueError>{Ok((RetainedCloneRef::<XlsxSnapshot>::projection_demand::<String>(),RetainedCloneRef::<XlsxSnapshot>::projection_work_demand(3)?))}
    /// 📤 Projects the original row value for an accepted existing key, without copying it.
    pub fn previous_value<'a,M:ContentTypeMutationSource>(&self,mutation:RetainedCloneRef<'_,M>,snapshot:RetainedCloneRef<'a,XlsxSnapshot>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<(RetainedCloneRef<'a,String>,RetainedCloneProgress)>>{
        let before=effect.performed_work();let result=(||{self.check(mutation,snapshot,effect)?;if self.phase!=Phase::Ready{return Err(fault());}let Some(index)=self.matched else{return Ok(None);};let fields=mutation.get().content_type_fields().ok_or_else(fault)?;if self.conflict && fields.value.is_some(){return Err(fault());}let(q,w)=Self::previous_value_quote()?;if !granted(effect,q,w)?||!effect.performed(w)?{return Ok(None);}
            let turn=snapshot.project_paid(index,3,w,effect.grant(),|source|{let rows=if fields.is_override{&source.opc.content_types.overrides}else{&source.opc.content_types.defaults};RetainedWorkOutcome{result:rows.get(index).map(|row|&row.1).ok_or_else(fault),work:3}});
            if turn.work!=u128::from(w){return Err(turn.result.err().unwrap_or_else(fault));}turn.result
        })();RetainedWorkOutcome{result,work:effect.performed_work()-before}
    }
    /// ♻ Returns the cursor under its original Store issuer.
    pub fn retire(output:&mut Option<Self>,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>{let Some(owner)=output.as_ref()else{return Ok(RetainedCloneStep::Complete(Default::default()));};let q=Self::custody_demand();if !granted(effect,q,1)?||!effect.performed(1)?{return Ok(pending());}let mark=progress(q);if effect.work_source_turn().map(|t|t.issuer())!=Some(owner.issuer){return Err(fault().with_retained_progress(mark));}*output=None;Ok(RetainedCloneStep::Complete(mark))}
    fn next_row(&mut self){self.row+=1;self.offset=0;self.exact=true;self.folded=true;self.phase=Phase::Name;}
    fn check<M>(&self,mutation:RetainedCloneRef<'_,M>,snapshot:RetainedCloneRef<'_,XlsxSnapshot>,effect:&RetainedAllocationEffect<'_>)->Result<(),ValueError>{if self.mutation!=mutation.reference_identity()||self.snapshot!=snapshot.reference_identity()||effect.work_source_turn().map(|t|t.issuer())!=Some(self.issuer){return Err(fault());}Ok(())}
    fn selection(&self,fields:&ContentTypeFields<'_>,snapshot:RetainedCloneRef<'_,XlsxSnapshot>)->ContentTypeSelection{if fields.value.is_some()&&self.conflict{return ContentTypeSelection::CaseConflict;}match (fields.value,self.matched){(Some(_),Some(i))=>if self.same{ContentTypeSelection::Same(i)}else{ContentTypeSelection::Update(i)},(None,Some(i))=>ContentTypeSelection::Remove(i),(None,None)=>ContentTypeSelection::Absent,(Some(_),None)=>{let n=if fields.is_override{snapshot.get().opc.content_types.overrides.len()}else{snapshot.get().opc.content_types.defaults.len()};ContentTypeSelection::Insert(fields.index.unwrap_or(n).min(n))}}}
}
fn granted(effect:&RetainedAllocationEffect<'_>,q:RetirementDemand,w:u64)->Result<bool,ValueError>{Ok(retained_clone_grant_admits(effect.grant(),q)&&effect.remaining_work_units()?>=w)}
fn fixed(copy_bytes:usize)->RetirementDemand{RetirementDemand{copy_bytes,depth:1,..Default::default()}}
fn progress(q:RetirementDemand)->RetainedCloneProgress{RetainedCloneProgress{copied_items:1,copied_bytes:q.copy_bytes,..Default::default()}}
fn pending()->RetainedCloneStep{RetainedCloneStep::Progress(Default::default())}
fn fault()->ValueError{ValueError::invariant("content type selection changed its original Store source")}
