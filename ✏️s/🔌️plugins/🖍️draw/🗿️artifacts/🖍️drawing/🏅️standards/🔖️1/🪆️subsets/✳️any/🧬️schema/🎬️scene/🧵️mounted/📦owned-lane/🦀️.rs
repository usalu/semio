//! 📦️ A funded immutable Canvas2d lane bound to one mounted scene generation.
use semio_framework_value::{RetainedWorkOutcome,ValueError,retained_clone::{RetainedCloneGrant,RetainedCloneProgress,RetainedCloneStep}};
use semio_s_artifact_draw_drawing_scene::identity::SceneIdentity;

pub(super) type SceneLaneBytes = semio_framework_value::paged::PagedBytes<{ usize::MAX }>;
const OFFSET:u64=0xcbf2_9ce4_8422_2325;
const PRIME:u64=0x0000_0100_0000_01b3;
const SEGMENT_BYTES:usize=semio_ui_contract::window_resource::WINDOW_RESOURCE_MAX_BYTES;
const MIN_SEGMENT_BYTES:usize=SEGMENT_BYTES-3;

/// 🧩️ One contiguous UTF-8 resource segment and its original FNV-1a digest.
#[derive(semio_framework_value::RetireOwned)]
pub struct LaneSegment{start:usize,end:usize,digest:u64}
impl semio_plugin::ScenePageSegment for LaneSegment{
 fn start(&self)->usize{self.start}
 fn end(&self)->usize{self.end}
 fn digest(&self)->u64{self.digest}
}

/// 👁️ A complete lane borrowed from its authenticated mounted owner.
pub struct LaneView<'a>{pub lane:&'a SceneLaneBytes,pub digest:u64,pub segments:&'a [LaneSegment]}

/// 🔐️ Retains the exact text while bounded turns prepare its resource digests.
#[derive(semio_framework_value::RetireOwned)]
pub(super) struct OwnedLane{
 instance:u32,base:u64,generation:u64,revision0:u64,revision1:u64,revision2:u64,revision3:u64,job:u64,
 lane:SceneLaneBytes,segments:Vec<LaneSegment>,position:usize,start:usize,end:usize,digest:u64,segment_digest:u64,complete:bool,
}
fn revision(id:SceneIdentity)->[u64;4]{std::array::from_fn(|i|u64::from_le_bytes(id.revision[i*8..i*8+8].try_into().unwrap()))}
fn segment_end(length: usize, start: usize) -> usize { start.saturating_add(MIN_SEGMENT_BYTES).min(length) }
impl OwnedLane{
 pub(super) fn admit(id:SceneIdentity,job:u64,lane:SceneLaneBytes,segments:Vec<LaneSegment>,grant:RetainedCloneGrant)->Result<(Self,RetainedCloneProgress),(SceneLaneBytes,Vec<LaneSegment>)>{
  let count=lane.len().div_ceil(MIN_SEGMENT_BYTES);let bytes=std::mem::size_of::<Self>();
  if id.instance==0||job==0||lane.is_empty()||lane.len()>u32::MAX as usize||count>semio_plugin::canvas2d_borrowed_page_segment_limit(1)||!segments.is_empty()||segments.capacity()<count||grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_copy_bytes<bytes{return Err((lane,segments))}
  let [revision0,revision1,revision2,revision3]=revision(id);let end=segment_end(lane.len(),0);
  Ok((Self{instance:id.instance,base:id.base,generation:id.generation,revision0,revision1,revision2,revision3,job,lane,segments,position:0,start:0,end,digest:OFFSET,segment_digest:OFFSET,complete:false},RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()}))
 }
 fn matches(&self,id:SceneIdentity,job:u64)->bool{let r=revision(id);id.instance!=0&&self.instance==id.instance&&self.base==id.base&&self.generation==id.generation&&[self.revision0,self.revision1,self.revision2,self.revision3]==r&&self.job==job}
 pub(super) fn ready(&self)->bool{self.complete}
 pub(super) fn segment_count(&self)->usize{self.segments.len()}
 pub(super) fn view(&self,id:SceneIdentity,job:u64)->Option<LaneView<'_>>{(self.complete&&self.matches(id,job)).then_some(LaneView{lane:&self.lane,digest:self.digest,segments:&self.segments})}
 pub(super) fn rebind(&mut self,old:SceneIdentity,old_job:u64,new:SceneIdentity,new_job:u64)->bool{
  if !self.complete||!self.matches(old,old_job)||new.instance!=old.instance||new_job==0{return false}
  let [a,b,c,d]=revision(new);self.instance=new.instance;self.base=new.base;self.generation=new.generation;self.revision0=a;self.revision1=b;self.revision2=c;self.revision3=d;self.job=new_job;true
 }
    pub(super) fn step(
        &mut self,
        identity: SceneIdentity,
        job: u64,
        units: usize,
        grant: RetainedCloneGrant,
    ) -> RetainedWorkOutcome<RetainedCloneStep, ValueError> {
        let pending = || RetainedWorkOutcome {
            result: Ok(RetainedCloneStep::Progress(Default::default())),
            work: 0,
        };
        let refused = |error| RetainedWorkOutcome { result: Err(error), work: 0 };
        if !self.matches(identity, job) {
            return refused(ValueError::invariant("drawing.viewer.lane-identity"));
        }
        if self.complete {
            return RetainedWorkOutcome {
                result: Ok(RetainedCloneStep::Complete(Default::default())),
                work: 0,
            };
        }

        let bytes = self.lane.retained_bytes();
        let depth = match bytes.next_get_depth_demand(self.position) {
            Ok(depth) => depth,
            Err(error) => return refused(error.into()),
        };
        let lookup = match bytes.get_source_work_demand(self.position) {
            Ok(lookup) => usize::try_from(lookup).unwrap_or(usize::MAX),
            Err(error) => return refused(error.into()),
        };
        let base = std::mem::size_of::<usize>() + 2 * std::mem::size_of::<u64>();
        let boundary = 2 * std::mem::size_of::<usize>()
            + std::mem::size_of::<bool>() + std::mem::size_of::<LaneSegment>();
        let limit = units.saturating_sub(lookup);
        let might_end = self.position.saturating_add(limit) >= self.end;
        let demand = base + if might_end { boundary } else { 0 };
        if limit == 0 || grant.maximum_items == 0 || grant.maximum_depth < depth.max(1)
            || grant.maximum_copy_bytes < demand
        {
            return pending();
        }
        let Some(page) = bytes.contiguous_at(self.position) else {
            return RetainedWorkOutcome {
                result: Err(ValueError::invariant("drawing.viewer.lane-source-missing")),
                work: lookup as u128,
            };
        };

        let mut work = lookup as u128;
        let mut ended = false;
        for &byte in page.iter().take(limit) {
            work += 1;
            if self.position >= self.end && byte & 0xC0 != 0x80 {
                ended = true;
                break;
            }
            self.digest = (self.digest ^ u64::from(byte)).wrapping_mul(PRIME);
            if self.start != 0 {
                self.segment_digest = (self.segment_digest ^ u64::from(byte)).wrapping_mul(PRIME);
            }
            self.position += 1;
        }
        if self.start == 0 {
            self.segment_digest = self.digest;
        }
        ended |= self.position == self.lane.len();
        if ended {
            self.segments.push(LaneSegment {
                start: self.start, end: self.position, digest: self.segment_digest,
            });
            self.start = self.position;
            self.segment_digest = OFFSET;
            self.complete = self.position == self.lane.len();
            if !self.complete {
                self.end = segment_end(self.lane.len(), self.start);
            }
        }
        let progress = RetainedCloneProgress {
            copied_items: 1,
            copied_bytes: base + if ended { boundary } else { 0 },
            ..Default::default()
        };
        RetainedWorkOutcome {
            result: Ok(if self.complete { RetainedCloneStep::Complete(progress) } else { RetainedCloneStep::Progress(progress) }),
            work,
        }
    }
}

#[cfg(test)]
mod tests{
 use super::*;
 use semio_plugin::ScenePageSegment;
 fn identity()->SceneIdentity{SceneIdentity{instance:1,base:2,generation:3,revision:[4;32]}}
 fn grant()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:usize::MAX,maximum_copy_bytes:usize::MAX,maximum_capacity_bytes:usize::MAX,maximum_release_bytes:usize::MAX,maximum_depth:usize::MAX}}
 #[test]
 fn digest_and_boundaries_are_funded_and_identity_bound(){
  let mut short=OwnedLane::admit(identity(),9,SceneLaneBytes::try_from_slice(b"hello").unwrap(),Vec::with_capacity(1),grant()).ok().unwrap().0;while !short.ready(){assert!(short.step(identity(),9,32,grant()).result.is_ok());}assert_eq!(short.view(identity(),9).unwrap().digest,0xa430_d846_80aa_bd0b);
  let input=format!("{}🙂é","a".repeat(SEGMENT_BYTES-1));let count=input.len().div_ceil(MIN_SEGMENT_BYTES);let mut lane=OwnedLane::admit(identity(),9,SceneLaneBytes::try_from_slice(input.as_bytes()).unwrap(),Vec::with_capacity(count),grant()).ok().unwrap().0;
  assert!(lane.view(identity(),9).is_none());
  let denied=lane.step(identity(),9,10,RetainedCloneGrant::default());assert_eq!(denied.work,0);
  while !lane.ready(){let turn=lane.step(identity(),9,1024,grant());assert!(turn.result.is_ok());}
  let view=lane.view(identity(),9).unwrap();let mut position=0;
  for segment in view.segments{assert_eq!(segment.start(),position);assert!(input.is_char_boundary(segment.end()));assert!(segment.end()-segment.start()<=SEGMENT_BYTES);let digest=semio_ui_contract::window_resource::WindowResource::new("w","k",&input[segment.start()..segment.end()]).unwrap().digest;assert_eq!(segment.digest(),digest);position=segment.end();}
  assert_eq!(position,view.lane.len());assert!(lane.view(identity(),10).is_none());let mut newer=identity();newer.generation+=1;assert!(!lane.rebind(newer,9,identity(),10));assert!(lane.rebind(identity(),9,newer,10));assert!(lane.view(newer,10).is_some());
 }
}
