"""Order: `filter` first (it repairs shipped code and needs nothing), then the colour session's export route (115 edits), then
`bands`, then `rolling`.
Exact single-match edits that make the TS painter paint in row bands identically to one piece. `--apply` writes them;
without it they are only checked. The Rust effect filter is replaced by `✨️effect.rs` next to this file."""
import json, sys, shutil, os

ROOT = "/Users/ueli/Documents/semio/"
PX = "🧰️framework/🔨️modules/🔲️pixels/"
S = "✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/"
COVERAGE, AFFINE, FILTER = PX + "🖊️coverage/🟦️.ts", PX + "🎨️sampling/↗️affine/🟦️.ts", PX + "🧩️compositing/✨️effect/🟦️.ts"
PATH, SCENE = S + "🧮️geometry/📷️raster/🟦️.ts", S + "🎬️scene/📷️raster/🟦️.ts"

EDITS = [
 (COVERAGE, "export type CoverageInput={width:number;height:number;", "export type CoverageInput={rows?:readonly[number,number];width:number;height:number;"),
 (COVERAGE, "private dirtyStart:number;private dirtyEnd=0;", "private dirtyStart:number;private dirtyEnd=0;private top=0;private limit=0;"),
 (COVERAGE, "this.count=validateExtent(input.width,input.height);", "this.top=input.rows?.[0]??0;this.limit=this.top+(input.rows?.[1]??input.height);this.count=validateExtent(input.width,this.limit-this.top);this.row=this.top;this.y=this.top;"),
 (COVERAGE, "start=Math.max(0,lowY),end=Math.min(this.input!.height,highY);", "start=Math.max(this.top,lowY),end=Math.min(this.limit,highY);"),
 (COVERAGE, 'this.stage==="apply"&&this.y>=this.input!.height||this.stage==="done";', 'this.stage==="apply"&&this.y>=this.limit||this.stage==="done";'),
 (COVERAGE, ':this.row*(this.input?.width??0),total:', ':(this.row-this.top)*(this.input?.width??0),total:'),
 (COVERAGE, 'case"apply":{if(this.y>=this.input!.height){', 'case"apply":{if(this.y>=this.limit){'),
 (COVERAGE, "new OwnedCoverageMask(this.input!.width,this.input!.height,this.#mask!)", "new OwnedCoverageMask(this.input!.width,this.limit-this.top,this.#mask!)"),
 (COVERAGE, "this.end=Math.min(this.row+1,event?.y??this.input!.height,this.input!.height);", "this.end=Math.min(this.row+1,event?.y??this.limit,this.limit);"),
 (COVERAGE, "this.maskAt=this.row*this.input!.width+x;", "this.maskAt=(this.row-this.top)*this.input!.width+x;"),

 (PATH, "export type PathRasterInput={width:number;height:number;", "export type PathRasterInput={rows?:readonly[number,number];width:number;height:number;"),
 (PATH, "private readonly width:number;private readonly height:number;private readonly count:number;", "private readonly width:number;private readonly height:number;private readonly top:number;private readonly count:number;"),
 (PATH, "this.count=validateExtent(input.width,input.height);this.width=input.width;this.height=input.height;", "this.top=input.rows?.[0]??0;this.width=input.width;this.height=input.rows?.[1]??input.height;this.count=validateExtent(this.width,this.height);"),
 (PATH, "this.coverage=new CoverageJob({width:this.width,height:this.height,transform:this.transform,rule:this.rule,contours:this.fillContours});", "this.coverage=new CoverageJob({width:this.width,height:this.top+this.height,rows:[this.top,this.height],transform:this.transform,rule:this.rule,contours:this.fillContours});"),
 (PATH, 'this.coverage=new CoverageJob({width:this.width,height:this.height,transform:this.transform,rule:"nonzero",contours:this.strokePolygons!});', 'this.coverage=new CoverageJob({width:this.width,height:this.top+this.height,rows:[this.top,this.height],transform:this.transform,rule:"nonzero",contours:this.strokePolygons!});'),
 (PATH, "if(fa&&this.fill&&this.inverse) {const m=this.inverse,x=at%this.width+.5,y=Math.floor(at/this.width)+.5;", "if(fa&&this.fill&&this.inverse) {const m=this.inverse,x=at%this.width+.5,y=this.top+Math.floor(at/this.width)+.5;"),
 (PATH, "if(sa&&this.strokePaint&&this.inverse) {const m=this.inverse,x=at%this.width+.5,y=Math.floor(at/this.width)+.5;", "if(sa&&this.strokePaint&&this.inverse) {const m=this.inverse,x=at%this.width+.5,y=this.top+Math.floor(at/this.width)+.5;"),

 (AFFINE, "export type AffineImageInput={source:PixelImage;width:number;height:number;", "export type AffineImageInput={rows?:readonly[number,number];source:PixelImage;width:number;height:number;"),
 (AFFINE, "this.count=validateExtent(input.width,input.height);validateImage", "this.count=validateExtent(input.width,input.rows?.[1]??input.height);validateImage"),
 (AFFINE, "this.width=input.width;this.height=input.height;this.source=input.source;this.input=input;this.output=new OwnedPixelImage(input.width,input.height);", "this.width=input.width;this.height=input.rows?.[1]??input.height;this.source=input.source;this.input=input;this.output=new OwnedPixelImage(input.width,this.height);"),
 (AFFINE, 'this.coverage=new CoverageJob({width:this.width,height:this.height,transform:this.matrix!,rule:"nonzero",contours:this.contours!});', 'this.coverage=new CoverageJob({width:this.width,height:(this.input!.rows?.[0]??0)+this.height,rows:[this.input!.rows?.[0]??0,this.height],transform:this.matrix!,rule:"nonzero",contours:this.contours!});'),
 (AFFINE, "Math.floor(this.at/this.width)+(this.quadAt>=2?1:0)", "(this.input!.rows?.[0]??0)+Math.floor(this.at/this.width)+(this.quadAt>=2?1:0)"),
 (AFFINE, "this.point(this.at%this.width+.5,Math.floor(this.at/this.width)+.5);", "this.point(this.at%this.width+.5,(this.input!.rows?.[0]??0)+Math.floor(this.at/this.width)+.5);"),

 (FILTER, "const box=(size:number,left:number):Pass=>", "/** 🔢️ Premultiplied samples are held as integers of 255 × 255, so box sums are exact and a line's result does not depend\n * on where its buffer starts. */\nconst UNIT=65025;\nconst box=(size:number,left:number):Pass=>"),
 (FILTER, "for(let c=0;c<3;c++)this.content[at+c]=this.source[at+c]!/255*alpha;this.content[at+3]=alpha;}", "for(let c=0;c<3;c++)this.content[at+c]=this.source[at+c]!*this.source[at+3]!;this.content[at+3]=this.source[at+3]!*255;}"),
 (FILTER, "const size=kernel.length,weight=kernel[0]!;", "const size=kernel.length;"),
 (FILTER, "target[start+at*stride+c]=sum*weight;", "target[start+at*stride+c]=Math.round(sum/size);"),
 (FILTER, "sum+=scratch[from*4+c]!*kernel[k]!;}target[start+at*stride+c]=sum;}", "sum+=scratch[from*4+c]!*kernel[k]!;}target[start+at*stride+c]=Math.round(sum);}"),
 (FILTER, "const{dx,dy,color}=this.effect.shadow!,y=this.line-dy,top=Math.floor(y),fy=y-top;", "const{dx,dy,color}=this.effect.shadow!,rowShift=Math.floor(-dy),columnShift=Math.floor(-dx),fy=-dy-rowShift,fx=-dx-columnShift,top=this.line+rowShift;"),
 (FILTER, "const sx=x-dx,left=Math.floor(sx),fx=sx-left;", "const left=x+columnShift;"),
 (FILTER, "for(let c=0;c<3;c++)this.shadow[at+c]=color[c]!*alpha;this.shadow[at+3]=alpha;", "for(let c=0;c<3;c++)this.shadow[at+c]=Math.round(color[c]!*alpha);this.shadow[at+3]=Math.round(alpha);"),
 (FILTER, "under=this.effect.shadow?1-this.content[at+3]!:0;", "under=this.effect.shadow?1-this.content[at+3]!/UNIT:0;"),
 (FILTER, "this.output[at+c]=Math.round(Math.min(1,(this.content[at+c]!+(under?this.shadow[at+c]!*under:0))/alpha)*255);this.output[at+3]=Math.round(Math.min(1,alpha)*255);", "this.output[at+c]=Math.round(Math.min(1,(this.content[at+c]!+(under?this.shadow[at+c]!*under:0))/alpha)*255);this.output[at+3]=Math.round(Math.min(1,alpha/UNIT)*255);"),

 (SCENE, "export type RasterSceneInput={width:number;", "export type RasterSceneInput={rows?:readonly[number,number];width:number;"),
 (SCENE, "private readonly width:number;private readonly height:number;", "private readonly width:number;private readonly height:number;private readonly band:{readonly top:number;readonly rows:number};"),
 (SCENE, "  validateExtent(input.width,input.height);\n", "  validateExtent(input.width,input.rows?.[1]??input.height);this.band={top:input.rows?.[0]??0,rows:input.rows?.[1]??input.height};\n"),
 (SCENE, " private reserve(count:number):void{", " /** 🎞️ The rows of a canvas-clipped shape this band paints, counted from the shape's own top. */\n private held(top:number,bottom:number):{readonly first:number;readonly count:number}|null{return shapeRows(top,bottom,this.band,this.reach());}\n private reserve(count:number):void{"),
 (SCENE, "if(right<=left||bottom<=top){this.current=null;this.nodes++;this.phase=\"nodes\";return;}\n  this.reserve((right-left)*(bottom-top));const origin:[number,number]=[this.origin[0]+left,this.origin[1]+top];this.crop=[1,0,0,1,...origin];", "const held=right>left&&bottom>top?this.held(top,bottom):null;if(!held){this.current=null;this.nodes++;this.phase=\"nodes\";return;}\n  this.reserve((right-left)*held.count);const origin:[number,number]=[this.origin[0]+left,this.origin[1]+top];this.crop=[1,0,0,1,origin[0],origin[1]+held.first];"),
 (SCENE, "this.painter=new PathRasterJob({width:right-left,height:bottom-top,origin,", "this.painter=new PathRasterJob({rows:[held.first,held.count],width:right-left,height:bottom-top,origin,"),
 (SCENE, "this.reserve((right-left)*(bottom-top));const origin:[number,number]=[this.origin[0]+left,this.origin[1]+top];this.crop=[1,0,0,1,...origin];\n  this.sampler=new AffineImageJob({", "const held=this.held(top,bottom);if(!held){this.skip();return;}\n  this.reserve((right-left)*held.count);const origin:[number,number]=[this.origin[0]+left,this.origin[1]+top];this.crop=[1,0,0,1,origin[0],origin[1]+held.first];\n  this.sampler=new AffineImageJob({rows:[held.first,held.count],"),
 (SCENE, "new CompositeJob({width:this.width,height:this.height,origin:this.origin,", "new CompositeJob({width:this.width,height:this.band.rows,origin:[this.origin[0],this.origin[1]+this.band.top],"),
 (SCENE, "import {CompositeJob,effectSpread,type CompositeLayer} from \"@semio-tech/framework/pixels/compositing\";", "import {CompositeJob,effectSpread,type CompositeLayer} from \"@semio-tech/framework/pixels/compositing\";\nimport {shapeRows} from \"../../../../../../../../../../../../🧰️framework/🔨️modules/🔲️pixels/🎞️bands/🟦️.ts\";"),
]

RCOVERAGE, RAFFINE, RPATH = PX + "🖊️coverage/🦀️.rs", PX + "🎨️sampling/↗️affine/🦀️.rs", S + "🧮️geometry/📷️raster/🦀️.rs"
RUST = [
 (RCOVERAGE, "row:usize,y:f64,", "row:usize,top:usize,y:f64,"),
 (RCOVERAGE, "Self{input,mask,areas:Vec::new(),", "Self{top:0,input,mask,areas:Vec::new(),"),
 (RCOVERAGE, " fn initialize(&mut self,work:&mut RetainedWorkLedger,alloc:&mut Option<usize>)->Result<bool,PixelEditError>{", " /// 🎞️ Sweeps only the rows from `top` on; `input.height` stays the row the sweep ends at, and the mask holds those rows.\n pub fn from_row(mut self,top:u32)->Self{self.top=top as usize;self.row=top as usize;self.y=f64::from(top);self.mask.height=self.input.height-top;self}\n fn initialize(&mut self,work:&mut RetainedWorkLedger,alloc:&mut Option<usize>)->Result<bool,PixelEditError>{"),
 (RCOVERAGE, "self.count=validate_extent(self.input.width,self.input.height)?;", "self.count=validate_extent(self.input.width,self.input.height-self.top as u32)?;"),
 (RCOVERAGE, "let start=low[1].max(0.);", "let start=low[1].max(self.top as f64);"),
 (RCOVERAGE, "self.mask.coverage[self.row*self.input.width as usize+x]", "self.mask.coverage[(self.row-self.top)*self.input.width as usize+x]"),
 (RCOVERAGE, "_=>(self.row*self.input.width as usize,", "_=>((self.row-self.top)*self.input.width as usize,"),
 (RPATH, "width:u32,height:u32,count:usize,origin:[f64;2],", "width:u32,height:u32,top:u32,count:usize,origin:[f64;2],"),
 (RPATH, " pub fn new(input:PathRasterInput)->Self{Self{width:input.width,height:input.height,count:0,", " /// 🎞️ Paints only `count` rows from `top` on, at the pixels they have in the whole tile.\n pub fn rows(mut self,top:u32,count:u32)->Self{self.top=top;self.height=count;self}\n pub fn new(input:PathRasterInput)->Self{Self{top:0,width:input.width,height:input.height,count:0,"),
 (RPATH, "self.coverage=Some(CoverageJob::new(CoverageInput{width:self.width,height:self.height,transform:self.transform,rule:self.rule,contours:std::mem::take(&mut self.fill_contours)}));", "self.coverage=Some(CoverageJob::new(CoverageInput{width:self.width,height:self.top+self.height,transform:self.transform,rule:self.rule,contours:std::mem::take(&mut self.fill_contours)}).from_row(self.top));"),
 (RPATH, "self.coverage=Some(CoverageJob::new(CoverageInput{width:self.width,height:self.height,transform:self.transform,rule:CoverageRule::NonZero,contours:std::mem::take(&mut self.stroke_polygons)}));", "self.coverage=Some(CoverageJob::new(CoverageInput{width:self.width,height:self.top+self.height,transform:self.transform,rule:CoverageRule::NonZero,contours:std::mem::take(&mut self.stroke_polygons)}).from_row(self.top));"),
 (RPATH, "fill,self.inverse){let x=(at%self.width as usize)as f64+0.5;let y=(at/self.width as usize)as f64+0.5;", "fill,self.inverse){let x=(at%self.width as usize)as f64+0.5;let y=(at/self.width as usize+self.top as usize)as f64+0.5;"),
 (RPATH, "paint,self.inverse){let x=(at%self.width as usize)as f64+0.5;let y=(at/self.width as usize)as f64+0.5;", "paint,self.inverse){let x=(at%self.width as usize)as f64+0.5;let y=(at/self.width as usize+self.top as usize)as f64+0.5;"),
 (RAFFINE, "#[doc(hidden)] pub source:Option<RasterSourceLease>,", "#[doc(hidden)] pub source:Option<RasterSourceLease>,top:u32,"),
 (RAFFINE, "Self{source:Some(input.source),output:", "Self{top:0,source:Some(input.source),output:"),
 (RAFFINE, " fn prepare(&mut self,work:&mut RetainedWorkLedger,alloc:&mut Option<usize>)->Result<bool,AffineImageError>{", " /// 🎞️ Samples only `count` rows from `top` on, at the pixels they have in the whole tile.\n pub fn rows(mut self,top:u32,count:u32)->Self{self.top=top;self.output.height=count;self}\n fn prepare(&mut self,work:&mut RetainedWorkLedger,alloc:&mut Option<usize>)->Result<bool,AffineImageError>{"),
 (RAFFINE, "self.coverage=Some(CoverageJob::new(CoverageInput{width:self.output.width,height:self.output.height,transform:self.transform,rule:CoverageRule::NonZero,contours:std::mem::take(&mut self.contours)}));", "self.coverage=Some(CoverageJob::new(CoverageInput{width:self.output.width,height:self.top+self.output.height,transform:self.transform,rule:CoverageRule::NonZero,contours:std::mem::take(&mut self.contours)}).from_row(self.top));"),
 (RAFFINE, "let y=(self.at/self.output.width as usize)as f64;", "let y=(self.at/self.output.width as usize+self.top as usize)as f64;"),
]
EDITS += RUST

# ---- Rust raster job: bands ----
RSCENE, RFILL = S + "🎬️scene/📷️raster/🦀️.rs", S + "🎨️fill/🎨️sampling/🦀️.rs"
RBANDS = PX + "📦️packages/🦀️rust/🦀️.rs"
JOB = [
 (RBANDS, '#[path = "../../🧩️compositing/🦀️.rs"]\npub mod compositing;', '#[path = "../../🧩️compositing/🦀️.rs"]\npub mod compositing;\n#[path = "../../🎞️bands/🦀️.rs"]\npub mod bands;'),
 (RAFFINE, "validate_extent(input.width,input.height).map_err(AffineImageError::Pixels)?;validate_raster_source", "crate::compositing::validate_canvas(input.width,input.height).map_err(AffineImageError::Pixels)?;validate_raster_source"),
 (RFILL, " pub fn new(input:FillStyle)->Self{Self::with_tile(input,None)}", " pub fn new(input:FillStyle)->Self{Self::with_tile(input,None)}\n /// ♻️ Gives the authored paint back once sampling is over, so another band can prepare it again.\n pub fn reclaim_input(&mut self)->FillStyle{std::mem::replace(&mut self.input,FillStyle::Solid{color:[0.0;4]})}"),
 (RPATH, " pub fn into_retirement(mut self)->(PathRasterRetirement,Option<RasterImage>){", """ /// ♻️ Gives the authored geometry and paints of a completed job back to the scene that lent them.
 pub fn reclaim(&mut self)->(Vec<PathSegment>,Option<FillStyle>,Option<StrokeStyle>){
  let fill=self.fill.as_mut().map(PreparedFill::reclaim_input).or_else(||self.raw_fill.take());let mut stroke=self.raw_stroke.take();
  if let(Some(stroke),Some(paint))=(stroke.as_mut(),self.stroke_paint.as_mut()){stroke.paint=Some(paint.reclaim_input());}
  (std::mem::take(&mut self.source),fill,stroke)
 }
 pub fn into_retirement(mut self)->(PathRasterRetirement,Option<RasterImage>){"""),
 (RSCENE, "use semio_s_artifact_draw_drawing_geometry::raster::{PathRasterJob, PathRasterInput, PathRasterRetirement};", "use semio_s_artifact_draw_drawing_geometry::raster::{PathRasterJob, PathRasterInput, PathRasterRetirement, close_one};\nuse semio_framework_pixels::{bands::{shape_rows,Band},compositing::validate_canvas};"),
 (RSCENE, "fn grow(bounds:[f64;4],next:[f64;4])->[f64;4]{", "semio_framework_2d::physical_work_retirement!(EffectFilterRetirement,EffectFilterJob);\nfn grow(bounds:[f64;4],next:[f64;4])->[f64;4]{"),
 (RSCENE, "pub retired_filters:Vec<EffectFilterJob>,region:[f64;4],", "pub retired_filters:Vec<EffectFilterRetirement>,region:[f64;4],band_top:u32,band_rows:u32,spare:Option<Vec<u8>>,"),
 (RSCENE, "retired_filters:Vec::new(),region:[0.0;4],", "retired_filters:Vec::new(),region:[0.0;4],band_top:0,band_rows,spare:None,"),
 (RSCENE, "pub fn validate_scene_input(input:&RasterSceneInput)->Result<(),RasterSceneError>{validate_extent(input.width,input.height).map_err(pixels)?;", "pub fn validate_scene_input(input:&RasterSceneInput)->Result<(),RasterSceneError>{validate_canvas(input.width,input.height).map_err(pixels)?;"),
 (RSCENE, " pub fn new(input:RasterSceneInput)->Self{let failure=validate_scene_input(&input).err();Self{", """ pub fn new(input:RasterSceneInput)->Self{let rows=input.height;Self::build(input,rows,false)}
 /// 🎞️ Paints `rows` rows at a time; each band is handed out by `take_band` and followed by `next_band`.
 pub fn new_banded(input:RasterSceneInput,rows:u32)->Self{Self::build(input,rows,true)}
 pub(crate) fn build(input:RasterSceneInput,rows:u32,banded:bool)->Self{let band_rows=rows.clamp(1,input.height.max(1));let failure=validate_scene_input(&input).and_then(|_|validate_extent(input.width,band_rows).map(|_|()).map_err(pixels)).err();Self{"""),
 (RSCENE, " fn layers(&mut self)->Result<&mut Vec<CompositeLayer>,DocumentSceneError>{", """ /// 🎞️ The canvas rows being painted.
 pub fn held_band(&self)->Band{Band{top:self.band_top,rows:self.band_rows.min(self.input.height-self.band_top)}}
 /// 🤲️ Hands the finished band's pixels and first row to the caller, who owns them from here on.
 pub fn take_band(&mut self)->Option<(u32,RasterImage)>{if self.phase!="band"&&self.phase!="complete"{return None;}self.output.take().map(|image|(self.band_top,image))}
 /// ⏭️ Takes the emptied buffer back and goes on to the next band once this one's children are closed.
 pub fn next_band(&mut self,spare:Vec<u8>){if self.phase=="band"&&self.output.is_none(){self.spare=Some(spare);self.phase="bandClose";}}
 fn reach_of(&self,node:usize)->f64{self.input.nodes[node].groups.iter().filter_map(|group|group.effect.as_ref()).map(|effect|effect_spread(&composite_effect(effect))).sum()}
 fn close_band(&mut self,work:&mut RetainedWorkLedger,effect:&mut RetainedAllocationEffect<'_>)->Result<bool,RasterSceneError>{
  macro_rules! drain{($list:expr)=>{if let Some(owner)=$list.last_mut(){if owner.terminal_is_empty(){$list.pop();self.step_work=1;return Ok(false);}let turn=close_one(&mut owner.owner,work,effect);self.step_work=turn.cpu;if turn.error.is_some(){return Err(invalid("Band retirement was refused"));}return Ok(false);}};}
  drain!(self.retired_painters);drain!(self.retired_samplers);drain!(self.retired_compositors);drain!(self.retired_filters);
  self.band_top+=self.band_rows;self.next=0;self.nodes=0;self.pixels=0;self.entries=0;self.closed_len=0;self.asset_admitted=[false;1024];self.admitted_images=0;self.phase="nodes";self.step_work=1;Ok(false)
 }
 fn layers(&mut self)->Result<&mut Vec<CompositeLayer>,DocumentSceneError>{"""),
 (RSCENE, "let(width,height)=((right-left)as u32,(bottom-top)as u32);self.reserve_pixels(width as usize*height as usize)?;let origin=[self.input.origin[0]+left,self.input.origin[1]+top];self.crop=[1.0,0.0,0.0,1.0,origin[0],origin[1]];", "let Some((first,count))=shape_rows(top as i64,bottom as i64,self.held_band(),reach as u32)else{self.finish_node();self.step_work=1;return Ok(());};let(width,height)=((right-left)as u32,(bottom-top)as u32);self.reserve_pixels(width as usize*count as usize)?;let origin=[self.input.origin[0]+left,self.input.origin[1]+top];self.crop=[1.0,0.0,0.0,1.0,origin[0],origin[1]+f64::from(first)];"),
 (RSCENE, "fill:fill.take(),stroke:stroke.take(),fill_tile,stroke_tile}));self.phase=\"path\";", "fill:fill.take(),stroke:stroke.take(),fill_tile,stroke_tile}).rows(first,count));self.phase=\"path\";"),
 (RSCENE, "let(width,height)=((right-left)as u32,(bottom-top)as u32);let crop_cost=if direct{0}else{width as usize*height as usize};", "let held=if direct{None}else{match shape_rows(top as i64,bottom as i64,self.held_band(),self.reach() as u32){Some(held)=>Some(held),None=>{self.finish_node();return Ok(());}}};let(width,height)=((right-left)as u32,(bottom-top)as u32);let crop_cost=held.map_or(0,|(_,count)|width as usize*count as usize);"),
 (RSCENE, "}if direct{self.begin_publish(image,m);}else{let origin=[self.input.origin[0]+left,self.input.origin[1]+top];self.crop=[1.0,0.0,0.0,1.0,origin[0],origin[1]];self.sampler=Some(AffineImageJob::new(AffineImageInput{source:image,width,height,origin,transform:m,sampling:AffineSampling::Auto}));", "}if let Some((first,count))=held{let origin=[self.input.origin[0]+left,self.input.origin[1]+top];self.crop=[1.0,0.0,0.0,1.0,origin[0],origin[1]+f64::from(first)];self.sampler=Some(AffineImageJob::new(AffineImageInput{source:image,width,height,origin,transform:m,sampling:AffineSampling::Auto}).rows(first,count));"),
 (RSCENE, "self.phase=\"image\";}Ok(())}", "self.phase=\"image\";}else{self.begin_publish(image,m);}Ok(())}"),
 (RSCENE, "if child.result().is_ok(){let(retired,image)=self.painter.take().ok_or_else(DocumentSceneError::held)?.into_retirement();", "if child.result().is_ok(){let parts=child.reclaim();let index=self.current.ok_or_else(DocumentSceneError::held)?;if let RasterSceneContent::Path{segments,fill,stroke,..}=&mut self.input.nodes[index].content{(*segments,*fill,*stroke)=parts;}let(retired,image)=self.painter.take().ok_or_else(DocumentSceneError::held)?.into_retirement();"),
 (RSCENE, "self.compositor=Some(CompositeJob::new_owned(self.input.width,self.input.height,self.input.origin,std::mem::take(&mut self.images).0,std::mem::take(&mut self.root)));", "let band=self.held_band();let mut compositor=CompositeJob::new_owned(self.input.width,band.rows,[self.input.origin[0],self.input.origin[1]+f64::from(band.top)],std::mem::take(&mut self.images).0,std::mem::take(&mut self.root));if let Some(mut spare)=self.spare.take(){if let Some(candidate)=compositor.candidate.as_mut(){spare.clear();candidate.pixels=spare;}}self.compositor=Some(compositor);"),
 (RSCENE, "self.phase=\"complete\";self.step_work=1;Ok(false)},_=>Ok(false)}}", "self.phase=if self.held_band().top+self.held_band().rows<self.input.height{\"band\"}else{\"complete\"};self.step_work=1;Ok(false)},\n \"bandClose\"=>self.close_band(work,effect),_=>Ok(false)}}"),
 (RSCENE, "let mut top=bounds[1].max(-spread).floor()-spread;", "let band=self.held_band();let reach=self.reach_of(self.stack[at].as_ref().ok_or_else(DocumentSceneError::held)?.node);let lower=(f64::from(band.top)-reach-spread).max(-spread);let upper=(f64::from(band.top+band.rows)+reach+spread).min(canvas_height+spread);let mut top=bounds[1].max(lower).floor()-spread;"),
 (RSCENE, "let mut height=bounds[3].min(canvas_height+spread).ceil()+spread-top;", "let mut height=bounds[3].min(upper).ceil()+spread-top;"),
 (RSCENE, "if archive(&mut self.retired_filters,&mut self.filter,work,effect)?{self.step_work=1;}return Ok(false);}", "if row(&mut self.retired_filters,work,effect)?{let retired=EffectFilterRetirement::new(self.filter.take().ok_or_else(DocumentSceneError::held)?);if let Err((error,_))=work.vec_push(&mut self.retired_filters,retired){return Err(invalid(error));}self.step_work=1;}return Ok(false);}"),
 (RSCENE, "|\"effectCleanup\"|\"effectArchive\"|\"effectPublish\"|\"complete\")", "|\"effectCleanup\"|\"effectArchive\"|\"effectPublish\"|\"bandClose\"|\"band\"|\"complete\")"),
 (RSCENE, "for _ in 0..budget{if self.phase==\"complete\"||", "for _ in 0..budget{if self.phase==\"complete\"||self.phase==\"band\"||"),
 (RSCENE, '#[path="🧪️tests/🔬️unit/🦀️.rs"]\nmod tests;', '#[path="🧪️tests/🔬️unit/🦀️.rs"]\nmod tests;\n#[cfg(test)]\n#[path="🧪️tests/🎞️bands/🦀️.rs"]\nmod band_tests;\n#[cfg(test)]\n#[path="🧪️tests/🏔️limits/🦀️.rs"]\nmod limit_tests;'),
 (S + "🎬️scene/📷️raster/🧬️schema/🔣️.json", '"compositingCleanup",', '"compositingCleanup",\n          "band",\n          "bandClose",'),
]

# ---- the export producer passes the bands to the encoder (applies after the 115 edits of 📤️plan-export-route.md) ----
ANY = S.rsplit("🧬️schema/", 1)[0]
PREPARE, OWNED = S + "🎬️scene/📋️prepare/🦀️.rs", ANY + "🚪️io/📤️export/📦️owned/🦀️.rs"
# Adapted 2026-12-23 for the crate split: the raster jobs moved from 📋️prepare/🦀️.rs to 📋️prepare/🧵️jobs/🦀️.rs (file only).
JOBS = S + "🎬️scene/📋️prepare/🧵️jobs/🦀️.rs"
LAWS = ANY + "✏️editor/🧪️tests/🔬️unit/🖼️canvas-laws/🦀️.rs"
NOTICES = S + "📢️fault-notices/🦀️.rs"
PRODUCER = [
 (JOBS, "pixel_scale:[f64;2],", "pixel_scale:[f64;2],band_bytes:usize,"),
 (JOBS, "viewport,max_work,vector_retirement:None,raster_retirement:None,handoff:None,pixel_scale:[1.0;2],", "viewport,max_work,vector_retirement:None,raster_retirement:None,handoff:None,pixel_scale:[1.0;2],band_bytes:0,"),
 (JOBS, "viewport,max_work:algorithms.max_work,vector_retirement:None,raster_retirement:None,handoff:None,pixel_scale:[1.0;2],", "viewport,max_work:algorithms.max_work,vector_retirement:None,raster_retirement:None,handoff:None,pixel_scale:[1.0;2],band_bytes:0,"),
 (JOBS, "crate::raster::RasterSceneJob::new(self.viewport.input(std::mem::take(&mut self.assets),std::mem::take(&mut self.nodes)))", "{let rows=self.band_rows()?;self.max_work=self.max_work.saturating_add(16*u64::from(self.viewport.width)*u64::from(self.viewport.height)*(self.nodes.len() as u64+1));crate::raster::RasterSceneJob::build(self.viewport.input(std::mem::take(&mut self.assets),std::mem::take(&mut self.nodes)),rows,self.band_bytes!=0)}"),
 (JOBS, " pub fn set_pixel_scale(", """ /// 🎞️ Hands the picture out in bands of at most `bytes`, each a multiple of eight rows; admitted before the first turn.
 pub fn set_band_bytes(&mut self,bytes:usize){if self.work==0{self.band_bytes=bytes;}}
 /// 📐️ The pixel extent of the whole picture.
 pub fn extent(&self)->(u32,u32){(self.viewport.width,self.viewport.height)}
 /// 🤲️ The finished band and its first row, handed to the caller; the last band comes with the retired job instead.
 pub fn take_band(&mut self)->Option<(u32,semio_framework_pixels::RasterImage)>{self.raster.as_mut().filter(|job|job.phase=="band").and_then(crate::raster::RasterSceneJob::take_band)}
 /// ⏭️ Returns the emptied band buffer and lets painting go on.
 pub fn next_band(&mut self,spare:Vec<u8>){if let Some(job)=self.raster.as_mut(){job.next_band(spare);}}
  /// 🎞️ Bands of at most `band_bytes`. A picture with blur or shadow is still painted in one piece, and refused where that
 /// piece would not fit what a turn grants: banding it would leave buffers no worker step can release.
 fn band_rows(&self)->Result<u32,DocumentSceneError>{
  let(width,height)=(self.viewport.width.max(1),self.viewport.height);if self.band_bytes==0{return Ok(height);}
  let spread=self.nodes.iter().map(|node|node.groups.iter().filter_map(|group|group.effect.as_ref()).map(|effect|(3.0*effect.blur).ceil()+effect.shadow.map_or(0.0,|shadow|(shadow.dx.abs().max(shadow.dy.abs())+3.0*shadow.blur).ceil()+1.0)).sum::<f64>()).fold(0.0,f64::max);
  if spread==0.0{return Ok(((self.band_bytes/(4*width as usize))as u32/8*8).max(8));}
  if !semio_s_artifact_draw_drawing_geometry::export_runs::effects_fit(width,height,spread){return Err(DocumentSceneError::literal("drawing.export.raster-effect-size"));}
  Ok(height)
 }
 /// 🌫️ How far the effects reach beyond their content, how many effect scopes are nested, and the pixel scale painted at.
 pub fn effect_reach(&self)->(f64,u32,f64){
  let spread=self.nodes.iter().map(|node|node.groups.iter().filter_map(|group|group.effect.as_ref()).map(|effect|(3.0*effect.blur).ceil()+effect.shadow.map_or(0.0,|shadow|(shadow.dx.abs().max(shadow.dy.abs())+3.0*shadow.blur).ceil()+1.0)).sum::<f64>()).fold(0.0,f64::max);
  let depth=self.nodes.iter().map(|node|node.groups.iter().filter(|group|group.effect.is_some()).count()).max().unwrap_or(0);
  (spread,depth as u32,self.pixel_scale[0].max(self.pixel_scale[1]))
 }
 pub fn set_pixel_scale("""),
 (OWNED, "codec:Option<RasterCodec>,", "codec:Option<RasterCodec>,extent:(u32,u32),band_top:u32,"),
 (OWNED, "codec:None,", "codec:None,extent:(0,0),band_top:0,"),
 (OWNED, "}if selected{let ids=", "}producer.set_band_bytes(1_048_576);if selected{let ids="),
 (OWNED, """        if progress.done {
            let (close, image) = self.raster.take().ok_or_else(held)?.into_retirement();
            self.raster_close = Some(close);
            owners.image = image;
            self.phase = "background";
""", """        self.extent = self.raster.as_ref().ok_or_else(held)?.extent();
        if let Some((top, image)) = self.raster.as_mut().ok_or_else(held)?.take_band() {
            owners.image = Some(image);
            self.band_top = top;
            self.pixel = 0;
            self.phase = "background";
        } else if progress.done {
            let (close, image) = self.raster.take().ok_or_else(held)?.into_retirement();
            self.raster_close = Some(close);
            self.band_top = self.extent.1 - image.as_ref().map_or(self.extent.1, |image| image.height);
            owners.image = image;
            self.pixel = 0;
            self.phase = "background";
"""),
 (OWNED, "codec:&mut Option<RasterCodec>,options:&ExportOptions)->Result<bool,Fault>{", "codec:&mut Option<RasterCodec>,options:&ExportOptions,extent:(u32,u32))->Result<bool,Fault>{"),
 (OWNED, "let source=owners.image.as_ref().ok_or_else(held)?;\n    let(width,height)=(source.width,source.height);", "let(width,height)=extent;"),
 (OWNED, "if !admit_raster_codec(cx,owners,&mut self.codec,&self.options)?{return Ok(false);}", "if self.codec.is_none()&&!admit_raster_codec(cx,owners,&mut self.codec,&self.options,self.extent)?{return Ok(false);}"),
 (OWNED, "staged:&mut usize,written:&mut usize)->Result<Option<bool>,Fault>{", "staged:&mut usize,written:&mut usize,first_row:u32)->Result<Option<bool>,Fault>{"),
 (OWNED, "let done=job.advance(pixels,0,&mut owners.staging,RAW_OUTPUT_LIMIT)", "let done=job.advance(pixels,first_row,&mut owners.staging,RAW_OUTPUT_LIMIT)"),
 (OWNED, "advance_raster_codec(cx,owners,&mut self.codec,&mut self.staged,&mut self.written)?else{return Ok(false);};if done{self.phase=\"output\";}},", "advance_raster_codec(cx,owners,&mut self.codec,&mut self.staged,&mut self.written,self.band_top)?else{return Ok(false);};if done{self.phase=\"output\";}else if let(Some(codec),Some(image))=(self.codec.as_ref(),owners.image.as_ref()){let end=self.band_top+image.height;if end<self.extent.1&&codec.next_row()>=end{let mut spare=owners.image.take().ok_or_else(held)?.pixels;spare.clear();self.raster.as_mut().ok_or_else(held)?.next_band(spare);self.phase=\"raster\";}}},"),
 (OWNED, "self.raster.as_mut().ok_or_else(held)?.advance_original(cx).map_err(|error| semio_s_artifact_draw_drawing_model::drawing_fault(error.domain_message()))?;", "self.raster.as_mut().ok_or_else(held)?.advance_original(cx).map_err(|error| if error.domain_message() == \"drawing.export.raster-effect-size\" { let job = self.raster.as_ref(); match job.and_then(|job| { let (width, height) = job.extent(); let (spread, depth, scale) = job.effect_reach(); semio_s_artifact_draw_drawing_geometry::export_runs::largest_effect_scale(width, height, scale, spread, depth) }) { Some(scale) => Fault::from(\"drawing.export.raster-effect-scale\").with_param(\"scale\", scale.to_string()), None => Fault::from(\"drawing.export.raster-effect-size\") } } else { semio_s_artifact_draw_drawing_model::drawing_fault(error.domain_message()) })?;"),
 (NOTICES, '("drawing.export.raster-size", ', '("drawing.export.raster-effect-scale", LocalizedLabel::native("Blur and shadow cannot yet be exported this large. The largest scale that works is {scale}.", "Weichzeichnung und Schatten lassen sich noch nicht so groß exportieren. Die größte mögliche Skalierung ist {scale}.")),\n            ("drawing.export.raster-effect-size", LocalizedLabel::native("Blur and shadow cannot yet be exported this large. Export at a smaller scale or remove the effect.", "Weichzeichnung und Schatten lassen sich noch nicht so groß exportieren. Kleiner skaliert exportieren oder den Effekt entfernen.")),\n            ("drawing.export.raster-size", '),
 (LAWS, "/// 📤️ `exportDocument` (palette default `pdf`)", """/// 🏔️ A 3840 × 2160 PNG goes through the export command, the banded painter and the row encoder under the app's own grants.
#[semio_framework_async_macros::async_test]
async fn export_document_writes_a_3840_by_2160_png() {
    let (mut app, meta) = inline_selection_app().await;
    let (_result, receipt) = settled(&mut app, DrawingCommand::ExportDocument(export_document::ExportDocument { format: "png".into(), width: Some(3840), height: Some(2160), ..Default::default() }), &meta).await;
    let [download] = receipt.downloads.as_slice() else { panic!("one picture required") };
    let bytes = base64_codec::base64_standard_decode(std::str::from_utf8(&download.data).unwrap()).expect("base64 body");
    assert!(bytes.starts_with(b"\\x89PNG\\r\\n\\x1a\\n"));
    assert_eq!((u32::from_be_bytes(bytes[16..20].try_into().unwrap()), u32::from_be_bytes(bytes[20..24].try_into().unwrap())), (3840, 2160));
    assert!(bytes.ends_with(b"IEND\\xaeB\\x60\\x82"));
    artifact_laws::close_registered_fixture_app(&mut app.0, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, app.1.cx()).expect("original caller paid app close");
}

/// 📤️ `exportDocument` (palette default `pdf`)"""),
]
JOB += PRODUCER

# ---- limits of large pictures: layers are composited one by one, sides and bands are bounded instead of the canvas ----
COMPOSITE = PX + "🧩️compositing/🦀️.rs"
SIDES = "if input.width==0||input.height==0||input.width>16_384||input.height>16_384{return Err(invalid(\"Image extent exceeds the side limit\"));}"
LAYERED = [
 (COMPOSITE, '#[path="✨️effect/🦀️.rs"]\npub mod effect;', '#[path="✨️effect/🦀️.rs"]\npub mod effect;\n#[path="🪟️surface/🦀️.rs"]\npub mod surface;'),
 (RAFFINE, "crate::compositing::validate_canvas(input.width,input.height).map_err(AffineImageError::Pixels)?;", SIDES),
 (RSCENE, "use semio_framework_pixels::{bands::{shape_rows,Band},compositing::validate_canvas};", "use semio_framework_pixels::{bands::{shape_rows,Band},compositing::surface::BandSurface};"),
 (RSCENE, "validate_canvas(input.width,input.height).map_err(pixels)?;", SIDES),
 (RSCENE, "semio_framework_2d::physical_work_retirement!(EffectFilterRetirement,EffectFilterJob);", "semio_framework_2d::physical_work_retirement!(EffectFilterRetirement,EffectFilterJob);\nsemio_framework_2d::physical_work_retirement!(LeaseRetirement,RasterSourceLease);"),
 (RSCENE, "band_top:u32,band_rows:u32,spare:Option<Vec<u8>>,", "band_top:u32,band_rows:u32,spare:Option<Vec<u8>>,surface:Option<BandSurface>,dropping:Option<LeaseRetirement>,"),
 (RSCENE, "band_top:0,band_rows,spare:None,", "band_top:0,band_rows,spare:None,surface,dropping:None,"),
 (RSCENE, "validate_extent(input.width,band_rows).map(|_|()).map_err(pixels)).err();Self{", "validate_extent(input.width,band_rows).map(|_|()).map_err(pixels)).err();let surface=(banded&&!input.nodes.iter().any(|node|node.groups.iter().any(|group|group.effect.is_some()))).then(||BandSurface::new(input.width as usize));Self{"),
 (RSCENE, "else{self.phase=\"nodes\";return Ok(true);};", "else{self.phase=if self.surface.is_some(){\"surfaceStart\"}else{\"nodes\"};return Ok(true);};"),
 (RSCENE, "self.asset_admitted=[false;1024];self.admitted_images=0;self.phase=\"nodes\";", "self.asset_admitted=[false;1024];self.admitted_images=0;self.phase=if self.surface.is_some(){\"surfaceStart\"}else{\"nodes\"};"),
 (RSCENE, "if self.current.is_none(){if self.next==self.input.nodes.len(){if self.stack_len>0{return self.close(work,effect);}", "if self.current.is_none(){if self.surface.is_some()&&(self.dropping.is_some()||!self.retired_painters.is_empty()||!self.retired_samplers.is_empty()){return self.drain_node(work,effect);}if self.next==self.input.nodes.len(){if self.stack_len>0{return self.close(work,effect);}if self.surface.is_some(){self.phase=\"surfaceCommit\";self.step_work=1;return Ok(false);}"),
 (RSCENE, "layers:Vec::new(),bounds:UNPAINTED});self.stack_len+=1;", "layers:Vec::new(),bounds:UNPAINTED});self.stack_len+=1;if self.surface.is_some(){self.phase=\"surfaceOpen\";}"),
 (RSCENE, "if let Some(authored)=g.effect{return self.close_effect(authored);}", "if let Some(authored)=g.effect{return self.close_effect(authored);}if self.surface.is_some(){let(node,group)=(s.node,s.group);self.closing=Some((node,group));self.closed[self.closed_len]=(node,group);self.closed_len+=1;self.stack[at]=None;self.stack_len-=1;self.phase=\"surfaceClose\";self.step_work=1;return Ok(false);}"),
 (RSCENE, "fn begin_publish(&mut self,image:RasterSourceLease,matrix:[f64;6]){", "fn begin_publish(&mut self,image:RasterSourceLease,matrix:[f64;6]){if self.surface.is_some(){self.publish_image=Some(image);self.publish_transform=matrix;self.phase=\"surfaceDraw\";return;}"),
 (RSCENE, " fn layers(&mut self)->Result<&mut Vec<CompositeLayer>,DocumentSceneError>{", """ /// 🧹️ Releases the tile just composited and its painter before the next node is painted.
 fn drain_node(&mut self,work:&mut RetainedWorkLedger,effect:&mut RetainedAllocationEffect<'_>)->Result<bool,RasterSceneError>{
  macro_rules! drain{($list:expr)=>{if let Some(owner)=$list.last_mut(){if owner.terminal_is_empty(){$list.pop();self.step_work=1;return Ok(false);}let turn=close_one(&mut owner.owner,work,effect);self.step_work=turn.cpu;if turn.error.is_some(){return Err(invalid("Tile retirement was refused"));}return Ok(false);}};}
  if let Some(owner)=self.dropping.as_mut(){if owner.terminal_is_empty(){self.dropping=None;self.step_work=1;return Ok(false);}let turn=close_one(&mut owner.owner,work,effect);self.step_work=turn.cpu;if turn.error.is_some(){return Err(invalid("Tile retirement was refused"));}return Ok(false);}
  drain!(self.retired_painters);drain!(self.retired_samplers);Ok(false)
 }
 fn surface(&mut self)->Result<&mut BandSurface,RasterSceneError>{self.surface.as_mut().ok_or_else(DocumentSceneError::held)}
 fn layers(&mut self)->Result<&mut Vec<CompositeLayer>,DocumentSceneError>{"""),
 (RSCENE, " \"publishing\"=>self.publish(work,effect),", """ "surfaceStart"=>{let rows=self.held_band().rows as usize;if self.surface()?.enter(0,rows,work,effect.actual()).map_err(pixels)?{self.phase="nodes";}self.step_work=1;Ok(false)},
 "surfaceOpen"=>{let(level,rows)=(self.stack_len,self.held_band().rows as usize);if self.surface()?.enter(level,rows,work,effect.actual()).map_err(pixels)?{self.phase="nodes";}self.step_work=1;Ok(false)},
 "surfaceDraw"=>{let index=self.current.ok_or_else(DocumentSceneError::held)?;let(opacity,blend)={let node=&self.input.nodes[index];(node.opacity,style(node.opacity,&node.blend_mode)?)};let inverse=semio_framework_pixels::compositing::inverse(self.publish_transform).map_err(pixels)?;let origin=[self.input.origin[0],self.input.origin[1]+f64::from(self.held_band().top)];let level=self.stack_len;let image=self.publish_image.as_ref().ok_or_else(DocumentSceneError::held)?;let done=self.surface.as_mut().ok_or_else(DocumentSceneError::held)?.draw(level,image,&inverse,origin,opacity,blend).map_err(pixels)?;if done{let lease=self.publish_image.take().ok_or_else(DocumentSceneError::held)?;self.dropping=Some(LeaseRetirement::new(lease));self.pixels=0;self.finish_node();}self.step_work=1;Ok(false)},
 "surfaceClose"=>{let(node,group)=self.closing.ok_or_else(DocumentSceneError::held)?;let(opacity,blend)={let scope=&self.input.nodes[node].groups[group];(scope.opacity,style(scope.opacity,&scope.blend_mode)?)};let level=self.stack_len+1;if self.surface()?.merge(level,opacity,blend){self.closing=None;self.phase="nodes";}self.step_work=1;Ok(false)},
 "surfaceCommit"=>{let band=self.held_band();if self.output.is_none(){let mut spare=self.spare.take().unwrap_or_default();spare.clear();self.output=Some(RasterImage{width:self.input.width,height:band.rows,pixels:spare});}let image=self.output.as_mut().ok_or_else(DocumentSceneError::held)?;let done=self.surface.as_mut().ok_or_else(DocumentSceneError::held)?.commit(&mut image.pixels,work,effect.actual()).map_err(pixels)?;if done{self.phase=if band.top+band.rows<self.input.height{"band"}else{"complete"};}self.step_work=1;Ok(false)},
 "publishing"=>self.publish(work,effect),"""),
 (S + "🎬️scene/📷️raster/🧬️schema/🔣️.json", '"bandClose",', '"bandClose",\n          "surfaceStart",\n          "surfaceOpen",\n          "surfaceDraw",\n          "surfaceClose",\n          "surfaceCommit",'),
]
JOB += LAYERED
TSC = PX + "🧩️compositing/🟦️.ts"
SURFACE_TS = """/** 🪟️ One band composited layer by layer: a buffer per open group, kept from band to band, with the compositor's own blend. */
export class BandSurface{
 private readonly levels:Float64Array[]=[];private row=0;
 constructor(readonly width:number,readonly rows:number){this.enter(0);}
 /** 🌱️ Readies the empty buffer of group level `level`. */
 enter(level:number):void{(this.levels[level]??=new Float64Array(this.width*this.rows*4)).fill(0);}
 private stepRow():boolean{if(++this.row<this.rows)return false;this.row=0;return true;}
 /** 🖌️ Draws one image onto a level, a row per call; `true` once every row is drawn. */
 draw(level:number,image:PixelImage,inverted:CompositeAffine,origin:readonly[number,number],opacity:number,blend:CompositeBlend):boolean{
  const target=this.levels[level]!,data=image.pixels,y=origin[1]+this.row+0.5;
  for(let x=0;x<this.width;x++){const at=indexAt(inverted,origin[0]+x+0.5,y,image.width,image.height)*4;if(at>=0)sourceOver(target,(this.row*this.width+x)*4,[data[at]!/255,data[at+1]!/255,data[at+2]!/255],data[at+3]!/255*opacity,blend);}
  return this.stepRow();
 }
 /** 🧩️ Composites the closed group at `level` into the one below it, a row per call. */
 merge(level:number,opacity:number,blend:CompositeBlend):boolean{
  const front=this.levels[level]!,back=this.levels[level-1]!;
  for(let x=0,at=this.row*this.width*4;x<this.width;x++,at+=4)sourceOver(back,at,[front[at]!,front[at+1]!,front[at+2]!],front[at+3]!*opacity,blend);
  return this.stepRow();
 }
 /** 🖨️ The band as straight RGBA8. */
 image():PixelImage{const pixels=new Uint8Array(this.width*this.rows*4);for(let at=0;at<pixels.length;at++)pixels[at]=Math.round(clamp(this.levels[0]![at]!)*255);return{width:this.width,height:this.rows,pixels};}
}
export class CompositeJob {"""
TSLAYERED = [
 (TSC, "export class CompositeJob {", SURFACE_TS),
 (PX + "📦️packages/🟦️typescript/🧩️compositing/🟦️.ts", "export { CompositeJob, ", "export { BandSurface, CompositeJob, "),
 ("🧰️framework/📦️packages/🟦️typescript/🔲️pixels/🧩️compositing/🟦️.ts", "export { CompositeJob, ", "export { BandSurface, CompositeJob, "),
 (SCENE, 'import {CompositeJob,effectSpread,', 'import {BandSurface,CompositeJob,inverse,effectSpread,'),
 (SCENE, "private stack:Scope[]=[];private root:CompositeLayer[]=[];", "private stack:Scope[]=[];private root:CompositeLayer[]=[];private surface:BandSurface|null=null;private drawing:{image:PixelImage;inverted:CompositeAffine}|null=null;private merging:{opacity:number;blend:CompositeBlend}|null=null;private dropping:RetainedWorkRetirementCursor|null=null;"),
 (SCENE, "this.assetSource=input.assets;this.totalAssets=input.assets.length;\n", "this.assetSource=input.assets;this.totalAssets=input.assets.length;\n  if(input.rows&&input.nodes.every(n=>n.groups?.every(g=>!g.effect)!==false))this.surface=new BandSurface(this.width,this.band.rows);\n"),
 (SCENE, "private close():void{const scope=this.stack.pop()!;this.closed.add(scope.group.id);", "private close():void{const scope=this.stack.pop()!;this.closed.add(scope.group.id);if(this.surface){this.merging={opacity:scope.group.opacity,blend:scope.group.blendMode};this.phase=\"surfaceMerge\";return;}"),
 (SCENE, "const n=this.current!,key=String(this.nodes);", "if(this.surface){this.drawing={image,inverted:inverse(matrix)};this.phase=\"surfaceDraw\";return;}const n=this.current!,key=String(this.nodes);"),
 (SCENE, "this.stack.push({group:{...g},layers:[]});", "this.stack.push({group:{...g},layers:[]});this.surface?.enter(this.stack.length);"),
 (SCENE, "if(this.at===this.source.length){if(this.stack.length){this.close();return;}", "if(this.at===this.source.length){if(this.stack.length){this.close();return;}if(this.surface){this.output=this.surface.image();this.phase=\"complete\";return;}"),
 (SCENE, "  private step(c:RetainedWorkProducerStep):void{\n", """  private surfaceStep():void{
   if(this.phase==="surfaceMerge"){if(this.surface!.merge(this.stack.length+1,this.merging!.opacity,this.merging!.blend)){this.merging=null;this.phase="nodes";}return;}
   const n=this.current!,{image,inverted}=this.drawing!;
   if(!this.surface!.draw(this.stack.length,image,inverted,[this.origin[0],this.origin[1]+this.band.top],n.opacity,n.blendMode))return;
   this.drawing=null;const owned=this.ownedImages.pop();if(owned)this.dropping=owned.intoRetirement();this.pixels=0;this.current=null;this.nodes++;this.phase="nodes";
  }
  private step(c:RetainedWorkProducerStep):void{
   if(this.dropping){if(!advanceCursor(this.dropping,c.work,c.retainedTurn)){this.dropping=null;c.commitControlWork();}return;}
   if(this.phase==="surfaceDraw"||this.phase==="surfaceMerge"){this.surfaceStep();c.commitSemanticWork();return;}
"""),
 (SCENE, "for(const child of [this.painterRetirement,this.samplerRetirement])", "for(const child of [this.painterRetirement,this.samplerRetirement,this.dropping])"),
]
EDITS += TSLAYERED

# ---- blurred scopes as rolling stages (applies after `bands`) ----
ROLL = [
 (SCENE, "this.surface=new BandSurface(this.width,this.band.rows);", "this.surface=new BandSurface(this.across.count,this.band.rows);"),
 (SCENE, "[this.origin[0],this.origin[1]+this.band.top],n.opacity,n.blendMode))return;", "[this.origin[0]+this.across.left,this.origin[1]+this.band.top],n.opacity,n.blendMode))return;"),
 (SCENE, "export type RasterSceneInput={rows?:readonly[number,number];width:number;", "export type RasterSceneInput={rows?:readonly[number,number];columns?:readonly[number,number];width:number;"),
 (SCENE, '|{readonly kind:"pixels";readonly image:PixelImage}|', '|{readonly kind:"pixels";readonly image:PixelImage}|{readonly kind:"placed";readonly image:PixelImage;readonly left:number;readonly top:number}|'),
 (SCENE, "private readonly band:{readonly top:number;readonly rows:number};", "private readonly band:{readonly top:number;readonly rows:number};private readonly across:{readonly left:number;readonly count:number};"),
 (SCENE, "  validateExtent(input.width,input.rows?.[1]??input.height);this.band={top:input.rows?.[0]??0,rows:input.rows?.[1]??input.height};\n", "  validateExtent(input.columns?.[1]??input.width,input.rows?.[1]??input.height);this.band={top:input.rows?.[0]??0,rows:input.rows?.[1]??input.height};this.across={left:input.columns?.[0]??0,count:input.columns?.[1]??input.width};\n"),
 (SCENE, " private reserve(count:number):void{", """ /** 🖼️ The painted frame: the canvas, widened to a window that reaches past it. */
 private frame():{readonly left:number;readonly top:number;readonly right:number;readonly bottom:number}{const{left,count}=this.across,{top,rows}=this.band;return{left:Math.min(0,left),top:Math.min(0,top),right:Math.max(this.width,left+count),bottom:Math.max(this.height,top+rows)};}
 private reserve(count:number):void{"""),
 (SCENE, "const reach=this.reach(),left=Math.max(-reach,Math.floor(this.bounds[0]-px-this.origin[0])),top=Math.max(-reach,Math.floor(this.bounds[1]-py-this.origin[1])),right=Math.min(this.width+reach,Math.ceil(this.bounds[2]+px-this.origin[0])),bottom=Math.min(this.height+reach,Math.ceil(this.bounds[3]+py-this.origin[1]));",
  "const reach=this.reach(),frame=this.frame(),left=Math.max(frame.left-reach,Math.floor(this.bounds[0]-px-this.origin[0])),top=Math.max(frame.top-reach,Math.floor(this.bounds[1]-py-this.origin[1])),right=Math.min(frame.right+reach,Math.ceil(this.bounds[2]+px-this.origin[0])),bottom=Math.min(frame.bottom+reach,Math.ceil(this.bounds[3]+py-this.origin[1]));"),
 (SCENE, "const reach=this.reach(),left=Math.max(-reach,Math.floor(Math.min(...points.map(p=>p[0]))-this.origin[0])),right=Math.min(this.width+reach,Math.ceil(Math.max(...points.map(p=>p[0]))-this.origin[0])),top=Math.max(-reach,Math.floor(Math.min(...points.map(p=>p[1]))-this.origin[1])),bottom=Math.min(this.height+reach,Math.ceil(Math.max(...points.map(p=>p[1]))-this.origin[1]));",
  "const reach=this.reach(),frame=this.frame(),left=Math.max(frame.left-reach,Math.floor(Math.min(...points.map(p=>p[0]))-this.origin[0])),right=Math.min(frame.right+reach,Math.ceil(Math.max(...points.map(p=>p[0]))-this.origin[0])),top=Math.max(frame.top-reach,Math.floor(Math.min(...points.map(p=>p[1]))-this.origin[1])),bottom=Math.min(frame.bottom+reach,Math.ceil(Math.max(...points.map(p=>p[1]))-this.origin[1]));"),
 (SCENE, "new CompositeJob({width:this.width,height:this.band.rows,origin:[this.origin[0],this.origin[1]+this.band.top],", "new CompositeJob({width:this.across.count,height:this.band.rows,origin:[this.origin[0]+this.across.left,this.origin[1]+this.band.top],"),
 (SCENE, 'if(c.kind==="pixels")this.image(c.image);', 'if(c.kind==="placed"){this.reserve(c.image.width*c.image.height);this.add(c.image,[1,0,0,1,this.origin[0]+c.left,this.origin[1]+c.top]);}\n   else if(c.kind==="pixels")this.image(c.image);'),
 (SCENE, '!["path","pixels","image"].includes(n.content.kind))', '!["path","pixels","image","placed"].includes(n.content.kind))'),
]

GROUPS = {
 "filter": [edit for edit in EDITS if edit[0] == FILTER],
 "bands": [edit for edit in EDITS if edit[0] != FILTER] + JOB,
 "rolling": ROLL,
}
ANYFIXTURE = S.rsplit("🧬️schema/", 1)[0] + "🧪️tests/🧫️fixtures/🎬️scene/📷️raster/🎞️rolling/🔣️.json"
COPIES = {
 "filter": [("✨️effect.rs", PX + "🧩️compositing/✨️effect/🦀️.rs")],
 "bands": [("🪟️surface.rs", PX + "🧩️compositing/🪟️surface/🦀️.rs"), ("🔣️limits.json", ANY + "🧪️tests/🧫️fixtures/🎬️scene/📷️raster/🏔️limits/🔣️.json"), ("🟦️limits.test.ts", S + "🎬️scene/📷️raster/🧪️tests/🏔️limits/🟦️.ts"), ("🦀️limits.test.rs", S + "🎬️scene/📷️raster/🧪️tests/🏔️limits/🦀️.rs"), ("🟦️banded.test.ts", S + "🎬️scene/📷️raster/🧪️tests/🎞️bands/🟦️.ts"), ("🔣️fixture.json", S.rsplit("🧬️schema/", 1)[0] + "🧪️tests/🧫️fixtures/🎬️scene/📷️raster/🎞️bands/🔣️.json"), ("🦀️banded.test.rs", S + "🎬️scene/📷️raster/🧪️tests/🎞️bands/🦀️.rs")],
 "rolling": [("🟦️rolling.ts", S + "🎬️scene/📷️raster/🎞️rolling/🟦️.ts"), ("🟦️rolling.test.ts", S + "🎬️scene/📷️raster/🧪️tests/🎞️rolling/🟦️.ts"), ("🔣️rolling.json", ANYFIXTURE)],
}

def edited(groups):
    texts = {}
    for group in (["bands", *groups] if "rolling" in groups and "bands" not in groups else groups):
        for path, old, new in GROUPS[group]:
            text = texts.setdefault(path, open(ROOT + path, encoding="utf-8").read())
            count = text.count(old)
            if count != 1:
                raise SystemExit(f"{group}: {path}: {count} matches for {old[:90]!r}")
            texts[path] = text.replace(old, new)
    return texts

if __name__ == "__main__":
    groups = [name for name in GROUPS if name in sys.argv] or list(GROUPS)
    texts = edited(groups)
    if "--apply" in sys.argv:
        here = os.path.dirname(os.path.abspath(__file__))
        for path, text in texts.items():
            open(ROOT + path, "w", encoding="utf-8").write(text)
        for group in groups:
            for source, target in COPIES[group]:
                os.makedirs(os.path.dirname(ROOT + target), exist_ok=True)
                shutil.copyfile(os.path.join(here, source), ROOT + target)
    if "--json" in sys.argv:
        json.dump({ROOT + path: text for path, text in texts.items()}, sys.stdout)
    else:
        print(", ".join(f"{name}: {len(GROUPS[name])} edits" for name in groups), f"match in {len(texts)} files")
