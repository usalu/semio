//! 🎚️ Incremental arrangement witnesses for paint clipped by nested mattes.
use super::{PreparedScene,PreparedPaint,PreparedSceneIdentity,quad_contains};
use super::super::super::PreparedRegionQueryJob;
use semio_s_artifact_draw_drawing_scene::preparation::DocumentSceneError;
use semio_s_artifact_draw_drawing_scene::view::matte_scope_depth;
use std::collections::BTreeMap;

type Point=[f64;2];
type Edge=[Point;2];
pub(super) type Members=BTreeMap<String,Vec<usize>>;
fn contains([x,y,r,b]:[f64;4],p:Point)->bool{p[0]>=x&&p[0]<=r&&p[1]>=y&&p[1]<=b}
fn overlaps(a:[f64;4],b:[f64;4])->bool{a[0]<=b[2]&&a[2]>=b[0]&&a[1]<=b[3]&&a[3]>=b[1]}
fn bounds([a,b]:Edge)->[f64;4]{[a[0].min(b[0]),a[1].min(b[1]),a[0].max(b[0]),a[1].max(b[1])]}
fn intersection([a,b]:Edge,[c,d]:Edge)->Option<Point>{let(ax,ay,bx,by,cx,cy)=(b[0]-a[0],b[1]-a[1],d[0]-c[0],d[1]-c[1],c[0]-a[0],c[1]-a[1]);let determinant=ax*by-ay*bx;if determinant==0.0{return None;}let t=(cx*by-cy*bx)/determinant;let u=(cx*ay-cy*ax)/determinant;(t>=0.0&&t<=1.0&&u>=0.0&&u<=1.0).then_some([a[0]+t*ax,a[1]+t*ay])}

struct Frame{entry:usize,at:usize,member:usize,waiting:bool,painted:bool,query:Option<PreparedRegionQueryJob>}
impl Frame{fn new(entry:usize,at:usize)->Self{Self{entry,at,member:0,waiting:false,painted:false,query:None}}}
struct Coverage{point:Point,frames:Vec<Frame>,returned:Option<bool>,memo:BTreeMap<usize,bool>}
impl Coverage{
 fn new(entry:usize,point:Point)->Self{Self{point,frames:vec![Frame::new(entry,0)],returned:None,memo:BTreeMap::new()}}
 fn finish(&mut self,value:bool)->Option<bool>{let frame=self.frames.pop().unwrap();self.memo.insert(frame.entry,value);if self.frames.is_empty(){Some(value)}else{self.returned=Some(value);None}}
 fn advance(&mut self,scene:&PreparedScene,members:&Members,identity:PreparedSceneIdentity)->Result<Option<bool>,DocumentSceneError>{
  let frame=self.frames.last_mut().unwrap();let node=&scene.plan.nodes[frame.entry];let geometry=&scene.geometry[frame.entry];
  if !frame.painted{
   if let Some(&known)=self.memo.get(&frame.entry){return Ok(self.finish(known));}
   if !geometry.bounds.is_some_and(|b|contains(b,self.point)){return Ok(self.finish(false));}
   match &geometry.paint{
    PreparedPaint::Empty=>return Ok(self.finish(false)),
    PreparedPaint::Image(quad)=>{if !quad_contains(*quad,self.point,0.0){return Ok(self.finish(false));}frame.painted=true;return Ok(None);},
    PreparedPaint::Path(regions)=>{
     if regions.flatness!=identity.flatness{return Err("Prepared scene cache precision changed".into());}
     if frame.query.is_none(){frame.query=Some(PreparedRegionQueryJob::new(identity.stamp(frame.entry),self.point,0.0,identity.flatness)?);return Ok(None);}
     let query=frame.query.as_mut().unwrap();if !query.advance(regions,identity.stamp(frame.entry),1)?.done{return Ok(None);}let hit=query.result(identity.stamp(frame.entry))?;frame.query=None;if !hit{return Ok(self.finish(false));}frame.painted=true;return Ok(None);
    }
   }
  }
  if frame.waiting{frame.waiting=false;if self.returned.take().unwrap_or(false){frame.at+=1;frame.member=0;}return Ok(None);}
  if frame.at>=node.groups.len(){return Ok(self.finish(true));}
  let Some(options)=members.get(node.groups[frame.at].id.as_str())else{frame.at+=1;return Ok(None);};
  if frame.member>=options.len(){return Ok(self.finish(false));}
  let entry=options[frame.member];frame.member+=1;frame.waiting=true;let depth=matte_scope_depth(&scene.plan.nodes[entry].groups).unwrap_or(0);self.frames.push(Frame::new(entry,depth));Ok(None)
 }
}

#[derive(Clone,PartialEq)]
struct EdgeSource{rectangle:usize,source:usize,slot:usize,contour:usize,edge:usize,piece:usize}
impl EdgeSource{
 fn new()->Self{Self{rectangle:0,source:0,slot:0,contour:0,edge:0,piece:0}}
 fn next(&mut self,scene:&PreparedScene,sources:&[usize],rect:[f64;4])->Option<Option<Edge>>{
  if self.rectangle<4{let [x,y,r,b]=rect;let p=[[x,y],[r,y],[r,b],[x,b]];let at=self.rectangle;self.rectangle+=1;return Some(Some([p[at],p[(at+1)%4]]));}
  let Some(&entry)=sources.get(self.source)else{return None};let geometry=&scene.geometry[entry];
  if !geometry.bounds.is_some_and(|b|overlaps(b,rect)){self.source+=1;self.slot=0;self.contour=0;self.edge=0;self.piece=0;return Some(None);}
  match &geometry.paint{
   PreparedPaint::Empty=>{self.source+=1;self.slot=0;self.contour=0;self.edge=0;self.piece=0;Some(None)},
   PreparedPaint::Image(quad)=>{if self.edge<4{let at=self.edge;self.edge+=1;Some(Some([quad[at],quad[(at+1)%4]]))}else{self.source+=1;self.edge=0;Some(None)}},
   PreparedPaint::Path(regions)=>{
    if self.slot<2{let contours=if self.slot==0{&regions.fill}else{&regions.stroke};let Some(c)=contours.get(self.contour)else{self.slot+=1;self.contour=0;self.edge=0;return Some(None);};if self.edge>=c.len(){self.contour+=1;self.edge=0;return Some(None);}let at=self.edge;self.edge+=1;return Some(Some([c[at],c[(at+1)%c.len()]]));}
    if self.contour>=regions.lines.len(){self.source+=1;self.slot=0;self.contour=0;self.edge=0;self.piece=0;return Some(None);}
    if self.piece>=regions.line_slots(self.contour){self.contour+=1;self.piece=0;self.edge=0;return Some(None);}
    let Some(piece)=regions.line_piece(self.contour,self.piece)else{self.piece+=1;self.edge=0;return Some(None);};let corners=piece.corners();if self.edge>=corners.len(){self.piece+=1;self.edge=0;return Some(None);}let at=self.edge;self.edge+=1;Some(Some([corners[at],corners[(at+1)%corners.len()]]))
   }
  }
 }
}

/// 🔬️ One witness, contour edge or edge-pair per turn, with nested matte point tests.
pub(super) struct MaskedCrossing{entry:usize,rect:[f64;4],sources:Vec<usize>,seen:std::collections::BTreeSet<usize>,expand:usize,group:usize,member:usize,edges:EdgeSource,inner:Option<EdgeSource>,stop:Option<EdgeSource>,current:Option<Edge>,center:bool,coverage:Option<Coverage>,selection:Option<[f64;4]>,seen_paint:bool}
impl MaskedCrossing{
 pub(super) fn new(entry:usize,rect:[f64;4],selection:Option<[f64;4]>)->Self{Self{entry,rect,sources:vec![entry],seen:std::iter::once(entry).collect(),expand:0,group:0,member:0,edges:EdgeSource::new(),inner:None,stop:None,current:None,center:false,coverage:None,selection,seen_paint:false}}
 pub(super) fn advance(&mut self,scene:&PreparedScene,members:&Members,identity:PreparedSceneIdentity)->Result<Option<bool>,DocumentSceneError>{
  if self.expand<self.sources.len(){let entry=self.sources[self.expand];let node=&scene.plan.nodes[entry];let first=if entry==self.entry{0}else{matte_scope_depth(&node.groups).unwrap_or(0)};if self.group<first{self.group=first;return Ok(None);}if self.group>=node.groups.len(){self.expand+=1;self.group=0;self.member=0;return Ok(None);}if let Some(options)=members.get(node.groups[self.group].id.as_str()){if let Some(&next)=options.get(self.member){self.member+=1;if self.seen.insert(next){self.sources.push(next);}return Ok(None);}}self.group+=1;self.member=0;return Ok(None);}
  if let Some(coverage)=self.coverage.as_mut(){match coverage.advance(scene,members,identity)?{Some(true)=>{let point=coverage.point;self.coverage=None;if let Some(selection)=self.selection{self.seen_paint=true;if !contains(selection,point){return Ok(Some(false));}}else{return Ok(Some(true));}},Some(false)=>self.coverage=None,None=>{}}return Ok(None);}
  if !self.center{self.center=true;self.coverage=Some(Coverage::new(self.entry,[(self.rect[0]+self.rect[2])*0.5,(self.rect[1]+self.rect[3])*0.5]));return Ok(None);}
  if let Some(edge)=self.current{
   let inner=self.inner.as_mut().unwrap();if Some(&*inner)==self.stop.as_ref(){self.current=None;self.inner=None;self.stop=None;return Ok(None);}
   if let Some(Some(prior))=inner.next(scene,&self.sources,self.rect){if overlaps(bounds(prior),self.rect)&&overlaps(bounds(edge),bounds(prior)){if let Some(hit)=intersection(edge,prior){if contains(self.rect,hit){self.coverage=Some(Coverage::new(self.entry,hit));}}}}return Ok(None);
  }
  match self.edges.next(scene,&self.sources,self.rect){None=>Ok(Some(self.selection.is_some()&&self.seen_paint)),Some(None)=>Ok(None),Some(Some(edge))=>{if overlaps(bounds(edge),self.rect){self.current=Some(edge);self.inner=Some(EdgeSource::new());self.stop=Some(self.edges.clone());if contains(self.rect,edge[0]){self.coverage=Some(Coverage::new(self.entry,edge[0]));}}Ok(None)}}
 }
}


struct SidePaint{slot:usize,contour:usize,edge:usize,piece:usize,winding:[i64;2],painted:[bool;2]}
impl SidePaint{
 fn new()->Self{Self{slot:0,contour:0,edge:0,piece:0,winding:[0;2],painted:[false;2]}}
 fn edge(&mut self,p:Point,n:Point,a:Point,b:Point){for side in 0..2{self.winding[side]+=super::lasso::side_winding(p,n,if side==0{-1.0}else{1.0},a,b);}}
 fn advance(&mut self,paint:&PreparedPaint,p:Point,n:Point,flatness:f64)->Result<Option<[bool;2]>,DocumentSceneError>{
  match paint{
   PreparedPaint::Empty=>Ok(Some([false;2])),
   PreparedPaint::Image(quad)=>{if self.edge<4{let at=self.edge;self.edge+=1;self.edge(p,n,quad[at],quad[(at+1)%4]);Ok(None)}else{Ok(Some(self.winding.map(|v|v!=0)))}},
   PreparedPaint::Path(regions)=>{
    if regions.flatness!=flatness{return Err("Prepared scene cache precision changed".into());}
    if self.slot<2{let contours=if self.slot==0{&regions.fill}else{&regions.stroke};if let Some(c)=contours.get(self.contour){if self.edge<c.len(){let at=self.edge;self.edge+=1;self.edge(p,n,c[at],c[(at+1)%c.len()]);return Ok(None);}self.contour+=1;self.edge=0;return Ok(None);}for side in 0..2{let inside=if self.slot==0&&regions.fill_rule==semio_s_artifact_draw_drawing_model::fill_rule::FillRule::Evenodd{self.winding[side]%2!=0}else{self.winding[side]!=0};self.painted[side]|=inside;}self.slot+=1;self.contour=0;self.edge=0;self.winding=[0;2];return Ok(None);}
    if self.contour>=regions.lines.len(){return Ok(Some(self.painted));}
    if self.piece>=regions.line_slots(self.contour){self.contour+=1;self.piece=0;self.edge=0;return Ok(None);}
    let Some(piece)=regions.line_piece(self.contour,self.piece)else{self.piece+=1;return Ok(None);};let corners=piece.corners();if self.edge<corners.len(){let at=self.edge;self.edge+=1;self.edge(p,n,corners[at],corners[(at+1)%corners.len()]);return Ok(None);}for side in 0..2{self.painted[side]|=self.winding[side]!=0;}self.winding=[0;2];self.edge=0;self.piece+=1;Ok(None)
   }
  }
 }
}
struct SideFrame{entry:usize,at:usize,member:usize,waiting:bool,paint:SidePaint,sides:Option<[bool;2]>,allowed:[bool;2]}
impl SideFrame{fn new(entry:usize,at:usize)->Self{Self{entry,at,member:0,waiting:false,paint:SidePaint::new(),sides:None,allowed:[false;2]}}}
struct SideCoverage{point:Point,normal:Point,frames:Vec<SideFrame>,returned:Option<[bool;2]>,memo:BTreeMap<usize,[bool;2]>}
impl SideCoverage{
 fn new(entry:usize,point:Point,normal:Point)->Self{Self{point,normal,frames:vec![SideFrame::new(entry,0)],returned:None,memo:BTreeMap::new()}}
 fn finish(&mut self,value:[bool;2])->Option<[bool;2]>{let frame=self.frames.pop().unwrap();self.memo.insert(frame.entry,value);if self.frames.is_empty(){Some(value)}else{self.returned=Some(value);None}}
 fn advance(&mut self,scene:&PreparedScene,members:&Members,flatness:f64)->Result<Option<[bool;2]>,DocumentSceneError>{
  let frame=self.frames.last_mut().unwrap();let node=&scene.plan.nodes[frame.entry];
  if frame.sides.is_none(){if let Some(&known)=self.memo.get(&frame.entry){return Ok(self.finish(known));}if let Some(sides)=frame.paint.advance(&scene.geometry[frame.entry].paint,self.point,self.normal,flatness)?{if !sides[0]&&!sides[1]{return Ok(self.finish(sides));}frame.sides=Some(sides);}return Ok(None);}
  if frame.waiting{frame.waiting=false;let value=self.returned.take().unwrap();for side in 0..2{frame.allowed[side]|=value[side];}return Ok(None);}
  if frame.at>=node.groups.len(){let sides=frame.sides.unwrap();return Ok(self.finish(sides));}
  let Some(options)=members.get(node.groups[frame.at].id.as_str())else{frame.at+=1;return Ok(None);};
  if frame.member>=options.len()||frame.allowed==[true,true]{let mut sides=frame.sides.unwrap();for side in 0..2{sides[side]&=frame.allowed[side];}if !sides[0]&&!sides[1]{return Ok(self.finish(sides));}frame.sides=Some(sides);frame.at+=1;frame.member=0;frame.allowed=[false;2];return Ok(None);}
  let entry=options[frame.member];frame.member+=1;frame.waiting=true;let depth=matte_scope_depth(&scene.plan.nodes[entry].groups).unwrap_or(0);self.frames.push(SideFrame::new(entry,depth));Ok(None)
 }
}
fn cut([from,to]:Edge,[a,b]:Edge,cuts:&mut Vec<f64>){let(dx,dy,ex,ey,ox,oy)=(to[0]-from[0],to[1]-from[1],b[0]-a[0],b[1]-a[1],a[0]-from[0],a[1]-from[1]);let denominator=dx*ey-dy*ex;let length=dx.hypot(dy);if length==0.0{return;}if denominator.abs()>f64::EPSILON*16.0*length*ex.hypot(ey){let t=(ox*ey-oy*ex)/denominator;let u=(ox*dy-oy*dx)/denominator;if t>0.0&&t<1.0&&(0.0..=1.0).contains(&u){cuts.push(t);}}else if(ox*dy-oy*dx).abs()<=f64::EPSILON*8.0*a.into_iter().chain(from).fold(1.0_f64,|m,v|m.max(v.abs()))*length{for point in [a,b]{let t=if dx.abs()>=dy.abs(){(point[0]-from[0])/dx}else{(point[1]-from[1])/dy};if t>0.0&&t<1.0{cuts.push(t);}}}}
struct SortCuts{from:Vec<f64>,to:Vec<f64>,width:usize,start:usize,left:usize,right:usize,middle:usize,end:usize}
impl SortCuts{
 fn new(from:Vec<f64>)->Self{let len=from.len();Self{to:Vec::with_capacity(len),from,width:1,start:0,left:0,right:1.min(len),middle:1.min(len),end:2.min(len)}}
 fn advance(&mut self)->bool{let len=self.from.len();if self.width>=len{return true;}if self.to.len()==len{std::mem::swap(&mut self.from,&mut self.to);self.to.clear();self.width*=2;self.start=0;self.left=0;self.middle=self.width.min(len);self.right=self.middle;self.end=(2*self.width).min(len);return false;}if self.left==self.middle&&self.right==self.end{self.start=self.end;self.left=self.start;self.middle=(self.start+self.width).min(len);self.right=self.middle;self.end=(self.start+2*self.width).min(len);return false;}let take_left=self.right>=self.end||(self.left<self.middle&&self.from[self.left]<=self.from[self.right]);if take_left{self.to.push(self.from[self.left]);self.left+=1;}else{self.to.push(self.from[self.right]);self.right+=1;}false}
}

/// 🪢️ Partitions contour and lasso edges and tests the two infinitesimal sides of every cell boundary.
pub(super) struct MaskedLasso{entry:usize,points:Vec<Point>,sources:Vec<usize>,seen:std::collections::BTreeSet<usize>,expand:usize,group:usize,member:usize,source:EdgeSource,edges:Vec<Edge>,polygon:usize,phase:u8,outer:usize,inner:usize,cuts:Vec<f64>,sort:Option<SortCuts>,interval:usize,point:Point,normal:Point,lasso_at:usize,winding:[i64;2],coverage:Option<SideCoverage>,visible:bool}
impl MaskedLasso{
 pub(super) fn new(entry:usize,points:&[Point])->Self{let mut source=EdgeSource::new();source.rectangle=4;Self{entry,points:points.to_vec(),sources:vec![entry],seen:std::iter::once(entry).collect(),expand:0,group:0,member:0,source,edges:Vec::new(),polygon:0,phase:0,outer:0,inner:0,cuts:Vec::new(),sort:None,interval:0,point:[0.0;2],normal:[0.0;2],lasso_at:0,winding:[0;2],coverage:None,visible:false}}
 pub(super) fn advance(&mut self,scene:&PreparedScene,members:&Members,identity:PreparedSceneIdentity)->Result<Option<bool>,DocumentSceneError>{
  if self.phase==0{if self.expand>=self.sources.len(){self.phase=1;return Ok(None);}let entry=self.sources[self.expand];let node=&scene.plan.nodes[entry];let first=if entry==self.entry{0}else{matte_scope_depth(&node.groups).unwrap_or(0)};if self.group<first{self.group=first;return Ok(None);}if self.group>=node.groups.len(){self.expand+=1;self.group=0;self.member=0;return Ok(None);}if let Some(options)=members.get(node.groups[self.group].id.as_str()){if let Some(&next)=options.get(self.member){self.member+=1;if self.seen.insert(next){self.sources.push(next);}return Ok(None);}}self.group+=1;self.member=0;return Ok(None);}
  if self.phase==1{match self.source.next(scene,&self.sources,[f64::NEG_INFINITY,f64::NEG_INFINITY,f64::INFINITY,f64::INFINITY]){Some(Some(edge))=>self.edges.push(edge),Some(None)=>{},None=>self.phase=2}return Ok(None);}
  if self.phase==2{if self.polygon<self.points.len(){let at=self.polygon;self.polygon+=1;self.edges.push([self.points[at],self.points[(at+1)%self.points.len()]]);}else{self.phase=3;}return Ok(None);}
  if self.phase==3{if self.outer>=self.edges.len(){return Ok(Some(self.visible));}let [a,b]=self.edges[self.outer];if a==b{self.outer+=1;return Ok(None);}self.cuts=vec![0.0,1.0];self.inner=0;self.phase=4;return Ok(None);}
  if self.phase==4{if self.inner<self.edges.len(){cut(self.edges[self.outer],self.edges[self.inner],&mut self.cuts);self.inner+=1;}else{self.sort=Some(SortCuts::new(std::mem::take(&mut self.cuts)));self.phase=5;}return Ok(None);}
  if self.phase==5{if self.sort.as_mut().unwrap().advance(){self.cuts=std::mem::take(&mut self.sort.as_mut().unwrap().from);self.sort=None;self.interval=0;self.phase=8;}return Ok(None);}
  if self.phase==8{if self.interval+1>=self.cuts.len(){self.outer+=1;self.phase=3;return Ok(None);}if self.cuts[self.interval]==self.cuts[self.interval+1]{self.interval+=1;return Ok(None);}let[a,b]=self.edges[self.outer];let t=(self.cuts[self.interval]+self.cuts[self.interval+1])*0.5;self.point=[a[0]*(1.0-t)+b[0]*t,a[1]*(1.0-t)+b[1]*t];self.normal=[a[1]-b[1],b[0]-a[0]];self.lasso_at=0;self.winding=[0;2];self.phase=6;return Ok(None);}
  if self.phase==6{if self.lasso_at<self.points.len(){let at=self.lasso_at;self.lasso_at+=1;let(a,b)=(self.points[at],self.points[(at+1)%self.points.len()]);for side in 0..2{self.winding[side]+=super::lasso::side_winding(self.point,self.normal,if side==0{-1.0}else{1.0},a,b);}}else{self.coverage=Some(SideCoverage::new(self.entry,self.point,self.normal));self.phase=7;}return Ok(None);}
  if let Some(sides)=self.coverage.as_mut().unwrap().advance(scene,members,identity.flatness)?{self.coverage=None;for side in 0..2{if sides[side]{self.visible=true;if self.winding[side]%2==0{return Ok(Some(false));}}}self.interval+=1;self.phase=8;}Ok(None)
 }
}

#[cfg(test)]
mod tests{
 use super::*;
 #[test]
 fn parallel_distant_endpoint_does_not_inflate_collinearity_tolerance(){let mut cuts=vec![0.0,1.0];cut([[0.0,0.0],[1.0,0.0]],[[0.5,1e-8],[1e9,1e-8]],&mut cuts);assert_eq!(cuts,[0.0,1.0]);}
}
