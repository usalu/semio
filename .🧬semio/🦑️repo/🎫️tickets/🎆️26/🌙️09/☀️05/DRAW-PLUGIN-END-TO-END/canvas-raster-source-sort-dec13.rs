//! 🗂️ Bounded in-place ordering of privately owned Canvas raster source pairs.

use std::{cmp::Ordering,mem::size_of};
use semio_framework_job::RetainedCloneProgress;
use semio_framework_value::{RetainedAllocationEffect,ValueError};

const CHUNK:usize=64;
type Pair=(String,String);
#[derive(Clone,Copy)]
enum Resume { Build(usize),Extract(usize) }
#[derive(Clone,Copy)]
enum Compare { Children{root:usize,end:usize,left:usize,right:usize,resume:Resume},Root{root:usize,end:usize,child:usize,resume:Resume},Duplicate{index:usize} }
#[derive(Clone,Copy)]
enum State { Build(usize),Extract(usize),Choose{root:usize,end:usize,resume:Resume},Compare{a:usize,b:usize,offset:usize,purpose:Compare},SwapRoot{root:usize,end:usize,child:usize,resume:Resume},SwapEnd(usize),Duplicates(usize),Done,Duplicate }
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum CanvasRasterSortStep { Pending,Complete,Duplicate }

/// 🧮 Heap ordering and adjacent uniqueness without copying strings or scanning them in one turn.
pub struct CanvasRasterSort { length:usize,state:State }

impl CanvasRasterSort {
    pub fn new(length:usize)->Self{Self{length,state:State::Build(length/2)}}
    pub fn step(&mut self,values:&mut [Pair],effect:&mut RetainedAllocationEffect<'_>)->Result<(CanvasRasterSortStep,RetainedCloneProgress),ValueError>{
        use CanvasRasterSortStep as Step;
        if values.len()!=self.length{return Err(ValueError::invariant("Canvas raster sort owner changed extent"))}
        match self.state {State::Done=>return Ok((Step::Complete,Default::default())),State::Duplicate=>return Ok((Step::Duplicate,Default::default())),_=>{}}
        let swap=matches!(self.state,State::SwapRoot{..}|State::SwapEnd(_));let bytes=size_of::<Self>()+if swap{2*size_of::<Pair>()}else{0};let grant=effect.grant();
        if grant.maximum_items==0||grant.maximum_copy_bytes<bytes||grant.maximum_depth==0{return Ok((Step::Pending,Default::default()))}
        let mut next=self.state;let work=match self.state {
            State::Build(0)=>{next=State::Extract(self.length);1},
            State::Build(n)=>{next=State::Choose{root:n-1,end:self.length,resume:Resume::Build(n-1)};1},
            State::Extract(n) if n<=1=>{next=State::Duplicates(1);1},
            State::Extract(n)=>{next=State::SwapEnd(n);1},
            State::Choose{root,end,resume}=>{let left=root.checked_mul(2).and_then(|v|v.checked_add(1)).ok_or_else(||ValueError::invariant("Canvas raster heap index overflow"))?;if left>=end{next=resume_state(resume)}else if left+1<end{next=State::Compare{a:left,b:left+1,offset:0,purpose:Compare::Children{root,end,left,right:left+1,resume}}}else{next=State::Compare{a:root,b:left,offset:0,purpose:Compare::Root{root,end,child:left,resume}}}1},
            State::Compare{a,b,offset,purpose}=>{
                let available=usize::try_from(effect.remaining_work_units()?).unwrap_or(usize::MAX).min(CHUNK);if available==0{return Ok((Step::Pending,Default::default()))}
                let left=values[a].0.as_bytes();let right=values[b].0.as_bytes();let mut i=offset;let limit=offset.saturating_add(available);let mut order=None;
                while i<limit {match (left.get(i),right.get(i)){(Some(x),Some(y)) if x==y=>i+=1,(Some(x),Some(y))=>{order=Some(x.cmp(y));i+=1;break},(None,None)=>{order=Some(Ordering::Equal);break},(None,Some(_))=>{order=Some(Ordering::Less);break},(Some(_),None)=>{order=Some(Ordering::Greater);break}}}
                let work=(i-offset).max(1);if let Some(order)=order{next=after_compare(purpose,order)}else{next=State::Compare{a,b,offset:i,purpose}}work
            },
            State::SwapRoot{root,end,child,resume}=>{if !effect.performed(1)?{return Ok((Step::Pending,Default::default()))}values.swap(root,child);self.state=State::Choose{root:child,end,resume};return Ok((Step::Pending,RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()}))},
            State::SwapEnd(end)=>{if !effect.performed(1)?{return Ok((Step::Pending,Default::default()))}values.swap(0,end-1);self.state=State::Choose{root:0,end:end-1,resume:Resume::Extract(end-1)};return Ok((Step::Pending,RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()}))},
            State::Duplicates(index) if index>=self.length=>{next=State::Done;1},
            State::Duplicates(index)=>{next=State::Compare{a:index-1,b:index,offset:0,purpose:Compare::Duplicate{index}};1},
            State::Done|State::Duplicate=>unreachable!(),
        };
        if !effect.performed(work as u64)?{return Ok((Step::Pending,Default::default()))}self.state=next;
        Ok((Step::Pending,RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()}))
    }
}
fn resume_state(resume:Resume)->State{match resume{Resume::Build(n)=>State::Build(n),Resume::Extract(n)=>State::Extract(n)}}
fn after_compare(purpose:Compare,order:Ordering)->State{match purpose{
    Compare::Children{root,end,left,right,resume}=>{let child=if order==Ordering::Less{right}else{left};State::Compare{a:root,b:child,offset:0,purpose:Compare::Root{root,end,child,resume}}},
    Compare::Root{root,end,child,resume}=>if order==Ordering::Less{State::SwapRoot{root,end,child,resume}}else{resume_state(resume)},
    Compare::Duplicate{index}=>if order==Ordering::Equal{State::Duplicate}else{State::Duplicates(index+1)},
}}
