//! 🚪️ Sequential pre-commit gate for typed archive blob dependencies.
use semio_os_kernel::channel::archive_ingress::blob_page::{BlobPageLoan,session::VerifiedOwnedBlobPage};

/// 🧬️ Metadata from a typed, retained archive envelope.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct ArchiveBlobRoot { pub digest:[u8;32], pub size:u64, pub pages:u32 }
/// 🧭️ A typed owner advances its own bounded visitation cursor by one unit.
pub enum RootVisit { Pending, Root(ArchiveBlobRoot), Complete, UnsupportedMember, Quarantined }
/// 🪪️ A receipt is trusted only through the durable store owner bound to this load.
pub trait DurableArchivePage {
    fn acknowledged(&mut self, operation:u64, generation:u64, page:&VerifiedOwnedBlobPage)->bool;
}
/// 🚦️ Holds only the current authenticated chain frontier, without collecting roots.
pub struct ArchiveBlobGate { operation:u64, generation:u64, root:Option<ArchiveBlobRoot>, index:u32, digest:[u8;32], complete:bool, failed:bool }
impl ArchiveBlobGate {
    pub fn new(operation:u64,generation:u64)->Self { Self {operation,generation,root:None,index:0,digest:[0;32],complete:false,failed:false} }
    /// 📥️ A root may enter only from the typed visitor for the retained envelope.
    pub fn visit(&mut self,operation:u64,generation:u64,visit:RootVisit)->Result<(),()> {
        if !self.current(operation,generation)||self.root.is_some()||self.complete{return Err(())}
        match visit {
            RootVisit::Pending=>Ok(()),
            RootVisit::UnsupportedMember|RootVisit::Quarantined=>{self.failed=true;Err(())},
            RootVisit::Complete=>{self.complete=true;Ok(())},
            RootVisit::Root(root)=>{
                if root.size>268435456 {self.failed=true;return Err(())}
                let pages=((root.size+65479)/65480).max(1);
                if u64::from(root.pages)!=pages {self.failed=true;return Err(())}
                self.digest=root.digest;self.index=0;self.root=Some(root);Ok(())
            }
        }
    }
    pub fn expected(&self,operation:u64,generation:u64)->Option<BlobPageLoan> {
        if !self.current(operation,generation){return None}let root=self.root?;
        Some(BlobPageLoan{root:root.digest,digest:self.digest,size:root.size,pages:root.pages,index:self.index})
    }
    /// ✅️ The current page advances only after its verified owner has a durable acknowledgement.
    pub fn acknowledge(&mut self,operation:u64,generation:u64,page:&VerifiedOwnedBlobPage,store:&mut impl DurableArchivePage)->Result<bool,()> {
        if self.expected(operation,generation)!=Some(page.loan()){return Err(())}
        let root=self.root.ok_or(())?;let next=page.next();
        if (self.index+1==root.pages)!=(next==[0;32]){self.failed=true;return Err(())}
        if !store.acknowledged(operation,generation,page){return Ok(false)}
        self.index+=1;if self.index==root.pages{self.root=None;self.digest=[0;32]}else{self.digest=next}Ok(true)
    }
    pub fn ready(&self,operation:u64,generation:u64)->bool {self.current(operation,generation)&&self.complete&&self.root.is_none()}
    pub fn cancel(&mut self){self.failed=true}
    fn current(&self,operation:u64,generation:u64)->bool {!self.failed&&self.operation==operation&&self.generation==generation}
}

/// 📦️ Retains the exact hydrated candidate while its typed cursor and page chain advance.
pub struct ArchiveBlobPrecommit<E,C> { envelope:Option<E>, cursor:C, gate:ArchiveBlobGate }
impl<E,C> ArchiveBlobPrecommit<E,C> {
    pub fn new(envelope:E,cursor:C,operation:u64,generation:u64)->Self {
        Self { envelope:Some(envelope),cursor,gate:ArchiveBlobGate::new(operation,generation) }
    }
    /// 🔎️ The caller pays for one visitor step before invoking this method.
    pub fn visit(&mut self,operation:u64,generation:u64,step:impl FnOnce(&E,&mut C)->RootVisit)->Result<(),()> {
        if self.gate.expected(operation,generation).is_some()||self.gate.ready(operation,generation){return Err(())}
        let envelope=self.envelope.as_ref().ok_or(())?;
        if !self.gate.current(operation,generation){return Err(())}
        self.gate.visit(operation,generation,step(envelope,&mut self.cursor))
    }
    pub fn expected(&self,operation:u64,generation:u64)->Option<BlobPageLoan>{self.gate.expected(operation,generation)}
    pub fn acknowledge(&mut self,operation:u64,generation:u64,page:&VerifiedOwnedBlobPage,store:&mut impl DurableArchivePage)->Result<bool,()>{self.gate.acknowledge(operation,generation,page,store)}
    /// 🎟️ Transfers the original candidate only once the complete chain has been acknowledged.
    pub fn take_ready(&mut self,operation:u64,generation:u64)->Option<E>{if self.gate.ready(operation,generation){self.envelope.take()}else{None}}
    /// 🧹️ Marks the operation cancelled while retaining its original candidate.
    pub fn cancel(&mut self){self.gate.cancel()}
    /// 📏️ Borrows the candidate to quote its exact retirement before transfer.
    pub fn candidate(&self)->Option<&E>{self.envelope.as_ref()}
    /// 🎟️ Transfers a cancelled candidate after the caller has funded its retirement frame.
    pub fn take_cancelled(&mut self)->Option<E>{if self.gate.failed{self.envelope.take()}else{None}}
}
impl<E,C> Drop for ArchiveBlobPrecommit<E,C> {
    fn drop(&mut self){assert!(std::thread::panicking()||self.envelope.is_none(),"archive candidate reached Drop before transfer or retirement")}
}
