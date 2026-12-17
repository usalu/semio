//! 🧭️ The resumable frontier of one clone: the active nesting path as a generation-stamped chain of child selectors stored in the field frames themselves, so a turn resumes at the deepest frame by hopping the chain (no quote, grant, route or reply scope per level) instead of re-entering one protocol frame per level from the root; every push and pop is constant and each frame is pushed and popped once per structural step.
use super::*;
use std::sync::atomic::{AtomicU64,Ordering};

type Reply<'r>=OriginalEffectReply<'r,RetainedCloneStep,OriginalRetirementFailure>;
type Complete<'r>=Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,OriginalRetirementFailure>,ValueError>;

/// 🏷️ What the parent of the top frame found after a quiescent turn.
#[doc(hidden)]
pub enum FrameSettle{Extended(usize),Popped,Broken}

/// 🪢️ One field frame of the active path: it quotes and performs its own admitted turn and names, by selector, the next frame its cursor forwards to; every structural method below is provided from those few primitives.
#[doc(hidden)]
pub trait RetainedFrame{
 /// 🎯️ Quotes the turn of this frame alone, exactly as the levels above it would forward it.
 fn frame_quote(&self,body:usize,maximum:u64)->Result<RetainedCloneSelection,ValueError>;
 /// 🕹️ Performs or recovers the turn of this frame under the original reply of the root.
 fn frame_resume<'r>(&mut self,body:usize,maximum:u64,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>,recover:bool)->Complete<'r>;
 /// 🧯️ Performs or recovers the close turn of this frame under the original reply of the root.
 fn frame_resume_close<'r>(&mut self,original:Option<&mut OriginalRetirementCloseLoan<'_>>,body:usize,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>,recover:bool)->Complete<'r>;
 /// 🚪️ Whether this frame is live for the advance or the close phase.
 fn frame_open(&self,close:bool)->bool;
 /// 🔗️ The selector of the next frame this frame's cursor forwards its advance, or its close, to, if it forwards at all.
 fn frame_link(&mut self,close:bool)->Option<u32>;
 /// 🏷️ The generation and selector stamped on this frame; generation zero is no stamp.
 fn frame_mark(&self)->(u64,u32);
 /// 📌️ Stamps the selector of the frame below this one.
 fn frame_set_mark(&mut self,mark:(u64,u32));
 /// 🌱️ Re-links the frames below the frame its cursor reaches by `selector`; the count of frames pushed strictly below that frame.
 fn frame_below(&mut self,selector:u32,generation:u64,close:bool)->Option<usize>;
 /// 🪜️ Hops into the cursor below this frame and keeps descending for `steps` more frames.
 fn frame_step(&mut self,selector:u32,generation:u64,steps:usize,close:bool,visit:&mut dyn FnMut(&mut dyn RetainedFrame))->bool;
 /// 👁️ Hops without mutation into the cursor below this frame.
 fn frame_look(&self,selector:u32,generation:u64,steps:usize,visit:&mut dyn FnMut(&dyn RetainedFrame))->bool;
 /// 🪞️ This frame as a trait object.
 fn frame_this(&mut self)->&mut dyn RetainedFrame;
 /// 🔍️ This frame as a shared trait object.
 fn frame_this_ref(&self)->&dyn RetainedFrame;
 /// 🏁️ The selector of the frame below this one if its stamp belongs to `generation`.
 fn frame_marked(&self,generation:u64)->Option<u32>{let(stamp,selector)=self.frame_mark();(generation!=0&&stamp==generation).then_some(selector)}
 /// 🌿️ Stamps and counts the frames this frame's cursor forwards to now, itself not counted.
 fn frame_extend(&mut self,generation:u64,close:bool)->usize{
  let below=self.frame_link(close).and_then(|selector|Some((selector,self.frame_below(selector,generation,close)?)));
  self.frame_set_mark(below.map_or((0,0),|(selector,_)|(generation,selector)));
  below.map_or(0,|(_,below)|1+below)
 }
 /// ⚖️ Checks that this frame still forwards to the frame stamped below it and extends that frame; otherwise forgets the stamp.
 fn frame_settle(&mut self,generation:u64,close:bool)->FrameSettle{
  match(self.frame_link(close),self.frame_marked(generation)){
   (Some(link),Some(marked))if link==marked=>self.frame_below(link,generation,close).map_or(FrameSettle::Broken,FrameSettle::Extended),
   _=>{self.frame_set_mark((0,0));FrameSettle::Popped}
  }
 }
 /// 🪂️ Follows the stamps `steps` frames deep and visits the live frame found there.
 fn frame_descend(&mut self,generation:u64,steps:usize,close:bool,visit:&mut dyn FnMut(&mut dyn RetainedFrame))->bool{
  if steps<=1{if !self.frame_open(close){return false}visit(self.frame_this());return true}
  let Some(selector)=self.frame_marked(generation)else{return false};
  self.frame_step(selector,generation,steps-1,close,visit)
 }
 /// 🔭️ Follows the stamps `steps` frames deep without mutation and visits the live advance frame found there.
 fn frame_peek(&self,generation:u64,steps:usize,visit:&mut dyn FnMut(&dyn RetainedFrame))->bool{
  if steps<=1{if !self.frame_open(false){return false}visit(self.frame_this_ref());return true}
  let Some(selector)=self.frame_marked(generation)else{return false};
  self.frame_look(selector,generation,steps-1,visit)
 }
}

/// 🌳️ The tree one frontier walks: the links, extensions and descents of the root cursor that owns the frames.
pub(crate) trait FrameTree{
 /// 🔗️ The selector of the first frame the root forwards to.
 fn link(&mut self,close:bool)->Option<u32>;
 /// 🌱️ Re-links the frames below the first frame; the count of frames pushed strictly below it.
 fn below(&mut self,selector:u32,generation:u64,close:bool)->Option<usize>;
 /// 🪜️ Follows the stamps `steps` frames deep from the root and visits the live frame found there.
 fn descend(&mut self,selector:u32,generation:u64,steps:usize,close:bool,visit:&mut dyn FnMut(&mut dyn RetainedFrame))->bool;
}

/// 🌲️ A root cursor lent to its frontier together with the original source of an advance turn.
pub(crate) struct Root<'a,'s,O:RetainedClone,C>{cursor:&'a mut C,source:Option<RetainedCloneRef<'s,O>>}
impl<O:RetainedClone,C:RetainedCloneCursor<O>> FrameTree for Root<'_,'_,O,C>{
 fn link(&mut self,close:bool)->Option<u32>{match(close,self.source){(true,_)=>self.cursor.frontier_close_link(),(false,Some(source))=>self.cursor.frontier_link(source),(false,None)=>None}}
 fn below(&mut self,selector:u32,generation:u64,close:bool)->Option<usize>{self.cursor.frontier_below(selector,generation,close)}
 fn descend(&mut self,selector:u32,generation:u64,steps:usize,close:bool,visit:&mut dyn FnMut(&mut dyn RetainedFrame))->bool{self.cursor.frontier_descend(selector,generation,steps,close,visit)}
}

/// 🎛️ What one turn drives: the resumed top frame, or the whole protocol of the root cursor.
pub(crate) enum Drive<'a,C>{Frame(&'a mut dyn RetainedFrame),Slow(&'a mut C)}

/// 📨️ The outcome of entering the frontier: the turn ran, or the reply is handed back untouched.
pub(crate) enum Resumed<R,X>{Turn(X),Declined(R)}

static GENERATIONS:AtomicU64=AtomicU64::new(0);

/// 🧭️ The frame stack of one root cursor: `first` selects the first frame, every frame stamps the selector of the next one with this frontier's `generation`, `depth` counts the frames and `pending` marks a turn whose reply stayed open below the top. The value is owned by the root and taken for the length of a turn, so a panic leaves a fresh frontier behind.
#[derive(Default)]
pub(crate) struct Frontier{generation:u64,first:Option<u32>,depth:usize,pending:bool,close:bool}
impl Frontier{
 /// ⏳️ Whether a turn awaits the recovery of its open reply.
 pub(crate) fn pending(&self)->bool{self.pending}
 /// 🧹️ Forgets every frame: the next generation never matches a stale stamp.
 pub(crate) fn reset(&mut self){*self=Self::default()}
 /// 🚪️ Whether a turn of this phase and kind enters the stack: only a quiescent root with a live stack, or its pending recovery.
 pub(crate) fn entered(&self,idle:bool,close:bool,recover:bool)->bool{idle&&self.depth>0&&self.generation!=0&&self.close==close&&self.pending==recover}
 /// 🎯️ The quote of the deepest frame, equal to the quote every level above it forwards.
 pub(crate) fn quote(&self,peek:&dyn Fn(u32,u64,usize,&mut dyn FnMut(&dyn RetainedFrame))->bool,idle:bool,body:usize,maximum:u64)->Option<Result<RetainedCloneSelection,ValueError>>{
  if !self.entered(idle,false,false){return None}
  let mut quote=None;
  peek(self.first?,self.generation,self.depth,&mut |frame|quote=Some(frame.frame_quote(body,maximum)));
  quote
 }
 /// 🕹️ Runs one turn at the deepest frame; a turn whose reply is not recorded stays pending, an error forgets the stack, an unresolvable stack hands the reply back.
 pub(crate) fn resume<R,X>(&mut self,tree:&mut impl FrameTree,idle:bool,close:bool,recover:bool,reply:R,recorded:&dyn Fn(&X)->Option<bool>,run:&mut dyn FnMut(&mut dyn RetainedFrame,R)->X)->Resumed<R,X>{
  let Some(first)=self.first.filter(|_|self.entered(idle,close,recover))else{return Resumed::Declined(reply)};
  let mut reply=Some(reply);let mut turn=None;
  tree.descend(first,self.generation,self.depth,close,&mut |frame|if let Some(reply)=reply.take(){turn=Some(run(frame,reply))});
  match(turn,reply){
   (Some(turn),_)=>{match recorded(&turn){Some(done)=>self.pending=!done,None=>self.reset()}Resumed::Turn(turn)}
   (None,Some(reply))=>{self.reset();Resumed::Declined(reply)}
   (None,None)=>unreachable!("a frame turn that ran records its output"),
  }
 }
 /// 🧲️ Moves the stack to the deepest forwarding frame after a quiescent turn: pops every frame its parent no longer forwards to, pushes every frame its cursor now forwards to, one structural step at a time.
 pub(crate) fn settle(&mut self,tree:&mut impl FrameTree,close:bool){
  if self.pending{return}
  if self.generation==0||self.close!=close{*self=Self{generation:GENERATIONS.fetch_add(1,Ordering::Relaxed)+1,close,..Self::default()}}
  let generation=self.generation;
  loop{
   let Some(first)=self.first else{
    let Some(selector)=tree.link(close)else{return};
    let Some(below)=tree.below(selector,generation,close)else{return self.reset()};
    self.first=Some(selector);self.depth=1+below;return
   };
   let settled=if self.depth<=1{
    match tree.link(close){Some(link)if link==first=>tree.below(first,generation,close).map_or(FrameSettle::Broken,FrameSettle::Extended),_=>FrameSettle::Popped}
   }else{
    let mut settled=FrameSettle::Broken;
    tree.descend(first,generation,self.depth-1,close,&mut |parent|settled=parent.frame_settle(generation,close));
    settled
   };
   match settled{
    FrameSettle::Extended(below)=>{self.depth+=below;return}
    FrameSettle::Popped=>{self.depth-=1;if self.depth==0{self.first=None}}
    FrameSettle::Broken=>return self.reset(),
   }
  }
 }
 /// 📤️ One advance turn of a root cursor: resumes the stack when it is quiescent, otherwise runs the whole protocol on a fresh stack, then settles the stack on any recorded reply.
 pub(crate) fn advance<'r,O:RetainedClone,C:RetainedCloneCursor<O>>(&mut self,cursor:&mut C,idle:bool,source:RetainedCloneRef<'_,O>,recover:bool,reply:Reply<'r>,turn:&mut dyn FnMut(Drive<'_,C>,Reply<'r>)->Complete<'r>)->Complete<'r>{
  if self.pending&&!recover{return Err(ValueError::invariant("retained clone turn awaits its recovery"))}
  let resumed=self.resume(&mut Root::<O,C>{cursor:&mut *cursor,source:Some(source)},idle,false,recover,reply,&recorded,&mut |frame,reply|turn(Drive::Frame(frame),reply));
  let out=match resumed{Resumed::Turn(out)=>out,Resumed::Declined(reply)=>{self.reset();turn(Drive::Slow(&mut *cursor),reply)}};
  match recorded(&out){Some(true)=>self.settle(&mut Root::<O,C>{cursor,source:Some(source)},false),Some(false)=>{},None=>self.reset()}
  out
 }
 /// 🧯️ One close turn of a root cursor under the same discipline as an advance turn.
 pub(crate) fn close<'r,O:RetainedClone,C:RetainedCloneCursor<O>>(&mut self,cursor:&mut C,idle:bool,recover:bool,reply:Reply<'r>,turn:&mut dyn FnMut(Drive<'_,C>,Reply<'r>)->Complete<'r>)->Complete<'r>{
  if self.pending&&!recover{return Err(ValueError::invariant("retained clone turn awaits its recovery"))}
  let resumed=self.resume(&mut Root::<O,C>{cursor:&mut *cursor,source:None},idle,true,recover,reply,&recorded,&mut |frame,reply|turn(Drive::Frame(frame),reply));
  let out=match resumed{Resumed::Turn(out)=>out,Resumed::Declined(reply)=>{self.reset();turn(Drive::Slow(&mut *cursor),reply)}};
  match recorded(&out){Some(true)=>self.settle(&mut Root::<O,C>{cursor,source:None},true),Some(false)=>{},None=>self.reset()}
  out
 }
}

fn recorded(out:&Complete<'_>)->Option<bool>{out.as_ref().ok().map(|done|done.is_recorded())}

/// 🔬️ Counts the field frames a thread enters and quotes between `begin` and `finish`, so a test can assert the work of a turn without a clock.
pub mod frame_observation{
 use std::cell::Cell;
 thread_local!{static ACTIVE:Cell<bool>=const{Cell::new(false)};static FRAMES:Cell<usize>=const{Cell::new(0)};}
 /// ▶️ Starts counting from zero.
 pub fn begin(){FRAMES.with(|frames|frames.set(0));ACTIVE.with(|active|active.set(true))}
 /// 🪜️ Counts one entered or quoted frame while observing.
 pub fn enter(){if ACTIVE.with(Cell::get){FRAMES.with(|frames|frames.set(frames.get()+1))}}
 /// ⏹️ Stops counting and returns the frames counted since `begin`.
 pub fn finish()->usize{ACTIVE.with(|active|active.set(false));FRAMES.with(Cell::get)}
}

#[cfg(test)]
mod tests{
 use super::*;
 use std::cell::Cell;
 use std::rc::Rc;
 use std::panic::{catch_unwind,AssertUnwindSafe};

 /// 🧱️ One toy frame of a chain: it forwards to its child while `forwards` and the child is `open`.
 struct Node{mark:(u64,u32),forwards:Rc<Cell<bool>>,open:Rc<Cell<bool>>,child:Option<Box<Node>>}
 impl RetainedFrame for Node{
  fn frame_quote(&self,_:usize,_:u64)->Result<RetainedCloneSelection,ValueError>{Ok(RetainedCloneSelection::new(Default::default(),7))}
  fn frame_resume<'r>(&mut self,_:usize,_:u64,_:&mut RetainedAllocationEffect<'_>,_:Reply<'r>,_:bool)->Complete<'r>{unreachable!("toy frames never take a protocol turn")}
  fn frame_resume_close<'r>(&mut self,_:Option<&mut OriginalRetirementCloseLoan<'_>>,_:usize,_:&mut RetainedAllocationEffect<'_>,_:Reply<'r>,_:bool)->Complete<'r>{unreachable!("toy frames never take a protocol turn")}
  fn frame_open(&self,_:bool)->bool{self.open.get()}
  fn frame_link(&mut self,_:bool)->Option<u32>{(self.forwards.get()&&self.child.as_ref().is_some_and(|child|child.open.get())).then_some(0)}
  fn frame_mark(&self)->(u64,u32){self.mark}
  fn frame_set_mark(&mut self,mark:(u64,u32)){self.mark=mark}
  fn frame_below(&mut self,_:u32,generation:u64,close:bool)->Option<usize>{Some(self.child.as_mut()?.frame_extend(generation,close))}
  fn frame_step(&mut self,_:u32,generation:u64,steps:usize,close:bool,visit:&mut dyn FnMut(&mut dyn RetainedFrame))->bool{self.child.as_mut().is_some_and(|child|child.frame_descend(generation,steps,close,visit))}
  fn frame_look(&self,_:u32,generation:u64,steps:usize,visit:&mut dyn FnMut(&dyn RetainedFrame))->bool{self.child.as_ref().is_some_and(|child|child.frame_peek(generation,steps,visit))}
  fn frame_this(&mut self)->&mut dyn RetainedFrame{self}
  fn frame_this_ref(&self)->&dyn RetainedFrame{self}
 }
 /// 🌿️ The root of a toy chain.
 struct Toy{first:Option<Box<Node>>,flags:Vec<Rc<Cell<bool>>>,opens:Vec<Rc<Cell<bool>>>}
 impl FrameTree for Toy{
  fn link(&mut self,_:bool)->Option<u32>{self.first.as_ref().is_some_and(|first|first.open.get()).then_some(0)}
  fn below(&mut self,_:u32,generation:u64,close:bool)->Option<usize>{Some(self.first.as_mut()?.frame_extend(generation,close))}
  fn descend(&mut self,_:u32,generation:u64,steps:usize,close:bool,visit:&mut dyn FnMut(&mut dyn RetainedFrame))->bool{self.first.as_mut().is_some_and(|first|first.frame_descend(generation,steps,close,visit))}
 }
 fn chain(length:usize)->Toy{
  let flags:Vec<_>=(0..length).map(|_|Rc::new(Cell::new(true))).collect();let opens:Vec<_>=(0..length).map(|_|Rc::new(Cell::new(true))).collect();
  let first=(0..length).rev().fold(None,|child,index|Some(Box::new(Node{mark:(0,0),forwards:flags[index].clone(),open:opens[index].clone(),child})));
  Toy{first,flags,opens}
 }
 fn run(frontier:&mut Frontier,toy:&mut Toy,recover:bool,done:Option<bool>,visits:&Cell<usize>)->Resumed<(),Option<bool>>{
  frontier.resume(toy,true,false,recover,(),&|turn:&Option<bool>|*turn,&mut |_,()|{visits.set(visits.get()+1);done})
 }
 /// 📈️ LAW: settling builds the whole chain once, then pops and pushes one structural step at a time.
 #[test]
 fn settle_pushes_and_pops_to_the_deepest_forwarding_frame(){
  let mut toy=chain(5);let mut frontier=Frontier::default();
  frontier.settle(&mut toy,false);assert_eq!(frontier.depth,5);
  toy.flags[3].set(false);frontier.settle(&mut toy,false);assert_eq!(frontier.depth,4);
  toy.flags[3].set(true);frontier.settle(&mut toy,false);assert_eq!(frontier.depth,5);
  for index in [3,2,1,0]{toy.flags[index].set(false)}frontier.settle(&mut toy,false);assert_eq!(frontier.depth,1,"only the parent of the top frame is examined, one structural step at a time");
  toy.opens[0].set(false);frontier.settle(&mut toy,false);assert_eq!(frontier.depth,0);assert!(frontier.first.is_none());
 }
 /// 🧊️ F2 regression: a pending turn is neither settled nor entered by a fresh turn, and its recovery enters the same top frame.
 #[test]
 fn pending_turn_is_resumed_only_by_its_recovery_and_never_settled_over(){
  let mut toy=chain(4);let mut frontier=Frontier::default();let visits=Cell::new(0);
  frontier.settle(&mut toy,false);
  assert!(matches!(run(&mut frontier,&mut toy,false,Some(false),&visits),Resumed::Turn(Some(false))));
  assert!(frontier.pending());assert_eq!(visits.get(),1);
  toy.flags[2].set(false);toy.flags[1].set(false);frontier.settle(&mut toy,false);assert_eq!(frontier.depth,4,"a pending frontier keeps its frames");
  assert!(matches!(run(&mut frontier,&mut toy,false,Some(true),&visits),Resumed::Declined(())));
  assert!(frontier.pending(),"a declined re-entry leaves the pending turn intact");assert_eq!(visits.get(),1);
  assert!(matches!(run(&mut frontier,&mut toy,true,Some(true),&visits),Resumed::Turn(Some(true))));
  assert!(!frontier.pending());assert_eq!(visits.get(),2);
  frontier.settle(&mut toy,false);assert_eq!(frontier.depth,2);
 }
 /// 🪦️ F3 regression: after a release the stale stamps are never followed and a rebuilt stack lives under a fresh generation.
 #[test]
 fn released_frame_is_never_followed_and_stale_stamps_do_not_match_a_new_generation(){
  let mut toy=chain(4);let mut frontier=Frontier::default();let visits=Cell::new(0);
  frontier.settle(&mut toy,false);let stale=frontier.generation;assert_ne!(stale,0);
  toy.opens[3].set(false);
  assert!(matches!(run(&mut frontier,&mut toy,false,Some(true),&visits),Resumed::Declined(())));
  assert_eq!(visits.get(),0,"a released top frame is never entered");assert_eq!((frontier.depth,frontier.generation),(0,0));
  toy.opens[3].set(true);frontier.settle(&mut toy,false);
  assert_eq!(frontier.depth,4);assert!(frontier.generation>stale);
  let node=toy.first.as_ref().unwrap();assert_eq!(node.frame_marked(stale),None);assert_eq!(node.frame_marked(frontier.generation),Some(0));
  toy.first.as_mut().unwrap().child=None;
  assert!(matches!(run(&mut frontier,&mut toy,false,Some(true),&visits),Resumed::Declined(())));assert_eq!(frontier.depth,0,"a missing frame resets the stack");
 }
 /// 💥️ F5 regression: a panic inside the top frame's turn leaves a fresh frontier behind, so the cursor resumes on the slow path and rebuilds.
 #[test]
 fn panic_inside_a_turn_leaves_a_fresh_frontier_that_rebuilds(){
  let mut toy=chain(3);let mut holder=Frontier::default();let visits=Cell::new(0);
  holder.settle(&mut toy,false);
  let outcome=catch_unwind(AssertUnwindSafe(||{let mut frontier=std::mem::take(&mut holder);let _=frontier.resume(&mut toy,true,false,false,(),&|turn:&Option<bool>|*turn,&mut |_,()|->Option<bool>{panic!("frame turn panics")});holder=frontier}));
  assert!(outcome.is_err());assert_eq!((holder.depth,holder.generation,holder.pending()),(0,0,false));
  assert!(matches!(run(&mut holder,&mut toy,false,Some(true),&visits),Resumed::Declined(())),"a fresh frontier declines and the slow path runs");
  holder.settle(&mut toy,false);assert_eq!(holder.depth,3);
  assert!(matches!(run(&mut holder,&mut toy,false,Some(true),&visits),Resumed::Turn(Some(true))));assert_eq!(visits.get(),1);
 }
 /// 👁️ The toy tree's shared descent for quotes.
 fn peeker(toy:&Toy)->impl Fn(u32,u64,usize,&mut dyn FnMut(&dyn RetainedFrame))->bool+'_{move|_,generation,steps,visit|toy.first.as_ref().is_some_and(|first|first.frame_peek(generation,steps,visit))}
 /// 🔭️ LAW: a quote reaches the deepest live frame by the stamps alone and falls back when the stack is pending, closing or unresolvable.
 #[test]
 fn quote_reaches_the_deepest_frame_only_while_the_stack_is_quiescent(){
  let mut toy=chain(4);let mut frontier=Frontier::default();frontier.settle(&mut toy,false);
  assert!(frontier.quote(&peeker(&toy),true,0,1).is_some_and(|quote|quote.is_ok_and(|quote|quote.work()==7)));
  assert!(frontier.quote(&peeker(&toy),false,0,1).is_none());
  toy.opens[3].set(false);assert!(frontier.quote(&peeker(&toy),true,0,1).is_none());
 }
}
