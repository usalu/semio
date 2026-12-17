//! 🚚 Candidate-owned window-independent scene lane.
use semio_framework_value::{RetainedCloneGrant,RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,ValueError,ValueRefusalKind};
use semio_s_artifact_draw_drawing_scene::identity::SceneIdentity;
use semio_ui_contract::window_resource::WINDOW_RESOURCE_MAX_BYTES;
const OFFSET:u64=0xcbf2_9ce4_8422_2325;
const PRIME:u64=0x0000_0100_0000_01b3;
const QUANTUM:usize=1024;
#[derive(Clone,Copy)]
pub struct LaneSegment{pub start:usize,pub end:usize,pub digest:u64}
semio_framework_value::artifact_retire_leaf!(LaneSegment);
impl semio_plugin::ScenePageSegment for LaneSegment {
 fn start(&self)->usize{self.start}
 fn end(&self)->usize{self.end}
 fn digest(&self)->u64{self.digest}
}
/// 🧺 Owns a funded lane and segment table until publication or controlled retirement.
pub struct OwnedLane{source:SceneIdentity,build:u64,lane:String,segments:Vec<LaneSegment>,start:usize,at:usize,end:usize,whole:u64,part:u64}
/// 👁️ A complete authenticated candidate lane, borrowed from its owner.
pub struct LaneView<'a>{pub lane:&'a str,pub segments:&'a [LaneSegment],pub digest:u64}
fn fault()->ValueError{ValueError::literal(ValueRefusalKind::InvariantViolated,"drawing.viewer.lane-invalid")}
impl OwnedLane{
 /// 🎟️ Moves already funded owners; capacity covers all segments including UTF-8 boundaries.
 pub fn admit(source:SceneIdentity,build:u64,lane:String,segments:Vec<LaneSegment>,grant:RetainedCloneGrant)->Result<(Self,RetainedCloneProgress),(String,Vec<LaneSegment>)>{
  let minimum=WINDOW_RESOURCE_MAX_BYTES.saturating_sub(3);
  let count=if lane.is_empty(){0}else{lane.len().div_ceil(minimum)};
  let bytes=std::mem::size_of::<Self>();
  if !source.matches(source)||build==0||minimum==0||lane.len()>u32::MAX as usize||count>semio_plugin::canvas2d_borrowed_page_segment_limit()||!segments.is_empty()||segments.capacity()<count||grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_copy_bytes<bytes{return Err((lane,segments))}
  let mut end=lane.len().min(WINDOW_RESOURCE_MAX_BYTES);while !lane.is_char_boundary(end){end-=1}
  Ok((Self{source,build,lane,segments,start:0,at:0,end,whole:OFFSET,part:OFFSET},RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()}))
 }
 fn valid(&self,source:SceneIdentity,build:u64)->bool{build!=0&&self.build==build&&self.source.matches(source)}
 /// ▶️ Pays at most 1024 byte folds, or one segment publication, per call.
 pub fn step(&mut self,source:SceneIdentity,build:u64,units:usize,grant:RetainedCloneGrant)->RetainedWorkOutcome{
  if !self.valid(source,build){return RetainedWorkOutcome{result:Err(fault()),work:0}}
  if self.ready(){return RetainedWorkOutcome{result:Ok(RetainedCloneStep::Complete(Default::default())),work:0}}
  let bytes=std::mem::size_of::<LaneSegment>()+3*std::mem::size_of::<usize>()+2*std::mem::size_of::<u64>();
  if units==0||grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_copy_bytes<bytes{return RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work:0}}
  let work=if self.at<self.end{let n=units.min(QUANTUM).min(self.end-self.at);for byte in &self.lane.as_bytes()[self.at..self.at+n]{self.whole=(self.whole^u64::from(*byte)).wrapping_mul(PRIME);self.part=(self.part^u64::from(*byte)).wrapping_mul(PRIME)}self.at+=n;n}else{
   self.segments.push(LaneSegment{start:self.start,end:self.end,digest:self.part});self.start=self.end;self.at=self.start;self.part=OFFSET;self.end=self.start.saturating_add(WINDOW_RESOURCE_MAX_BYTES).min(self.lane.len());while !self.lane.is_char_boundary(self.end){self.end-=1}1};
  RetainedWorkOutcome{result:Ok(if self.ready(){RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})}else{RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})}),work:work as u128}
 }
 pub fn ready(&self)->bool{self.start==self.lane.len()}
 /// 🔐 Refuses stale or partial output.
 pub fn view(&self,source:SceneIdentity,build:u64)->Option<LaneView<'_>>{(self.ready()&&self.valid(source,build)).then_some(LaneView{lane:&self.lane,segments:&self.segments,digest:self.whole})}
 /// ♻️ Returns both owners for separate controlled retirement.
 pub fn into_parts(self)->(String,Vec<LaneSegment>){(self.lane,self.segments)}
}

impl semio_framework_value::retirement::RetireOwned for OwnedLane {
 type RetirementCursor=<(String,Vec<LaneSegment>) as semio_framework_value::retirement::RetireOwned>::RetirementCursor;
 fn retirement_seed(self)->Self::RetirementCursor{semio_framework_value::retirement::RetireOwned::retirement_seed((self.lane,self.segments))}
 fn controlled_retirement_supported()->bool{true}
}
