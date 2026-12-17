//! 🪵️ Indexed hollow-chisel mortising of an aligned timber blank.
//! Each stroke idealizes square waste separation and chip evacuation after pilot clearance; fracture dynamics are outside the model.
pub type Bounds=[[f64;3];2];
#[derive(Clone,Copy,Debug)]
pub struct MortiseCut {pub width:f64,pub length:f64,pub depth:f64}
#[derive(Clone,Copy,Debug)]
pub struct MortiserTool {pub chisel_side:f64,pub chisel_inner:f64,pub chisel_length:f64,pub auger_diameter:f64,pub auger_length:f64,pub pilot_inset:f64,pub tip_height:f64,pub stroke:f64,pub approach:f64,pub index_travel:f64,pub min_web:f64,pub min_edge:f64,pub head_size:[f64;3],pub head_bottom_offset:f64,pub table:Bounds,pub fence:Bounds,pub clamp:Bounds}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Refusal{Timber,Invalid,Face,Chisel,Pilot,Stroke,Web,Support,Obstruction}
#[derive(Clone,Copy,Debug)]
pub struct MortisePlan {pub stock:Bounds,pub cut:Bounds,pub tool_sweep:Bounds,pub head_sweep:Bounds,pub first_center:f64,pub index_step:f64,pub plunges:usize,pub removed_volume:f64}
fn valid([lo,hi]:Bounds)->bool {lo.into_iter().zip(hi).all(|(a,b)|a.is_finite()&&b.is_finite()&&b>a)}
fn hits([a,b]:Bounds,[c,d]:Bounds)->bool {(0..3).all(|i|a[i]<=d[i]&&b[i]>=c[i])}
/// 🪚️ Plans finite vertical plunges and fully retracted index travel with conservative envelopes.
pub fn plan_mortise(stock:Bounds,timber:bool,face:bool,support:bool,datum:[f64;3],cut:MortiseCut,t:MortiserTool,occupied:&[Bounds])->Result<MortisePlan,Refusal>{
 if !timber{return Err(Refusal::Timber)}
 let dims=[cut.width,cut.length,cut.depth,t.chisel_side,t.chisel_inner,t.chisel_length,t.auger_diameter,t.auger_length,t.tip_height,t.stroke,t.approach,t.index_travel,t.min_web,t.min_edge,t.head_bottom_offset];
 if !valid(stock)||![t.table,t.fence,t.clamp].into_iter().all(valid)||occupied.iter().any(|b|!valid(*b))||!datum.into_iter().all(f64::is_finite)||!t.pilot_inset.is_finite()||!dims.into_iter().chain(t.head_size).all(|n|n.is_finite()&&n>0.0){return Err(Refusal::Invalid)}
 let [lo,hi]=stock;let [x,y,z]=datum;let near=|a:f64,b:f64|(a-b).abs()<1e-9;
 if !face||!near(z,hi[2]){return Err(Refusal::Face)}
 if cut.length<cut.width||t.chisel_inner>=t.chisel_side||!near(cut.width,t.chisel_side)||t.auger_diameter>=t.chisel_inner{return Err(Refusal::Chisel)}
 if t.pilot_inset<0.0||t.pilot_inset>=cut.depth||t.pilot_inset+t.auger_length>t.head_bottom_offset||t.auger_length<t.tip_height||t.auger_length<cut.depth-t.pilot_inset||t.chisel_length<cut.depth||t.head_bottom_offset<t.chisel_length{return Err(Refusal::Pilot)}
 let delta=cut.length-cut.width;if t.stroke<cut.depth+t.approach||t.index_travel<delta||t.head_bottom_offset<cut.depth{return Err(Refusal::Stroke)}
 if x-lo[0]<t.min_edge||hi[0]-x-cut.length<t.min_edge||y-cut.width/2.0-lo[1]<t.min_edge||hi[1]-y-cut.width/2.0<t.min_edge||hi[2]-cut.depth-lo[2]<t.min_web{return Err(Refusal::Web)}
 let [tl,th]=t.table;let [fl,fh]=t.fence;let [cl,ch]=t.clamp;
 if !support||!near(th[2],lo[2])||tl[0]>lo[0]||th[0]<hi[0]||tl[1]>lo[1]||th[1]<hi[1]||!near(fh[1],lo[1])||fh[0]<hi[0]||fl[0]>lo[0]||fh[2]<=lo[2]||fl[2]>=hi[2]||!near(cl[2],hi[2])||ch[0]<=lo[0]||cl[0]>=hi[0]||ch[1]<=lo[1]||cl[1]>=hi[1]{return Err(Refusal::Support)}
 let count=if delta==0.0{1}else{let n=(delta/cut.width).ceil();if !n.is_finite()||n>4095.0{return Err(Refusal::Invalid)}n as usize+1};let step=if count==1{0.0}else{delta/(count-1) as f64};
 let floor=z-cut.depth;let tool_sweep=[[x,y-cut.width/2.0,floor],[x+cut.length,y+cut.width/2.0,z+t.approach+t.chisel_length.max(t.pilot_inset+t.auger_length)]];
 let head_sweep=[[x+cut.width/2.0-t.head_size[0]/2.0,y-t.head_size[1]/2.0,floor+t.head_bottom_offset],[x+cut.length-cut.width/2.0+t.head_size[0]/2.0,y+t.head_size[1]/2.0,z+t.approach+t.head_bottom_offset+t.head_size[2]]];
 if occupied.iter().any(|b|hits(*b,stock)){return Err(Refusal::Obstruction)}
 for b in [t.table,t.fence,t.clamp].into_iter().chain(occupied.iter().copied()){if hits(b,tool_sweep)||hits(b,head_sweep){return Err(Refusal::Obstruction)}}
 let removed_volume=cut.width*cut.length*cut.depth;if !removed_volume.is_finite(){return Err(Refusal::Invalid)}
 Ok(MortisePlan{stock,cut:[[x,y-cut.width/2.0,floor],[x+cut.length,y+cut.width/2.0,z]],tool_sweep,head_sweep,first_center:x+cut.width/2.0,index_step:step,plunges:count,removed_volume})
}
