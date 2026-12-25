//! 🧳️ Bitmap decisions and exact inverses advance one authored row at a time.
use crate::{BitmapMutation as M, diff::*};
use crate::schema::snapshot::*;
use mutations::restore_pins::RestorePins;
use mutations::restrict_pixels::RestrictPixels;
use crate::standards::v1::subsets::any::schema::mutations as mutations;
use protocol::{RetainedMutation, RetainedMutationPreparation, RetainedMutationDecision, RetainedMutationCloseContext};
use protocol::{retained_conclude as conclude, retained_polled as polled, RetainedDone as Done, RetainedFlight as Flight, RetainedReply as Reply};
use protocol::retained_routed;
use semio_framework_value::{OriginalRetirementCloseLoan,RetainedAllocationEffect,RetainedWorkOutcome,RetirementPollExit,ValueError,ValueRefusalKind,RetirementDemand,retained_clone::{RetainedCloneGrant,RetainedCloneRef,RetainedCloneProgress,RetainedCloneStep,RetainedCloneClose}};
use semio_framework_value_factory::vector::FactoryVectorRetirement;
use std::mem::{ManuallyDrop,size_of};

fn demand(copy_bytes:usize,capacity_bytes:usize)->RetirementDemand{RetirementDemand{copy_bytes,capacity_bytes,depth:1,..Default::default()}}
fn fits(d:RetirementDemand,effect:&RetainedAllocationEffect<'_>)->bool{protocol::retained_mutation_demand_fits(d,effect.grant())}
fn receipt(d:RetirementDemand)->RetainedCloneProgress{RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,retained_capacity_bytes:d.capacity_bytes,..Default::default()}}
fn allocate<T>(count:usize,effect:&mut RetainedAllocationEffect<'_>)->Result<Vec<T>,ValueError>{let bytes=semio_framework_value::retained_clone::allocation::backing::exact_vector_bytes::<T>(count)?;if bytes>0{if effect.actual().is_some(){return Err(ValueError::invariant("bitmap allocation marker is occupied"));}*effect.actual()=Some(0);}let rows=semio_framework_value::retained_clone::allocation::backing::allocate_exact_vector::<T>(count)?;if bytes>0{*effect.actual()=Some(bytes);}Ok(rows)}
fn paid_pin_key(x:u32,y:u32,effect:&mut RetainedAllocationEffect<'_>)->Result<String,ValueError>{use std::fmt::Write;let mut key=String::from_utf8(allocate(21,effect)?).map_err(|_|ValueError::invariant("bitmap pin key is not UTF-8"))?;write!(&mut key,"{x}:{y}").map_err(|_|ValueError::invariant("bitmap pin key formatting failed"))?;Ok(key)}
fn refusal()->ValueError{ValueError::literal(ValueRefusalKind::InvalidValue,"Invalid bitmap mutation source or payload")}
fn cells(p:&BitmapSnapshot)->usize{p.input.width as usize*p.input.height as usize}
fn assigns(m:&M)->bool{matches!(m,M::PinSolution(_)|M::RestorePins(_))}
fn output_rect(p:&BitmapSnapshot)->BitmapPixelRect{BitmapPixelRect{x:0,y:0,width:p.output.width,height:p.output.height}}
fn assigned_rect(m:&M,p:&BitmapSnapshot)->BitmapPixelRect{match m{M::RestorePins(v)=>v.rect(),M::PinSolution(v)=>solution_rect(&v.pins).unwrap_or(BitmapPixelRect{x:0,y:0,width:0,height:0}),_=>output_rect(p)}}
fn assigned_word(m:&M,at:usize,area:usize)->u16{match m{M::PinSolution(v)=>v.pins.get(at).map_or(PIXEL_KEEP,|pin|color_word(pin.color)),M::RestorePins(v)=>packed_word(&v.pins,at,area).unwrap_or(PIXEL_KEEP),_=>PIXEL_KEEP}}
fn drops(m:&M,p:&BitmapSnapshot,row:BitmapPinnedPixel)->bool{let rect=assigned_rect(m,p);if row.x<rect.x||row.y<rect.y||row.x-rect.x>=rect.width||row.y-rect.y>=rect.height{return false;}let word=assigned_word(m,(row.y-rect.y)as usize*rect.width as usize+(row.x-rect.x)as usize,rect.area());word!=PIXEL_KEEP&&takes_pin(p,row.x,row.y,word)&&(word==PIXEL_UNPIN||u32::from(word)!=row.color)}
fn set_len(set:&str)->usize{packed_bytes(set).unwrap_or(0)}
fn named_set<'a>(v:&'a RestrictPixels,x:u32,y:u32)->Option<&'a String>{let rect=v.rect();if x<rect.x||y<rect.y||x-rect.x>=rect.width||y-rect.y>=rect.height{return None;}packed_word(&v.cells,(y-rect.y)as usize*rect.width as usize+(x-rect.x)as usize,rect.area()).filter(|word|*word!=PIXEL_KEEP).and_then(|word|v.sets.get(usize::from(word)))}
fn restricts(m:&M)->bool{matches!(m,M::RestrictPixels(_)|M::ResizeOutput(_))||palette_boundary(m).is_some()}
fn restriction_key(row:BitmapRestrictedPixel)->(u32,u32,u32){(row.y,row.x,row.color)}
fn palette_boundary(m:&M)->Option<(u32,bool)>{match m{M::AddPaletteColor(p)=>Some((p.index as u32,true)),M::RemovePaletteColor(p)=>Some((p.index as u32,false)),_=>None}}
fn region(m:&M)->Option<(u32,u32,u32,u32)>{match m{M::SetInputPixels(p)=>Some((p.x,p.y,p.width,p.height)),_=>None}}
fn pin_target(m:&M)->Option<(u32,u32)>{match m{M::PinPixel(p)=>Some((p.x,p.y)),M::UnpinPixel(p)=>Some((p.x,p.y)),_=>None}}

struct FixedText<const N:usize>{bytes:[u8;N],len:usize}
impl<const N:usize>Default for FixedText<N>{fn default()->Self{Self{bytes:[0;N],len:0}}}
impl<const N:usize>std::fmt::Write for FixedText<N>{fn write_str(&mut self,value:&str)->std::fmt::Result{let end=self.len.checked_add(value.len()).ok_or(std::fmt::Error)?;if end>N{return Err(std::fmt::Error);}self.bytes[self.len..end].copy_from_slice(value.as_bytes());self.len=end;Ok(())}}
impl<const N:usize>FixedText<N>{fn text(&self)->&str{std::str::from_utf8(&self.bytes[..self.len]).expect("formatted bitmap diagnostic is UTF-8")}}
pub struct Preparation{
 diff:ManuallyDrop<Option<BitmapDiff>>,discarded:ManuallyDrop<Option<BitmapDiff>>,inverse:ManuallyDrop<Option<Vec<M>>>,
 bytes:ManuallyDrop<Option<Vec<u8>>>,prior:ManuallyDrop<Option<Vec<u8>>>,mask:ManuallyDrop<Option<Vec<u8>>>,
 words:ManuallyDrop<Option<Vec<u16>>>,packed:ManuallyDrop<Option<String>>,sets:ManuallyDrop<Option<Vec<String>>>,cell_rows:ManuallyDrop<Option<Vec<BitmapPixelCell>>>,
 limits:ManuallyDrop<Option<Vec<BitmapRestrictedPixel>>>,released:ManuallyDrop<Option<Vec<BitmapRestrictedPixel>>>,cursor:usize,stage:u8,named:usize,allowed_rows:usize,color_at:usize,wide:bool,packer:BitmapPacker,skipped:usize,first_skipped:(u32,u32),released_pins:usize,first_released:(u32,u32),pending_kind:u8,pin_pass:bool,released_cells:usize,limits_same:bool,
 messages:ManuallyDrop<Option<Vec<protocol::MutationMessage>>>,ledger:Option<protocol::MutationMessageLedgerRetirement>,inverse_close:Option<FactoryVectorRetirement<M>>,retirement:RetainedCloneClose,flight:Flight,
 phase:u8,reserve_phase:u8,diagnostic_kind:u8,diagnostic_level:u8,diagnostic_code:&'static str,diagnostic_text:FixedText<512>,diagnostic_target:FixedText<32>,index:usize,found:Option<usize>,insert_at:usize,assigned:usize,same:bool,partial:bool,
 extent:(u32,u32,u32,u32),segment:usize,line:Option<(i64,i64,i64,i64,i64,i64,i64,i64,i64)>,
 inverse_phase:u8,inverse_index:usize,strip:u8,closing:bool,refused:bool,noop:bool,carried_capacity:usize,key_capacity:usize,
}
impl RetainedMutation<BitmapSnapshot> for M{type Preparation=Preparation;}
impl Preparation{
 fn fixed()->usize{size_of::<BitmapDiff>()+size_of::<M>()*2+size_of::<Self>()}
 fn counts(&self,m:&M,p:&BitmapSnapshot)->[usize;9]{
  let assigned=match m{M::PinSolution(_)|M::RestorePins(_)=>p.pinned.len().saturating_add(assigned_rect(m,p).area()).min(output_rect(p).area()),_=>0};
  let remove=if assigns(m)||matches!(m,M::ResizeOutput(_)|M::RestrictPixels(_)){p.pinned.len()}else{usize::from(matches!(m,M::UnpinPixel(_)))};
  let insert=if assigns(m){assigned}else{usize::from(matches!(m,M::PinPixel(_)))};
  let modified=if palette_boundary(m).is_some(){p.pinned.len()}else{usize::from(matches!(m,M::PinPixel(_)))};
  let region=region(m).map_or_else(||if matches!(m,M::PaintInputStroke(_)){cells(p)}else{0},|(_,_,w,h)|w as usize*h as usize);
  [remove,insert,modified,if palette_boundary(m).is_some(){cells(p)}else{0},region,if matches!(m,M::PaintInputStroke(_)){cells(p)}else{0},if restricts(m)&&!matches!(m,M::RestrictPixels(_)){p.restricted.len()}else{0},usize::from(palette_boundary(m).is_some()||matches!(m,M::ChangePaletteColor(_))),usize::from(region>0||palette_boundary(m).is_some())]
 }
 fn reject(&mut self,level:u8,code:&'static str,text:std::fmt::Arguments<'_>,target:std::fmt::Arguments<'_>)->ValueError{self.diagnostic_text=Default::default();self.diagnostic_target=Default::default();if std::fmt::write(&mut self.diagnostic_text,text).is_err()||std::fmt::write(&mut self.diagnostic_target,target).is_err(){return ValueError::invariant("bitmap diagnostic exceeds its bounded plan");}self.refused=true;self.diagnostic_kind=4;self.diagnostic_level=level;self.diagnostic_code=code;refusal()}
 fn validate(&mut self,m:&M,p:&BitmapSnapshot)->Result<(),ValueError>{
  let color=match m{M::AddPaletteColor(v)=>Some(v.color),M::ChangePaletteColor(v)=>Some(v.color),_=>None};
  if color.is_some_and(|c|[c.r,c.g,c.b,c.a].into_iter().any(|v|v>255)){return Err(self.reject(2,"mutation.invariant",format_args!("{}",crate::schema::snapshot::messages::CHANNEL_RANGE.with(&[])),format_args!("{}","palette")));}
  match m{
   M::ResizeInput(v)=>{
    if v.width==0||v.height==0{return Err(self.reject(2,"mutation.invariant",format_args!("{}",crate::schema::snapshot::messages::INPUT_ZERO_EDGE.with(&[])),format_args!("{}","input")));}
    if v.width>BITMAP_MAX_EDGE||v.height>BITMAP_MAX_EDGE{return Err(self.reject(2,"mutation.invariant",format_args!("{}",crate::schema::snapshot::messages::INPUT_EDGE_LIMIT.with(&[&BITMAP_MAX_EDGE])),format_args!("{}","input")));}
   },
   M::ResizeOutput(v)=>{
    if v.width==0||v.height==0{return Err(self.reject(2,"mutation.invariant",format_args!("{}",crate::schema::snapshot::messages::OUTPUT_ZERO_EDGE.with(&[])),format_args!("{}","output")));}
    if v.width>BITMAP_MAX_EDGE||v.height>BITMAP_MAX_EDGE{return Err(self.reject(2,"mutation.invariant",format_args!("{}",crate::schema::snapshot::messages::OUTPUT_EDGE_LIMIT.with(&[&BITMAP_MAX_EDGE])),format_args!("{}","output")));}
   },
   M::SetInputPixels(v)=>{
    if v.width==0||v.height==0||(v.width as usize).checked_mul(v.height as usize)!=Some(v.pixels.len()){return Err(self.reject(2,"mutation.invariant",format_args!("{}",crate::schema::snapshot::messages::REGION_LENGTH.with(&[&v.pixels.len(), &v.width, &v.height])),format_args!("{}","pixels")));}
    if v.x.saturating_add(v.width)>p.input.width||v.y.saturating_add(v.height)>p.input.height{return Err(self.reject(2,"mutation.invariant",format_args!("{}",crate::schema::snapshot::messages::REGION_OUTSIDE.with(&[&p.input.width, &p.input.height])),format_args!("{}","pixels")));}
   },
   M::AddPaletteColor(v)=>{
    if v.index>p.input.palette.len(){return Err(self.reject(2,"mutation.invariant",format_args!("{}",crate::schema::snapshot::messages::PALETTE_PAST_END.with(&[&v.index, &p.input.palette.len()])),format_args!("{}","palette")));}
    if p.input.palette.len()>=BITMAP_MAX_PALETTE{return Err(self.reject(2,"mutation.invariant",format_args!("{}",crate::schema::snapshot::messages::PALETTE_FULL.with(&[&BITMAP_MAX_PALETTE])),format_args!("{}","palette")));}
   },
   M::RemovePaletteColor(v)=>{
    if v.index>=p.input.palette.len(){return Err(self.reject(1,"mutation.target-missing",format_args!("{}",crate::schema::snapshot::messages::PALETTE_NO_COLOUR.with(&[&v.index])),format_args!("{}",v.index)));}
    if p.input.palette.len()==1{return Err(self.reject(2,"mutation.invariant",format_args!("{}",crate::schema::snapshot::messages::PALETTE_LAST_COLOUR.with(&[])),format_args!("{}",v.index)));}
   },
   M::ChangePaletteColor(v)=>if v.index>=p.input.palette.len(){return Err(self.reject(1,"mutation.target-missing",format_args!("{}",crate::schema::snapshot::messages::PALETTE_NO_COLOUR.with(&[&v.index])),format_args!("{}","palette")));},
   M::ChangeModel(v)=>{
    if v.pattern_size<BITMAP_PATTERN_SIZE_RANGE.0||v.pattern_size>BITMAP_PATTERN_SIZE_RANGE.1{return Err(self.reject(2,"mutation.invariant",format_args!("{}",crate::schema::snapshot::messages::PATTERN_SIZE_RANGE.with(&[&BITMAP_PATTERN_SIZE_RANGE.0, &BITMAP_PATTERN_SIZE_RANGE.1])),format_args!("{}","model")));}
    if v.symmetry<BITMAP_SYMMETRY_RANGE.0||v.symmetry>BITMAP_SYMMETRY_RANGE.1{return Err(self.reject(2,"mutation.invariant",format_args!("{}",crate::schema::snapshot::messages::SYMMETRY_RANGE.with(&[&BITMAP_SYMMETRY_RANGE.0, &BITMAP_SYMMETRY_RANGE.1])),format_args!("{}","model")));}
    if let Some(ground)=v.ground{if ground as usize>=p.input.palette.len(){return Err(self.reject(1,"mutation.target-missing",format_args!("{}",crate::schema::snapshot::messages::GROUND_UNKNOWN.with(&[&ground])),format_args!("{}","model")));}}
   },
   M::ChangeSolver(v)=>if let Some(reason)=v.solver.refusal(){return Err(self.reject(2,"mutation.invariant",format_args!("{}",reason),format_args!("{}","solver")));},
   M::RestorePins(v)=>if !v.rect().well_formed()||packed_stride(&v.pins,v.rect().area()).is_none(){return Err(self.reject(2,"mutation.invariant",format_args!("{}",crate::schema::snapshot::messages::PIN_SHAPE.with(&[])),format_args!("{}","pinned")));},
   M::RestrictPixels(v)=>if !v.rect().well_formed()||packed_stride(&v.cells,v.rect().area()).is_none(){return Err(self.reject(2,"mutation.invariant",format_args!("{}",crate::schema::snapshot::messages::RESTRICTION_SHAPE.with(&[])),format_args!("{}","restricted")));},
   M::PaintInputStroke(v)=>{
    if v.points.is_empty()||v.points.len()>mutations::paint_input_stroke::BITMAP_STROKE_MAXIMUM_POINTS{return Err(self.reject(2,"mutation.invariant",format_args!("{}",crate::schema::snapshot::messages::STROKE_LENGTH.with(&[&mutations::paint_input_stroke::BITMAP_STROKE_MAXIMUM_POINTS, &v.points.len()])),format_args!("{}","points")));}
    if v.color as usize>=p.input.palette.len(){return Err(self.reject(1,"mutation.target-missing",format_args!("{}",crate::schema::snapshot::messages::PALETTE_UNKNOWN.with(&[&v.color])),format_args!("{}","color")));}
   },
   M::PinSolution(v)=>if solution_rect(&v.pins).is_none(){return Err(self.reject(2,"mutation.invariant",format_args!("{}",crate::schema::snapshot::messages::SOLUTION_SHAPE.with(&[])),format_args!("{}","pinned")));},
   _=>{}
  }
  if (matches!(m,M::AddPaletteColor(_)|M::PaintInputStroke(_))||matches!(m,M::ResizeInput(v)if(v.width,v.height)!=(p.input.width,p.input.height)))&&p.input.pixels.len()!=cells(p){return Err(self.reject(2,"mutation.apply.invalid-base",format_args!("{}",crate::schema::snapshot::messages::BASE_UNDECODABLE.with(&[])),format_args!("{}","input")));}
  self.same=true;self.insert_at=p.pinned.len();self.extent=region(m).unwrap_or((p.input.width,p.input.height,0,0));
  let d=self.diff.as_mut().ok_or_else(refusal)?;match m{
   M::ChangeSeed(v)=>if v.seed!=p.seed{d.seed=Some(v.seed)},
   M::ChangeSolver(v)=>if v.solver!=p.solver{d.solver=Some(v.solver)},
   M::ResizeInput(v)=>if(v.width,v.height)!=(p.input.width,p.input.height){d.input.size=Some(BitmapSize{width:v.width,height:v.height})},
   M::ResizeOutput(v)=>{let output=BitmapOutputSpec{width:v.width,height:v.height,periodic:v.periodic};if output!=p.output{d.output=Some(output)}},
   M::ChangeModel(v)=>{let model=BitmapOverlappingModel{pattern_size:v.pattern_size,symmetry:v.symmetry,periodic_input:v.periodic_input,ground:v.ground};if model!=p.model{d.model=Some(model)}},
   _=>{}
  }Ok(())
 }
 fn reserve_demand(&self,m:&M,p:&BitmapSnapshot)->RetirementDemand{
  let n=self.counts(m,p);let bytes=match self.phase{1=>n[0]*size_of::<BitmapPinnedRemoval>(),2=>n[1]*size_of::<BitmapPinnedInsertion>(),3=>n[2]*size_of::<BitmapPinnedModification>(),4=>n[3]*size_of::<BitmapPixelCell>(),5|6=>n[4],7=>n[5],8=>n[6]*size_of::<BitmapRestrictedPixel>(),9=>n[7]*match self.reserve_phase{0=>size_of::<u32>(),1=>size_of::<BitmapPaletteInsertion>(),2=>size_of::<BitmapPaletteRecolor>(),_=>0},10=>n[8]*size_of::<BitmapInputWrite>(),_=>0};demand(Self::fixed(),bytes)
 }
 fn reserve(&mut self,m:&M,p:&BitmapSnapshot,effect:&mut RetainedAllocationEffect<'_>)->Result<(),ValueError>{
  let n=self.counts(m,p);let d=self.diff.as_mut().ok_or_else(refusal)?;match self.phase{
   1=>d.pinned.removed=allocate(n[0],effect)?,2=>d.pinned.inserted=allocate(n[1],effect)?,3=>d.pinned.modified=allocate(n[2],effect)?,
   4=>*self.cell_rows=Some(allocate(n[3],effect)?),5=>*self.bytes=Some(allocate(n[4],effect)?),6=>*self.prior=Some(allocate(n[4],effect)?),
   7=>*self.mask=Some(allocate(n[5],effect)?),8=>*self.limits=Some(allocate(n[6],effect)?),9=>{match self.reserve_phase{0=>d.palette.removed=allocate(n[7],effect)?,1=>d.palette.inserted=allocate(n[7],effect)?,2=>d.palette.recolored=allocate(n[7],effect)?,_=>match m{
    M::AddPaletteColor(v)=>d.palette.inserted.push(BitmapPaletteInsertion{index:v.index as u32,color:v.color}),
    M::RemovePaletteColor(v)=>d.palette.removed.push(v.index as u32),
    M::ChangePaletteColor(v)=>if p.input.palette[v.index]!=v.color{d.palette.recolored.push(BitmapPaletteRecolor{index:v.index as u32,color:v.color})},_=>{}}}if self.reserve_phase<3{self.reserve_phase+=1;return Ok(());}},
   10=>d.input.writes=allocate(n[8],effect)?,_=>{}
  }self.phase+=1;
 Ok(())}
 fn diagnostic_message(&mut self,m:&M,p:&BitmapSnapshot,effect:&mut RetainedAllocationEffect<'_>)->Result<(),ValueError>{
  match self.phase{
   21=>{let count=if self.pending_kind==0{1}else{2};let rows=self.messages.as_mut().ok_or_else(refusal)?;if rows.capacity()==0{*rows=allocate(count,effect)?;}rows.push(if matches!(self.diagnostic_kind,2|6){protocol::MutationMessage::info(String::new(),String::new())}else if self.diagnostic_kind==4&&self.diagnostic_level==2{protocol::MutationMessage::fatal(String::new(),String::new())}else if self.diagnostic_kind==4{protocol::MutationMessage::error(String::new(),String::new())}else{protocol::MutationMessage::warning(String::new(),String::new())});self.phase=22;},
   22=>{let value=match self.diagnostic_kind{1=>"mutation.no-op",2=>"mutation.cascade",3|5=>"mutation.partial",4=>self.diagnostic_code,6=>"mutation.cascade",_=>return Err(ValueError::invariant("bitmap diagnostic kind changed"))};let mut code=String::from_utf8(allocate(value.len(),effect)?).map_err(|_|ValueError::invariant("bitmap diagnostic code is not UTF-8"))?;code.push_str(value);self.messages.as_mut().and_then(|rows|rows.last_mut()).ok_or_else(refusal)?.code.0=code;self.phase=23;},
   23=>{use std::fmt::Write;let capacity=if self.diagnostic_kind==4{self.diagnostic_text.len}else{512};let mut message=String::from_utf8(allocate(capacity,effect)?).map_err(|_|ValueError::invariant("bitmap diagnostic text is not UTF-8"))?;let result=match self.diagnostic_kind{
    1=>match m{M::ChangeSeed(v)=>write!(&mut message,"{}",crate::schema::snapshot::messages::SEED_HELD.with(&[&v.seed])),M::ResizeInput(v)=>write!(&mut message,"{}",crate::schema::snapshot::messages::INPUT_SIZE_HELD.with(&[&v.width, &v.height])),M::ResizeOutput(v)=>write!(&mut message,"{}",crate::schema::snapshot::messages::OUTPUT_SIZE_HELD.with(&[&v.width, &v.height])),M::ChangeModel(_)=>write!(&mut message,"{}",crate::schema::snapshot::messages::MODEL_HELD.with(&[])),M::ChangeSolver(_)=>write!(&mut message,"{}",crate::schema::snapshot::messages::SOLVER_HELD.with(&[])),M::ChangePaletteColor(v)=>write!(&mut message,"{}",crate::schema::snapshot::messages::COLOUR_HELD.with(&[&v.index])),M::PinPixel(v)=>write!(&mut message,"{}",crate::schema::snapshot::messages::PIN_HELD.with(&[&v.x, &v.y, &v.color])),M::SetInputPixels(_)=>write!(&mut message,"{}",crate::schema::snapshot::messages::REGION_HELD.with(&[])),M::PaintInputStroke(_)=>write!(&mut message,"{}",crate::schema::snapshot::messages::STROKE_HELD.with(&[])),M::PinSolution(_)|M::RestorePins(_)=>write!(&mut message,"{}",crate::schema::snapshot::messages::ASSIGNMENT_HELD.with(&[])),M::RestrictPixels(_)=>write!(&mut message,"{}",crate::schema::snapshot::messages::RESTRICTIONS_HELD.with(&[])),_=>return Err(ValueError::invariant("bitmap no-op diagnostic changed mutation"))},
    2=>write!(&mut message,"{}",crate::schema::snapshot::messages::CELLS_CROPPED.with(&[&(self.diff.as_ref().ok_or_else(refusal)?.pinned.removed.len()+self.released_cells)])),
    3=>write!(&mut message,"{}",crate::schema::snapshot::messages::STROKE_CLIPPED.with(&[&p.input.width, &p.input.height])),
    4=>message.write_str(self.diagnostic_text.text()),
    5=>if matches!(m,M::RestrictPixels(_)){write!(&mut message,"{}",crate::schema::snapshot::messages::RESTRICTION_SKIPPED.with(&[&self.skipped, &self.first_skipped.0, &self.first_skipped.1]))}else{write!(&mut message,"{}",crate::schema::snapshot::messages::PINS_SKIPPED.with(&[&self.skipped, &self.first_skipped.0, &self.first_skipped.1]))},
    6=>write!(&mut message,"{}",crate::schema::snapshot::messages::PINS_RELEASED.with(&[&self.released_pins, &self.first_released.0, &self.first_released.1])),
    _=>return Err(ValueError::invariant("bitmap diagnostic kind changed"))
   };result.map_err(|_|ValueError::invariant("bitmap diagnostic formatting failed"))?;self.messages.as_mut().and_then(|rows|rows.last_mut()).ok_or_else(refusal)?.message=message;self.phase=if self.diagnostic_kind==4{24}else if self.pending_kind!=0{self.diagnostic_kind=std::mem::take(&mut self.pending_kind);21}else{19};},
   24=>{let target=allocate(1,effect)?;self.messages.as_mut().ok_or_else(refusal)?[0].target=target;self.phase=25;},
   25=>{let mut target=String::from_utf8(allocate(self.diagnostic_target.len,effect)?).map_err(|_|ValueError::invariant("bitmap diagnostic target is not UTF-8"))?;target.push_str(self.diagnostic_target.text());self.messages.as_mut().ok_or_else(refusal)?[0].target.push(target);self.phase=19;},
   _=>return Err(ValueError::invariant("bitmap diagnostic phase changed"))
  }Ok(())
 }
 fn skip(&mut self,x:u32,y:u32){if self.skipped==0{self.first_skipped=(x,y);}self.skipped+=1;}
 fn scan_pin(&mut self,m:&M,p:&BitmapSnapshot,effect:&mut RetainedAllocationEffect<'_>)->Result<(),ValueError>{
  if !assigns(m)&&!matches!(m,M::RestrictPixels(_))&&palette_boundary(m).is_none()&&pin_target(m).is_none()&&!matches!(m,M::ResizeOutput(_)){self.index=0;self.phase=14;return Ok(());}
  if let Some(row)=p.pinned.get(self.index){
   let d=self.diff.as_mut().ok_or_else(refusal)?;
   let remove=match m{M::PinSolution(_)|M::RestorePins(_)=>drops(m,p,*row),M::ResizeOutput(v)=>d.output.is_some()&&(row.x>=v.width||row.y>=v.height),M::UnpinPixel(v)=>row.x==v.x&&row.y==v.y,_=>false};
   if remove{let id=paid_pin_key(row.x,row.y,effect)?;self.key_capacity+=id.capacity();d.pinned.removed.push(BitmapPinnedRemoval{id,index:self.index});}
   if let M::RestrictPixels(v)=m{if named_set(v,row.x,row.y).is_some_and(|set|releases_pin(p,row.x,row.y,set,row.color)){if self.released_pins==0{self.first_released=(row.x,row.y);}self.released_pins+=1;let id=paid_pin_key(row.x,row.y,effect)?;self.key_capacity+=id.capacity();d.pinned.removed.push(BitmapPinnedRemoval{id,index:self.index});}}
   if let Some((x,y))=pin_target(m){if(row.x,row.y)==(x,y)&&self.found.is_none(){self.found=Some(self.index);}if(row.y,row.x)>(y,x)&&self.insert_at==p.pinned.len(){self.insert_at=self.index;}}
   if let Some((boundary,add))=palette_boundary(m){if !add&&row.color==boundary{return Err(self.reject(1,"mutation.target-referenced",format_args!("{}",crate::schema::snapshot::messages::PALETTE_REFERENCED.with(&[&boundary])),format_args!("{}",boundary)));}if(add&&row.color>=boundary)||(!add&&row.color>boundary){let id=paid_pin_key(row.x,row.y,effect)?;self.key_capacity+=id.capacity();d.pinned.modified.push(BitmapPinnedModification{id,patch:BitmapPinnedPatch{color:Some(if add{row.color+1}else{row.color-1})}});}}
   self.index+=1;
  }else{self.index=0;self.phase=14;}Ok(())
 }
 fn keep(&mut self,p:&BitmapSnapshot,row:BitmapRestrictedPixel)->Result<(),ValueError>{let rows=self.limits.as_mut().ok_or_else(refusal)?;self.limits_same&=p.restricted.get(rows.len())==Some(&row);rows.push(row);Ok(())}
 fn release(&mut self,row:BitmapRestrictedPixel)->Result<(),ValueError>{let rows=self.released.as_mut().ok_or_else(refusal)?;if rows.last().is_none_or(|last|(last.x,last.y)!=(row.x,row.y)){self.released_cells+=1;}rows.push(row);Ok(())}
 fn scan_restricted(&mut self,m:&M,p:&BitmapSnapshot,effect:&mut RetainedAllocationEffect<'_>)->Result<(),ValueError>{
  if restricts(m){
   if self.released.is_none(){*self.released=Some(allocate(p.restricted.len(),effect)?);self.index=0;self.cursor=0;return Ok(());}
   let row=p.restricted.get(self.index).copied();
   if let M::RestrictPixels(v)=m{
    if !self.merge_restriction(v,p,row,effect)?{return Ok(());}
   }else if let Some(row)=row{
    if let Some((boundary,add))=palette_boundary(m){if !add&&row.color==boundary{return Err(self.reject(1,"mutation.target-referenced",format_args!("{}",crate::schema::snapshot::messages::PALETTE_REFERENCED.with(&[&boundary])),format_args!("{}",boundary)));}let color=if add&&row.color>=boundary{row.color+1}else if !add&&row.color>boundary{row.color-1}else{row.color};self.keep(p,BitmapRestrictedPixel{color,..row})?;}
    else if let M::ResizeOutput(v)=m{if row.x<v.width&&row.y<v.height{self.keep(p,row)?;}else{self.release(row)?;}}
    self.index+=1;return Ok(());
   }
   self.limits_same&=self.limits.as_ref().ok_or_else(refusal)?.len()==p.restricted.len();
  }
  self.index=0;self.cursor=0;self.phase=13;Ok(())
 }
 /// 🧵️ One step of a packed restriction: every set is checked, the new rows are counted and reserved, then merged in row-major order.
 fn merge_restriction(&mut self,v:&RestrictPixels,p:&BitmapSnapshot,row:Option<BitmapRestrictedPixel>,effect:&mut RetainedAllocationEffect<'_>)->Result<bool,ValueError>{
  let rect=v.rect();let area=rect.area();
  match self.stage{
   0=>{if let Some(set)=v.sets.get(self.cursor){let ascending=packed_bytes(set).is_some()&&packed_colors(set).try_fold(None,|last,color|last.is_none_or(|last|last<color).then_some(Some(color))).is_some();if !ascending{return Err(self.reject(2,"mutation.invariant",format_args!("{}",crate::schema::snapshot::messages::COLOUR_ORDER.with(&[])),format_args!("{}","restricted")));}self.cursor+=1;}else{self.cursor=0;self.stage=1;}},
   1=>{if self.cursor<area{if let Some(word)=packed_word(&v.cells,self.cursor,area).filter(|word|*word!=PIXEL_KEEP){let Some(set)=v.sets.get(usize::from(word))else{let(x,y)=rect.pixel(self.cursor);return Err(self.reject(2,"mutation.invariant",format_args!("{}",crate::schema::snapshot::messages::COLOUR_SET_MISSING.with(&[])),format_args!("{x}:{y}")));};let(x,y)=rect.pixel(self.cursor);let taken=takes_set(p,x,y,set);if !taken||surviving_colors(set,p.input.palette.len()).count()!=set_len(set){self.skip(x,y);}if taken{self.named+=1;self.allowed_rows+=set_len(set);}}self.cursor+=1;}else{self.cursor=0;self.stage=2;}},
   2=>{*self.limits=Some(allocate(p.restricted.len()+self.allowed_rows,effect)?);self.stage=3;},
   _=>{
    let named=if self.cursor<area{match packed_word(&v.cells,self.cursor,area).filter(|word|*word!=PIXEL_KEEP){Some(word)=>{let(x,y)=rect.pixel(self.cursor);let set=v.sets.get(usize::from(word)).ok_or_else(refusal)?;if !takes_set(p,x,y,set){self.cursor+=1;return Ok(false);}Some(((x,y),set))},None=>{self.cursor+=1;return Ok(false);}}}else{None};
    match(row,named){
     (Some(row),named)if named.is_none_or(|((x,y),_)|(row.y,row.x)<(y,x))=>{self.keep(p,row)?;self.index+=1;},
     (row,Some(((x,y),set)))=>{if row.is_some_and(|row|(row.x,row.y)==(x,y)){self.index+=1;}else if let Some(color)=packed_byte(set,self.color_at).filter(|color|usize::from(*color)<p.input.palette.len()){self.keep(p,BitmapRestrictedPixel{x,y,color:u32::from(color)})?;self.color_at+=1;}else{self.color_at=0;self.cursor+=1;}},
     _=>return Ok(true),
    }
   }
  }
  Ok(false)
 }
 fn scan_pixel(&mut self,m:&M,p:&BitmapSnapshot)->Result<(),ValueError>{
  let i=self.index;
  if matches!(m,M::RemovePaletteColor(_))&&p.input.pixels.len()!=cells(p){return Err(self.reject(2,"mutation.apply.invalid-base",format_args!("{}",crate::schema::snapshot::messages::BASE_UNDECODABLE.with(&[])),format_args!("{}","input")));}
  if let Some((boundary,add))=palette_boundary(m){if let Some(&value)=p.input.pixels.get(i){if !add&&u32::from(value)==boundary{return Err(self.reject(1,"mutation.target-referenced",format_args!("{}",crate::schema::snapshot::messages::PALETTE_REFERENCED.with(&[&boundary])),format_args!("{}",boundary)));}if(add&&u32::from(value)>=boundary)||(!add&&u32::from(value)>boundary){self.cell_rows.as_mut().ok_or_else(refusal)?.push(BitmapPixelCell{x:(i%p.input.width as usize)as u32,y:(i/p.input.width as usize)as u32,value:if add{u32::from(value)+1}else{u32::from(value)-1}});}self.index+=1;return Ok(());}}
  if let M::SetInputPixels(v)=m{if let Some(&value)=v.pixels.get(i){if value as usize>=p.input.palette.len(){return Err(self.reject(1,"mutation.target-missing",format_args!("{}",crate::schema::snapshot::messages::PALETTE_UNKNOWN.with(&[&value])),format_args!("{}","pixels")));}let x=v.x+i as u32%v.width;let y=v.y+i as u32/v.width;let old=p.input.pixels.get((y*p.input.width+x)as usize).copied().unwrap_or(0);self.same&=value==old;self.bytes.as_mut().ok_or_else(refusal)?.push(value);self.prior.as_mut().ok_or_else(refusal)?.push(old);self.index+=1;return Ok(());}}
  if matches!(m,M::SetInputPixels(_))&&p.input.pixels.len()!=cells(p){return Err(self.reject(2,"mutation.apply.invalid-base",format_args!("{}",crate::schema::snapshot::messages::BASE_UNDECODABLE.with(&[])),format_args!("{}","input")));}self.index=0;self.phase=15;Ok(())
 }
 fn assign(&mut self,row:BitmapPinnedPixel,fresh:bool)->Result<(),ValueError>{if fresh{self.diff.as_mut().ok_or_else(refusal)?.pinned.inserted.push(BitmapPinnedInsertion{index:self.assigned,row});}self.assigned+=1;Ok(())}
 fn scan_assignment(&mut self,m:&M,p:&BitmapSnapshot)->Result<(),ValueError>{
  match m{
   M::PinSolution(_)|M::RestorePins(_)=>{
    let rect=assigned_rect(m,p);let area=rect.area();let held=p.pinned.get(self.index).copied();let at=(self.cursor<area).then(||rect.pixel(self.cursor));
    match(held,at){
     (Some(held),at)if at.is_none_or(|(x,y)|(held.y,held.x)<(y,x))=>{self.assign(held,false)?;self.index+=1;return Ok(());},
     (held,Some((x,y)))=>{
      let held=held.filter(|row|(row.x,row.y)==(x,y));
      if let M::PinSolution(v)=m{if v.pins.get(self.cursor).is_none_or(|pin|(pin.x,pin.y)!=(x,y)){return Err(self.reject(2,"mutation.invariant",format_args!("{}",crate::schema::snapshot::messages::SOLUTION_SHAPE.with(&[])),format_args!("{}","pinned")));}}
      let word=assigned_word(m,self.cursor,area);let skipped=word!=PIXEL_KEEP&&!takes_pin(p,x,y,word);
      if skipped{self.skip(x,y);}
      match word{
       PIXEL_UNPIN if !skipped=>self.same&=held.is_none(),
       color if !skipped&&color!=PIXEL_KEEP=>{let row=BitmapPinnedPixel{x,y,color:u32::from(color)};let fresh=held!=Some(row);self.same&=!fresh;self.assign(row,fresh)?;},
       _=>{if let Some(row)=held{self.assign(row,false)?;}},
      }
      self.index+=usize::from(held.is_some());self.cursor+=1;return Ok(());
     },
     _=>{}
    }
   },
   _=>{}
  }
  self.index=0;self.cursor=0;self.phase=16;Ok(())
 }
 fn stroke(&mut self,m:&M,p:&BitmapSnapshot)->Result<(),ValueError>{
  let M::PaintInputStroke(v)=m else{self.phase=18;return Ok(())};
  if self.line.is_none(){
   if self.segment>=v.points.len(){if self.extent.2==0{return Err(self.reject(1,"mutation.target-missing",format_args!("{}",crate::schema::snapshot::messages::STROKE_OUTSIDE.with(&[&p.input.width, &p.input.height])),format_args!("{}","points")));}self.index=0;self.phase=17;return Ok(());}
   let first=v.points[self.segment.saturating_sub(1)];let last=v.points[self.segment];let(x,y,ex,ey)=(i64::from(first.x),i64::from(first.y),i64::from(last.x),i64::from(last.y));let(dx,dy)=((ex-x).abs(),-(ey-y).abs());self.line=Some((x,y,ex,ey,dx,dy,if x<ex{1}else{-1},if y<ey{1}else{-1},dx+dy));
  }
  let(x,y,ex,ey,dx,dy,sx,sy,e)=self.line.ok_or_else(refusal)?;
  if x<i64::from(p.input.width)&&y<i64::from(p.input.height){let at=(y*i64::from(p.input.width)+x)as usize;self.mask.as_mut().ok_or_else(refusal)?[at]=1;let(minx,miny,w,h)=self.extent;let maxx=if w==0{x as u32}else{(minx+w-1).max(x as u32)};let maxy=if h==0{y as u32}else{(miny+h-1).max(y as u32)};let minx=minx.min(x as u32);let miny=miny.min(y as u32);self.extent=(minx,miny,maxx-minx+1,maxy-miny+1);}else{self.partial=true;}
  if(x,y)==(ex,ey){self.line=None;self.segment+=1;}else{let doubled=2*e;let(mut x,mut y,mut e)=(x,y,e);if doubled>=dy{e+=dy;x+=sx;}if doubled<=dx{e+=dx;y+=sy;}self.line=Some((x,y,ex,ey,dx,dy,sx,sy,e));}Ok(())
 }
 fn stroke_region(&mut self,m:&M,p:&BitmapSnapshot){
  let M::PaintInputStroke(v)=m else{self.phase=18;return};
  let(x,y,w,h)=self.extent;if self.index<w as usize*h as usize{let px=x+self.index as u32%w;let py=y+self.index as u32/w;let at=(py*p.input.width+px)as usize;let old=p.input.pixels[at];let(Some(mask),Some(bytes),Some(prior))=(self.mask.as_ref(),self.bytes.as_mut(),self.prior.as_mut())else{self.phase=18;return};let next=if mask[at]!=0{v.color as u8}else{old};self.same&=next==old;bytes.push(next);prior.push(old);self.index+=1;}else{self.index=0;self.phase=18;}
 }
}
impl RetainedMutationPreparation<BitmapSnapshot,M> for Preparation{
 fn birth_work()->Result<u64,ValueError>{u64::try_from(size_of::<Self>()).ok().and_then(|n|n.checked_add(1)).ok_or_else(||ValueError::literal(ValueRefusalKind::WorkLimit,"retained mutation birth work overflow"))}
 fn new()->Self{Self{diff:ManuallyDrop::new(None),discarded:ManuallyDrop::new(None),inverse:ManuallyDrop::new(None),bytes:ManuallyDrop::new(None),prior:ManuallyDrop::new(None),mask:ManuallyDrop::new(None),words:ManuallyDrop::new(None),packed:ManuallyDrop::new(None),sets:ManuallyDrop::new(None),cell_rows:ManuallyDrop::new(None),limits:ManuallyDrop::new(None),released:ManuallyDrop::new(None),cursor:0,stage:0,named:0,allowed_rows:0,color_at:0,wide:false,packer:Default::default(),skipped:0,first_skipped:(0,0),released_pins:0,first_released:(0,0),pending_kind:0,pin_pass:false,released_cells:0,limits_same:true,messages:ManuallyDrop::new(None),ledger:None,inverse_close:None,retirement:Default::default(),flight:Default::default(),phase:0,reserve_phase:0,diagnostic_kind:0,diagnostic_level:0,diagnostic_code:"",diagnostic_text:Default::default(),diagnostic_target:Default::default(),index:0,found:None,insert_at:0,assigned:0,same:true,partial:false,extent:(0,0,0,0),segment:0,line:None,inverse_phase:0,inverse_index:0,strip:0,closing:false,refused:false,noop:false,carried_capacity:0,key_capacity:0}}
 fn decision_demand(&self,m:RetainedCloneRef<'_,M>,p:RetainedCloneRef<'_,BitmapSnapshot>,_:usize,maximum_work_units:u64)->Result<RetirementDemand,ValueError>{
  if maximum_work_units==0{return Ok(Default::default());}
  Ok(if(1..=10).contains(&self.phase){self.reserve_demand(m.get(),p.get())}else if self.phase==12&&restricts(m.get())&&(self.released.is_none()||self.stage==2){let rows=p.get().restricted.len()+if self.released.is_none(){0}else{self.allowed_rows};demand(Self::fixed()+512,1024.max(rows*size_of::<BitmapRestrictedPixel>()))}else{demand(Self::fixed()+512,1024)})
 }
 fn decision_work_demand(&self,m:RetainedCloneRef<'_,M>,p:RetainedCloneRef<'_,BitmapSnapshot>,body:usize,maximum_work_units:u64)->Result<u64,ValueError>{self.decision_demand(m,p,body,maximum_work_units)?;Ok(u64::from(maximum_work_units>0))}
 fn decide_reply<'r>(&mut self,m:RetainedCloneRef<'_,M>,p:RetainedCloneRef<'_,BitmapSnapshot>,body:usize,maximum_work_units:u64,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>,recover:bool)->Result<Done<'r>,ValueError>{
  let g=effect.grant();let base=effect.performed_work();let mut work:u128=0;
  let result:Result<RetainedCloneStep,RetirementPollExit>=(||{
   if recover{return Err(ValueError::invariant("bitmap decision has no unrecorded callback").into());}
   if maximum_work_units==0{return Ok(RetainedCloneStep::Progress(Default::default()));}
   let q=self.decision_demand(m,p,body,maximum_work_units)?;if !fits(q,effect){return Ok(RetainedCloneStep::Progress(Default::default()));}
   work=1;
   let before=self.capacity();let reserved=(1..=10).contains(&self.phase)||(21..=25).contains(&self.phase);if(1..=10).contains(&self.phase){self.reserve(m.get(),p.get(),effect)?;}else if(21..=25).contains(&self.phase){self.diagnostic_message(m.get(),p.get(),effect)?;}let result=(||->Result<(),ValueError>{if reserved{return Ok(());}let(m,p)=(m.get(),p.get());match self.phase{
    0=>{*self.diff=Some(BitmapDiff::default());*self.messages=Some(Vec::new());self.validate(m,p)?;self.phase=1;},
    1..=10=>self.reserve(m,p,effect)?,
    11=>{let mask=self.mask.as_mut().ok_or_else(refusal)?;if mask.len()<mask.capacity(){mask.push(0);}else{self.phase=12;}},
    12=>self.scan_restricted(m,p,effect)?,
    13=>self.scan_pin(m,p,effect)?,
    14=>self.scan_pixel(m,p)?,
    15=>self.scan_assignment(m,p)?,
    16=>self.stroke(m,p)?,
    17=>self.stroke_region(m,p),
    18=>{self.finalize(m,p,effect)?;self.phase=if self.diagnostic_kind==0{19}else{21};},
    _=>{}
   }Ok(())})();
   if let Err(error)=result{if self.refused{self.phase=21;}else{return Err(error.into());}}
   let mut r=receipt(q);r.retained_capacity_bytes=self.capacity().saturating_sub(before);
   if !r.fits(g){return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"Bitmap preparation exceeded its admitted quote").with_retained_progress(r).into());}
   Ok(if self.phase==19{RetainedCloneStep::Complete(r)}else{RetainedCloneStep::Progress(r)})
  })();
  conclude(effect,base,result,work,|step|step.progress(),reply)
 }
 fn take_decision(&mut self)->RetainedMutationDecision<BitmapDiff>{assert_eq!(self.phase,19);self.phase=20;match(self.refused,self.diff.take(),self.messages.take()){(false,Some(diff),Some(messages))=>RetainedMutationDecision::Admitted(diff,messages),(_,_,messages)=>RetainedMutationDecision::Refused(messages.unwrap_or_default())}}
fn inverse_demand(&self,m:RetainedCloneRef<'_,M>,p:RetainedCloneRef<'_,BitmapSnapshot>,_:RetainedCloneRef<'_,BitmapDiff>,_:usize,maximum_work_units:u64)->Result<RetirementDemand,ValueError>{
  if maximum_work_units==0{return Ok(Default::default());}
  let(m,p)=(m.get(),p.get());let cap=self.inverse_capacity(m,p);Ok(demand(Self::fixed()+512,cap))
 }
 fn inverse_work_demand(&self,m:RetainedCloneRef<'_,M>,p:RetainedCloneRef<'_,BitmapSnapshot>,d:RetainedCloneRef<'_,BitmapDiff>,body:usize,maximum_work_units:u64)->Result<u64,ValueError>{self.inverse_demand(m,p,d,body,maximum_work_units)?;Ok(u64::from(maximum_work_units>0))}
 fn inverse_reply<'r>(&mut self,m:RetainedCloneRef<'_,M>,p:RetainedCloneRef<'_,BitmapSnapshot>,d:RetainedCloneRef<'_,BitmapDiff>,body:usize,maximum_work_units:u64,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>,recover:bool)->Result<Done<'r>,ValueError>{
  let g=effect.grant();let base=effect.performed_work();let mut work:u128=0;
  let result:Result<RetainedCloneStep,RetirementPollExit>=(||{
   if recover{return Err(ValueError::invariant("bitmap inverse has no unrecorded callback").into());}
   if maximum_work_units==0{return Ok(RetainedCloneStep::Progress(Default::default()));}
   let q=self.inverse_demand(m,p,d,body,maximum_work_units)?;if !fits(q,effect){return Ok(RetainedCloneStep::Progress(Default::default()));}
   work=1;
   let before=self.capacity();let(m,p)=(m.get(),p.get());match self.inverse_phase{
   0=>{*self.inverse=Some(allocate(self.inverse_count(m,p),effect)?);self.inverse_phase=if self.inverse_count(m,p)==0{9}else{1};},
   1=>{match m{M::PinSolution(_)|M::RestorePins(_)|M::RestrictPixels(_)=>{*self.words=Some(allocate(self.inverse_rect(m,p).area(),effect)?);self.pin_pass=assigns(m)||matches!(m,M::RestrictPixels(_))&&(self.limits_same||self.released_pins>0);self.inverse_phase=if !matches!(m,M::RestrictPixels(_)){2}else if self.pin_pass{15}else{11};},_=>self.inverse_phase=2}self.inverse_index=0;self.index=0;self.cursor=0;},
   15=>self.revert_released(m,p)?,
   11=>{*self.sets=Some(allocate(if matches!(m,M::RestrictPixels(_)){self.named}else{self.released_cells},effect)?);self.inverse_phase=if matches!(m,M::RestrictPixels(_)){2}else{13};},
   2=>match m{
    M::PinSolution(_)|M::RestorePins(_)=>self.revert_pins(m,p)?,
    M::ResizeOutput(v)=>if self.inverse_index<p.pinned.len(){let row=p.pinned[p.pinned.len()-1-self.inverse_index];if row.x>=v.width||row.y>=v.height{self.inverse.as_mut().ok_or_else(refusal)?.push(mutations::pin_pixel(row.x,row.y,row.color));}self.inverse_index+=1;}else if self.released_cells>0{self.cursor=0;self.extent=(0,0,0,0);self.inverse_phase=3;}else{self.inverse.as_mut().ok_or_else(refusal)?.push(mutations::resize_output(p.output.width,p.output.height,p.output.periodic));self.inverse_phase=9;},
    M::RestrictPixels(v)=>self.revert_restriction(v,p,effect)?,
    M::ResizeInput(v)=>{self.strip=0;self.extent=(0,v.height,v.width.min(p.input.width),p.input.height.saturating_sub(v.height));self.inverse_phase=4;},
    _=>{self.inverse_scalar(m,p);self.inverse_phase=9;}
   },
   3=>{if let Some(&row)=self.released.as_ref().ok_or_else(refusal)?.get(self.cursor){let(left,top,width,height)=self.extent;self.extent=if width==0{(row.x,row.y,1,1)}else{let(right,bottom)=((left+width-1).max(row.x),(top+height-1).max(row.y));let(left,top)=(left.min(row.x),top.min(row.y));(left,top,right-left+1,bottom-top+1)};self.cursor+=1;}else{self.cursor=0;self.inverse_phase=12;}},
   12=>{*self.words=Some(allocate(self.inverse_rect(m,p).area(),effect)?);self.inverse_phase=11;},
   13=>{let area=self.inverse_rect(m,p).area();let words=self.words.as_mut().ok_or_else(refusal)?;if words.len()<area{words.push(PIXEL_KEEP);}else{self.inverse_phase=14;}},
   14=>{let rect=self.inverse_rect(m,p);let rows=self.released.take().ok_or_else(refusal)?;if let Some(&first)=rows.get(self.cursor){let end=self.cursor+rows[self.cursor..].iter().take_while(|row|(row.x,row.y)==(first.x,first.y)).count();let word=self.set_index(&rows[self.cursor..end],effect);*self.released=Some(rows);let word=word?;self.words.as_mut().ok_or_else(refusal)?[((first.y-rect.y)*rect.width+first.x-rect.x)as usize]=word;self.wide|=!narrow_word(word);self.cursor=end;}else{*self.released=Some(rows);self.inverse_phase=7;}},
   7=>{let bytes=packed_len(self.inverse_rect(m,p).area()*if self.wide{2}else{1});*self.packed=Some(String::from_utf8(allocate(bytes,effect)?).map_err(|_|ValueError::invariant("bitmap packed words are not UTF-8"))?);self.cursor=0;self.packer=Default::default();self.inverse_phase=8;},
   8=>self.pack(m,p)?,
   4=>{if self.extent.2==0||self.extent.3==0{self.inverse_phase=6;}else{*self.prior=Some(allocate(self.extent.2 as usize*self.extent.3 as usize,effect)?);self.inverse_index=0;self.inverse_phase=5;}},
   5=>{let(x,y,w,h)=self.extent;if self.inverse_index<w as usize*h as usize{let at=(y+self.inverse_index as u32/w)*p.input.width+x+self.inverse_index as u32%w;self.prior.as_mut().ok_or_else(refusal)?.push(p.input.pixels[at as usize]);self.inverse_index+=1;}else{let pixels=self.prior.take().ok_or_else(refusal)?;self.carried_capacity+=pixels.capacity();self.inverse.as_mut().ok_or_else(refusal)?.push(mutations::set_input_pixels(x,y,w,h,pixels));self.inverse_phase=6;}},
   6=>{let M::ResizeInput(v)=m else{unreachable!()};if self.strip==0{self.strip=1;self.extent=(v.width,0,p.input.width.saturating_sub(v.width),p.input.height);self.inverse_phase=4;}else{self.inverse.as_mut().ok_or_else(refusal)?.push(mutations::resize_input(p.input.width,p.input.height));self.inverse_phase=9;}},
   _=>{}
  }
   let mut r=receipt(q);r.retained_capacity_bytes=self.capacity().saturating_sub(before);if !r.fits(g){return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"Bitmap inverse exceeded its admitted quote").with_retained_progress(r).into());}
   Ok(if self.inverse_phase==9{RetainedCloneStep::Complete(r)}else{RetainedCloneStep::Progress(r)})
  })();
  conclude(effect,base,result,work,|step|step.progress(),reply)
 }
 fn take_inverse(&mut self)->Vec<M>{assert_eq!(self.inverse_phase,9);self.inverse_phase=10;self.inverse.take().unwrap_or_default()}
 fn begin_close(&mut self){self.closing=true;}
 fn close_started(&self)->bool{self.closing}
 fn begin_close_demand(&self)->RetirementDemand{if self.closing{Default::default()}else{demand(size_of::<bool>(),0)}}
 fn begin_close_work_demand(&self)->u64{u64::from(!self.closing)}
 fn begin_close_paid(&mut self,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneProgress,ValueError>{
  let d=self.begin_close_demand();if self.closing||effect.maximum_work_units()==0||!fits(d,effect){return RetainedWorkOutcome{result:Ok(Default::default()),work:0};}
  let work=match effect.performed(1){Ok(true)=>1,Ok(false)=>return RetainedWorkOutcome{result:Err(ValueError::literal(ValueRefusalKind::WorkLimit,"Bitmap preparation close start exceeded its original action")),work:1},Err(error)=>return RetainedWorkOutcome{result:Err(error),work:1}};
  self.closing=true;RetainedWorkOutcome{result:Ok(receipt(d)),work}
 }
 fn close_demand(&self,c:RetainedMutationCloseContext<'_,M>,body:usize)->Result<RetirementDemand,ValueError>{
  if !self.retirement.is_empty(){return self.retirement.next_owner_demands::<BitmapDiff>(false,&None,body);}
  if self.diff.is_some()||self.discarded.is_some(){return self.retirement.next_owner_demands::<BitmapDiff>(true,&None,body);}
  if self.bytes.is_some()||self.prior.is_some()||self.mask.is_some(){return self.retirement.next_owner_demands::<Vec<u8>>(true,&None,body);}
  if self.words.is_some(){return self.retirement.next_owner_demands::<Vec<u16>>(true,&None,body);}
  if self.packed.is_some(){return self.retirement.next_owner_demands::<String>(true,&None,body);}
  if self.sets.is_some(){return self.retirement.next_owner_demands::<Vec<String>>(true,&None,body);}
  if self.cell_rows.is_some(){return self.retirement.next_owner_demands::<Vec<BitmapPixelCell>>(true,&None,body);}
  if self.limits.is_some()||self.released.is_some(){return self.retirement.next_owner_demands::<Vec<BitmapRestrictedPixel>>(true,&None,body);}
  if let Some(o)=self.inverse_close.as_ref(){return o.demands(c.mutations,body);}
  if self.inverse.is_some(){return Ok(FactoryVectorRetirement::<M>::constructor_demand());}
  if let Some(o)=self.ledger.as_ref(){return Ok(RetirementDemand{copy_bytes:o.next_copy_byte_demand(),capacity_bytes:o.next_capacity_byte_demand(body)?,release_bytes:o.next_release_byte_demand()?,depth:o.next_depth_demand()?});}
  if self.messages.is_some(){return Ok(demand(size_of::<protocol::MutationMessageLedgerRetirement>(),0));}
  Ok(Default::default())
 }
 fn close_work_demand(&self,c:RetainedMutationCloseContext<'_,M>,body:usize)->Result<u64,ValueError>{
  self.close_demand(c,body)?;
  if !self.retirement.is_empty(){return self.retirement.next_owner_work::<BitmapDiff>(false,&None,body);}
  if self.diff.is_some()||self.discarded.is_some(){return self.retirement.next_owner_work::<BitmapDiff>(true,&None,body);}
  if self.bytes.is_some()||self.prior.is_some()||self.mask.is_some(){return self.retirement.next_owner_work::<Vec<u8>>(true,&None,body);}
  if self.words.is_some(){return self.retirement.next_owner_work::<Vec<u16>>(true,&None,body);}
  if self.packed.is_some(){return self.retirement.next_owner_work::<String>(true,&None,body);}
  if self.sets.is_some(){return self.retirement.next_owner_work::<Vec<String>>(true,&None,body);}
  if self.cell_rows.is_some(){return self.retirement.next_owner_work::<Vec<BitmapPixelCell>>(true,&None,body);}
  if self.limits.is_some()||self.released.is_some(){return self.retirement.next_owner_work::<Vec<BitmapRestrictedPixel>>(true,&None,body);}
  if let Some(o)=self.inverse_close.as_ref(){return o.close_work_demand(c.mutations,body);}
  if self.inverse.is_some()||self.ledger.is_some()||self.messages.is_some(){return Ok(1);}
  Ok(0)
 }
 fn requires_original_birth(&self)->bool{self.flight.idle()&&!self.retirement.is_empty()&&self.retirement.requires_original_birth()}
 fn requires_original_control(&self)->bool{if let Some(loaned)=self.flight.loaned(){return loaned;}!self.retirement.is_empty()&&self.retirement.requires_original_control()}
 fn close_original_birth_step(&mut self,original:&mut OriginalRetirementCloseLoan<'_>,grant:RetainedCloneGrant)->semio_framework_value::OriginalRetirementPoll{self.retirement.step_original_birth(original,grant)}
 fn close_reply<'r>(&mut self,c:RetainedMutationCloseContext<'_,M>,mut original:Option<&mut OriginalRetirementCloseLoan<'_>>,body:usize,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>,recover:bool)->Result<Done<'r>,ValueError>{
  let base=effect.performed_work();let mut work:u128=0;
  let result:Result<RetainedCloneStep,RetirementPollExit>=(||{
   assert!(self.closing);
   let route:u8;
   if recover{route=self.flight.route().ok_or_else(||ValueError::invariant("bitmap close has no recorded route"))?;}else{
    if !self.flight.idle(){return Err(ValueError::invariant("bitmap close requires recovery").into());}
    if self.terminal_is_empty(){return Ok(RetainedCloneStep::Complete(Default::default()));}
    let q=self.close_demand(c,body)?;if !fits(q,effect){return Ok(RetainedCloneStep::Progress(Default::default()));}
    if self.requires_original_birth(){return Err(ValueError::invariant("bitmap close Birth must settle before effect").into());}
    if self.requires_original_control()&&original.is_none(){return Err(ValueError::invariant("bitmap close requires its original controller").into());}
    if !self.retirement.is_empty(){route=if self.retirement.requires_original_control(){3}else{2};}
    else if self.inverse_close.is_some(){route=4;}
    else if self.inverse.is_some()&&self.diff.is_none()&&self.discarded.is_none()&&self.bytes.is_none()&&self.prior.is_none()&&self.mask.is_none()&&self.words.is_none()&&self.packed.is_none()&&self.sets.is_none()&&self.cell_rows.is_none()&&self.limits.is_none()&&self.released.is_none(){route=5;}
    else{
     macro_rules! begin{($field:expr)=>{let turn=self.retirement.begin_granted(&mut $field,effect);work+=turn.work;if let Some(s)=turn.result?{return Ok(RetainedCloneStep::Progress(s.progress()));}};}
     begin!(self.diff);begin!(self.discarded);begin!(self.bytes);begin!(self.prior);begin!(self.mask);begin!(self.words);begin!(self.packed);begin!(self.sets);begin!(self.cell_rows);begin!(self.limits);begin!(self.released);
     if self.inverse.is_some(){route=5;}
     else if let Some(o)=self.ledger.as_mut(){let turn=o.close_step(effect.grant());work+=u128::from(o.last_turn_work());let s=turn?;if o.terminal_is_empty(){self.ledger=None;}return Ok(RetainedCloneStep::Progress(s.progress()));}
     else if let Some(rows)=self.messages.take(){self.ledger=Some(protocol::MutationMessageLedgerRetirement::new(String::new(),rows));work+=1;return Ok(RetainedCloneStep::Progress(receipt(q)));}
     else{return Ok(RetainedCloneStep::Complete(Default::default()));}
    }
   }
   let step=match route{
    4=>{let close=self.inverse_close.as_mut().ok_or_else(||ValueError::invariant("bitmap inverse close is absent"))?;let s=polled(&mut self.flight,effect,recover,4,body,&mut work,|e|close.close_step(c.mutations,body,e))?.map_err(RetirementPollExit::from)?;if close.terminal_is_empty(){self.inverse_close=None;}s}
    5=>polled(&mut self.flight,effect,recover,5,body,&mut work,|e|FactoryVectorRetirement::admit(&mut *self.inverse,&mut self.inverse_close,e))?.map_err(RetirementPollExit::from)?,
    _=>{
     let loan=if route==3{original.as_deref_mut()}else{None};let missing=||ValueError::invariant("bitmap original controller missing");
     retained_routed!(self.flight,effect,recover,route,body,0,loan,work,|r| match route{
      2=>self.retirement.step_into(body,effect,r),
      3=>self.retirement.step_original_into(original.as_deref_mut().ok_or_else(missing)?,body,effect,r),
      _=>Err(ValueError::invariant("bitmap close route changed"))},
      match route{
      2=>self.retirement.recover_step_into(body,effect,r),
      3=>self.retirement.recover_step_original_into(original.as_deref_mut().ok_or_else(missing)?,body,effect,r),
      _=>Err(ValueError::invariant("bitmap close route changed"))})?
    }
   };
   Ok(RetainedCloneStep::Progress(step.progress()))
  })();
  conclude(effect,base,result,work,|step|step.progress(),reply)
 }
 fn terminal_is_empty(&self)->bool{self.diff.is_none()&&self.discarded.is_none()&&self.inverse.is_none()&&self.bytes.is_none()&&self.prior.is_none()&&self.mask.is_none()&&self.words.is_none()&&self.packed.is_none()&&self.sets.is_none()&&self.cell_rows.is_none()&&self.limits.is_none()&&self.released.is_none()&&self.messages.is_none()&&self.ledger.is_none()&&self.inverse_close.is_none()&&self.retirement.is_empty()&&self.flight.idle()}
}
impl Preparation{
 fn capacity(&self)->usize{
  let mut n=self.key_capacity+self.carried_capacity;for d in [self.diff.as_ref(),self.discarded.as_ref()].into_iter().flatten(){n+=d.pinned.removed.capacity()*size_of::<BitmapPinnedRemoval>()+d.pinned.inserted.capacity()*size_of::<BitmapPinnedInsertion>()+d.pinned.modified.capacity()*size_of::<BitmapPinnedModification>()+d.input.writes.capacity()*size_of::<BitmapInputWrite>()+d.palette.removed.capacity()*size_of::<u32>()+d.palette.inserted.capacity()*size_of::<BitmapPaletteInsertion>()+d.palette.recolored.capacity()*size_of::<BitmapPaletteRecolor>()+d.restricted.as_ref().map_or(0,Vec::capacity)*size_of::<BitmapRestrictedPixel>();}
  n+=self.inverse.as_ref().map_or(0,|v|v.capacity()*size_of::<M>());
  n+=self.bytes.as_ref().map_or(0,Vec::capacity)+self.prior.as_ref().map_or(0,Vec::capacity)+self.mask.as_ref().map_or(0,Vec::capacity);
  n+=self.words.as_ref().map_or(0,Vec::capacity)*size_of::<u16>()+self.packed.as_ref().map_or(0,String::capacity)+self.sets.as_ref().map_or(0,Vec::capacity)*size_of::<String>();
  n+=self.cell_rows.as_ref().map_or(0,|v|v.capacity()*size_of::<BitmapPixelCell>());
  n+=(self.limits.as_ref().map_or(0,Vec::capacity)+self.released.as_ref().map_or(0,Vec::capacity))*size_of::<BitmapRestrictedPixel>();
  if let Some(rows)=self.messages.as_ref(){n+=rows.capacity()*size_of::<protocol::MutationMessage>()+rows.iter().map(|r|r.code.0.capacity()+r.message.capacity()+r.target.capacity()*size_of::<String>()+r.target.iter().map(String::capacity).sum::<usize>()).sum::<usize>();}n
 }
 fn finalize(&mut self,m:&M,p:&BitmapSnapshot,effect:&mut RetainedAllocationEffect<'_>)->Result<(),ValueError>{
  let d=self.diff.as_mut().ok_or_else(refusal)?;
  match m{
   M::PinPixel(v)=>if !takes_pin(p,v.x,v.y,color_word(v.color)){self.skip(v.x,v.y);}else{match self.found{
    Some(i)=>if p.pinned[i].color!=v.color{let id=paid_pin_key(v.x,v.y,effect)?;self.key_capacity+=id.capacity();d.pinned.modified.push(BitmapPinnedModification{id,patch:BitmapPinnedPatch{color:Some(v.color)}})},
    None=>d.pinned.inserted.push(BitmapPinnedInsertion{index:self.insert_at,row:BitmapPinnedPixel{x:v.x,y:v.y,color:v.color}})
   }},
   M::UnpinPixel(v)=>if self.found.is_none(){self.skip(v.x,v.y);},
   M::SetInputPixels(_)|M::PaintInputStroke(_)=>if !self.same{let(x,y,width,height)=self.extent;let pixels=self.bytes.take().ok_or_else(refusal)?;self.carried_capacity+=pixels.capacity();d.input.writes.push(BitmapInputWrite::Region{region:BitmapPixelRegion{x,y,width,height,pixels}});},
   M::AddPaletteColor(_)|M::RemovePaletteColor(_)=>if !self.cell_rows.as_ref().ok_or_else(refusal)?.is_empty(){let cells=self.cell_rows.take().ok_or_else(refusal)?;self.carried_capacity+=cells.capacity()*size_of::<BitmapPixelCell>();d.input.writes.push(BitmapInputWrite::Cells{cells});},
   M::PinSolution(_)|M::RestorePins(_)=>if self.same{*self.discarded=self.diff.take();*self.diff=Some(BitmapDiff::default());},
   _=>{}
  }
  if restricts(m)&&!self.limits_same{let rows=self.limits.take();self.diff.as_mut().ok_or_else(refusal)?.restricted=rows;}
  let warning=match m{
   M::ChangeSeed(_)=>self.diff.as_ref().ok_or_else(refusal)?.seed.is_none(),
   M::ResizeInput(_)=>self.diff.as_ref().ok_or_else(refusal)?.input.size.is_none(),
   M::ResizeOutput(_)=>self.diff.as_ref().ok_or_else(refusal)?.output.is_none(),
   M::ChangeModel(_)=>self.diff.as_ref().ok_or_else(refusal)?.model.is_none(),
   M::ChangeSolver(_)=>self.diff.as_ref().ok_or_else(refusal)?.solver.is_none(),
   M::ChangePaletteColor(_)=>self.diff.as_ref().ok_or_else(refusal)?.palette.recolored.is_empty(),
   M::PinPixel(v)=>self.skipped==0&&self.found.is_some_and(|i|p.pinned[i].color==v.color),
   M::RestrictPixels(_)=>self.limits_same&&self.released_pins==0&&self.skipped==0,
   M::SetInputPixels(_)|M::PaintInputStroke(_)=>self.same,
   M::PinSolution(_)|M::RestorePins(_)=>self.same&&self.skipped==0,
   _=>false};
  self.pending_kind=if self.skipped>0&&self.released_pins>0{6}else{0};
  self.diagnostic_kind=if warning{1}else if self.skipped>0{5}else if self.released_pins>0{6}else if matches!(m,M::ResizeOutput(_))&&(!self.diff.as_ref().ok_or_else(refusal)?.pinned.removed.is_empty()||self.released_cells>0){2}else if matches!(m,M::PaintInputStroke(_))&&self.partial{3}else{0};
  self.noop=protocol::DiffAlgebra::<BitmapSnapshot>::is_empty(self.diff.as_ref().ok_or_else(refusal)?);Ok(())
 }
 fn inverse_rect(&self,m:&M,p:&BitmapSnapshot)->BitmapPixelRect{match m{M::RestrictPixels(v)=>v.rect(),M::ResizeOutput(_)=>BitmapPixelRect{x:self.extent.0,y:self.extent.1,width:self.extent.2,height:self.extent.3},_=>assigned_rect(m,p)}}
 fn inverse_capacity(&self,m:&M,p:&BitmapSnapshot)->usize{match self.inverse_phase{
  0=>self.inverse_count(m,p)*size_of::<M>(),
  1|12 if assigns(m)||matches!(m,M::RestrictPixels(_))||self.inverse_phase==12=>self.inverse_rect(m,p).area()*size_of::<u16>(),
  11=>if matches!(m,M::RestrictPixels(_)){self.named*size_of::<String>()}else{self.released_cells*size_of::<String>()},
  2 if matches!(m,M::RestrictPixels(_))=>1024,
  14=>1024,
  4=>self.extent.2 as usize*self.extent.3 as usize,
  7=>packed_len(self.inverse_rect(m,p).area()*if self.wide{2}else{1}),
  _=>0
 }}
 /// 📌️ One step of a pin edit's undo: the prior word of the next rectangle pixel.
 fn revert_pins(&mut self,m:&M,p:&BitmapSnapshot)->Result<(),ValueError>{
  let rect=assigned_rect(m,p);let area=rect.area();
  if self.cursor>=area{self.inverse_phase=7;return Ok(());}
  let(x,y)=rect.pixel(self.cursor);
  if p.pinned.get(self.index).is_some_and(|row|(row.y,row.x)<(y,x)){self.index+=1;return Ok(());}
  let old=pin_word(p.pinned.get(self.index).filter(|row|(row.x,row.y)==(x,y)).map(|row|row.color));let new=assigned_word(m,self.cursor,area);
  let word=if new==PIXEL_KEEP||new==old||!takes_pin(p,x,y,new){PIXEL_KEEP}else{old};
  self.words.as_mut().ok_or_else(refusal)?.push(word);self.wide|=!narrow_word(word);self.cursor+=1;Ok(())
 }
 /// 📍️ One step of bringing back the pins a restriction released.
 fn revert_released(&mut self,m:&M,p:&BitmapSnapshot)->Result<(),ValueError>{
  let M::RestrictPixels(v)=m else{return Err(refusal());};let rect=v.rect();
  if self.cursor>=rect.area(){self.inverse_phase=7;return Ok(());}
  let(x,y)=rect.pixel(self.cursor);
  if p.pinned.get(self.index).is_some_and(|row|(row.y,row.x)<(y,x)){self.index+=1;return Ok(());}
  let held=p.pinned.get(self.index).filter(|row|(row.x,row.y)==(x,y)).map(|row|row.color);
  let word=match(named_set(v,x,y),held){(Some(set),Some(color))if releases_pin(p,x,y,set,color)=>pin_word(Some(color)),_=>PIXEL_KEEP};
  self.words.as_mut().ok_or_else(refusal)?.push(word);self.wide|=!narrow_word(word);self.cursor+=1;Ok(())
 }
 /// 🚧️ One step of a restriction's undo: the prior set of the next rectangle pixel.
 fn revert_restriction(&mut self,v:&RestrictPixels,p:&BitmapSnapshot,effect:&mut RetainedAllocationEffect<'_>)->Result<(),ValueError>{
  let rect=v.rect();let area=rect.area();
  if self.cursor>=area{self.inverse_phase=7;return Ok(());}
  let(x,y)=rect.pixel(self.cursor);
  if p.restricted.get(self.index).is_some_and(|row|(row.y,row.x)<(y,x)){self.index+=1;return Ok(());}
  let count=p.restricted[self.index..].iter().take_while(|row|(row.x,row.y)==(x,y)).count();let prior=&p.restricted[self.index..self.index+count];
  let new=packed_word(&v.cells,self.cursor,area).filter(|word|*word!=PIXEL_KEEP).and_then(|word|v.sets.get(usize::from(word)));
  let word=match new{Some(new) if takes_set(p,x,y,new)&&!prior.iter().map(|row|row.color).eq(surviving_colors(new,p.input.palette.len()))=>self.set_index(prior,effect)?,_=>PIXEL_KEEP};
  self.words.as_mut().ok_or_else(refusal)?.push(word);self.wide|=!narrow_word(word);self.cursor+=1;Ok(())
 }
 /// 🎨️ The twin of `set_word`: the word of the colours of `rows`, a new set only when none of the last few is it.
 fn set_index(&mut self,rows:&[BitmapRestrictedPixel],effect:&mut RetainedAllocationEffect<'_>)->Result<u16,ValueError>{
  let sets=self.sets.as_mut().ok_or_else(refusal)?;
  if let Some(at)=sets.iter().enumerate().rev().take(SETS_SEARCHED).find(|(_,set)|packed_colors(set).eq(rows.iter().map(|row|row.color))).map(|(at,_)|at){return Ok(at as u16);}
  let mut set=String::from_utf8(allocate(packed_len(rows.len()),effect)?).map_err(|_|ValueError::invariant("bitmap colour set is not UTF-8"))?;let mut packer=BitmapPacker::default();for row in rows{packer.push(&mut set,row.color as u8);}packer.finish(&mut set);
  self.key_capacity+=set.capacity();sets.push(set);Ok((sets.len()-1)as u16)
 }
 /// 📤️ Packs one word of the undo per step, then publishes it.
 fn pack(&mut self,m:&M,p:&BitmapSnapshot)->Result<(),ValueError>{
  let rect=self.inverse_rect(m,p);let stride=if self.wide{2}else{1};
  let text=self.packed.as_mut().ok_or_else(refusal)?;
  if let Some(&word)=self.words.as_ref().ok_or_else(refusal)?.get(self.cursor){self.packer.push_word(text,word,stride);self.cursor+=1;return Ok(());}
  self.packer.finish(text);
  let text=self.packed.take().ok_or_else(refusal)?;self.carried_capacity+=text.capacity();
  let inverse=self.inverse.as_mut().ok_or_else(refusal)?;
  if self.pin_pass{inverse.push(mutations::restore_pins(RestorePins{x:rect.x,y:rect.y,width:rect.width,height:rect.height,pins:text}));
   if matches!(m,M::RestrictPixels(_))&&!self.limits_same{self.pin_pass=false;self.words.as_mut().ok_or_else(refusal)?.clear();self.wide=false;self.cursor=0;self.index=0;self.inverse_phase=11;return Ok(());}
  }else{
   let sets=self.sets.take().ok_or_else(refusal)?;self.carried_capacity+=sets.capacity()*size_of::<String>();
   inverse.push(mutations::restrict_pixels(RestrictPixels{x:rect.x,y:rect.y,width:rect.width,height:rect.height,sets,cells:text}));
   if matches!(m,M::ResizeOutput(_)){inverse.push(mutations::resize_output(p.output.width,p.output.height,p.output.periodic));}
  }
  self.inverse_phase=9;Ok(())
 }
 fn inverse_count(&self,m:&M,p:&BitmapSnapshot)->usize{if self.noop{return 0;}match m{
  M::PinSolution(_)|M::RestorePins(_)=>usize::from(!self.same),
  M::ResizeInput(v)=>if(v.width,v.height)==(p.input.width,p.input.height){0}else{3},
  M::ResizeOutput(v)=>if(v.width,v.height,v.periodic)==(p.output.width,p.output.height,p.output.periodic){0}else{p.pinned.len()+1+usize::from(self.released_cells>0)},
  M::RestrictPixels(_)=>usize::from(!self.limits_same)+usize::from(self.released_pins>0),
  M::PinPixel(v)=>usize::from(self.found.is_none_or(|i|p.pinned[i].color!=v.color)),
  _=>1
 }}
 fn inverse_scalar(&mut self,m:&M,p:&BitmapSnapshot){
  let Some(rows)=self.inverse.as_mut()else{return};match m{
   M::ChangeSeed(_)=>rows.push(mutations::change_seed(p.seed)),
   M::ChangeSolver(_)=>rows.push(mutations::change_solver(p.solver)),
   M::ChangeModel(_)=>rows.push(mutations::change_model(p.model.pattern_size,p.model.symmetry,p.model.periodic_input,p.model.ground)),
   M::AddPaletteColor(v)=>rows.push(mutations::remove_palette_color(v.index)),
   M::RemovePaletteColor(v)=>rows.push(mutations::add_palette_color(v.index,p.input.palette[v.index])),
   M::ChangePaletteColor(v)=>rows.push(mutations::change_palette_color(v.index,p.input.palette[v.index])),
   M::PinPixel(v)=>rows.push(match self.found{Some(i)=>mutations::pin_pixel(v.x,v.y,p.pinned[i].color),None=>mutations::unpin_pixel(v.x,v.y)}),
   M::UnpinPixel(_)=>{if let Some(row)=self.found.and_then(|at|p.pinned.get(at)){rows.push(mutations::pin_pixel(row.x,row.y,row.color));}},
   M::SetInputPixels(_)|M::PaintInputStroke(_)=>{let(x,y,w,h)=self.extent;let pixels=self.prior.take().unwrap_or_default();self.carried_capacity+=pixels.capacity();rows.push(mutations::set_input_pixels(x,y,w,h,pixels));},
   _=>unreachable!()
  }
 }
}
impl Drop for Preparation{
 fn drop(&mut self){let empty=self.terminal_is_empty();assert!(std::thread::panicking()||empty,"Bitmap preparation requires admitted closure");if empty{unsafe{ManuallyDrop::drop(&mut self.diff);ManuallyDrop::drop(&mut self.discarded);ManuallyDrop::drop(&mut self.inverse);ManuallyDrop::drop(&mut self.bytes);ManuallyDrop::drop(&mut self.prior);ManuallyDrop::drop(&mut self.mask);ManuallyDrop::drop(&mut self.words);ManuallyDrop::drop(&mut self.packed);ManuallyDrop::drop(&mut self.sets);ManuallyDrop::drop(&mut self.cell_rows);ManuallyDrop::drop(&mut self.limits);ManuallyDrop::drop(&mut self.released);ManuallyDrop::drop(&mut self.messages);}}}
}

#[cfg(test)]
#[path="🧪️tests/🦀️.rs"]
mod tests;
