//! 🪵️ Straight blind CNC slot with declared vacuum support and bounded spindle motion.
pub type Bounds=[[f64;3];2];
#[derive(Clone,Copy,Debug)]
pub struct SlotCut{pub width:f64,pub length:f64,pub depth:f64}
#[derive(Clone,Copy,Debug)]
pub struct RouterTool{pub bed_width:f64,pub bed_depth:f64,pub flute_length:f64,pub stroke:f64,pub approach:f64,pub feed_travel:f64,pub minimum_web:f64,pub minimum_edge:f64,pub spindle_radius:f64,pub spindle_height:f64,pub spindle_bottom_offset:f64,pub head_size:[f64;3],pub head_offset:[f64;3],pub cup_radius:f64}
#[derive(Clone,Copy,Debug)]
pub struct RouterHold{pub bed:Bounds,pub cups:[[f64;2];3],pub vacuum_confirmed:bool}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Refusal{Material,Invalid,Datum,Cut,Web,Support,Stroke,Travel,Rig,Obstruction}
#[derive(Clone,Copy,Debug)]
pub struct SlotPlan{pub stock:Bounds,pub minimum_edge:f64,pub path:[[f64;2];2],pub floor:f64,pub cutter:Bounds,pub spindle:Bounds,pub head:Bounds,pub removed_volume:f64}
fn valid([a,b]:Bounds)->bool {a.into_iter().zip(b).all(|(x,y)|x.is_finite()&&y.is_finite()&&y>x)}
fn hits([a,b]:Bounds,[c,d]:Bounds)->bool {(0..3).all(|i|a[i]<=d[i]&&b[i]>=c[i])}
/// 🛠️ Plans a blind +X capsule pass with explicit bed and three cup witnesses.
pub fn plan_cnc_slot(stock:Bounds,timber:bool,datum:[f64;3],cut:SlotCut,t:RouterTool,hold:RouterHold,occupied:&[Bounds])->Result<SlotPlan,Refusal>{
 if !timber{return Err(Refusal::Material)}
 let dims=[t.bed_width,t.bed_depth,t.flute_length,t.stroke,t.approach,t.feed_travel,t.minimum_web,t.minimum_edge,t.spindle_radius,t.spindle_height,t.spindle_bottom_offset,t.cup_radius];
 if !valid(stock)||!valid(hold.bed)||!datum.into_iter().chain(t.head_offset).chain(hold.cups.into_iter().flatten()).chain([cut.width,cut.length,cut.depth]).all(f64::is_finite)||!dims.into_iter().chain(t.head_size).all(|v|v.is_finite()&&v>0.0)||occupied.iter().any(|b|!valid(*b)){return Err(Refusal::Invalid)}
 let [lo,hi]=stock;let [x,y,z]=datum;let near=|a:f64,b:f64|(a-b).abs()<1e-8;
 if !near(z,hi[2]){return Err(Refusal::Datum)}
 if cut.width<=0.0||cut.length<=cut.width||cut.depth<=0.0{return Err(Refusal::Cut)}
 let r=cut.width/2.0;let start=x+r;let end=x+cut.length-r;let floor=z-cut.depth;
 let minimum_edge=(x-lo[0]).min(hi[0]-x-cut.length).min(y-r-lo[1]).min(hi[1]-y-r);
 if minimum_edge<t.minimum_edge||floor-lo[2]<t.minimum_web{return Err(Refusal::Web)}
 let [bl,bh]=hold.bed;if !hold.vacuum_confirmed||!near(bh[2],lo[2])||bl[0]>lo[0]||bh[0]<hi[0]||bl[1]>lo[1]||bh[1]<hi[1]||bh[0]-bl[0]>t.bed_width+1e-8||bh[1]-bl[1]>t.bed_depth+1e-8{return Err(Refusal::Support)}
 for (i,[cx,cy]) in hold.cups.into_iter().enumerate(){if cx-t.cup_radius<lo[0]||cx+t.cup_radius>hi[0]||cy-t.cup_radius<lo[1]||cy+t.cup_radius>hi[1]{return Err(Refusal::Support)}for [px,py] in hold.cups[..i].iter().copied(){if (cx-px).hypot(cy-py)<=2.0*t.cup_radius{return Err(Refusal::Support)}}}
 if t.stroke<cut.depth+t.approach||t.flute_length<cut.depth{return Err(Refusal::Stroke)}if end-start>t.feed_travel{return Err(Refusal::Travel)}
 let cutter=[[start-r,y-r,floor],[end+r,y+r,z+t.approach+t.flute_length]];
 let spindle=[[start-t.spindle_radius,y-t.spindle_radius,floor+t.spindle_bottom_offset],[end+t.spindle_radius,y+t.spindle_radius,z+t.approach+t.spindle_bottom_offset+t.spindle_height]];
 let head=[[start+t.head_offset[0]-t.head_size[0]/2.0,y+t.head_offset[1]-t.head_size[1]/2.0,floor+t.head_offset[2]-t.head_size[2]/2.0],[end+t.head_offset[0]+t.head_size[0]/2.0,y+t.head_offset[1]+t.head_size[1]/2.0,z+t.approach+t.head_offset[2]+t.head_size[2]/2.0]];
 let mut spindle_start=spindle;spindle_start[1][0]=start+t.spindle_radius;let mut head_start=head;head_start[1][0]=start+t.head_offset[0]+t.head_size[0]/2.0;
 if t.spindle_radius<r||spindle[0][2]<=z||head[0][2]<=z||!hits(spindle_start,head_start){return Err(Refusal::Rig)}
 for &o in occupied{if hits(o,stock)||[cutter,spindle,head].into_iter().any(|b|hits(o,b)){return Err(Refusal::Obstruction)}}
 let removed_volume=cut.depth*(cut.width*(end-start)+std::f64::consts::PI*r*r);if !removed_volume.is_finite()||removed_volume<=0.0{return Err(Refusal::Invalid)}
 Ok(SlotPlan{stock,minimum_edge,path:[[start,y],[end,y]],floor,cutter,spindle,head,removed_volume})
}
