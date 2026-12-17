//! 🎟️ Repeated-ticket actor over one exclusively owned paid master arena.
use std::num::NonZeroU32;
use semio_framework_value::{RetainedCloneGrant,PagedListReservationFailure,PagedListReservationOutcome,RetainedCloneStep};

/// 🧾 One exact storage operation selected by the directory cursor.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(super) enum StorageRequest{
    FindOrInsert{parent:u32,edge:usize},Record{node:u32,master:Master},
    ReadChild{parent:u32,edge:usize},ReadMaster{node:u32},
}
/// 🪪 Pins a request to one cursor episode and ordinal.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(super) struct StorageTicket{pub episode:u64,pub ordinal:u64,pub request:StorageRequest}
/// 📬 The exact typed answer retained until explicit acknowledgement.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(super) enum StorageReply{Child(Option<NonZeroU32>),Recorded,Master(Option<Master>)}
/// 🚦 An admitted storage turn and its actual physical progress.
pub(super) enum StorageTurn{Pending(RetainedCloneProgress),Reply(StorageReply,RetainedCloneProgress)}
/// ♻️ Paid closure remains pending until every original page is returned.
pub(super) enum StorageCloseTurn{Pending(RetainedCloneProgress),Complete(RetainedCloneProgress)}
/// 🚨 Preserves child failure and the already performed actor progress.
pub(super) enum StorageFailureKind{Value(ValueError),Reserve(PagedListReservationFailure),Close(MasterCloseError),Conflict}
pub(super) struct StorageFailure{pub kind:StorageFailureKind,pub actor:RetainedCloneProgress}
#[derive(Clone,Copy,PartialEq,Eq)]
enum StoragePhase{RootReserve,RootSeed,RootAppend,Dispatch,ChildReserve,ChildSeed,ChildAppend,ChildLink,Done}

/// 🗂️ Holds one repeated ticket and an unpublished child until link or paid rollback.
pub(super) struct MasterStorageActor<const N:usize>{
    pages:PaidMasterPages<N>,active:Option<StorageTicket>,closed:Option<StorageTicket>,
    reply:Option<StorageReply>,phase:StoragePhase,donor:Option<MasterNode>,
    tail:Option<NonZeroU32>,retired:Option<MasterNode>,closing:bool,closed_ack:bool,
}
impl<const N:usize> MasterStorageActor<N>{
    pub(super) fn new(page_items:usize)->Self{Self{pages:PaidMasterPages::new(page_items),active:None,closed:None,reply:None,phase:StoragePhase::RootReserve,donor:None,tail:None,retired:None,closing:false,closed_ack:false}}
    /// 📍 Borrows a finished reply only for the same unacknowledged ticket.
    pub(super) fn result(&self,ticket:StorageTicket)->Option<&StorageReply>{if self.active==Some(ticket){self.reply.as_ref()}else{None}}
    /// ✅ Observes whether this actor has most recently closed this exact ticket.
    pub(super) fn is_acknowledged(&self,ticket:StorageTicket)->bool{self.closed==Some(ticket)&&self.active!=Some(ticket)&&self.closed_ack}
    /// 🛑 Observes whether this actor most recently canceled this exact ticket.
    pub(super) fn is_canceled(&self,ticket:StorageTicket)->bool{self.closed==Some(ticket)&&self.active!=Some(ticket)&&!self.closed_ack}
    /// ⏭ Performs at most one paid node or page action for the exact repeated ticket.
    pub(super) fn advance(&mut self,ticket:StorageTicket,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<StorageTurn,StorageFailure>{
        let before=effect.performed_work();
        let result=(||{
            if self.closing{return Err(fail(StorageFailureKind::Conflict,Default::default()))}
            if let Some(active)=self.active {if active!=ticket{return Err(fail(StorageFailureKind::Conflict,Default::default()))}}
            else if self.closed.is_some_and(|closed|closed.episode==ticket.episode&&closed.ordinal==ticket.ordinal){return Err(fail(StorageFailureKind::Conflict,Default::default()))}
            let Some((fee,grant))=actor_fund(effect)? else{return Ok(StorageTurn::Pending(Default::default()))};
            if let Some(reply)=self.reply{return Ok(StorageTurn::Reply(reply,fee))}
            if self.active.is_none(){
                self.active=Some(ticket);
                self.phase=if self.pages.len()==0{StoragePhase::RootReserve}else{StoragePhase::Dispatch};
                return Ok(StorageTurn::Pending(fee))
            }
            let mut child=effect.nested(grant);
            let mut physical=RetainedCloneProgress::default();
            let step=match self.phase{
                StoragePhase::RootReserve|StoragePhase::ChildReserve=>{
                    if self.pages.has_slot(){self.phase=if self.phase==StoragePhase::RootReserve{StoragePhase::RootSeed}else{StoragePhase::ChildSeed};None}
                    else{let turn=self.pages.reserve(&mut child);match turn.result{
                        Err(e)=>return Err(fail(StorageFailureKind::Reserve(e),fee)),
                        Ok(PagedListReservationOutcome::Denied)=>{},
                        Ok(PagedListReservationOutcome::Ready(p))=>physical=p,
                    }None}
                },
                StoragePhase::RootSeed|StoragePhase::ChildSeed=>{
                    let index=self.pages.len();
                    if index>=N||u32::try_from(index).is_err()||(self.phase==StoragePhase::ChildSeed&&index==0){return Err(fail(StorageFailureKind::Conflict,fee))}
                    self.donor=Some(MasterNode::default());
                    self.phase=if self.phase==StoragePhase::RootSeed{StoragePhase::RootAppend}else{StoragePhase::ChildAppend};None
                },
                StoragePhase::RootAppend|StoragePhase::ChildAppend=>{
                    let is_root=self.phase==StoragePhase::RootAppend;
                    let turn=self.pages.append(&mut self.donor,&mut child);
                    match turn.result{
                        Err(e)=>return Err(fail(StorageFailureKind::Value(e),fee)),
                        Ok(RetainedCloneStep::Progress(p))=>physical=p,
                        Ok(RetainedCloneStep::Complete(p))=>{
                            physical=p;
                            let index=self.pages.len().checked_sub(1).ok_or_else(||fail(StorageFailureKind::Conflict,fee))?;
                            if is_root {if index!=0{return Err(fail(StorageFailureKind::Conflict,fee))}self.phase=StoragePhase::Dispatch;}
                            else{let id=u32::try_from(index).ok().and_then(NonZeroU32::new).ok_or_else(||fail(StorageFailureKind::Conflict,fee))?;self.tail=Some(id);self.phase=StoragePhase::ChildLink;}
                        },
                    }None
                },
                StoragePhase::Dispatch=>match ticket.request{
                    StorageRequest::FindOrInsert{parent,edge}|StorageRequest::ReadChild{parent,edge}=>{
                        let turn=self.pages.child(parent,edge,&mut child);
                        match turn.result{
                            Err(e)=>return Err(fail(StorageFailureKind::Value(e),fee)),
                            Ok(None)=>None,
                            Ok(Some(found))=>{
                                physical=RetainedCloneProgress{copied_items:1,copied_bytes:std::mem::size_of::<Option<NonZeroU32>>(),..Default::default()};
                                match ticket.request{
                                    StorageRequest::FindOrInsert{..} if found.is_none()=>{self.phase=StoragePhase::ChildReserve;None},
                                    _=>Some(StorageReply::Child(found)),
                                }
                            }
                        }
                    },
                    StorageRequest::Record{node,master}=>{
                        let turn=self.pages.record_first(node,master,&mut child);
                        match turn.result{Err(e)=>return Err(fail(StorageFailureKind::Value(e),fee)),Ok((answer,p))=>{physical=p;answer.map(|_|StorageReply::Recorded)}}
                    },
                    StorageRequest::ReadMaster{node}=>{
                        let turn=self.pages.read_master(node,&mut child);
                        match turn.result{Err(e)=>return Err(fail(StorageFailureKind::Value(e),fee)),Ok((answer,p))=>{physical=p;answer.map(StorageReply::Master)}}
                    }
                },
                StoragePhase::ChildLink=>{
                    let StorageRequest::FindOrInsert{parent,edge}=ticket.request else{return Err(fail(StorageFailureKind::Conflict,fee))};
                    let id=self.tail.ok_or_else(||fail(StorageFailureKind::Conflict,fee))?;
                    let turn=self.pages.link(parent,edge,id,&mut child);
                    match turn.result{
                        Err(e)=>return Err(fail(StorageFailureKind::Value(e),fee)),
                        Ok(None)=>None,
                        Ok(Some(false))=>return Err(fail(StorageFailureKind::Conflict,fee)),
                        Ok(Some(true))=>{physical=RetainedCloneProgress{copied_items:1,copied_bytes:std::mem::size_of::<Option<NonZeroU32>>(),..Default::default()};self.tail=None;Some(StorageReply::Child(Some(id)))}
                    }
                },
                StoragePhase::Done=>return Err(fail(StorageFailureKind::Conflict,fee)),
            };
            let progress=fee.saturating_add(physical);
            if let Some(reply)=step{self.reply=Some(reply);self.phase=StoragePhase::Done;Ok(StorageTurn::Reply(reply,progress))}
            else{Ok(StorageTurn::Pending(progress))}
        })();
        RetainedWorkOutcome{result,work:effect.performed_work()-before}
    }
    /// ✅ Closes exactly one completed ticket before another request can be bound.
    pub(super) fn acknowledge(&mut self,ticket:StorageTicket,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<(bool,RetainedCloneProgress),StorageFailure>{
        let before=effect.performed_work();
        let result=(||{
            if self.is_acknowledged(ticket){return Ok((true,Default::default()))}
            if self.active!=Some(ticket)||self.reply.is_none(){return Err(fail(StorageFailureKind::Conflict,Default::default()))}
            let Some((fee,_))=actor_fund(effect)? else{return Ok((false,Default::default()))};
            self.closed=self.active.take();self.closed_ack=true;self.reply=None;self.phase=StoragePhase::Dispatch;Ok((true,fee))
        })();RetainedWorkOutcome{result,work:effect.performed_work()-before}
    }
    /// ♻️ Retires one node or page only after all tickets are acknowledged or canceled.
    pub(super) fn close(&mut self,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<StorageCloseTurn,StorageFailure>{
        let before=effect.performed_work();
        let result=(||{
            if self.active.is_some()||self.tail.is_some()||self.donor.is_some(){return Err(fail(StorageFailureKind::Conflict,Default::default()))}
            let Some((fee,grant))=actor_fund(effect)? else{return Ok(StorageCloseTurn::Pending(Default::default()))};
            self.closing=true;
            let mut child=effect.nested(grant);
            let turn=self.pages.close_step(&mut self.retired,&mut child);
            match turn.result{
                Err(e)=>Err(fail(StorageFailureKind::Close(e),fee)),
                Ok(MasterCloseStep::Pending)=>Ok(StorageCloseTurn::Pending(fee)),
                Ok(MasterCloseStep::Progress(p))=>Ok(StorageCloseTurn::Pending(fee.saturating_add(p))),
                Ok(MasterCloseStep::Complete)=>Ok(StorageCloseTurn::Complete(fee)),
            }
        })();RetainedWorkOutcome{result,work:effect.performed_work()-before}
    }
    /// ♻️ Returns a private tail before discarding an unfinished ticket.
    pub(super) fn cancel(&mut self,ticket:StorageTicket,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<StorageTurn,StorageFailure>{
        let before=effect.performed_work();
        let result=(||{
            if self.active!=Some(ticket)||self.reply.is_some(){return Err(fail(StorageFailureKind::Conflict,Default::default()))}
            let Some((fee,grant))=actor_fund(effect)? else{return Ok(StorageTurn::Pending(Default::default()))};
            let mut child=effect.nested(grant);
            if let Some(id)=self.tail {
                let turn=self.pages.rollback_tail(id,&mut self.retired,&mut child);
                return match turn.result{
                    Err(e)=>Err(fail(StorageFailureKind::Value(e),fee)),
                    Ok(RetainedCloneStep::Progress(p))=>Ok(StorageTurn::Pending(fee.saturating_add(p))),
                    Ok(RetainedCloneStep::Complete(p))=>{self.tail=None;Ok(StorageTurn::Pending(fee.saturating_add(p)))}
                }
            }
            if self.retired.is_some(){
                let turn=self.pages.close_step(&mut self.retired,&mut child);
                return match turn.result{
                    Err(e)=>Err(fail(StorageFailureKind::Close(e),fee)),
                    Ok(MasterCloseStep::Pending)=>Ok(StorageTurn::Pending(fee)),
                    Ok(MasterCloseStep::Progress(p))=>Ok(StorageTurn::Pending(fee.saturating_add(p))),
                    Ok(MasterCloseStep::Complete)=>Err(fail(StorageFailureKind::Conflict,fee))
                }
            }
            self.closed=self.active.take();self.closed_ack=false;self.donor=None;self.phase=StoragePhase::Dispatch;Ok(StorageTurn::Pending(fee))
        })();RetainedWorkOutcome{result,work:effect.performed_work()-before}
    }
}
fn fail(kind:StorageFailureKind,actor:RetainedCloneProgress)->StorageFailure{StorageFailure{kind,actor}}
fn actor_fund(effect:&mut RetainedAllocationEffect<'_>)->Result<Option<(RetainedCloneProgress,RetainedCloneGrant)>,StorageFailure>{
    let bytes=2*std::mem::size_of::<Option<StorageTicket>>()+std::mem::size_of::<Option<StorageReply>>()+std::mem::size_of::<StoragePhase>()+2*std::mem::size_of::<Option<MasterNode>>()+std::mem::size_of::<Option<NonZeroU32>>()+2*std::mem::size_of::<bool>();
    let demand=RetirementDemand{copy_bytes:bytes,depth:1,..Default::default()};
    let mut grant=effect.grant();
    if grant.maximum_items<2||!retained_clone_grant_admits(grant,demand)||effect.remaining_work_units().map_err(|e|fail(StorageFailureKind::Value(e),Default::default()))?<1{return Ok(None)}
    if !effect.performed(1).map_err(|e|fail(StorageFailureKind::Value(e),Default::default()))?{return Ok(None)}
    grant.maximum_items-=1;grant.maximum_copy_bytes-=bytes;
    Ok(Some((RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()},grant)))
}
