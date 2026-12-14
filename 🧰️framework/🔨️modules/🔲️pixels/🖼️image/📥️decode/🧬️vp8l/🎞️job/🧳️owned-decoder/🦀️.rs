//! 🧳️ Owned simple-lossless WebP job with paid workspace cleanup before publication.
use std::mem::size_of;
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,ValueError};
use super::{OwnedWebpPreludeResult,WebpPreludeError,owned_prelude::OwnedWebpPrelude,allocation::{OwnedWebpWorkspace,WorkspaceError},tables::{OwnedHuffmanSet,HuffmanSetError},rgba::{RgbaTransfer,RgbaTransferError}};
use crate::entropy::{LiteralFeatures,output::{OutputError,workspace::OwnedOutputWorkspace}};
use crate::huffman::Vp8lHuffman;

type Tables=[Vp8lHuffman<'static>;5];
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum OwnedWebpError{Cancelled,Bounds,Prelude(WebpPreludeError),Workspace(WorkspaceError),Tables(HuffmanSetError),Output(OutputError),Transfer(RgbaTransferError),NotReady}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct OwnedWebpDemand{pub items:usize,pub copy_bytes:usize,pub capacity_bytes:usize,pub release_bytes:usize,pub work:u64}
pub struct OwnedWebpTurn{pub progress:RetainedCloneProgress,pub complete:bool,pub failure:Option<OwnedWebpError>}
enum Phase{Prelude(Option<OwnedWebpPrelude>),WorkspaceInput(Option<Vec<u8>>),Workspace(Option<OwnedWebpWorkspace>),TablesInput{source:Option<Vec<u8>>,rosters:Option<[Vec<u8>;5]>},Tables(Option<OwnedHuffmanSet>),OutputInput{source:Option<Vec<u8>>,tables:Option<Tables>,next:usize},Output{owner:Option<OwnedOutputWorkspace>,inverse:bool},Cleanup{source:Option<Vec<u8>>,cache:Option<Vec<[u8;4]>>,tables:[Option<Vp8lHuffman<'static>>;5],index:u8},TransferInput,Transfer(Option<RgbaTransfer>),Ready(Option<Vec<u8>>),Transferred,Retired}
/// 🧵️ Owns all WebP phases and allocations without retaining references to its own fields.
pub struct OwnedWebpJob{phase:Phase,info:Option<OwnedWebpPreludeResult>,maximum_pixels:usize,maximum_workspace_bytes:usize,rosters:[Option<Vec<u8>>;5],pixels:Option<Vec<[u8;4]>>,cache:Option<Vec<[u8;4]>>,output:Option<Vec<u8>>,failure:Option<OwnedWebpError>,retiring:bool}
impl OwnedWebpJob{
    pub fn admission_copy_demand()->usize{size_of::<Self>()+size_of::<OwnedWebpPrelude>()+size_of::<Option<Vec<u8>>>()}
    pub fn admission_work_demand()->u64{Self::admission_copy_demand() as u64+1}
    /// 🎟️ Moves the normal image owner's encoded source into the first paid phase.
    pub fn admit(source:&mut Option<Vec<u8>>,maximum_pixels:usize,maximum_workspace_bytes:usize,cancelled:bool,effect:&mut RetainedAllocationEffect<'_>)->Result<Result<Option<(Self,RetainedCloneProgress)>,OwnedWebpError>,ValueError>{
        if cancelled{return Ok(Err(OwnedWebpError::Cancelled));}if source.is_none()||maximum_pixels==0{return Ok(Err(OwnedWebpError::Bounds));}let bytes=Self::admission_copy_demand();let grant=effect.grant();if grant.maximum_items<3||grant.maximum_copy_bytes<bytes||grant.maximum_depth<1||effect.remaining_work_units()?<bytes as u64+1{return Ok(Ok(None));}let (prelude,p)=match OwnedWebpPrelude::admit(source,maximum_pixels as u64,false,effect)?{Ok(Some(v))=>v,Ok(None)=>return Err(ValueError::invariant("funded owned prelude admission stalled")),Err(e)=>return Ok(Err(OwnedWebpError::Prelude(e)))};if !effect.performed(bytes as u64)?{return Err(ValueError::invariant("funded owned job placement stalled"));}let job=Self{phase:Phase::Prelude(Some(prelude)),info:None,maximum_pixels,maximum_workspace_bytes,rosters:[const{None};5],pixels:None,cache:None,output:None,failure:None,retiring:false};Ok(Ok(Some((job,RetainedCloneProgress{copied_items:p.copied_items+1,copied_bytes:bytes,..Default::default()}))))
    }
    pub fn complete(&self)->bool{matches!(&self.phase,Phase::Ready(Some(_)))&&self.failure.is_none()}
    pub fn failure(&self)->Option<OwnedWebpError>{self.failure}
    pub fn dimensions(&self)->Option<(u32,u32)>{self.info.map(|i|(i.header.width,i.header.height))}
    pub fn total_pixels(&self)->usize{self.info.map_or(0,|i|(u64::from(i.header.width)*u64::from(i.header.height)) as usize)}
    pub fn pixels(&self)->usize{match &self.phase{Phase::Output{owner:Some(owner),..}=>owner.frontier().1,Phase::Cleanup{..}|Phase::TransferInput|Phase::Transfer(_)|Phase::Ready(_)|Phase::Transferred=>self.total_pixels(),_=>0}}
    pub fn cleanup_remaining(&self)->usize{if self.complete(){0}else{1}}
    pub fn frontier(&self)->(u8,usize,usize){match &self.phase{Phase::Prelude(Some(c))=>{let(a,b)=c.frontier();(0,a as usize,b)},Phase::WorkspaceInput(_)=>(1,0,0),Phase::Workspace(Some(c))=>{let(a,b)=c.frontier();(2,a as usize,b)},Phase::TablesInput{..}=>(3,0,0),Phase::Tables(Some(c))=>{let(a,b)=c.frontier();(4,a,b)},Phase::OutputInput{next,..}=>(5,0,*next),Phase::Output{owner:Some(c),..}=>{let(a,b,c)=c.frontier();(6,a,b+c)},Phase::Cleanup{index,..}=>(7,*index as usize,0),Phase::TransferInput=>(8,0,0),Phase::Transfer(Some(c))=>(9,c.copied_pixels(),usize::from(c.source_retired())),Phase::Ready(_)=>(10,0,0),_ =>(11,0,0)}}
    /// 📏️ Quotes the next physical child turn, phase move, allocation or release.
    pub fn next_demand(&self)->OwnedWebpDemand{
        let phase=2*size_of::<Phase>();let table=size_of::<Vp8lHuffman<'static>>();let large=|items,extra:usize,work:u64|OwnedWebpDemand{items,copy_bytes:phase+extra,capacity_bytes:0,release_bytes:0,work:phase as u64+work};let fixed=|items,copy_bytes,work|OwnedWebpDemand{items,copy_bytes,capacity_bytes:0,release_bytes:0,work};
        match &self.phase{
            Phase::Prelude(Some(c)) if c.outcome().is_none()=>fixed(4,4096,7),Phase::Prelude(_)=>large(5,4096,4),
            Phase::WorkspaceInput(_)=>large(4,size_of::<OwnedWebpWorkspace>()*2+1024,4),
            Phase::Workspace(Some(c)) if !c.ready()=>OwnedWebpDemand{items:3,copy_bytes:1024,capacity_bytes:c.next_capacity_demand(),release_bytes:0,work:3},Phase::Workspace(_)=>large(5,size_of::<OwnedWebpWorkspace>()*2+1024,4),
            Phase::TablesInput{..}=>large(5,2*size_of::<OwnedHuffmanSet>()+1024,(2*size_of::<OwnedHuffmanSet>()+1024) as u64),
            Phase::Tables(Some(c)) if c.outcome().is_none()=>{let(i,b,w)=c.next_demand();fixed(i+1,b+128,w+1)},Phase::Tables(_)=>large(10,2*size_of::<OwnedHuffmanSet>()+5*table+1024,(2*size_of::<OwnedHuffmanSet>()+5*table+1024) as u64),
            Phase::OutputInput{..}=>large(8,3*size_of::<Tables>()+2*size_of::<OwnedOutputWorkspace>()+4096,(3*size_of::<Tables>()+2*size_of::<OwnedOutputWorkspace>()+4096) as u64),
            Phase::Output{owner:Some(c),inverse} if !c.complete()=>if *inverse{fixed(2,1024,5)}else{let(i,b,w)=c.next_demand();fixed(i+1,b+128,w+1)},
            Phase::Output{owner:Some(c),inverse:false} if c.complete()&&self.info.is_some_and(|i|i.subtract_green)=>fixed(2,1024,2),Phase::Output{..}=>large(7,2*size_of::<OwnedOutputWorkspace>()+size_of::<Tables>()+4096,(2*size_of::<OwnedOutputWorkspace>()+size_of::<Tables>()+4096) as u64),
            Phase::Cleanup{source,cache,tables,index} if *index<(if self.retiring{14}else{12})=>{let released=match *index{0=>source.as_ref().map_or(0,Vec::capacity),1..=5=>self.rosters[usize::from(*index-1)].as_ref().map_or(0,Vec::capacity),6=>cache.as_ref().map_or(0,|v|v.capacity()*4),12=>self.pixels.as_ref().map_or(0,|v|v.capacity()*4),13=>self.output.as_ref().map_or(0,Vec::capacity),_=>0};let copy=if (7..=11).contains(index)&&tables[usize::from(*index-7)].is_some(){table}else{size_of::<Vec<u8>>()+16};OwnedWebpDemand{items:2,copy_bytes:copy+128,capacity_bytes:0,release_bytes:released,work:copy as u64+1}},
            Phase::Cleanup{..}=>large(3,1024,3),Phase::TransferInput=>large(5,1024,4),
            Phase::Transfer(Some(c)) if !c.copied()=>fixed(3,1024,6),Phase::Transfer(Some(c)) if !c.source_retired()=>OwnedWebpDemand{items:2,copy_bytes:1024,capacity_bytes:0,release_bytes:c.next_release_demand(),work:2},Phase::Transfer(_)=>large(4,1024,3),Phase::Ready(_)|Phase::Transferred|Phase::Retired=>fixed(0,0,0),
        }
    }
    /// ▶️ Pays one child turn or one phase and cleanup handoff.
    pub fn advance(&mut self,cancelled:bool,effect:&mut RetainedAllocationEffect<'_>)->Result<Result<Option<OwnedWebpTurn>,OwnedWebpError>,ValueError>{
        if cancelled{return Ok(Err(OwnedWebpError::Cancelled));}if let Some(error)=self.failure{return Ok(Err(error));}if self.complete(){return Ok(Ok(None));}let demand=self.next_demand();let grant=effect.grant();if grant.maximum_items<demand.items||grant.maximum_copy_bytes<demand.copy_bytes||grant.maximum_capacity_bytes<demand.capacity_bytes||grant.maximum_release_bytes<demand.release_bytes||grant.maximum_depth<1||effect.remaining_work_units()?<demand.work||!effect.performed(1)?{return Ok(Ok(None));}
        let phase_bytes=2*size_of::<Phase>();let mut progress=RetainedCloneProgress{copied_items:1,copied_bytes:128,..Default::default()};let mut next=None;let mut error=None;
        macro_rules! paid{($p:expr)=>{{let p=$p;progress.copied_items+=p.copied_items;progress.copied_bytes+=p.copied_bytes;progress.retained_capacity_bytes+=p.retained_capacity_bytes;progress.released_bytes+=p.released_bytes;}}}macro_rules! transfer{()=>{{if !effect.performed(phase_bytes as u64)?{return Err(ValueError::invariant("funded WebP phase transfer stalled"));}progress.copied_bytes+=phase_bytes;}}}
        match &mut self.phase{
            Phase::Prelude(slot)=>{let child=slot.as_mut().expect("prelude");if let Some(result)=child.outcome(){match result{Err(e)=>error=Some(OwnedWebpError::Prelude(e)),Ok(info)=>{self.info=Some(info);match OwnedWebpPrelude::take_source(slot,false,effect)?{Ok(Some((source,p)))=>{paid!(p);transfer!();next=Some(Phase::WorkspaceInput(Some(source)));},Ok(None)=>return Err(ValueError::invariant("funded prelude handoff stalled")),Err(e)=>error=Some(OwnedWebpError::Prelude(e))}}}}else{match child.advance(false,effect)?{Ok(Some(turn))=>paid!(turn.progress),Ok(None)=>return Err(ValueError::invariant("funded prelude turn stalled")),Err(e)=>error=Some(OwnedWebpError::Prelude(e))}}},
            Phase::WorkspaceInput(source)=>match OwnedWebpWorkspace::admit(source,self.info.expect("prelude result"),self.maximum_pixels,self.maximum_workspace_bytes,false,effect)?{Ok(Some((owner,p)))=>{paid!(p);transfer!();next=Some(Phase::Workspace(Some(owner)));},Ok(None)=>return Err(ValueError::invariant("funded workspace admission stalled")),Err(e)=>error=Some(OwnedWebpError::Workspace(e))},
            Phase::Workspace(slot)=>if slot.as_ref().expect("workspace").ready(){match OwnedWebpWorkspace::finish(slot,false,effect)?{Ok(Some((parts,p)))=>{paid!(p);self.info=Some(parts.info);self.pixels=Some(parts.pixels);self.cache=parts.cache;self.output=Some(parts.output);transfer!();next=Some(Phase::TablesInput{source:Some(parts.source),rosters:Some(parts.rosters)});},Ok(None)=>return Err(ValueError::invariant("funded workspace handoff stalled")),Err(e)=>error=Some(OwnedWebpError::Workspace(e))}}else{match slot.as_mut().unwrap().advance(false,effect)?{Ok(Some(p))=>paid!(p),Ok(None)=>return Err(ValueError::invariant("funded workspace turn stalled")),Err(e)=>error=Some(OwnedWebpError::Workspace(e))}},
            Phase::TablesInput{source,rosters}=>match OwnedHuffmanSet::admit(source,rosters,self.info.expect("prelude result"),false,effect)?{Ok(Some((set,p)))=>{paid!(p);transfer!();next=Some(Phase::Tables(Some(set)));},Ok(None)=>return Err(ValueError::invariant("funded Huffman set admission stalled")),Err(e)=>error=Some(OwnedWebpError::Tables(e))},
            Phase::Tables(slot)=>if let Some(result)=slot.as_ref().expect("Huffman set").outcome(){match result{Err(e)=>error=Some(OwnedWebpError::Tables(e)),Ok(())=>match OwnedHuffmanSet::finish(slot,false,effect)?{Ok(Some((parts,p)))=>{paid!(p);let [a,b,c,d,e]=parts.rosters;self.rosters=[Some(a),Some(b),Some(c),Some(d),Some(e)];transfer!();next=Some(Phase::OutputInput{source:Some(parts.source),tables:Some(parts.tables),next:parts.next});},Ok(None)=>return Err(ValueError::invariant("funded Huffman set handoff stalled")),Err(e)=>error=Some(OwnedWebpError::Tables(e))}}}else{match slot.as_mut().unwrap().advance(false,effect)?{Ok(Some(turn))=>paid!(turn.progress),Ok(None)=>return Err(ValueError::invariant("funded Huffman set turn stalled")),Err(e)=>error=Some(OwnedWebpError::Tables(e))}},
            Phase::OutputInput{source,tables,next:at}=>{let info=self.info.expect("prelude result");let features=LiteralFeatures{transforms:false,cache_bits:info.cache_bits,meta_groups:1};match OwnedOutputWorkspace::admit(source,info.payload_start,info.payload_end,*at,tables,&mut self.pixels,&mut self.cache,info.header.width,info.header.height,self.maximum_pixels,features,false,effect)?{Ok(Some((owner,p)))=>{paid!(p);transfer!();next=Some(Phase::Output{owner:Some(owner),inverse:false});},Ok(None)=>return Err(ValueError::invariant("funded output workspace admission stalled")),Err(e)=>error=Some(OwnedWebpError::Output(e))}},
            Phase::Output{owner,inverse}=>{let child=owner.as_mut().expect("output workspace");if child.complete(){if self.info.expect("prelude result").subtract_green&&!*inverse{match child.begin_subtract_green(false,effect)?{Ok(Some(p))=>{paid!(p);*inverse=true;},Ok(None)=>return Err(ValueError::invariant("funded inverse admission stalled")),Err(e)=>error=Some(OwnedWebpError::Output(e))}}else{match OwnedOutputWorkspace::finish(owner,false,effect)?{Ok(Some((parts,p)))=>{paid!(p);self.pixels=Some(parts.pixels);transfer!();next=Some(Phase::Cleanup{source:Some(parts.source),cache:parts.cache,tables:parts.tables.map(Some),index:0});},Ok(None)=>return Err(ValueError::invariant("funded output workspace handoff stalled")),Err(e)=>error=Some(OwnedWebpError::Output(e))}}}else{let turn=if *inverse{child.advance_subtract_green(false,effect)?}else{child.advance(false,effect)?};match turn{Ok(Some(turn))=>{paid!(turn.progress);if let Some(e)=turn.failure{error=Some(OwnedWebpError::Output(e));}},Ok(None)=>return Err(ValueError::invariant("funded output workspace turn stalled")),Err(e)=>error=Some(OwnedWebpError::Output(e))}}},
            Phase::Cleanup{source,cache,tables,index}=>{if *index==(if self.retiring{14}else{12}){transfer!();next=Some(if self.retiring{Phase::Retired}else{Phase::TransferInput});}else{let released=demand.release_bytes;let copy=if (7..=11).contains(index)&&tables[usize::from(*index-7)].is_some(){size_of::<Vp8lHuffman<'static>>()}else{size_of::<Vec<u8>>()+16};if !effect.performed(copy as u64)?{return Err(ValueError::invariant("funded WebP cleanup stalled"));}match *index{0=>drop(source.take()),1..=5=>drop(self.rosters[usize::from(*index-1)].take()),6=>drop(cache.take()),7..=11=>drop(tables[usize::from(*index-7)].take()),12=>drop(self.pixels.take()),_=>drop(self.output.take())}*index+=1;progress.copied_items+=1;progress.copied_bytes+=copy;progress.released_bytes+=released;}},
            Phase::TransferInput=>match RgbaTransfer::admit(&mut self.pixels,&mut self.output,false,effect)?{Ok(Some((transfer,p)))=>{paid!(p);transfer!();next=Some(Phase::Transfer(Some(transfer)));},Ok(None)=>return Err(ValueError::invariant("funded RGBA admission stalled")),Err(e)=>error=Some(OwnedWebpError::Transfer(e))},
            Phase::Transfer(slot)=>{let child=slot.as_mut().expect("RGBA transfer");if !child.copied(){match child.advance(false,effect)?{Ok(Some(p))=>paid!(p),Ok(None)=>return Err(ValueError::invariant("funded RGBA copy stalled")),Err(e)=>error=Some(OwnedWebpError::Transfer(e))}}else if !child.source_retired(){match child.retire_source(false,effect)?{Ok(Some(p))=>paid!(p),Ok(None)=>return Err(ValueError::invariant("funded RGBA retirement stalled")),Err(e)=>error=Some(OwnedWebpError::Transfer(e))}}else{match child.take_result(false,effect)?{Ok(Some((bytes,p)))=>{paid!(p);transfer!();next=Some(Phase::Ready(Some(bytes)));},Ok(None)=>return Err(ValueError::invariant("funded RGBA handoff stalled")),Err(e)=>error=Some(OwnedWebpError::Transfer(e))}}},
            Phase::Ready(_)|Phase::Transferred|Phase::Retired=>return Ok(Ok(None)),
        }
        if let Some(phase)=next{self.phase=phase;}if let Some(e)=error{self.failure=Some(e);}Ok(Ok(Some(OwnedWebpTurn{progress,complete:self.complete(),failure:self.failure})))
    }
    /// ♻️ Starts cancellation or retirement without releasing any allocation.
    pub fn begin_retire(&mut self,cancelled:bool,effect:&mut RetainedAllocationEffect<'_>)->Result<Result<Option<RetainedCloneProgress>,OwnedWebpError>,ValueError>{
        if cancelled{return Ok(Err(OwnedWebpError::Cancelled));}if self.retiring{return Ok(Err(OwnedWebpError::NotReady));}let bytes=size_of::<bool>();let grant=effect.grant();if grant.maximum_items<1||grant.maximum_copy_bytes<bytes||grant.maximum_depth<1||effect.remaining_work_units()?<1||!effect.performed(1)?{return Ok(Ok(None));}self.retiring=true;Ok(Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})))
    }
    pub fn retired(&self)->bool{matches!(&self.phase,Phase::Retired)&&self.rosters.iter().all(Option::is_none)&&self.pixels.is_none()&&self.cache.is_none()&&self.output.is_none()}
    fn retirement_phase_empty(&self)->bool{match &self.phase{Phase::Prelude(slot)=>slot.is_none(),Phase::WorkspaceInput(slot)=>slot.is_none(),Phase::Workspace(slot)=>slot.is_none(),Phase::TablesInput{source,rosters}=>source.is_none()&&rosters.is_none(),Phase::Tables(slot)=>slot.is_none(),Phase::OutputInput{source,tables,..}=>source.is_none()&&tables.is_none(),Phase::Output{owner,..}=>owner.is_none(),Phase::Cleanup{source,cache,tables,..}=>source.is_none()&&cache.is_none()&&tables.iter().all(Option::is_none),Phase::TransferInput=>true,Phase::Transfer(slot)=>slot.is_none(),Phase::Ready(slot)=>slot.is_none(),Phase::Transferred|Phase::Retired=>true}}
    /// 📏️ Quotes one in-place cleanup action compatible with a one-item retirement grant.
    pub(crate) fn retire_one_demand(&self)->crate::job::retire_one::Quote{
        use crate::job::retire_one::{Quote,vector,option_vector,inline};
        if !matches!(&self.phase,Phase::Retired){if self.retirement_phase_empty(){let copy=2*size_of::<Phase>();return Quote{copy,release:0,work:copy as u64};}
            return match &self.phase{
                Phase::Prelude(slot)=>{let c=slot.as_ref().unwrap();if !c.retirement_empty(){c.retirement_demand()}else{inline(slot)}},
                Phase::WorkspaceInput(slot)=>option_vector(slot),
                Phase::Workspace(slot)=>{let c=slot.as_ref().unwrap();if !c.retirement_started(){Quote{copy:size_of::<bool>(),release:0,work:1}}else if !c.retired(){Quote{copy:size_of::<Vec<u8>>()+size_of::<u8>(),release:c.next_retire_release(),work:1}}else{inline(slot)}},
                Phase::TablesInput{source,rosters}=>if source.is_some(){option_vector(source)}else if let Some(rows)=rosters.as_ref(){if let Some(row)=rows.iter().find(|r|r.capacity()!=0){vector(row)}else{inline(rosters)}}else{unreachable!()},
                Phase::Tables(slot)=>{let c=slot.as_ref().unwrap();if !c.retirement_empty(){c.retirement_demand()}else{inline(slot)}},
                Phase::OutputInput{source,tables,..}=>if source.is_some(){option_vector(source)}else{inline(tables)},
                Phase::Output{owner,..}=>{let c=owner.as_ref().unwrap();if !c.retirement_empty(){c.retirement_demand()}else{inline(owner)}},
                Phase::Cleanup{source,cache,tables,..}=>if source.is_some(){option_vector(source)}else if cache.is_some(){option_vector(cache)}else{inline(tables.iter().find(|t|t.is_some()).unwrap())},
                Phase::Transfer(slot)=>{let c=slot.as_ref().unwrap();if !c.retirement_empty(){c.retirement_demand()}else{inline(slot)}},Phase::Ready(slot)=>option_vector(slot),Phase::TransferInput|Phase::Transferred|Phase::Retired=>unreachable!(),
            };}
        if let Some(slot)=self.rosters.iter().find(|v|v.is_some()){return option_vector(slot);}if self.pixels.is_some(){return option_vector(&self.pixels);}if self.cache.is_some(){return option_vector(&self.cache);}if self.output.is_some(){return option_vector(&self.output);}Quote{copy:0,release:0,work:0}
    }
    /// 🧹️ Retires exactly one nested buffer or cold owner without widening the caller's grant.
    pub(crate) fn retire_one(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<RetainedCloneProgress>,ValueError>{
        use crate::job::retire_one::{admits,release_vec,release_option_vec,release_inline};if !self.retiring||self.retired(){return Ok(None);}
        if !matches!(&self.phase,Phase::Retired){if self.retirement_phase_empty(){let q=self.retire_one_demand();if !admits(q,effect)?||!effect.performed(q.work)?{return Ok(None);}self.phase=Phase::Retired;return Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:q.copy,..Default::default()}));}
            return match &mut self.phase{
                Phase::Prelude(slot)=>{let c=slot.as_mut().unwrap();if !c.retirement_empty(){c.retire_one(effect)}else{release_inline(slot,effect)}},Phase::WorkspaceInput(slot)=>release_option_vec(slot,effect),
                Phase::Workspace(slot)=>{let c=slot.as_mut().unwrap();if !c.retirement_started(){match c.begin_retire(false,effect)?{Ok(p)=>Ok(p),Err(_)=>Err(ValueError::invariant("workspace retirement start refused"))}}else if !c.retired(){match c.retire(false,effect)?{Ok(p)=>Ok(p),Err(_)=>Err(ValueError::invariant("workspace retirement refused"))}}else{release_inline(slot,effect)}},
                Phase::TablesInput{source,rosters}=>if source.is_some(){release_option_vec(source,effect)}else if let Some(rows)=rosters.as_mut(){if let Some(row)=rows.iter_mut().find(|r|r.capacity()!=0){release_vec(row,effect)}else{release_inline(rosters,effect)}}else{unreachable!()},
                Phase::Tables(slot)=>{let c=slot.as_mut().unwrap();if !c.retirement_empty(){c.retire_one(effect)}else{release_inline(slot,effect)}},Phase::OutputInput{source,tables,..}=>if source.is_some(){release_option_vec(source,effect)}else{release_inline(tables,effect)},
                Phase::Output{owner,..}=>{let c=owner.as_mut().unwrap();if !c.retirement_empty(){c.retire_one(effect)}else{release_inline(owner,effect)}},
                Phase::Cleanup{source,cache,tables,..}=>if source.is_some(){release_option_vec(source,effect)}else if cache.is_some(){release_option_vec(cache,effect)}else{release_inline(tables.iter_mut().find(|t|t.is_some()).unwrap(),effect)},
                Phase::Transfer(slot)=>{let c=slot.as_mut().unwrap();if !c.retirement_empty(){c.retire_one(effect)}else{release_inline(slot,effect)}},Phase::Ready(slot)=>release_option_vec(slot,effect),Phase::TransferInput|Phase::Transferred|Phase::Retired=>unreachable!(),
            };}
        if let Some(slot)=self.rosters.iter_mut().find(|v|v.is_some()){return release_option_vec(slot,effect);}if self.pixels.is_some(){return release_option_vec(&mut self.pixels,effect);}if self.cache.is_some(){return release_option_vec(&mut self.cache,effect);}if self.output.is_some(){return release_option_vec(&mut self.output,effect);}Ok(None)
    }
    /// 📏️ Quotes the next recovery, allocation release or final phase transfer.
    pub fn retire_demand(&self)->OwnedWebpDemand{
        let phase=2*size_of::<Phase>();let fixed=|items,copy_bytes,release_bytes,work|OwnedWebpDemand{items,copy_bytes,capacity_bytes:0,release_bytes,work};let transition=|items,extra:usize,work:u64|fixed(items,phase+extra,0,phase as u64+work);
        match &self.phase{
            Phase::Prelude(_)=>transition(4,4096,4),Phase::WorkspaceInput(_)|Phase::TablesInput{..}|Phase::OutputInput{..}|Phase::TransferInput|Phase::Ready(_)|Phase::Transferred=>transition(2,1024,2),
            Phase::Workspace(Some(owner)) if !owner.retirement_started()=>fixed(2,1024,0,2),Phase::Workspace(Some(owner)) if !owner.retired()=>fixed(2,1024,owner.next_retire_release(),2),Phase::Workspace(_)=>transition(2,1024,2),
            Phase::Tables(Some(owner)) if owner.has_child()=>{let bytes=size_of::<crate::huffman::description::OwnedHuffmanDescription>()+2*size_of::<Vec<u8>>()+512;fixed(5,bytes,0,bytes as u64+2)},Phase::Tables(_)=>{let extra=size_of::<OwnedHuffmanSet>()+size_of::<super::tables::OwnedHuffmanSetAborted>()+2048;transition(9,extra,extra as u64+2)},
            Phase::Output{..}=>{let extra=size_of::<Option<OwnedOutputWorkspace>>()+size_of::<crate::entropy::output::workspace::OwnedOutputParts>()+2048;transition(6,extra,extra as u64+2)},
            Phase::Cleanup{..}=>self.next_demand(),Phase::Transfer(_)=>transition(5,2048,4),Phase::Retired=>fixed(0,0,0,0),
        }
    }
    /// 🧹️ Recovers one active phase or retires one allocation under the quoted grant.
    pub fn retire_step(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<RetainedCloneProgress>,ValueError>{
        if !self.retiring||self.retired(){return Ok(None);}if matches!(&self.phase,Phase::Cleanup{..}){let failure=self.failure.take();let result=self.advance(false,effect);self.failure=failure;return match result?{Ok(Some(turn))=>Ok(Some(turn.progress)),Ok(None)=>Ok(None),Err(_)=>Err(ValueError::invariant("WebP cleanup phase refused"))};}
        let demand=self.retire_demand();let grant=effect.grant();if grant.maximum_items<demand.items||grant.maximum_copy_bytes<demand.copy_bytes||grant.maximum_release_bytes<demand.release_bytes||grant.maximum_depth<1||effect.remaining_work_units()?<demand.work||!effect.performed(1)?{return Ok(None);}let phase_bytes=2*size_of::<Phase>();let mut progress=RetainedCloneProgress{copied_items:1,copied_bytes:128,..Default::default()};let mut next=None;
        macro_rules! paid{($p:expr)=>{{let p=$p;progress.copied_items+=p.copied_items;progress.copied_bytes+=p.copied_bytes;progress.retained_capacity_bytes+=p.retained_capacity_bytes;progress.released_bytes+=p.released_bytes;}}}macro_rules! transfer{()=>{{if !effect.performed(phase_bytes as u64)?{return Err(ValueError::invariant("funded WebP recovery transfer stalled"));}progress.copied_bytes+=phase_bytes;}}}
        match &mut self.phase{
            Phase::Prelude(slot)=>match OwnedWebpPrelude::take_source(slot,false,effect)?{Ok(Some((source,p)))=>{paid!(p);transfer!();next=Some(Phase::Cleanup{source:Some(source),cache:None,tables:[const{None};5],index:0});},_=>return Err(ValueError::invariant("funded prelude recovery stalled"))},
            Phase::WorkspaceInput(source)=>{let source=source.take();transfer!();next=Some(Phase::Cleanup{source,cache:None,tables:[const{None};5],index:0});},
            Phase::Workspace(slot)=>{let owner=slot.as_mut().expect("workspace");if !owner.retirement_started(){match owner.begin_retire(false,effect)?{Ok(Some(p))=>paid!(p),_=>return Err(ValueError::invariant("funded workspace retirement start stalled"))}}else if !owner.retired(){match owner.retire(false,effect)?{Ok(Some(p))=>paid!(p),_=>return Err(ValueError::invariant("funded workspace retirement stalled"))}}else{transfer!();next=Some(Phase::Retired);}},
            Phase::TablesInput{source,rosters}=>{let [a,b,c,d,e]=rosters.take().expect("rosters");self.rosters=[Some(a),Some(b),Some(c),Some(d),Some(e)];let source=source.take();transfer!();next=Some(Phase::Cleanup{source,cache:self.cache.take(),tables:[const{None};5],index:0});},
            Phase::Tables(slot)=>{let owner=slot.as_mut().expect("table set");if owner.has_child(){match owner.recover_child(false,effect)?{Ok(Some(p))=>paid!(p),_=>return Err(ValueError::invariant("funded table child recovery stalled"))}}else{match OwnedHuffmanSet::abandon(slot,false,effect)?{Ok(Some((parts,p)))=>{paid!(p);self.rosters=parts.rosters;transfer!();next=Some(Phase::Cleanup{source:Some(parts.source),cache:self.cache.take(),tables:parts.tables,index:0});},_=>return Err(ValueError::invariant("funded table recovery stalled"))}}},
            Phase::OutputInput{source,tables,..}=>{let source=source.take();let tables=tables.take().expect("tables").map(Some);transfer!();next=Some(Phase::Cleanup{source,cache:self.cache.take(),tables,index:0});},
            Phase::Output{owner,..}=>match OwnedOutputWorkspace::abandon(owner,false,effect)?{Ok(Some((parts,p)))=>{paid!(p);self.pixels=Some(parts.pixels);transfer!();next=Some(Phase::Cleanup{source:Some(parts.source),cache:parts.cache,tables:parts.tables.map(Some),index:0});},_=>return Err(ValueError::invariant("funded output recovery stalled"))},
            Phase::TransferInput=>{transfer!();next=Some(Phase::Cleanup{source:None,cache:self.cache.take(),tables:[const{None};5],index:0});},
            Phase::Transfer(slot)=>match RgbaTransfer::abandon(slot,false,effect)?{Ok(Some(((pixels,output),p)))=>{paid!(p);self.pixels=pixels;self.output=output;transfer!();next=Some(Phase::Cleanup{source:None,cache:None,tables:[const{None};5],index:0});},_=>return Err(ValueError::invariant("funded RGBA recovery stalled"))},
            Phase::Ready(slot)=>{self.output=slot.take();transfer!();next=Some(Phase::Cleanup{source:None,cache:None,tables:[const{None};5],index:0});},
            Phase::Transferred=>{transfer!();next=Some(Phase::Retired);},Phase::Cleanup{..}|Phase::Retired=>unreachable!(),
        }
        if let Some(phase)=next{self.phase=phase;}Ok(Some(progress))
    }
    /// 📤️ Transfers byte pixels only after all intermediate workspace is retired.
    pub fn take_result(&mut self,cancelled:bool,effect:&mut RetainedAllocationEffect<'_>)->Result<Result<Option<(Vec<u8>,RetainedCloneProgress)>,OwnedWebpError>,ValueError>{
        if cancelled{return Ok(Err(OwnedWebpError::Cancelled));}let Phase::Ready(slot)=&mut self.phase else{return Ok(Err(OwnedWebpError::NotReady));};let bytes=2*size_of::<Option<Vec<u8>>>();let grant=effect.grant();if grant.maximum_items<2||grant.maximum_copy_bytes<bytes||grant.maximum_depth<1||effect.remaining_work_units()?<1||!effect.performed(1)?{return Ok(Ok(None));}let output=slot.take().expect("ready bytes");self.phase=Phase::Transferred;Ok(Ok(Some((output,RetainedCloneProgress{copied_items:2,copied_bytes:bytes,..Default::default()}))))
    }
}

/// ♻️ Controlled cursor that retires the owned job one funded item at a time.
pub struct OwnedWebpRetirement{owner:Option<OwnedWebpJob>}
impl semio_framework_value::retirement::RetireOwned for OwnedWebpJob{
    type RetirementCursor=OwnedWebpRetirement;
    fn retirement_seed(mut self)->Self::RetirementCursor{self.retiring=true;OwnedWebpRetirement{owner:Some(self)}}
    fn retirement_birth_bytes(&self)->Option<usize>{Some(size_of::<OwnedWebpRetirement>())}
    fn controlled_retirement_supported()->bool{true}
}
impl OwnedWebpRetirement{
    fn quote(&self)->crate::job::retire_one::Quote{match self.owner.as_ref(){None=>crate::job::retire_one::Quote{copy:0,release:0,work:0},Some(owner) if owner.retired()=>crate::job::retire_one::inline(&self.owner),Some(owner)=>owner.retire_one_demand()}}
    pub fn close_step(&mut self,_body:usize,effect:&mut RetainedAllocationEffect<'_>)->semio_framework_value::retirement::RetirementStep{
        use semio_framework_value::retirement::RetirementStep;
        let before=effect.performed_work();let result=match self.owner.as_mut(){None=>return RetirementStep::Complete(0),Some(owner) if owner.retired()=>crate::job::retire_one::release_inline(&mut self.owner,effect),Some(owner)=>owner.retire_one(effect)};
        match result{Ok(Some(progress))=>RetirementStep::Progress(progress,effect.performed_work()-before),Ok(None)=>RetirementStep::BudgetExhausted,Err(error)=>RetirementStep::Failure(error.into(),effect.performed_work()-before)}
    }
}
impl semio_framework_value::retirement::RetirementCursor for OwnedWebpRetirement{
    semio_framework_value::native_retirement_reply!();
    fn next_demand(&self,_body:usize)->Result<semio_framework_value::RetirementDemand,ValueError>{let q=self.quote();Ok(semio_framework_value::RetirementDemand{copy_bytes:q.copy,release_bytes:q.release,depth:usize::from(self.owner.is_some()),..Default::default()})}
    fn next_computational_work(&self,_body:usize)->Result<u64,ValueError>{Ok(self.quote().work)}
    fn terminal_is_empty(&self)->bool{self.owner.is_none()}
    fn next_close_byte_demand(&self)->Option<usize>{Some(self.quote().release)}
    fn next_work_byte_demand(&self)->Result<usize,ValueError>{Ok(self.quote().copy)}
    fn next_birth_bytes(&self,_body:usize)->Option<usize>{Some(0)}
    fn terminal_release_bytes(&self)->Option<usize>{Some(size_of::<Self>())}
}
