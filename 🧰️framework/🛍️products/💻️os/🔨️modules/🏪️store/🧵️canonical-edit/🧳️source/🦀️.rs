//! 🧳️ Canonical Store preparation drives the genuine original semantic, identity and hash owners.
use crate::ArtifactStoreOneItemLiveAuthority;
use semio_os_spr::Edit;
use semio_os_spr::command::{ArtifactCanonicalEditAuthority, ArtifactCanonicalEditAuthorityCursor, ArtifactCanonicalEditIdentityCursor};
use protocol::io::text::canonical::ArtifactCanonicalEditSealCursor;
use semio_framework_pack_json::{ArtifactCanonicalJsonTree,retained_alias,retained_alias_demand,retained_alias_work_demand};
use semio_framework_value::{ValueError,ValueRefusalKind,RetirementDemand,RetainedAllocationEffect,OriginalRetirementPoll,RetainedWorkPoll,paged::PagedUtf8,retirement::{RetireOwned,controlled::ControlledRetirement,arc_custody::ArcLeaseRetirement},retained_clone::{RetainedCloneSourceAdmission,RetainedCloneRef,RetainedCloneSource,RetainedOwnedProjection,RetainedCloneGrant,RetainedCloneProgress,RetainedCloneStep}};
use std::{mem::size_of,sync::Arc};
pub type Text=PagedUtf8<{usize::MAX}>;
type Identities=[Text;3];
type Live=ArtifactStoreOneItemLiveAuthority;
type Returned<M>=(Box<Edit<M>>,Identities,[u8;32],RetainedCloneProgress);
/// 🤝️ The native source leases the publication authority: the sealer keeps its own strong alias, so closing this alias must release one strong count instead of waiting for uniqueness.
pub(super) struct AuthorityLease(Arc<Live>);
impl RetireOwned for AuthorityLease{
 type RetirementCursor=ArcLeaseRetirement<Live>;
 fn retirement_seed(self)->ArcLeaseRetirement<Live>{ArcLeaseRetirement::lease(self.0)}
 fn retirement_birth_bytes(&self)->Option<usize>{Some(size_of::<ArcLeaseRetirement<Live>>())}
 fn controlled_retirement_supported()->bool{Live::controlled_retirement_supported()}
}
pub use semio_os_store_canonical_json::funded_work::{pay, paid_progress, polled};
fn refusal(reason:&'static str)->ValueError{ValueError::literal(ValueRefusalKind::InvariantViolated,reason)}
fn copy(bytes:usize)->RetirementDemand{RetirementDemand{copy_bytes:bytes,depth:1,..Default::default()}}
fn quote_window(mut demand:RetirementDemand,grant:RetainedCloneGrant,window:usize,active:bool)->RetirementDemand{
 if active{demand.copy_bytes=demand.copy_bytes.max(grant.maximum_copy_bytes.min(window));demand.capacity_bytes=grant.maximum_capacity_bytes;demand.release_bytes=grant.maximum_release_bytes;}
 demand
}
pub type LeaseClose=ControlledRetirement<semio_framework_value::retirement::arc_custody::ArcLease<Live>>;
type Authority=dyn ArtifactCanonicalEditAuthority;
pub fn permits(d:RetirementDemand,g:RetainedCloneGrant)->bool{g.maximum_items>0&&d.copy_bytes<=g.maximum_copy_bytes&&d.capacity_bytes<=g.maximum_capacity_bytes&&d.release_bytes<=g.maximum_release_bytes&&d.depth<=g.maximum_depth}
fn nested(mut d:RetirementDemand)->Result<RetirementDemand,ValueError>{d.depth=d.depth.checked_add(1).ok_or_else(||refusal("canonical native source depth overflow"))?;Ok(d)}
fn child(mut g:RetainedCloneGrant)->RetainedCloneGrant{g.maximum_items=1;g.maximum_depth-=1;g}
pub fn controlled<T:RetireOwned>(o:&ControlledRetirement<T>)->Result<RetirementDemand,ValueError>{let body=o.next_copy_byte_demand()?;nested(RetirementDemand{copy_bytes:body,capacity_bytes:o.next_capacity_byte_demand(body)?,release_bytes:o.next_release_byte_demand()?,depth:o.next_depth_demand()?})}
fn source<T:Sync+'static,A:RetireOwned+Sync>(o:&RetainedCloneSource<T,A>)->Result<RetirementDemand,ValueError>{let body=o.next_close_copy_byte_demand()?;nested(RetirementDemand{copy_bytes:body,capacity_bytes:o.next_close_capacity_byte_demand(body)?,release_bytes:o.next_close_release_byte_demand()?,depth:o.next_close_depth_demand()?})}

fn projection<T:?Sized+Sync>(o:&RetainedOwnedProjection<T>)->Result<RetirementDemand,ValueError>{let body=o.close_demand(0)?.copy_bytes;nested(o.close_demand(body)?)}

fn admission_demand<T: RetireOwned + Sync>(
 admission: &RetainedCloneSourceAdmission<T, T>,
) -> Result<RetirementDemand, ValueError> {
 nested(match admission.phase() {
  "projectionStart" => admission.owned_projection_demand()?,
  "ready" => admission.take_output_demand(),
  _ => admission.next_demand()?,
 })
}

fn admission_work<T: RetireOwned + Sync>(
 admission: &RetainedCloneSourceAdmission<T, T>,
) -> Result<u64, ValueError> {
 match admission.phase() {
  "projectionStart" => Ok(1),
  "ready" => Ok(admission.take_output_work_demand()),
  _ => admission.advance_work_demand(),
 }
}

fn authority_ref(source:&Option<RetainedCloneSource<AuthorityLease>>)->Result<RetainedCloneRef<'_,Authority>,ValueError>{Ok(source.as_ref().ok_or_else(||refusal("canonical original authority source is absent"))?.try_borrow()?.project(0,|lease:&AuthorityLease|&*lease.0 as &Authority))}
fn edit_ref<M:RetireOwned+Sync+'static>(source:&Option<RetainedCloneSource<Box<Edit<M>>>>)->Result<RetainedCloneRef<'_,Edit<M>>,ValueError>{Ok(source.as_ref().ok_or_else(||refusal("canonical original edit source is absent"))?.try_borrow()?.project(0,|edit:&Box<Edit<M>>|&**edit))}

/// 🪪️ Type-erased transport preserves the native typed original owner and every actual receipt.
pub trait ArtifactStoreCanonicalOwner<M>:Send{
 fn next_demand(&self)->Result<RetirementDemand,ValueError>;
 fn next_work_demand(&self)->Result<u64,ValueError>;
 /// 🪟️ Quotes the work of the next turn for the wide window the grant's copy credit funds, or for the narrow single run every grant funds.
 fn next_work_demand_for(&self,grant:RetainedCloneGrant,wide:bool)->Result<u64,ValueError>;
 /// 🪟️ Quotes the paid copy, capacity and release credit for the same active hash window.
 fn widened_demand(&self,demand:RetirementDemand,grant:RetainedCloneGrant,wide:bool)->RetirementDemand;
 fn advance(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>;
 fn begin_close(&mut self);
 fn terminal_is_empty(&self)->bool;
 fn ready(&self)->bool;
 /// 🪟️ Advances one turn chaining the wide window or the narrow one, so the turn spends exactly what [`Self::next_work_demand_for`] quoted.
 fn advance_for(&mut self,effect:&mut RetainedAllocationEffect<'_>,wide:bool)->Result<RetainedCloneStep,ValueError>;
 fn take(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<Returned<M>>,ValueError>;
}

enum Traversal<M:RetireOwned+Sync+ArtifactCanonicalJsonTree>{
 Semantic(ArtifactCanonicalEditAuthorityCursor<M>),
 Identity(ArtifactCanonicalEditIdentityCursor<M>),
 Hash(ArtifactCanonicalEditSealCursor<M>),
}

/// 🔬️ What one canonical sealing traversal spent: advances taken and the retained copying their receipts paid.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SealTraversalCost {
    pub advances: u64,
    pub copied_items: usize,
    pub copied_bytes: usize,
}

const SEAL_TRAVERSALS: [&str; 8] = ["semantic", "identity", "hash", "admit-edit", "admit-authority", "project", "hash-source", "other"];

thread_local! {
    static SEAL_TRAVERSAL_COSTS: std::cell::RefCell<[SealTraversalCost; 8]> = const { std::cell::RefCell::new([SealTraversalCost { advances: 0, copied_items: 0, copied_bytes: 0 }; 8]) };
}

fn note_seal_traversal(label: usize, progress: RetainedCloneProgress) {
    SEAL_TRAVERSAL_COSTS.with(|costs| {
        let mut costs = costs.borrow_mut();
        costs[label].advances += 1;
        costs[label].copied_items += progress.copied_items;
        costs[label].copied_bytes += progress.copied_bytes;
    });
}

thread_local! {
    static SEAL_WINDOWS: std::cell::RefCell<[(u64, u128); 3]> = const { std::cell::RefCell::new([(0, 0); 3]) };
}

/// 🔬️ Books one sealer advance: whether it ran the wide window, was refused it and fell back to the narrow turn, or ran narrow, with the work it quoted.
pub(crate) enum SealWindow { Wide, Refused, Narrow }

pub(crate) fn note_seal_window(kind: SealWindow, work: u64) {
    let kind = match kind { SealWindow::Wide => 0, SealWindow::Refused => 1, SealWindow::Narrow => 2 };
    SEAL_WINDOWS.with(|windows| {
        let mut windows = windows.borrow_mut();
        windows[kind].0 += 1;
        windows[kind].1 += u128::from(work);
    });
}

/// 🔬️ Drains this thread's wide, refused-wide and narrow sealer advance counts with their summed quoted work.
pub fn take_seal_windows() -> [(u64, u128); 3] {
    SEAL_WINDOWS.with(|windows| std::mem::replace(&mut *windows.borrow_mut(), [(0, 0); 3]))
}

/// 🔬️ Drains this thread's per-traversal sealing cost table.
pub fn take_seal_traversal_costs() -> Vec<(&'static str, SealTraversalCost)> {
    SEAL_TRAVERSAL_COSTS.with(|costs| std::mem::replace(&mut *costs.borrow_mut(), [SealTraversalCost::default(); 8]).into_iter().enumerate().filter(|(_, cost)| cost.advances != 0).map(|(index, cost)| (SEAL_TRAVERSALS[index], cost)).collect())
}

pub struct ArtifactStoreCanonicalSource<M:RetireOwned+Sync+ArtifactCanonicalJsonTree>{
 pub pending_edit:Option<Box<Edit<M>>>,
 pending_authority:Option<Arc<ArtifactStoreOneItemLiveAuthority>>,
 edit_admission:Option<RetainedCloneSourceAdmission<Box<Edit<M>>,Box<Edit<M>>>>,
 authority_admission:Option<RetainedCloneSourceAdmission<AuthorityLease,AuthorityLease>>,
 edit_source:Option<RetainedCloneSource<Box<Edit<M>>>>,
 authority_source:Option<RetainedCloneSource<AuthorityLease>>,
 authority_projection:Option<RetainedOwnedProjection<Authority>>,
 edit_projection:Option<RetainedOwnedProjection<Edit<M>>>,
 sub:u8,
 traversal:Option<Traversal<M>>,
 pub edit:Option<Box<Edit<M>>>,
 pub identities:Option<Identities>,
 pub digest:Option<[u8;32]>,
 edit_close:Option<ControlledRetirement<Box<Edit<M>>>>,
 identity_close:Option<ControlledRetirement<(Text,Text,Text)>>,
 pub authority_close:Option<LeaseClose>,
 pub phase:u8,
 pub closing:bool,
}
impl<M:RetireOwned+Sync+ArtifactCanonicalJsonTree> ArtifactStoreCanonicalSource<M>{
 pub fn new(authority:Arc<ArtifactStoreOneItemLiveAuthority>,edit:Box<Edit<M>>)->Self{Self{pending_edit:Some(edit),pending_authority:Some(authority),edit_admission:None,authority_admission:None,edit_source:None,authority_source:None,authority_projection:None,edit_projection:None,sub:0,traversal:None,edit:None,identities:None,digest:None,edit_close:None,identity_close:None,authority_close:None,phase:0,closing:false}}
 fn window(grant:RetainedCloneGrant,wide:bool)->usize{ArtifactCanonicalEditSealCursor::<M>::work_window(if wide{grant}else{RetainedCloneGrant{maximum_copy_bytes:0,..grant}})}
 pub fn source_constructor_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Arc<ArtifactStoreOneItemLiveAuthority>>()+size_of::<Box<Edit<M>>>(),capacity_bytes:size_of::<Self>()+size_of::<Edit<M>>(),depth:1,release_bytes:0}}
fn project_demand(&self)->Result<RetirementDemand,ValueError>{
  nested(match self.sub{
   0=>retained_alias_demand(authority_ref(&self.authority_source)?)?,
   1=>retained_alias_demand(edit_ref(&self.edit_source)?)?,
   _=>copy(if self.phase==2{ArtifactCanonicalEditAuthorityCursor::<M>::constructor_demand().copy_bytes}else{ArtifactCanonicalEditIdentityCursor::<M>::constructor_demand().copy_bytes}),
  })
 }
 fn project_work_demand(&self)->Result<u64,ValueError>{
  Ok(match self.sub{0=>retained_alias_work_demand(authority_ref(&self.authority_source)?)?,1=>retained_alias_work_demand(edit_ref(&self.edit_source)?)?,_=>1}.max(1))
 }
  /// 🪢️ One native alias per granted turn: authority alias, edit alias, then the traversal cursor.
 fn project_step(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneProgress,ValueError>{
  let g=child(effect.grant());
  Ok(match self.sub{
   0=>{let Some((projection,progress))=retained_alias(authority_ref(&self.authority_source)?,&mut effect.nested(g))? else{return Ok(Default::default())};self.authority_projection=Some(projection);self.sub=1;progress},
   1=>{let Some((projection,progress))=retained_alias(edit_ref(&self.edit_source)?,&mut effect.nested(g))? else{return Ok(Default::default())};self.edit_projection=Some(projection);self.sub=2;progress},
   _=>{
    let(authority,edit)=self.authority_projection.take().zip(self.edit_projection.take()).ok_or_else(||refusal("canonical original projections are absent"))?;
    pay(effect,1)?;
    let mut receipt=if self.phase==2{match ArtifactCanonicalEditAuthorityCursor::admit(authority,edit,g){Ok((owner,receipt))=>{self.traversal=Some(Traversal::Semantic(owner));receipt},Err((error,authority,edit))=>{self.authority_projection=Some(authority);self.edit_projection=Some(edit);return Err(error);}}}
    else{match ArtifactCanonicalEditIdentityCursor::admit(authority,edit,g){Ok((owner,receipt))=>{self.traversal=Some(Traversal::Identity(owner));receipt},Err((error,authority,edit))=>{self.authority_projection=Some(authority);self.edit_projection=Some(edit);return Err(error);}}};
    self.sub=0;receipt.copied_items=1;receipt
   },
  })
 }
 pub fn advance_original(&mut self,effect:&mut RetainedAllocationEffect<'_>,d:RetirementDemand,wide:bool)->Result<RetainedCloneProgress,ValueError>{
  let label=match(&self.traversal,self.phase){(Some(Traversal::Semantic(_)),_)=>0,(Some(Traversal::Identity(_)),_)=>1,(Some(Traversal::Hash(_)),_)=>2,(None,0)=>3,(None,1)=>4,(None,2|3)=>5,(None,4)=>6,_=>7};
  let advanced=self.advance_original_inner(effect,d,wide);
  note_seal_traversal(label,advanced.as_ref().ok().copied().unwrap_or_default());
  advanced
 }
 fn advance_original_inner(&mut self,effect:&mut RetainedAllocationEffect<'_>,d:RetirementDemand,wide:bool)->Result<RetainedCloneProgress,ValueError>{
  let g=effect.grant();
  let mut p=RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()};
  if let Some(Traversal::Semantic(o))=self.traversal.as_mut(){if o.terminal_is_empty(){pay(effect,1)?;if o.decision()!=Some(true){return Err(refusal("canonical original semantic edit disagrees with Store authority"));}self.traversal=None;self.phase=3;}else{p=polled(o.advance(&mut effect.nested(child(g))))?;}}
  else if let Some(Traversal::Identity(o))=self.traversal.as_mut(){if o.is_ready(){pay(effect,1)?;let(output,receipt)=o.take(child(g))?.ok_or_else(||refusal("canonical preadmitted identity return refused"))?;self.identities=Some(output);p=receipt;}else if o.terminal_is_empty(){pay(effect,1)?;self.traversal=None;self.phase=4;}else{p=polled(o.advance(&mut effect.nested(child(g))))?;}}
  else if let Some(Traversal::Hash(o))=self.traversal.as_mut(){if o.is_ready(){pay(effect,1)?;let(edit,digest,receipt)=o.take_edit(child(g))?.ok_or_else(||refusal("canonical preadmitted hash return refused"))?;self.edit=Some(edit);self.digest=Some(digest);p=receipt;}else if o.terminal_is_empty(){pay(effect,1)?;self.traversal=None;self.phase=5;}else{p=polled(o.advance_within(Self::window(g,wide),&mut effect.nested(child(g))))?;}}
  else{match self.phase{
   0=>{
    if self.edit_admission.is_none(){pay(effect,1)?;let original=self.pending_edit.take().ok_or_else(||refusal("canonical pending original edit is absent"))?;self.edit_admission=Some(RetainedCloneSource::<Box<Edit<M>>>::admission_owned(original,()));}
    else{let admission=self.edit_admission.as_mut().ok_or_else(||refusal("canonical original edit admission is absent"))?;
     if admission.phase()=="projectionStart"{p=admission.project_owned(&mut effect.nested(child(g))).result?.progress();}else if admission.phase()=="ready"{let step=admission.take_output(&mut self.edit_source,&mut effect.nested(child(g))).result?;if admission.terminal_is_empty(){self.edit_admission=None;self.phase=1;}p=step.progress();}else{p=admission.advance(&mut effect.nested(child(g))).result?.progress();}}
   },
   1=>{
    if self.authority_admission.is_none(){pay(effect,1)?;let original=self.pending_authority.take().ok_or_else(||refusal("canonical pending original authority is absent"))?;self.authority_admission=Some(RetainedCloneSource::<AuthorityLease>::admission_owned(AuthorityLease(original),()));}
    else{let admission=self.authority_admission.as_mut().ok_or_else(||refusal("canonical original authority admission is absent"))?;
     if admission.phase()=="projectionStart"{p=admission.project_owned(&mut effect.nested(child(g))).result?.progress();}else if admission.phase()=="ready"{let step=admission.take_output(&mut self.authority_source,&mut effect.nested(child(g))).result?;if admission.terminal_is_empty(){self.authority_admission=None;self.phase=2;}p=step.progress();}else{p=admission.advance(&mut effect.nested(child(g))).result?.progress();}}
   },
   2|3=>{p=self.project_step(effect)?;},
   4=>{pay(effect,1)?;let(owner,receipt)=ArtifactCanonicalEditSealCursor::admit_source(&mut self.edit_source,child(g))?.ok_or_else(||refusal("canonical paid original hash source transfer refused"))?;self.traversal=Some(Traversal::Hash(owner));p=receipt;},
   5=>{let o=self.authority_source.as_mut().ok_or_else(||refusal("canonical original authority close source is absent"))?;if o.terminal_is_empty(){pay(effect,1)?;self.authority_source=None;self.phase=6;}else{p=polled(o.close_step(g.maximum_copy_bytes,&mut effect.nested(child(g))))?;}},
   _=>return Err(refusal("canonical original preparation phase cannot advance")),
  }}Ok(p)
 }
 fn advance_close(&mut self,effect:&mut RetainedAllocationEffect<'_>,d:RetirementDemand)->Result<RetainedCloneProgress,ValueError>{
  let g=effect.grant();
  let mut p=RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()};
  if let Some(admission)=self.edit_admission.as_mut(){let mut returned=None;let turn=admission.return_inputs(&mut returned,&mut effect.nested(child(g)));if let Some((original,()))=returned{self.pending_edit=Some(original);}if admission.terminal_is_empty(){self.edit_admission=None;}p=turn.result?.progress();}
  else if let Some(admission)=self.authority_admission.as_mut(){let mut returned=None;let turn=admission.return_inputs(&mut returned,&mut effect.nested(child(g)));if let Some((lease,()))=returned{self.pending_authority=Some(lease.0);}if admission.terminal_is_empty(){self.authority_admission=None;}p=turn.result?.progress();}
  else if let Some(o)=self.authority_projection.as_mut(){if o.terminal_is_empty(){pay(effect,1)?;self.authority_projection=None;}else{p=polled(o.close_step(g.maximum_copy_bytes,&mut effect.nested(child(g))))?;}}
  else if let Some(o)=self.edit_projection.as_mut(){if o.terminal_is_empty(){pay(effect,1)?;self.edit_projection=None;}else{p=polled(o.close_step(g.maximum_copy_bytes,&mut effect.nested(child(g))))?;}}
  else if let Some(Traversal::Semantic(o))=self.traversal.as_mut(){if o.terminal_is_empty(){pay(effect,1)?;self.traversal=None;}else{p=polled(o.advance(&mut effect.nested(child(g))))?;}}
  else if let Some(Traversal::Identity(o))=self.traversal.as_mut(){if o.terminal_is_empty(){pay(effect,1)?;self.traversal=None;}else{p=polled(o.advance(&mut effect.nested(child(g))))?;}}
  else if let Some(Traversal::Hash(o))=self.traversal.as_mut(){if o.terminal_is_empty(){pay(effect,1)?;self.traversal=None;}else{p=polled(o.advance(&mut effect.nested(child(g))))?;}}
  else if let Some(o)=self.edit_source.as_mut(){if o.terminal_is_empty(){pay(effect,1)?;self.edit_source=None;}else{p=polled(o.close_step(g.maximum_copy_bytes,&mut effect.nested(child(g))))?;}}
  else if let Some(o)=self.authority_source.as_mut(){if o.terminal_is_empty(){pay(effect,1)?;self.authority_source=None;}else{p=polled(o.close_step(g.maximum_copy_bytes,&mut effect.nested(child(g))))?;}}
  else if self.pending_edit.is_some()||self.edit.is_some(){pay(effect,1)?;let original=if self.pending_edit.is_some(){self.pending_edit.take().unwrap()}else{self.edit.take().unwrap()};match ControlledRetirement::new(original){Ok(owner)=>self.edit_close=Some(owner),Err((error,original))=>{self.edit=Some(original);return Err(error);}}}
  else if let Some(o)=self.edit_close.as_mut(){if o.terminal_is_empty(){pay(effect,1)?;self.edit_close=None;}else{p=polled(o.step(g.maximum_copy_bytes,&mut effect.nested(child(g))))?;}}
  else if self.identities.is_some(){pay(effect,1)?;let[a,b,c]=self.identities.take().unwrap();match ControlledRetirement::new((a,b,c)){Ok(owner)=>self.identity_close=Some(owner),Err((error,(a,b,c)))=>{self.identities=Some([a,b,c]);return Err(error);}}}
  else if let Some(o)=self.identity_close.as_mut(){if o.terminal_is_empty(){pay(effect,1)?;self.identity_close=None;}else{p=polled(o.step(g.maximum_copy_bytes,&mut effect.nested(child(g))))?;}}
  else if self.pending_authority.is_some(){pay(effect,1)?;let original=self.pending_authority.take().ok_or_else(||refusal("canonical pending original authority is absent"))?;self.authority_close=Some(LeaseClose::retain(semio_framework_value::retirement::arc_custody::ArcLease::new(original)));}
  else if let Some(o)=self.authority_close.as_mut(){if o.terminal_is_empty(){pay(effect,1)?;self.authority_close=None;}else{p=polled(o.step(g.maximum_copy_bytes,&mut effect.nested(child(g))))?;}}
  Ok(p)
 }
}
impl<M:RetireOwned+Sync+ArtifactCanonicalJsonTree> ArtifactStoreCanonicalOwner<M> for ArtifactStoreCanonicalSource<M>{
 fn next_work_demand(&self)->Result<u64,ValueError>{
  Ok(match self.traversal.as_ref(){
   Some(Traversal::Semantic(owner))=>owner.next_work_demand().max(1),
   Some(Traversal::Identity(owner))=>if owner.is_ready()||owner.terminal_is_empty(){1}else{256},
   Some(Traversal::Hash(owner))=>owner.next_work_demand_within(Self::window(RetainedCloneGrant::default(),false))?.max(1),
   None if self.terminal_is_empty()=>0,
   None if !self.closing=>match self.phase{
    0=>self.edit_admission.as_ref().map_or(Ok(1),admission_work)?,
    1=>self.authority_admission.as_ref().map_or(Ok(1),admission_work)?,
    2|3=>self.project_work_demand()?,
    5=>{
     let owner=self.authority_source.as_ref().ok_or_else(||refusal("canonical original authority source disappeared"))?;
     if owner.terminal_is_empty(){1}else{owner.next_close_work_demand(owner.next_close_copy_byte_demand()?)?}
    },
    _=>3,
   },
   None=>3,
  })
 }
 fn next_demand(&self)->Result<RetirementDemand,ValueError>{
  if let Some(Traversal::Semantic(o))=self.traversal.as_ref(){return if o.terminal_is_empty(){Ok(copy(size_of::<Option<Traversal<M>>>()))}else{nested(o.next_demand()?)};}
  if let Some(Traversal::Identity(o))=self.traversal.as_ref(){return if o.is_ready(){nested(o.next_take_demand())}else if o.terminal_is_empty(){Ok(copy(size_of::<Option<Traversal<M>>>()))}else{nested(o.next_demand()?)};}
  if let Some(Traversal::Hash(o))=self.traversal.as_ref(){return if o.is_ready(){nested(o.next_take_demand())}else if o.terminal_is_empty(){Ok(copy(size_of::<Option<Traversal<M>>>()))}else{nested(o.next_demand()?)};}
  if self.closing{
   if let Some(o)=self.authority_projection.as_ref(){return if o.terminal_is_empty(){Ok(copy(size_of::<Option<RetainedOwnedProjection<Authority>>>()))}else{projection(o)};}
   if let Some(o)=self.edit_projection.as_ref(){return if o.terminal_is_empty(){Ok(copy(size_of::<Option<RetainedOwnedProjection<Edit<M>>>>()))}else{projection(o)};}
   if let Some(a)=self.edit_admission.as_ref(){return a.next_return_demand();}
   if let Some(a)=self.authority_admission.as_ref(){return a.next_return_demand();}
   if let Some(o)=self.edit_source.as_ref(){return if o.terminal_is_empty(){Ok(copy(size_of::<Option<RetainedCloneSource<Box<Edit<M>>>>>()))}else{source(o)};}
   if let Some(o)=self.authority_source.as_ref(){return if o.terminal_is_empty(){Ok(copy(size_of::<Option<RetainedCloneSource<AuthorityLease>>>()))}else{source(o)};}
   if self.pending_edit.is_some()||self.edit.is_some(){return Ok(copy(size_of::<Box<Edit<M>>>()+size_of::<ControlledRetirement<Box<Edit<M>>>>()));}
   if let Some(o)=self.edit_close.as_ref(){return if o.terminal_is_empty(){Ok(copy(size_of::<Option<ControlledRetirement<Box<Edit<M>>>>>() ))}else{controlled(o)};}
   if self.identities.is_some(){return Ok(copy(size_of::<Identities>()+size_of::<ControlledRetirement<(Text,Text,Text)>>()));}
   if let Some(o)=self.identity_close.as_ref(){return if o.terminal_is_empty(){Ok(copy(size_of::<Option<ControlledRetirement<(Text,Text,Text)>>>() ))}else{controlled(o)};}
   if self.pending_authority.is_some(){return Ok(copy(size_of::<Arc<ArtifactStoreOneItemLiveAuthority>>()+size_of::<LeaseClose>()));}
   if let Some(o)=self.authority_close.as_ref(){if o.terminal_is_empty(){return Ok(copy(size_of::<Option<LeaseClose>>()));}let body=o.next_copy_byte_demand()?;return nested(RetirementDemand{copy_bytes:body,capacity_bytes:o.next_capacity_byte_demand(body)?,release_bytes:o.next_release_byte_demand()?,depth:o.next_depth_demand()?});}
   return Ok(Default::default());
  }
  Ok(match self.phase{
   0=>self.edit_admission.as_ref().map_or_else(||nested(copy(size_of::<Box<Edit<M>>>())),admission_demand)?,
   1=>self.authority_admission.as_ref().map_or_else(||nested(copy(size_of::<Arc<ArtifactStoreOneItemLiveAuthority>>())),admission_demand)?,
   2|3=>self.project_demand()?,
   4=>nested(ArtifactCanonicalEditSealCursor::<M>::source_constructor_demand())?,
   5=>{let o=self.authority_source.as_ref().ok_or_else(||refusal("canonical original authority source disappeared"))?;if o.terminal_is_empty(){copy(size_of::<Option<RetainedCloneSource<AuthorityLease>>>())}else{return source(o);}},
   6=>copy(size_of::<Returned<M>>()),
   _=>return Err(refusal("canonical original source phase is invalid")),
  })
 }
 fn advance(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>{self.advance_for(effect,true)}
 fn advance_for(&mut self,effect:&mut RetainedAllocationEffect<'_>,wide:bool)->Result<RetainedCloneStep,ValueError>{let g=effect.grant();if self.terminal_is_empty(){return Ok(RetainedCloneStep::Complete(Default::default()));}if self.ready()||g.maximum_items==0{return Ok(RetainedCloneStep::Progress(Default::default()));}let d=self.next_demand()?;if !permits(d,g){return Ok(RetainedCloneStep::Progress(Default::default()));}let p=if self.closing{self.advance_close(effect,d)?}else{self.advance_original(effect,d,wide)?};if !p.fits(g){self.begin_close();return Err(refusal("canonical original child receipt exceeds caller grant").with_retained_progress(p));}
 Ok(if self.terminal_is_empty(){RetainedCloneStep::Complete(p)}else{RetainedCloneStep::Progress(p)})}
 fn next_work_demand_for(&self,grant:RetainedCloneGrant,wide:bool)->Result<u64,ValueError>{match self.traversal.as_ref(){Some(Traversal::Hash(owner))=>Ok(owner.next_work_demand_within(Self::window(grant,wide))?.max(1)),_=>self.next_work_demand()}}
 fn widened_demand(&self,demand:RetirementDemand,grant:RetainedCloneGrant,wide:bool)->RetirementDemand{
  let active=wide&&!self.closing&&matches!(self.traversal.as_ref(),Some(Traversal::Hash(owner)) if !owner.is_ready()&&!owner.terminal_is_empty());
  quote_window(demand,grant,Self::window(grant,wide),active)
 }
 fn begin_close(&mut self){self.closing=true;if let Some(Traversal::Semantic(o))=self.traversal.as_mut(){o.begin_close();}if let Some(Traversal::Identity(o))=self.traversal.as_mut(){o.begin_close();}if let Some(Traversal::Hash(o))=self.traversal.as_mut(){o.begin_close();}}
 fn terminal_is_empty(&self)->bool{self.pending_edit.is_none()&&self.pending_authority.is_none()&&self.edit_admission.is_none()&&self.authority_admission.is_none()&&self.edit_source.is_none()&&self.authority_source.is_none()&&self.authority_projection.is_none()&&self.edit_projection.is_none()&&self.traversal.is_none()&&self.edit.is_none()&&self.identities.is_none()&&self.edit_close.is_none()&&self.identity_close.is_none()&&self.authority_close.is_none()}
 fn ready(&self)->bool{!self.closing&&self.phase==6&&self.edit.is_some()&&self.identities.is_some()&&self.digest.is_some()}
 fn take(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<Returned<M>>,ValueError>{let g=effect.grant();if !self.ready(){return Ok(None);}let d=self.next_demand()?;if !permits(d,g){return Ok(None);}pay(effect,1)?;Ok(Some((self.edit.take().unwrap(),self.identities.take().unwrap(),self.digest.take().unwrap(),RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()})))}
}
impl<M:RetireOwned+Sync+ArtifactCanonicalJsonTree> Drop for ArtifactStoreCanonicalSource<M>{fn drop(&mut self){assert!(self.terminal_is_empty()||std::thread::panicking(),"canonical original source abandoned its native custody");}}



#[cfg(test)]
#[path = "🧪️tests/🔬️telemetry/🦀️.rs"]
mod telemetry_tests;
