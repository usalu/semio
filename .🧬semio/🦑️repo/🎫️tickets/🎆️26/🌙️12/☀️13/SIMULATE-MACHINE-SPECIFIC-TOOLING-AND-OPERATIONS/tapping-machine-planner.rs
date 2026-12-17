//! 🧵️ Bounded pilot engagement and synchronized tapping motion; no helical solid is published.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TapHand {Right,Left}
impl TapHand { pub fn from_key(key:&str)->Option<Self>{match key{"right"=>Some(Self::Right),"left"=>Some(Self::Left),_=>None}} }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TapForm {SymmetricV}
impl TapForm { pub fn from_key(key:&str)->Option<Self>{match key{"symmetricV"=>Some(Self::SymmetricV),_=>None}} }
/// 🪪️ A caller-supplied live through-bore witness. Kernel integration must issue this from topology, not user data.
#[derive(Clone, Copy, Debug)]
pub struct TapPilot<'a> {pub revision:&'a str,pub bounds:[[f64;3];2],pub center:[f64;2],pub radius:f64,pub axis:[f64;3],pub through:bool,pub mild_steel:bool}
#[derive(Clone, Copy, Debug)]
pub struct TapTool {pub form:TapForm,pub hand:TapHand,pub flank_angle:f64,pub minor_radius:f64,pub major_radius:f64,pub pitch:f64,pub thread_depth:f64,pub lead_in:f64,pub overtravel:f64,pub flute_length:f64,pub max_stroke:f64,pub rpm:f64,pub collet_radius:f64,pub collet_length:f64}
#[derive(Clone, Copy, Debug)]
pub struct TapMotionPlan {pub pitch:f64,pub engagement:[f64;2],pub full_turns:f64,pub feed_travel:f64,pub spindle_turns:f64,pub feed_speed:f64,pub rotation_sign:f64,pub half_width:f64,pub reference_removed_volume:f64,pub flute:[[f64;3];2],pub collet:[[f64;3];2]}
/// 🧵️ Tests a certified live pilot, finite V profile, full travel, and swept collet/flute clearance.
pub fn plan_tapping(pilot:Option<TapPilot<'_>>,tool:TapTool,entry:[f64;3],occupied:&[[[f64;3];2]],tolerance:f64)->Option<TapMotionPlan>{
 let pilot=pilot?;let [lo,hi]=pilot.bounds;
 if pilot.revision.is_empty()||!pilot.through||!pilot.mild_steel||!tolerance.is_finite()||tolerance<=0.0
  || !lo.into_iter().chain(hi).chain(pilot.center).chain(pilot.axis).chain(entry).chain([pilot.radius]).all(f64::is_finite)
  || (0..3).any(|i|hi[i]<=lo[i]||!(hi[i]-lo[i]).is_finite())
  || ![tool.flank_angle,tool.minor_radius,tool.major_radius,tool.pitch,tool.thread_depth,tool.lead_in,tool.overtravel,tool.flute_length,tool.max_stroke,tool.rpm,tool.collet_radius,tool.collet_length].into_iter().all(|v|v.is_finite()&&v>tolerance)
  || tool.flank_angle>=std::f64::consts::PI||tool.major_radius<=tool.minor_radius+tolerance
  || (pilot.radius-tool.minor_radius).abs()>tolerance||(pilot.axis[0]).abs()>tolerance||(pilot.axis[1]).abs()>tolerance||(pilot.axis[2]-1.0).abs()>tolerance
  || (entry[0]-pilot.center[0]).abs()>tolerance||(entry[1]-pilot.center[1]).abs()>tolerance||(entry[2]-hi[2]).abs()>tolerance {return None;}
 let h=tool.major_radius-tool.minor_radius;let half_width=h*(tool.flank_angle*0.5).tan();let top=hi[2]-tool.lead_in;let bottom=top-tool.thread_depth;let tip_start=hi[2]+tool.lead_in;let tip_end=bottom-tool.overtravel;let travel=tip_start-tip_end;
 if ![h,half_width,top,bottom,tip_start,tip_end,travel].into_iter().all(f64::is_finite)||half_width<=tolerance||2.0*half_width>=tool.pitch||tool.thread_depth<tool.pitch||bottom<=lo[2]+tolerance||tip_end<lo[2]||travel>tool.max_stroke||tip_end+tool.flute_length<=hi[2]+tolerance
  || (0..2).any(|i|pilot.center[i]-tool.major_radius<=lo[i]+tolerance||pilot.center[i]+tool.major_radius>=hi[i]-tolerance){return None;}
 let [x,y]=pilot.center;let flute=[[x-tool.major_radius,y-tool.major_radius,tip_end],[x+tool.major_radius,y+tool.major_radius,tip_start+tool.flute_length]];
 let collet=[[x-tool.collet_radius,y-tool.collet_radius,tip_end+tool.flute_length],[x+tool.collet_radius,y+tool.collet_radius,tip_start+tool.flute_length+tool.collet_length]];
 let valid=|[a,b]:[[f64;3];2]|a.into_iter().chain(b).all(f64::is_finite)&&(0..3).all(|i|a[i]<b[i]);
 let hits=|[a,b]:[[f64;3];2],[c,d]:[[f64;3];2]|(0..3).all(|i|a[i]<=d[i]+tolerance&&b[i]>=c[i]-tolerance);
 if !valid(flute)||!valid(collet)||hits(collet,pilot.bounds)||occupied.iter().any(|o|!valid(*o)||hits(flute,*o)||hits(collet,*o)){return None;}
 let full_turns=tool.thread_depth/tool.pitch;let spindle_turns=travel/tool.pitch;let feed_speed=tool.pitch*tool.rpm/60.0;
 let reference_removed_volume=std::f64::consts::PI*(2.0*tool.minor_radius*h*half_width/tool.pitch+(2.0/3.0)*h*h*half_width/tool.pitch)*tool.thread_depth;
 if ![full_turns,spindle_turns,feed_speed,reference_removed_volume].into_iter().all(|v|v.is_finite()&&v>0.0){return None;}
 Some(TapMotionPlan {pitch:tool.pitch,engagement:[top,bottom],full_turns,feed_travel:travel,spindle_turns,feed_speed,rotation_sign:if tool.hand==TapHand::Right{-1.0}else{1.0},half_width,reference_removed_volume,flute,collet})
}
/// 🔄️ Returns down-feed and reverse retraction angles for the same axial travel.
pub fn tap_rotation(plan:&TapMotionPlan,travel:f64)->Option<[f64;2]>{if !travel.is_finite()||travel<0.0||travel>plan.feed_travel{return None;}let angle=plan.rotation_sign*std::f64::consts::TAU*travel/plan.pitch;if !angle.is_finite(){return None;}Some([angle,-angle])}
