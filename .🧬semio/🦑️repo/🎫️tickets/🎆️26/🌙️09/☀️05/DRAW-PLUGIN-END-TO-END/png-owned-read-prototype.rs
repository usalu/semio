use std::mem::{self,size_of};
const FAN:usize=16;
const STACK:usize=usize::BITS as usize/4+2;
const PREFIX:&[u8]=b"data:image/png;base64,";
const ALPHABET:&[u8]=b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
#[derive(Debug)]
enum Page {Branch{height:usize,children:[Vec<Page>;FAN]},Leaf{items:Vec<u8>,slots:usize}}
#[derive(Debug)]
struct Frame {parent:Vec<Page>,slot:usize}
#[derive(Clone,Copy,Debug)]
struct Grant {items:usize,copy:usize,depth:usize,work:u64}
#[derive(Default,Debug)]
struct Receipt {items:usize,copy:usize,work:u64}
#[derive(Debug,PartialEq,Eq)]
enum Op {Prefix,Start,Descend,Read,Rejoin,Restore,Encode,Emit,Complete}
struct Work {
 root:Vec<Page>,current:Vec<Page>,frames:[Option<Frame>;STACK],depth:usize,index:usize,
 group:[u8;3],group_len:usize,quad:[u8;4],quad_at:usize,quad_len:usize,prefix:usize,
 output:Vec<u8>,closing:bool,done:bool,finished:bool,
}
impl Work {
 fn new(root:Vec<Page>,output_capacity:usize)->Self{Self{root,current:Vec::new(),frames:std::array::from_fn(|_|None),depth:0,index:0,group:[0;3],group_len:0,quad:[0;4],quad_at:0,quad_len:0,prefix:0,output:Vec::with_capacity(output_capacity),closing:false,done:false,finished:false}}
 fn cancel(&mut self){self.closing=true}
 fn op(&self)->Op{
  if self.done{return Op::Complete}
  if self.closing {return if self.depth>0{Op::Rejoin}else if !self.current.is_empty(){Op::Restore}else{Op::Complete}}
  if self.prefix<PREFIX.len(){return Op::Prefix}
  if self.quad_at<self.quad_len{return Op::Emit}
  if self.group_len==3{return Op::Encode}
  if self.current.is_empty(){return if !self.finished&&!self.root.is_empty(){Op::Start}else if self.group_len>0{Op::Encode}else{Op::Complete}}
  match &self.current[0]{Page::Branch{children,..}=>if self.index<FAN {if children[self.index].is_empty(){Op::Descend}else{Op::Descend}} else if self.depth>0{Op::Rejoin}else{Op::Restore},Page::Leaf{items,..}=>if self.index<items.len(){Op::Read}else if self.depth>0{Op::Rejoin}else{Op::Restore}}
 }
 fn cost(&self,op:&Op)->usize{match op{Op::Prefix|Op::Read|Op::Emit=>1,Op::Encode=>4,Op::Start|Op::Restore=>2*size_of::<Vec<Page>>(),Op::Descend=>2*size_of::<Vec<Page>>()+size_of::<Frame>(),Op::Rejoin=>2*size_of::<Vec<Page>>()+size_of::<Frame>(),Op::Complete=>0}}
 fn advance(&mut self,grant:Grant)->Receipt{
  let mut receipt=Receipt::default();
  while receipt.work<grant.work&&grant.items>0&&grant.depth>0 {
   let op=self.op();if op==Op::Complete{self.done=true;break}let cost=self.cost(&op);if cost>grant.copy-receipt.copy{break}
   match op {
    Op::Prefix=>{assert!(self.output.len()<self.output.capacity());self.output.push(PREFIX[self.prefix]);self.prefix+=1},
    Op::Start=>{self.current=mem::take(&mut self.root);self.index=0},
    Op::Descend=>{let Page::Branch{children,..}=&mut self.current[0] else{unreachable!()};if children[self.index].is_empty(){self.index+=1}else{assert!(self.depth<STACK);let child=mem::take(&mut children[self.index]);let parent=mem::replace(&mut self.current,child);self.frames[self.depth]=Some(Frame{parent,slot:self.index});self.depth+=1;self.index=0}},
    Op::Read=>{let Page::Leaf{items,..}=&self.current[0] else{unreachable!()};self.group[self.group_len]=items[self.index];self.group_len+=1;self.index+=1},
    Op::Rejoin=>{self.depth-=1;let Frame{mut parent,slot}=self.frames[self.depth].take().unwrap();let Page::Branch{children,..}=&mut parent[0] else{unreachable!()};assert!(children[slot].is_empty());children[slot]=mem::replace(&mut self.current,Vec::new());self.current=parent;self.index=slot+1},
    Op::Restore=>{assert!(self.root.is_empty());self.root=mem::take(&mut self.current);self.index=0;if !self.closing{self.finished=true}},
    Op::Encode=>{let n=(usize::from(self.group[0])<<16)|(usize::from(if self.group_len>1{self.group[1]}else{0})<<8)|usize::from(if self.group_len>2{self.group[2]}else{0});self.quad=[ALPHABET[n>>18],ALPHABET[n>>12&63],if self.group_len>1{ALPHABET[n>>6&63]}else{b'='},if self.group_len>2{ALPHABET[n&63]}else{b'='}];self.group_len=0;self.quad_at=0;self.quad_len=4},
    Op::Emit=>{assert!(self.output.len()<self.output.capacity());self.output.push(self.quad[self.quad_at]);self.quad_at+=1;if self.quad_at==self.quad_len{self.quad_at=0;self.quad_len=0}},Op::Complete=>unreachable!()
   }
   receipt.copy+=cost;receipt.work+=1;receipt.items=1;
  }
  if self.op()==Op::Complete{self.done=true}receipt
 }
 fn source(&self)->&Vec<Page>{assert!(self.done&&self.depth==0&&self.current.is_empty());&self.root}
}
fn make(data:&[u8],page:usize)->Vec<Page>{
 assert!(page>0);if data.is_empty(){return Vec::new()}
 let mut level:Vec<Page>=data.chunks(page).map(|c|Page::Leaf{items:c.to_vec(),slots:page}).collect();let mut height=0;
 while level.len()>1 {height+=1;let mut next=Vec::new();let mut iter=level.into_iter();loop{let mut children:[Vec<Page>;FAN]=std::array::from_fn(|_|Vec::new());let mut used=0;for child in &mut children{if let Some(page)=iter.next(){child.push(page);used+=1}else{break}}if used==0{break}next.push(Page::Branch{height,children})}level=next}level
}
fn flatten(root:&[Page],out:&mut Vec<u8>){for page in root{match page{Page::Branch{height,children}=>{assert!(*height>0);for child in children{flatten(child,out)}},Page::Leaf{items,slots}=>{assert!(items.len()<=*slots);out.extend_from_slice(items)}}}}
fn grant(work:u64)->Grant{Grant{items:1,copy:4096,depth:1,work}}
fn main(){let args:Vec<_>=std::env::args().collect();let data=std::fs::read(&args[1]).unwrap();let root=make(&data,args[3].parse().unwrap());let mut w=Work::new(root,PREFIX.len()+data.len().div_ceil(3)*4);let mut turns=0u64;let mut charged=0usize;while !w.done{let r=w.advance(grant(1));assert!(r.work<=1&&r.copy<=4096);turns+=1;charged+=r.copy;assert!(turns<100_000_000)}let mut restored=Vec::new();flatten(w.source(),&mut restored);assert_eq!(restored,data);std::fs::write(&args[2],&w.output).unwrap();println!("bytes={} turns={} copied={}",data.len(),turns,charged)}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn one_unit_cancel_restores_original_and_denials_do_not_move(){let data:Vec<u8>=(0..257).map(|i|(i%251)as u8).collect();for cut in 0..400{let root=make(&data,7);let root_ptr=root.as_ptr();let mut w=Work::new(root,4096);for _ in 0..cut{if w.done{break}let before=(w.depth,w.index,w.prefix,w.output.len());let denied=w.advance(Grant{items:0,..grant(1)});assert_eq!(denied.work,0);assert_eq!(before,(w.depth,w.index,w.prefix,w.output.len()));let denied=w.advance(Grant{work:0,..grant(1)});assert_eq!(denied.work,0);let r=w.advance(grant(1));assert!(r.work<=1&&r.copy<=4096)}w.cancel();let mut count=0;while !w.done{let r=w.advance(grant(1));assert!(r.work<=1);count+=1;assert!(count<100)}let mut restored=Vec::new();flatten(w.source(),&mut restored);assert_eq!(restored,data);assert_eq!(w.source().as_ptr(),root_ptr)}}
 #[test]fn quote_is_enforced_before_operation(){let mut w=Work::new(make(&[1,2,3],2),64);let before=w.prefix;let r=w.advance(Grant{copy:0,..grant(1)});assert_eq!(r.work,0);assert_eq!(w.prefix,before);w.cancel();while !w.done{w.advance(grant(1));}let mut restored=Vec::new();flatten(w.source(),&mut restored);assert_eq!(restored,[1,2,3])}
}
