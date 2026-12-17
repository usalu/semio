//! 🌱 Transactional multi-turn insertion over a paid private node arena.
use std::num::NonZeroU32;

/// ⏳ A paid arena operation either yields or completes without repeating effects.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Paid<T>{Pending,Ready(T)}

/// 🔌 Paid, exclusive arena operations supplied by the actual retained page owner.
pub trait PaidArena {
    type Error;
    fn child(&mut self,parent:u32,edge:usize)->Result<Paid<Option<NonZeroU32>>,Self::Error>;
    fn reserve(&mut self)->Result<Paid<()>,Self::Error>;
    fn append_empty(&mut self)->Result<Paid<NonZeroU32>,Self::Error>;
    fn link_if_empty(&mut self,parent:u32,edge:usize,child:NonZeroU32)->Result<Paid<bool>,Self::Error>;
    fn rollback_tail(&mut self,child:NonZeroU32)->Result<Paid<()>,Self::Error>;
}

/// 🚦 The published child or a demand for a later paid turn.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum InsertStep { Pending, Complete(NonZeroU32), Conflict }

/// 🌱 Holds an unpublished tail node until its parent link is paid and committed.
pub struct InsertChild { parent:u32,edge:usize,phase:u8,child:Option<NonZeroU32> }
impl InsertChild {
    /// 📍 Binds one exact parent and nibble for the full exclusive transaction.
    pub fn new(parent:u32,edge:usize)->Option<Self>{(edge<16).then_some(Self{parent,edge,phase:0,child:None})}
    /// ⏭ Performs at most one paid port operation, retaining any private tail on refusal.
    pub fn advance<A:PaidArena>(&mut self,arena:&mut A)->Result<InsertStep,A::Error>{
        match self.phase {
            0=>match arena.child(self.parent,self.edge)? {
                Paid::Pending=>Ok(InsertStep::Pending),
                Paid::Ready(Some(child))=>{self.phase=4;self.child=Some(child);Ok(InsertStep::Complete(child))},
                Paid::Ready(None)=>{self.phase=1;Ok(InsertStep::Pending)}
            },
            1=>match arena.reserve()?{Paid::Pending=>Ok(InsertStep::Pending),Paid::Ready(())=>{self.phase=2;Ok(InsertStep::Pending)}},
            2=>match arena.append_empty()?{Paid::Pending=>Ok(InsertStep::Pending),Paid::Ready(child)=>{self.child=Some(child);self.phase=3;Ok(InsertStep::Pending)}},
            3=>{let child=self.child.expect("private tail");match arena.link_if_empty(self.parent,self.edge,child)?{
                Paid::Pending=>Ok(InsertStep::Pending),Paid::Ready(false)=>Ok(InsertStep::Conflict),
                Paid::Ready(true)=>{self.phase=4;Ok(InsertStep::Complete(child))}
            }},
            4=>Ok(InsertStep::Complete(self.child.expect("completed child"))),
            _=>Ok(InsertStep::Conflict),
        }
    }
    /// ♻ Rolls back an unpublished tail before releasing the exclusive transaction.
    pub fn abort<A:PaidArena>(&mut self,arena:&mut A)->Result<Paid<()>,A::Error>{
        if self.phase==4{return Ok(Paid::Pending)}
        if self.phase==3 {
            let child=self.child.expect("private tail");
            if matches!(arena.rollback_tail(child)?,Paid::Pending){return Ok(Paid::Pending)}
        }
        self.phase=5;self.child=None;Ok(Paid::Ready(()))
    }
}
