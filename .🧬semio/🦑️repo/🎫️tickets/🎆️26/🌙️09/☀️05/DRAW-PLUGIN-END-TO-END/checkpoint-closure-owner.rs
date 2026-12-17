//! 📚️ Sequential checkpoint-bound SPB1 closure verification.
const PAGE: u64 = 65_480;
const MAX: u64 = 268_435_456;
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Root { pub digest: [u8;32], pub size:u64, pub pages:u32 }
#[derive(Debug, Eq, PartialEq)]
pub enum Refusal { Scope, Extent, Page, Complete, Cancelled }
pub struct Closure { checkpoint:[u8;32], root:Root, next:[u8;32], pages:Vec<[u8;32]>, complete:bool, cancelled:bool }
impl Closure {
    /// 🧭️ Starts from a root obtained from the exact trusted codec output.
    pub fn new(checkpoint:[u8;32], root:Root)->Result<Self,Refusal>{
        if root.size>MAX || u64::from(root.pages)!=root.size.div_ceil(PAGE).max(1){return Err(Refusal::Extent)}
        Ok(Self{checkpoint,root,next:root.digest,pages:Vec::new(),complete:false,cancelled:false})
    }
    /// 📄️ Verifies one complete bounded page before advancing the chain.
    pub fn accept(&mut self, checkpoint:[u8;32], bytes:&[u8], hash:impl FnOnce(&[u8])->[u8;32])->Result<(),Refusal>{
        if checkpoint!=self.checkpoint{return Err(Refusal::Scope)}
        if self.cancelled{return Err(Refusal::Cancelled)}
        if self.complete{return Err(Refusal::Complete)}
        let i=self.pages.len() as u32;
        let expected=(self.root.size-u64::from(i)*PAGE).min(PAGE) as usize;
        if bytes.len()!=56+expected || &bytes[..4]!=b"SPB1" || u32::from_be_bytes(bytes[4..8].try_into().unwrap())!=i || u32::from_be_bytes(bytes[8..12].try_into().unwrap())!=self.root.pages || u64::from_be_bytes(bytes[12..20].try_into().unwrap())!=self.root.size || u32::from_be_bytes(bytes[20..24].try_into().unwrap()) as usize!=expected || hash(bytes)!=self.next{return Err(Refusal::Page)}
        let next:[u8;32]=bytes[24..56].try_into().unwrap();
        if (i+1==self.root.pages)!=next.iter().all(|v|*v==0){return Err(Refusal::Page)}
        self.pages.push(self.next);self.next=next;self.complete=i+1==self.root.pages;Ok(())
    }
    /// 🛑️ Stops further page admission and revokes membership.
    pub fn cancel(&mut self){self.cancelled=true}
    pub fn next_digest(&self)->Option<[u8;32]>{(!self.complete && !self.cancelled).then_some(self.next)}
    /// 🔒️ Membership is unavailable until the complete chain has been checked.
    pub fn authorizes(&self,checkpoint:[u8;32],digest:[u8;32])->bool{!self.cancelled && self.complete && self.checkpoint==checkpoint && self.pages.contains(&digest)}
}
