//! 🎨️ Canonical Lowpoly paint storage and compute extent.
/// 📏️ The texture sides an object may declare.
pub const LOWPOLY_PAINT_TEXTURE_SIZES:[u32;7]=[16,32,64,128,256,512,1024];
/// 🔢️ The sides a person chooses from; the two smallest are for fixtures and imports.
pub const LOWPOLY_PAINT_TEXTURE_CHOICES:[u32;5]=[64,128,256,512,1024];
/// 📏️ The side of an object that declares none.
pub const LOWPOLY_PAINT_DEFAULT_SIDE:u32=256;
/// 📐️ Canvas units the UV view spans, whatever the texture side.
pub const LOWPOLY_UV_CANVAS_EXTENT:f32=256.0;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct PaintTextureError{pub actual_bytes:usize}
impl PaintTextureError{pub const CODE:&'static str="lowpoly.paint.invalid-texture";}
impl std::fmt::Display for PaintTextureError{fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{write!(f,"{}: {} bytes",Self::CODE,self.actual_bytes)}}
impl std::error::Error for PaintTextureError{}
impl From<PaintTextureError> for semio_framework_value::ValueError{fn from(error:PaintTextureError)->Self{Self::new(semio_framework_value::ValueRefusalKind::InvalidValue,error.to_string())}}
/// 📏️ The side of a whole RGBA buffer of an allowed size.
pub fn paint_side(bytes:usize)->Option<usize>{LOWPOLY_PAINT_TEXTURE_SIZES.iter().map(|side|*side as usize).find(|side|side*side*4==bytes)}
pub fn validate_paint_pixels(pixels:&[u8])->Result<(),PaintTextureError>{if pixels.is_empty()||paint_side(pixels.len()).is_some(){Ok(())}else{Err(PaintTextureError{actual_bytes:pixels.len()})}}
pub fn validate_compute_pixels(pixels:&[u8])->Result<usize,PaintTextureError>{paint_side(pixels.len()).ok_or(PaintTextureError{actual_bytes:pixels.len()})}

pub fn validate_layer(layer:&crate::snapshot::LowpolyPaintLayer)->Result<(),semio_framework_value::ValueError>{layer.validate_pixels().map_err(Into::into)}
pub fn validate_layer_controlled(layer:&crate::snapshot::LowpolyPaintLayer,control:&mut semio_framework_value::NativeDecodeControl<'_>)->Result<(),semio_framework_value::ValueError>{control.checkpoint()?;validate_layer(layer)}

/// 🎭️ The ids of every layer blend mode, in the order the layer panel lists them.
pub const PAINT_BLEND_MODE_IDS:[&str;7]=["normal","multiply","screen","overlay","add","darken","lighten"];

/// 🎭️ How a layer's colour mixes with what lies beneath it (W3C compositing; `add` is linear dodge).
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub enum PaintBlend{#[default]Normal,Multiply,Screen,Overlay,Add,Darken,Lighten}
impl PaintBlend{
 /// 🎭️ The mode an id names; an unknown id reads as `normal`.
 pub fn from_id(id:&str)->Self{match id{"multiply"=>Self::Multiply,"screen"=>Self::Screen,"overlay"=>Self::Overlay,"add"=>Self::Add,"darken"=>Self::Darken,"lighten"=>Self::Lighten,_=>Self::Normal}}
 pub fn id(self)->&'static str{PAINT_BLEND_MODE_IDS[self as usize]}
 /// 🧮️ The mixed channel of `source` over `backdrop`, both in `0..=1`.
 pub fn mix(self,backdrop:f64,source:f64)->f64{match self{
  Self::Normal=>source,
  Self::Multiply=>backdrop*source,
  Self::Screen=>backdrop+source-backdrop*source,
  Self::Overlay=>if backdrop<=0.5{2.0*backdrop*source}else{1.0-2.0*(1.0-backdrop)*(1.0-source)},
  Self::Add=>(backdrop+source).min(1.0),
  Self::Darken=>backdrop.min(source),
  Self::Lighten=>backdrop.max(source),
 }}
}

/// 🧱️ One visible layer as the compositor reads it; empty `pixels` are a fully transparent layer.
#[derive(Clone,Copy,Debug)]
pub struct PaintSheet<'a>{pub pixels:&'a [u8],pub opacity:f32,pub blend:PaintBlend}

/// 🔲️ A pixel rectangle of a square texture.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct PaintRect{pub x:usize,pub y:usize,pub width:usize,pub height:usize}

fn unit_byte(value:f64)->u8{(value*255.0).round().clamp(0.0,255.0) as u8}

/// 🎨️ THE compositor of the 3D view, the UV view and every export: `sheets` bottom to top over the opaque white surface of
/// an unpainted model, written into `rect` of the `side`² RGBA buffer `out`. Pixels outside `rect` stay as they are, so a
/// cache repaints only what a stroke touched.
pub fn composite_paint_rect(sheets:&[PaintSheet<'_>],side:usize,rect:PaintRect,out:&mut [u8]){
 for y in rect.y..(rect.y+rect.height).min(side){for x in rect.x..(rect.x+rect.width).min(side){
  let at=(y*side+x)*4;
  let mut under=[1.0_f64;3];
  for sheet in sheets{
   let Some(source)=sheet.pixels.get(at..at+4) else{continue};
   let alpha=f64::from(source[3])/255.0*f64::from(sheet.opacity.clamp(0.0,1.0));
   if alpha<=0.0{continue;}
   for channel in 0..3{under[channel]+=alpha*(sheet.blend.mix(under[channel],f64::from(source[channel])/255.0)-under[channel]);}
  }
  out[at..at+4].copy_from_slice(&[unit_byte(under[0]),unit_byte(under[1]),unit_byte(under[2]),255]);
 }}
}

/// 🧲️ `upper` merged down onto `lower` with `upper`'s opacity and blend mode, keeping true alpha (W3C compositing), so the
/// pair composites like the single layer it becomes. Empty buffers are transparent.
pub fn merge_paint_sheet(lower:&[u8],upper:&[u8],opacity:f32,blend:PaintBlend)->Vec<u8>{
 let length=lower.len().max(upper.len());
 let mut out=if lower.is_empty(){vec![0;length]}else{lower.to_vec()};
 for (under,over) in out.chunks_exact_mut(4).zip(upper.chunks_exact(4)){
  let source=f64::from(over[3])/255.0*f64::from(opacity.clamp(0.0,1.0));
  if source<=0.0{continue;}
  let backdrop=f64::from(under[3])/255.0;
  let alpha=source+backdrop*(1.0-source);
  for channel in 0..3{
   let (top,bottom)=(f64::from(over[channel])/255.0,f64::from(under[channel])/255.0);
   let mixed=(1.0-backdrop)*top+backdrop*blend.mix(bottom,top);
   under[channel]=unit_byte((source*mixed+backdrop*bottom*(1.0-source))/alpha);
  }
  under[3]=unit_byte(alpha);
 }
 out
}

/// 🖌️ One whole brush or eraser stroke: dabs through `points` (UV, v up), `spacing` as a fraction of the diameter; with a
/// `chart` the points lie on a model and the paint follows its surface.
#[derive(Clone,Copy,Debug)]
pub struct BrushStroke<'a>{pub color:[u8;3],pub radius:f32,pub hardness:f32,pub opacity:f32,pub spacing:f32,pub square:bool,pub eraser:bool,pub points:&'a [[f32;2]],pub chart:Option<&'a UvChart>}

/// 🧷️ The pixel a UV point lands on.
pub fn paint_pixel(side:usize,u:f32,v:f32)->(i64,i64){
 let span=(side-1) as f64;
 ((f64::from(u.clamp(0.0,1.0))*span).round() as i64,((1.0-f64::from(v.clamp(0.0,1.0)))*span).round() as i64)
}

/// 🩸️ How many texels an island's paint runs past its border, so filtering at a seam never shows the gutter.
pub const PAINT_BLEED:usize=2;
const NO_ISLAND:u32=u32::MAX;

/// 🧵️ One side of a UV seam: the island it borders, its edge in texels and the unit normal into that island.
#[derive(Clone,Copy,Debug)]
struct SeamSide{island:u32,from:[f64;2],to:[f64;2],inward:[f64;2]}

impl SeamSide{
 /// 📏️ How far inside its island a texel position lies (negative past the edge).
 fn depth(&self,at:[f64;2])->f64{(at[0]-self.from[0])*self.inward[0]+(at[1]-self.from[1])*self.inward[1]}
 fn distance(&self,at:[f64;2])->f64{
  let edge=[self.to[0]-self.from[0],self.to[1]-self.from[1]];
  let length=edge[0]*edge[0]+edge[1]*edge[1];
  let along=if length>0.0{(((at[0]-self.from[0])*edge[0]+(at[1]-self.from[1])*edge[1])/length).clamp(0.0,1.0)}else{0.0};
  (at[0]-self.from[0]-along*edge[0]).hypot(at[1]-self.from[1]-along*edge[1])
 }
 /// 🔁️ Where `at`, read in this side's island, lies in the frame of the island `across` the seam, and the factor lengths grow by.
 fn carry(&self,across:&SeamSide,at:[f64;2])->Option<([f64;2],f64)>{
  let edge=[self.to[0]-self.from[0],self.to[1]-self.from[1]];
  let far=[across.to[0]-across.from[0],across.to[1]-across.from[1]];
  let length=edge[0]*edge[0]+edge[1]*edge[1];
  if length<1e-12{return None;}
  let along=((at[0]-self.from[0])*edge[0]+(at[1]-self.from[1])*edge[1])/length;
  let scale=(far[0].hypot(far[1]))/length.sqrt();
  let outward=-self.depth(at)*scale;
  Some((std::array::from_fn(|axis|across.from[axis]+along*far[axis]+outward*across.inward[axis]),scale))
 }
}

/// 🗺️ The UV layout of a mesh on a `side`² texture: which island owns each texel (bleed included) and where the islands
/// continue into one another on the surface. The two directions of seam `n` are `seams[2n]` and `seams[2n + 1]`.
#[derive(Clone,Debug)]
pub struct UvChart{side:usize,owner:Vec<u32>,seams:Vec<(SeamSide,SeamSide)>}

impl UvChart{
 /// 🏗️ The chart of `faces`, each a loop of `(vertex, uv)` corners. Faces sharing an edge with the same UVs are one island.
 pub fn new(side:usize,faces:&[Vec<(u32,[f32;2])>])->Self{
  let span=side.saturating_sub(1) as f64;
  let texel=|uv:[f32;2]|[f64::from(uv[0])*span,(1.0-f64::from(uv[1]))*span];
  let mut edges:std::collections::BTreeMap<(u32,u32),Vec<(usize,[[f64;2];2],[f64;2])>>=std::collections::BTreeMap::new();
  for (face,corners) in faces.iter().enumerate(){
   let mut centre=[0.0;2];
   for corner in corners{let at=texel(corner.1);centre=[centre[0]+at[0]/corners.len() as f64,centre[1]+at[1]/corners.len() as f64];}
   for (index,&(from,from_uv)) in corners.iter().enumerate(){
    let (to,to_uv)=corners[(index+1)%corners.len()];
    let ends=if from<=to{[texel(from_uv),texel(to_uv)]}else{[texel(to_uv),texel(from_uv)]};
    edges.entry((from.min(to),from.max(to))).or_default().push((face,ends,centre));
   }
  }
  let joined=|a:&[[f64;2];2],b:&[[f64;2];2]|(0..2).all(|end|(a[end][0]-b[end][0]).hypot(a[end][1]-b[end][1])<1e-3);
  let mut parent:Vec<usize>=(0..faces.len()).collect();
  fn root(parent:&mut [usize],mut face:usize)->usize{while parent[face]!=face{parent[face]=parent[parent[face]];face=parent[face];}face}
  for uses in edges.values(){for (index,a) in uses.iter().enumerate(){for b in &uses[index+1..]{if joined(&a.1,&b.1){
   let (x,y)=(root(&mut parent,a.0),root(&mut parent,b.0));
   parent[x.max(y)]=x.min(y);
  }}}}
  let islands:Vec<u32>=(0..faces.len()).map(|face|root(&mut parent,face) as u32).collect();
  let side_of=|used:&(usize,[[f64;2];2],[f64;2])|{
   let (from,to)=(used.1[0],used.1[1]);
   let edge=[to[0]-from[0],to[1]-from[1]];
   let length=edge[0].hypot(edge[1]).max(1e-12);
   let normal=[-edge[1]/length,edge[0]/length];
   let flip=if (used.2[0]-from[0])*normal[0]+(used.2[1]-from[1])*normal[1]<0.0{-1.0}else{1.0};
   SeamSide{island:islands[used.0],from,to,inward:[normal[0]*flip,normal[1]*flip]}
  };
  let mut seams=Vec::new();
  for uses in edges.values(){for (index,a) in uses.iter().enumerate(){for b in &uses[index+1..]{if !joined(&a.1,&b.1){
   let (near,far)=(side_of(a),side_of(b));
   seams.push((near,far));
   seams.push((far,near));
  }}}}
  let mut owner=vec![NO_ISLAND;side*side];
  for (face,corners) in faces.iter().enumerate(){
   for fan in 1..corners.len().saturating_sub(1){
    let triangle=[texel(corners[0].1),texel(corners[fan].1),texel(corners[fan+1].1)];
    let [a,b,c]=triangle;
    let area=(b[0]-a[0])*(c[1]-a[1])-(b[1]-a[1])*(c[0]-a[0]);
    if area.abs()<1e-9{continue;}
    let low=|axis:usize|(triangle.iter().map(|at|at[axis]).fold(f64::MAX,f64::min)-1e-3).ceil().max(0.0) as usize;
    let high=|axis:usize|(triangle.iter().map(|at|at[axis]).fold(f64::MIN,f64::max)+1e-3).floor().min(span) as usize;
    for y in low(1)..=high(1){for x in low(0)..=high(0){
     let inside=[(a,b),(b,c),(c,a)].iter().all(|(from,to)|{
      let cross=(to[0]-from[0])*(y as f64-from[1])-(to[1]-from[1])*(x as f64-from[0]);
      cross*area.signum()>=-1e-3*(to[0]-from[0]).hypot(to[1]-from[1])
     });
     if inside&&owner[y*side+x]==NO_ISLAND{owner[y*side+x]=islands[face];}
    }}
   }
  }
  for _ in 0..PAINT_BLEED{
   let held=owner.clone();
   for y in 0..side{for x in 0..side{
    if held[y*side+x]!=NO_ISLAND{continue;}
    for ny in y.saturating_sub(1)..=(y+1).min(side-1){for nx in x.saturating_sub(1)..=(x+1).min(side-1){owner[y*side+x]=owner[y*side+x].min(held[ny*side+nx]);}}
   }}
  }
  Self{side,owner,seams}
 }

 fn island_at(&self,at:[f64;2])->u32{
  let (x,y)=(at[0].round(),at[1].round());
  if x<0.0||y<0.0||x>=self.side as f64||y>=self.side as f64{NO_ISLAND}else{self.owner[y as usize*self.side+x as usize]}
 }
}

/// 🗺️ The chart of an object's mesh on its texture; `None` without a mesh.
pub fn object_uv_chart(object:&crate::snapshot::LowpolyObject)->Option<UvChart>{
 let state=object.mesh_state.as_ref()?;
 let mesh=state.clone().into_mesh().ok()?;
 let faces=state.faces.iter().map(|face|{
  let mut corners=Vec::new();
  let mut edge=face.halfedge;
  loop{
   let Some(held)=state.halfedges.get(edge as usize) else{break};
   corners.push((held.vertex,mesh.corner_uv(semio_framework_3d::mesh::EdgeId(edge)).unwrap_or(held.uv)));
   edge=held.next;
   if edge==face.halfedge||corners.len()>state.halfedges.len(){break;}
  }
  corners
 }).collect::<Vec<_>>();
 Some(UvChart::new(object.texture_side(),&faces))
}

/// 🐾️ One stamp: its centre in texels, its radius and the island it may paint.
#[derive(Clone,Copy,Debug)]
struct Dab{at:[f64;2],radius:f64,island:u32}

/// 🐾️ The dabs of a stroke: every point, and between neighbours one dab per spacing step. Without a chart, neighbours farther
/// apart than a quarter of the texture stay unconnected. With one, neighbours on one island connect, neighbours on two islands
/// that share a seam connect in a straight line over that seam, and any other pair stays unconnected.
fn stroke_dabs(side:usize,stroke:&BrushStroke<'_>,chart:Option<&UvChart>)->Vec<Dab>{
 let radius=f64::from(stroke.radius).clamp(0.5,side as f64);
 let step=(f64::from(stroke.spacing)*2.0*f64::from(stroke.radius)).max(1.0);
 let span=side.saturating_sub(1) as f64;
 let snap=|at:[f64;2]|if stroke.square{at}else{[at[0].round(),at[1].round()]};
 let position=|point:&[f32;2]|snap([f64::from(point[0].clamp(0.0,1.0))*span,(1.0-f64::from(point[1].clamp(0.0,1.0)))*span]);
 let mut dabs:Vec<Dab>=Vec::new();
 let mut previous:Option<([f64;2],u32)>=None;
 for point in stroke.points{
  let at=position(point);
  let island=chart.map_or(NO_ISLAND,|chart|chart.island_at(at));
  if let Some((from,from_island))=previous{
   let crossing=chart.filter(|_|island!=from_island&&island!=NO_ISLAND&&from_island!=NO_ISLAND);
   let between=|to:[f64;2]|{
    let count=((to[0]-from[0]).hypot(to[1]-from[1])/step).ceil() as usize;
    (1..count).map(move|index|{let t=index as f64/count as f64;snap([from[0]+(to[0]-from[0])*t,from[1]+(to[1]-from[1])*t])})
   };
   match crossing{
    Some(chart)=>{
     let seam=chart.seams.iter().filter(|(near,far)|near.island==from_island&&far.island==island)
      .filter_map(|(near,far)|far.carry(near,at).map(|(seen,_)|(near,far,seen)))
      .min_by(|a,b|(a.2[0]-from[0]).hypot(a.2[1]-from[1]).total_cmp(&(b.2[0]-from[0]).hypot(b.2[1]-from[1])));
     if let Some((near,far,seen))=seam{
      for on in between(seen){
       if near.depth(on)>=0.0{dabs.push(Dab{at:on,radius,island:from_island});}
       else if let Some((over,scale))=near.carry(far,on){dabs.push(Dab{at:over,radius:radius*scale,island});}
      }
     }
    }
    None if (chart.is_some()&&island==from_island&&island!=NO_ISLAND)||(at[0]-from[0]).hypot(at[1]-from[1])<=side as f64/4.0=>dabs.extend(between(at).map(|on|Dab{at:on,radius,island})),
    None=>{}
   }
  }
  dabs.push(Dab{at,radius,island});
  previous=Some((at,island));
 }
 dabs
}

/// 🖐️ Raises `coverage` by one dab, within its island when there is a chart, and grows `reach` over the texels it touched.
fn stamp_dab(coverage:&mut [f64],side:usize,stroke:&BrushStroke<'_>,chart:Option<&UvChart>,dab:Dab,reach:&mut [usize;4]){
 let hardness=f64::from(stroke.hardness.clamp(0.0,1.0));
 let span=side.saturating_sub(1).max(1) as f64;
 let width=(2.0*dab.radius).round().max(1.0);
 let start:[f64;2]=std::array::from_fn(|axis|(dab.at[axis]*side as f64/span-0.5-(width-1.0)/2.0+0.5).floor());
 let (low,high):([f64;2],[f64;2])=if stroke.square{(start,std::array::from_fn(|axis|start[axis]+width-1.0))}else{(std::array::from_fn(|axis|(dab.at[axis]-dab.radius).floor()),std::array::from_fn(|axis|(dab.at[axis]+dab.radius).ceil()))};
 let clamp=|value:f64|value.clamp(0.0,span) as usize;
 if high[0]<0.0||high[1]<0.0||low[0]>span||low[1]>span{return;}
 for y in clamp(low[1])..=clamp(high[1]){for x in clamp(low[0])..=clamp(high[0]){
  if chart.is_some_and(|chart|chart.owner[y*side+x]!=dab.island){continue;}
  let amount=if stroke.square{1.0}else{
   let t=(x as f64-dab.at[0]).hypot(y as f64-dab.at[1])/dab.radius;
   if t>=1.0{0.0}else if t<=hardness{1.0}else{(1.0-t)/(1.0-hardness)}
  };
  if amount<=0.0{continue;}
  let held=&mut coverage[y*side+x];
  *held=held.max(amount);
  *reach=[reach[0].min(x),reach[1].min(y),reach[2].max(x),reach[3].max(y)];
 }}
}

/// 🐾️ Raises `coverage` (`side`² values in `0..=1`) by the dabs of `stroke` and answers the rectangle they reach. A round dab
/// is full within `hardness · radius` and falls linearly to zero at the rim; a square dab is a hard block of whole texels.
/// With a chart a dab paints its own island (bleed included) alone and continues on the islands its seams lead to.
pub fn cover_stroke(coverage:&mut [f64],side:usize,stroke:&BrushStroke<'_>)->Option<PaintRect>{
 if side==0||coverage.len()!=side*side||stroke.points.is_empty(){return None;}
 let chart=stroke.chart.filter(|chart|chart.side==side);
 let mut reach=[side,side,0_usize,0_usize];
 for first in stroke_dabs(side,stroke,chart){
  let mut pending=vec![(first,0_u8,None::<usize>)];
  while let Some((dab,hops,via))=pending.pop(){
   stamp_dab(coverage,side,stroke,chart,dab,&mut reach);
   let Some(chart)=chart.filter(|_|hops<2&&dab.island!=NO_ISLAND) else{continue};
   for (index,(near,far)) in chart.seams.iter().enumerate(){
    if near.island!=dab.island||via==Some(index^1)||near.distance(dab.at)>=dab.radius+PAINT_BLEED as f64+1.0{continue;}
    if let Some((at,scale))=near.carry(far,dab.at){pending.push((Dab{at,radius:dab.radius*scale,island:far.island},hops+1,Some(index)));}
   }
  }
 }
 let [min_x,min_y,max_x,max_y]=reach;
 (min_x<=max_x).then(||PaintRect{x:min_x,y:min_y,width:max_x-min_x+1,height:max_y-min_y+1})
}

/// 🖌️ Paints one stroke into a `side`² RGBA buffer and answers the touched rectangle. The dabs build ONE coverage mask by
/// maximum, so a stroke never darkens itself; the mask then lays the colour source-over (or removes alpha) once.
pub fn paint_brush_stroke(pixels:&mut [u8],side:usize,stroke:&BrushStroke<'_>)->Option<PaintRect>{
 if side==0||pixels.len()!=side*side*4{return None;}
 let mut coverage=vec![0.0_f64;side*side];
 let rect=cover_stroke(&mut coverage,side,stroke)?;
 let base=pixels.to_vec();
 lay_stroke(&base,pixels,side,rect,&coverage,stroke);
 Some(rect)
}

/// 🎨️ Lays `stroke`'s colour (or eraser) through `coverage` from `base` into `out` within `rect`, both `side`² RGBA buffers;
/// uncovered pixels of `rect` are copied from `base`, so re-laying a grown mask stays one stroke.
pub fn lay_stroke(base:&[u8],out:&mut [u8],side:usize,rect:PaintRect,coverage:&[f64],stroke:&BrushStroke<'_>){
 if base.len()!=side*side*4||out.len()!=base.len()||coverage.len()!=side*side{return;}
 let opacity=f64::from(stroke.opacity.clamp(0.0,1.0));
 for y in rect.y..(rect.y+rect.height).min(side){for x in rect.x..(rect.x+rect.width).min(side){
  let at=(y*side+x)*4;
  let mut pixel:[u8;4]=std::array::from_fn(|channel|base[at+channel]);
  let amount=coverage[y*side+x]*opacity;
  if amount>0.0{
   let under=f64::from(pixel[3])/255.0;
   if stroke.eraser{
    pixel[3]=unit_byte(under*(1.0-amount));
    if pixel[3]==0{pixel=[0;4];}
   }else{
    let alpha=amount+under*(1.0-amount);
    for channel in 0..3{pixel[channel]=unit_byte((f64::from(stroke.color[channel])/255.0*amount+f64::from(pixel[channel])/255.0*under*(1.0-amount))/alpha);}
    pixel[3]=unit_byte(alpha);
   }
  }
  out[at..at+4].copy_from_slice(&pixel);
 }}
}

/// 🗺️ The triangles of one island: every triangle reachable from `start` over an edge both share in UV space.
pub fn uv_island(triangles:&[[[f32;2];3]],start:usize)->Vec<usize>{
 let key=|point:[f32;2]|point.map(|value|(f64::from(value)*65536.0).round() as i64);
 let mut edges:std::collections::BTreeMap<[[i64;2];2],Vec<usize>>=std::collections::BTreeMap::new();
 let sides=|triangle:&[[f32;2];3]|[[0,1],[1,2],[2,0]].map(|[a,b]|{let mut edge=[key(triangle[a]),key(triangle[b])];edge.sort_unstable();edge});
 for (index,triangle) in triangles.iter().enumerate(){for edge in sides(triangle){edges.entry(edge).or_default().push(index);}}
 let mut seen=vec![false;triangles.len()];
 let mut island=Vec::new();
 let mut queue=if start<triangles.len(){seen[start]=true;vec![start]}else{Vec::new()};
 while let Some(index)=queue.pop(){
  island.push(index);
  for edge in sides(&triangles[index]){for &next in &edges[&edge]{if !seen[next]{seen[next]=true;queue.push(next);}}}
 }
 island.sort_unstable();
 island
}

/// 🎯️ The first triangle containing the UV point.
pub fn uv_triangle_at(triangles:&[[[f32;2];3]],point:[f32;2])->Option<usize>{
 triangles.iter().position(|triangle|covers(triangle,[f64::from(point[0]),f64::from(point[1])],1e-6))
}

fn covers(triangle:&[[f32;2];3],point:[f64;2],slack:f64)->bool{
 let [a,b,c]=triangle.map(|corner|[f64::from(corner[0]),f64::from(corner[1])]);
 let area=(b[0]-a[0])*(c[1]-a[1])-(b[1]-a[1])*(c[0]-a[0]);
 if area.abs()<1e-12{return false;}
 [(a,b),(b,c),(c,a)].iter().all(|(from,to)|{
  let cross=(to[0]-from[0])*(point[1]-from[1])-(to[1]-from[1])*(point[0]-from[0]);
  cross*area.signum()>=-slack*((to[0]-from[0]).hypot(to[1]-from[1]))
 })
}

/// 🩹️ One flag per pixel of a `side`² texture: inside one of the chosen triangles, or within `bleed` pixels of one so that
/// filtering at a seam never shows the unpainted gutter.
pub fn uv_mask(triangles:&[[[f32;2];3]],chosen:&[usize],side:usize,bleed:f32)->Vec<bool>{
 let mut mask=vec![false;side*side];
 if side<2{return mask;}
 let span=(side-1) as f64;
 let slack=f64::from(bleed)/span;
 for triangle in chosen.iter().filter_map(|index|triangles.get(*index)){
  let low=|axis:usize|triangle.iter().map(|corner|f64::from(corner[axis])).fold(f64::MAX,f64::min)-slack;
  let high=|axis:usize|triangle.iter().map(|corner|f64::from(corner[axis])).fold(f64::MIN,f64::max)+slack;
  let column=|u:f64|(u*span).round().clamp(0.0,span) as usize;
  let row=|v:f64|((1.0-v)*span).round().clamp(0.0,span) as usize;
  for y in row(high(1))..=row(low(1)){for x in column(low(0))..=column(high(0)){
   if covers(triangle,[x as f64/span,1.0-y as f64/span],slack){mask[y*side+x]=true;}
  }}
 }
 mask
}

/// 🎨️ Sets every pixel `mask` flags to `color`.
pub fn fill_paint_mask(pixels:&mut [u8],mask:&[bool],color:[u8;4]){
 for (pixel,_) in pixels.chunks_exact_mut(4).zip(mask).filter(|(_,covered)|**covered){pixel.copy_from_slice(&color);}
}

/// 🪜️ A flood fill in progress over a `side` by `side` RGBA sheet; every pixel is queued at most once.
pub struct PaintFlood{side:usize,color:[u8;4],tolerance:u8,target:[u8;4],seen:Vec<bool>,queue:Vec<usize>,visited:usize}

impl PaintFlood{
 /// 🌱️ Prepares the fill at `seed`; `None` when the seed or the sheet admits none.
 pub fn new(pixels:&[u8],side:usize,seed:(usize,usize),color:[u8;4],tolerance:u8,within:Option<&[bool]>)->Option<Self>{
  if seed.0>=side||seed.1>=side||pixels.len()!=side*side*4{return None;}
  let start=seed.1*side+seed.0;
  if !within.is_none_or(|mask|mask.get(start).copied().unwrap_or(false)){return None;}
  let target:[u8;4]=std::array::from_fn(|channel|pixels[start*4+channel]);
  let mut seen=vec![false;side*side];
  seen[start]=true;
  Some(Self{side,color,tolerance,target,seen,queue:vec![start],visited:0})
 }

 /// ✅️ Whether no pixel is left to visit.
 pub fn done(&self)->bool{self.queue.is_empty()}

 /// 📏️ Pixels visited so far.
 pub fn visited(&self)->usize{self.visited}

 /// 🪜️ Visits at most `budget` pixels of the same sheet and returns how many it visited.
 pub fn step(&mut self,pixels:&mut [u8],within:Option<&[bool]>,budget:usize)->usize{
  let side=self.side;
  let mut work=0;
  while work<budget{
   let Some(index)=self.queue.pop() else{break;};
   work+=1;
   if (0..4).any(|channel|pixels[index*4+channel].abs_diff(self.target[channel])>self.tolerance){continue;}
   pixels[index*4..index*4+4].copy_from_slice(&self.color);
   let (x,y)=(index%side,index/side);
   for (next,inside) in [(index.wrapping_sub(1),x>0),(index+1,x+1<side),(index.wrapping_sub(side),y>0),(index+side,y+1<side)]{
    if inside&&!self.seen[next]&&within.is_none_or(|mask|mask.get(next).copied().unwrap_or(false)){self.seen[next]=true;self.queue.push(next);}
   }
  }
  self.visited+=work;
  work
 }
}

/// 🪣️ Fills the 4-connected region around `seed` whose channels all differ from the seed pixel by at most `tolerance`,
/// restricted to `within` (one flag per pixel, e.g. a face or UV island) when given.
pub fn flood_paint_region(pixels:&mut [u8],side:usize,seed:(usize,usize),color:[u8;4],tolerance:u8,within:Option<&[bool]>){
 if let Some(mut flood)=PaintFlood::new(pixels,side,seed,color,tolerance,within){flood.step(pixels,within,usize::MAX);}
}

//#region 🔲️Resize
/// 🔲️ The RGBA square `pixels` of side `from` resampled to side `to`. Nearest takes the source texel under the centre of
/// each target texel; smooth averages whole blocks when shrinking by a whole factor and interpolates bilinearly when
/// growing, both weighted by alpha so a transparent texel lends no colour. An empty or wholly transparent result is empty.
pub fn resample_paint(pixels:&[u8],from:usize,to:usize,smooth:bool)->Vec<u8>{
    if pixels.len()!=from*from*4||from==0||to==0{return Vec::new();}
    let mut out=vec![0u8;to*to*4];
    for y in 0..to{
        for x in 0..to{
            let texel=if !smooth{
                let at=(((2*y+1)*from/(2*to))*from+(2*x+1)*from/(2*to))*4;
                [pixels[at],pixels[at+1],pixels[at+2],pixels[at+3]]
            }else if to<from&&from%to==0{
                let factor=from/to;
                blend_texels((0..factor*factor).map(|index|((y*factor+index/factor)*from+x*factor+index%factor,1.0)),pixels)
            }else{
                let place=|target:usize|{let centre=((target as f64+0.5)*from as f64/to as f64-0.5).clamp(0.0,(from-1) as f64);let low=centre.floor() as usize;(low,(low+1).min(from-1),centre-low as f64)};
                let ((left,right,along),(top,bottom,down))=(place(x),place(y));
                blend_texels([(top*from+left,(1.0-along)*(1.0-down)),(top*from+right,along*(1.0-down)),(bottom*from+left,(1.0-along)*down),(bottom*from+right,along*down)].into_iter(),pixels)
            };
            out[(y*to+x)*4..(y*to+x)*4+4].copy_from_slice(&texel);
        }
    }
    if out.iter().all(|byte|*byte==0){out.clear();}
    out
}

/// 📐️ Centred texture placement shared by scanline and in-memory RGBA imports.
pub struct PictureFit {
    width: usize,
    height: usize,
    side: usize,
    across: usize,
    down: usize,
}

impl PictureFit {
    /// 🖼️ Fit the longer edge to the square, rounding the shorter edge to its nearest pixel.
    pub fn new(width: usize, height: usize, side: usize) -> Self {
        let longest = width.max(height);
        let fitted = |length: usize| {
            if width == 0 || height == 0 || side == 0 { return 0; }
            ((length * side + longest / 2) / longest).max(1)
        };
        Self { width, height, side, across: fitted(width), down: fitted(height) }
    }

    /// ↕️ Number of non-padding scanlines.
    pub fn rows(&self) -> usize { self.down }

    /// 🔎️ Source row containing the destination pixel centre.
    pub fn source_y(&self, y: usize) -> usize {
        (2 * y + 1) * self.height / (2 * self.down)
    }

    /// 🖌️ Write one fitted row without touching the transparent margins.
    pub fn place_row(&self, y: usize, row: &[u8], pixels: &mut [u8]) {
        let top = (self.side - self.down) / 2;
        let left = (self.side - self.across) / 2;
        let start = ((top + y) * self.side + left) * 4;
        for x in 0..self.across {
            let from = (2 * x + 1) * self.width / (2 * self.across) * 4;
            let to = start + x * 4;
            pixels[to..to + 4].copy_from_slice(&row[from..from + 4]);
        }
    }
}

/// 🪟️ Place one complete RGBA picture on a transparent square.
pub fn place_picture(pixels: &[u8], width: usize, height: usize, side: usize) -> Vec<u8> {
    let mut out = vec![0; side * side * 4];
    if width.checked_mul(height).and_then(|n| n.checked_mul(4)) != Some(pixels.len()) { return out; }
    let fit = PictureFit::new(width, height, side);
    for y in 0..fit.rows() {
        let start = fit.source_y(y) * width * 4;
        fit.place_row(y, &pixels[start..start + width * 4], &mut out);
    }
    out
}

/// ⚖️ The alpha-weighted mean of the texels `at` with their weights.
fn blend_texels(at:impl Iterator<Item=(usize,f64)>,pixels:&[u8])->[u8;4]{
    let (mut color,mut alpha,mut total)=([0.0f64;3],0.0f64,0.0f64);
    for (index,weight) in at{
        let texel=&pixels[index*4..index*4+4];
        let weighted=weight*f64::from(texel[3]);
        for channel in 0..3{color[channel]+=weighted*f64::from(texel[channel]);}
        alpha+=weighted;
        total+=weight;
    }
    if alpha<=0.0||total<=0.0{return [0;4];}
    let byte=|value:f64|value.round().clamp(0.0,255.0) as u8;
    let opacity=byte(alpha/total);
    if opacity==0{return [0;4];}
    [byte(color[0]/alpha),byte(color[1]/alpha),byte(color[2]/alpha),opacity]
}
//#endregion 🔲️Resize

//#region 🎨️Colour
/// 🌈️ The swatches every document offers: black, white, red, orange, yellow, green, blue, purple, brown and grey.
pub const PAINT_DEFAULT_SWATCHES:[[u8;3];10]=[[0,0,0],[255,255,255],[229,57,53],[251,140,0],[253,216,53],[67,160,71],[30,136,229],[142,36,170],[121,85,72],[158,158,158]];

/// 🔤️ `#rgb`, `#rrggbb` or `#rrggbbaa`, the `#` optional, as RGBA; opaque unless an alpha is stated.
pub fn parse_hex_color(text:&str)->Option<[u8;4]>{
    let digits=text.strip_prefix('#').unwrap_or(text).as_bytes();
    let nibbles=digits.iter().map(|digit|(*digit as char).to_digit(16).map(|value|value as u8)).collect::<Option<Vec<u8>>>()?;
    match nibbles.len(){
        3=>Some([nibbles[0]*17,nibbles[1]*17,nibbles[2]*17,255]),
        6|8=>{let mut out=[255;4];for (channel,pair) in out.iter_mut().zip(nibbles.chunks_exact(2)){*channel=pair[0]*16+pair[1];}Some(out)}
        _=>None,
    }
}

/// #️⃣ A colour as `#rrggbb`.
pub fn color_hex(color:[u8;3])->String{format!("#{:02x}{:02x}{:02x}",color[0],color[1],color[2])}

/// 🖼️ The colours `composites` (RGBA squares with their side) show besides [`PAINT_DEFAULT_SWATCHES`], the most frequent
/// first, at most `limit`. A side past 256 is sampled every `side/256` pixels; a colour counts in a composite when it
/// covers 1/1024 of its samples, so the blended rim of a soft brush does not.
pub fn used_paint_colors<'a>(composites:impl IntoIterator<Item=(&'a [u8],usize)>,limit:usize)->Vec<[u8;3]>{
    let mut totals=std::collections::BTreeMap::<[u8;3],usize>::new();
    for (pixels,side) in composites{
        let step=(side/LOWPOLY_PAINT_DEFAULT_SIDE as usize).max(1);
        let mut counts=std::collections::HashMap::<[u8;3],usize>::new();
        let mut samples=0;
        for row in (0..side).step_by(step){
            for column in (0..side).step_by(step){
                let at=(row*side+column)*4;
                let Some(pixel)=pixels.get(at..at+3) else{continue};
                samples+=1;
                *counts.entry([pixel[0],pixel[1],pixel[2]]).or_default()+=1;
            }
        }
        let least=(samples/1024).max(4);
        for (color,count) in counts{if count>=least&&!PAINT_DEFAULT_SWATCHES.contains(&color){*totals.entry(color).or_default()+=count;}}
    }
    let mut ranked:Vec<([u8;3],usize)>=totals.into_iter().collect();
    ranked.sort_by(|left,right|right.1.cmp(&left.1).then(left.0.cmp(&right.0)));
    ranked.into_iter().take(limit).map(|(color,_)|color).collect()
}
//#endregion 🎨️Colour

#[cfg(test)]
#[path="🧪️tests/📏️resample/🦀️.rs"]
mod resample_tests;
#[cfg(test)]
#[path="🧪️tests/🎨️colour/🦀️.rs"]
mod colour_tests;
#[cfg(test)]
#[path="🧪️tests/🖌️compose/🦀️.rs"]
mod compose_tests;
#[cfg(test)]
#[path="🧪️tests/🧵️seams/🦀️.rs"]
mod seam_tests;
