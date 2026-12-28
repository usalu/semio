//! 📄️ Resumable PDF page import: interprets a page program into editable draw layers; what Draw cannot represent is counted; twin of `🟦️.ts`.
use std::collections::BTreeMap;
use std::sync::Arc;
use semio_s_artifact_draw_drawing_geometry::multiply;
use semio_s_artifact_draw_drawing_model::affine::drawing_matrix_to_transform;
use semio_s_artifact_draw_drawing_model::compositing::{DrawingCompositing,DrawingMask,DrawingMaskMode};
use semio_s_artifact_draw_drawing_model::fill_rule::FillRule;
use semio_s_artifact_draw_drawing_model::font_family::DrawingFontFamily;
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_s_artifact_draw_drawing_model::stroke::{StrokeCap,StrokeJoin,DEFAULT_MITER_LIMIT,MAX_MITER_LIMIT};
use semio_s_artifact_draw_drawing_model::{DrawingArtboard,DrawingAttributes,DrawingGroupBody,DrawingImageAsset,DrawingImageBody,DrawingLayerBase,DrawingLayerNode,DrawingPathBody,DrawingTextBody,FillStyle,GradientStop,PathSegment,StrokeStyle};

#[path="📜️program/🦀️.rs"]
pub mod program;
#[path="🎨️paint/🦀️.rs"]
pub mod paint;
#[path="🖼️image/🦀️.rs"]
pub mod image;
#[path="📢️report/🦀️.rs"]
pub mod report;
#[path="🔗️stdio/🦀️.rs"]
pub mod stdio;
#[path="📥️insert/🦀️.rs"]
pub mod insert;
#[path="📚️batch/🦀️.rs"]
pub mod batch;
#[path="📑️pages/🦀️.rs"]
pub mod pages;

use program::{PdfArg,PdfOperator,PdfPageProgram,PdfRefusal,PdfSpace};
use report::{PdfDroppedKind as Dropped,PdfImportReport};
use image::{admit_raster,original_jpeg,RasterConversion};
use semio_s_artifact_draw_drawing_model::picture_pixels::{AdmissionJob,EncodeJob};

type Matrix=[f64;6];
type Point=[f64;2];
const IDENTITY:Matrix=[1.0,0.0,0.0,1.0,0.0,0.0];
const ROOT:&str="pdf";
/// 🪜️ Deepest scope chain: with the inserted page group it stays within the drawing's own nesting limit.
const MAXIMUM_NESTING:usize=30;
const MAXIMUM_DASHES:usize=64;
const MAXIMUM_OPERANDS:usize=32;
const PIXEL_BUDGET:usize=16_384;
const MARKED_DEPTH:usize=64;
const STATE_DEPTH:usize=256;
const NAME_CHARS:usize=64;

/// 📏️ The bounds of one import.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct PdfImportLimits {pub operators:usize,pub layers:usize,pub segments:usize,pub form_depth:usize,pub image_pixels:u64}
impl Default for PdfImportLimits {
    fn default()->Self {Self {operators:1_000_000,layers:4_000,segments:2_000_000,form_depth:12,image_pixels:16_777_216}}
}
/// ⏱️ How far an import is.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct PdfImportProgress {pub completed:usize,pub pending:usize,pub done:bool}

struct Scope {serial:u64,name:String,visible:bool,opacity:f64,blend:&'static str,isolation:bool,clip:Option<(Vec<PathSegment>,bool)>,limit:Option<Vec<PathSegment>>}
struct Open {scope:Arc<Scope>,id:String,children:Vec<DrawingLayerNode>,exceeded:bool}

#[derive(Clone)]
struct Colour {space:Arc<PdfSpace>,values:Vec<f64>,pattern:Option<String>}
#[derive(Clone,Default)]
struct TextState {char_spacing:f64,word_spacing:f64,scale:f64,leading:f64,font:String,size:f64,rise:f64,mode:u32}
#[derive(Clone)]
struct State {ctm:Matrix,fill:Colour,stroke:Colour,fill_alpha:f64,stroke_alpha:f64,blend:&'static str,width:f64,cap:StrokeCap,join:StrokeJoin,miter:f64,dash:Vec<f64>,phase:f64,clips:Vec<Arc<Scope>>,text:TextState}

#[derive(Clone,PartialEq)]
enum Ink {Solid([f64;4]),Gradient {radial:bool,coords:Vec<f64>,stops:Vec<(f64,[f64;4])>,matrix:Matrix}}
#[derive(Clone,PartialEq)]
struct Line {ink:Ink,width:f64,cap:StrokeCap,join:StrokeJoin,miter:f64,dash:Vec<f64>,phase:f64}
#[derive(Clone)]
struct Style {chain:Vec<Arc<Scope>>,fill:Option<(Ink,bool)>,line:Option<Line>,ctm:Matrix,blend:&'static str}
impl Style {
    fn matches(&self,other:&Self)->bool {
        self.fill==other.fill && self.line==other.line && self.ctm[..4]==other.ctm[..4] && self.blend==other.blend && self.chain.len()==other.chain.len() && self.chain.iter().zip(&other.chain).all(|(a,b)|a.serial==b.serial)
    }
}
struct Frame {form:Option<String>,at:usize,states:usize,marked:usize,scope:Option<Arc<Scope>>,base:Matrix}
struct Glyphs {style:Style,segments:Vec<PathSegment>,content:String}
struct Picture {stage:PictureStage,key:(String,[u8;3]),layer:Placed}
/// 🚏️ Where one picture stands: pixels being converted, written as a file, or admitted as one.
enum PictureStage {Converting(Box<RasterConversion>),Encoding(Box<EncodeJob>),Admitting(Box<AdmissionJob>)}
impl PictureStage {
    fn turn(&mut self,resources:&program::PdfResources,size:[u32;2])->Result<Option<DrawingImageAsset>,Dropped> {
        match self {
            Self::Converting(conversion)=>if conversion.advance(resources,PIXEL_BUDGET)? {
                let pixels=std::mem::take(&mut conversion.pixels);
                *self=Self::Encoding(Box::new(EncodeJob::new(size[0],size[1],pixels).map_err(|_|Dropped::ImageLimit)?));
            },
            Self::Encoding(job)=>if let Some(file)=job.advance().map_err(|_|Dropped::ImageLimit)? {
                *self=Self::Admitting(Box::new(AdmissionJob::new(file).map_err(|_|Dropped::ImageLimit)?));
            },
            Self::Admitting(job)=>return job.advance().map_err(|_|Dropped::ImageInvalid),
        }
        Ok(None)
    }
}
struct Placed {chain:Vec<Arc<Scope>>,name:String,matrix:Matrix,opacity:f64,blend:&'static str,visible:bool,size:[u32;2]}

fn apply(m:Matrix,p:Point)->Point {[m[0]*p[0]+m[2]*p[1]+m[4],m[1]*p[0]+m[3]*p[1]+m[5]]}
fn invert(m:Matrix)->Option<Matrix> {
    let determinant=m[0]*m[3]-m[1]*m[2];
    if determinant==0.0 || !determinant.is_finite() {return None;}
    let [a,b,c,d]=[m[3]/determinant,-m[1]/determinant,-m[2]/determinant,m[0]/determinant];
    Some([a,b,c,d,-(a*m[4]+c*m[5]),-(b*m[4]+d*m[5])])
}
/// 🌗️ A radial gradient stays a circle only under a similarity; otherwise its layer keeps the gradient's own space.
fn own_space(ink:&Ink)->Option<Matrix> {
    match ink {Ink::Gradient {radial:true,matrix,..} if !similar(*matrix) && invert(*matrix).is_some()=>Some(*matrix),_=>None}
}
fn scale_of(m:Matrix)->f64 {(m[0]*m[3]-m[1]*m[2]).abs().sqrt()}
fn similar(m:Matrix)->bool {
    let (x,y,dot)=(m[0]*m[0]+m[1]*m[1],m[2]*m[2]+m[3]*m[3],m[0]*m[2]+m[1]*m[3]);
    let tolerance=1e-9*x.max(y);
    x>0.0 && (x-y).abs()<=tolerance && dot.abs()<=tolerance
}
fn mapped(segment:&PathSegment,m:Matrix)->PathSegment {
    match segment {
        PathSegment::Move {to}=>PathSegment::Move {to:apply(m,*to)},
        PathSegment::Line {to}=>PathSegment::Line {to:apply(m,*to)},
        PathSegment::Quad {ctrl,to}=>PathSegment::Quad {ctrl:apply(m,*ctrl),to:apply(m,*to)},
        PathSegment::Cubic {ctrl1,ctrl2,to}=>PathSegment::Cubic {ctrl1:apply(m,*ctrl1),ctrl2:apply(m,*ctrl2),to:apply(m,*to)},
        other=>other.clone(),
    }
}
fn transformed(segments:&[PathSegment],m:Matrix)->Vec<PathSegment> {
    if m==IDENTITY {segments.to_vec()} else {segments.iter().map(|segment|mapped(segment,m)).collect()}
}
fn points(segment:&PathSegment)->Vec<Point> {
    match segment {
        PathSegment::Move {to}|PathSegment::Line {to}|PathSegment::Arc {to,..}=>vec![*to],
        PathSegment::Quad {ctrl,to}=>vec![*ctrl,*to],
        PathSegment::Cubic {ctrl1,ctrl2,to}=>vec![*ctrl1,*ctrl2,*to],
        PathSegment::Close=>Vec::new(),
    }
}
fn extent(segments:&[PathSegment])->[f64;4] {
    segments.iter().flat_map(points).fold([f64::INFINITY,f64::INFINITY,f64::NEG_INFINITY,f64::NEG_INFINITY],|b,p|[b[0].min(p[0]),b[1].min(p[1]),b[2].max(p[0]),b[3].max(p[1])])
}
fn rectangle(x:f64,y:f64,w:f64,h:f64)->Vec<PathSegment> {
    vec![PathSegment::Move {to:[x,y]},PathSegment::Line {to:[x+w,y]},PathSegment::Line {to:[x+w,y+h]},PathSegment::Line {to:[x,y+h]},PathSegment::Close]
}
fn drawable(segments:&[PathSegment])->bool {segments.iter().any(|segment|!matches!(segment,PathSegment::Move {..}|PathSegment::Close))}
fn numbers<const N:usize>(args:&[PdfArg])->Option<[f64;N]> {
    if args.len()!=N {return None;}
    let mut out=[0.0;N];
    for (slot,arg) in out.iter_mut().zip(args) {match arg {PdfArg::Number(value) if value.is_finite()=>*slot=*value,_=>return None}}
    Some(out)
}
fn name_at(args:&[PdfArg],at:usize)->Option<&str> {match args.get(at) {Some(PdfArg::Name(name))=>Some(name),_=>None}}
fn number_list(arg:&PdfArg)->Vec<f64> {
    match arg {PdfArg::List(items)=>items.iter().filter_map(|item|match item {PdfArg::Number(value) if value.is_finite()=>Some(*value),_=>None}).collect(),_=>Vec::new()}
}
fn blend_of(name:&str)->Option<&'static str> {
    Some(match name {
        "Normal"|"Compatible"=>"normal","Multiply"=>"multiply","Screen"=>"screen","Overlay"=>"overlay","Darken"=>"darken","Lighten"=>"lighten","ColorDodge"=>"colorDodge","ColorBurn"=>"colorBurn","HardLight"=>"hardLight","SoftLight"=>"softLight","Difference"=>"difference","Exclusion"=>"exclusion","Hue"=>"hue","Saturation"=>"saturation","Color"=>"color","Luminosity"=>"luminosity",
        _=>return None,
    })
}
fn device(family:&str)->Arc<PdfSpace> {Arc::new(PdfSpace {family:family.into(),..Default::default()})}
fn clipped_name(name:&str,fallback:&str)->String {
    let short=name.trim().chars().take(NAME_CHARS).collect::<String>();
    if short.is_empty() {fallback.into()} else {short}
}

/// 🧭️ The crop box within the media box, and the matrix from PDF user space to the y-down page.
pub fn pdf_page_frame(program:&PdfPageProgram)->Result<(Matrix,[f64;2]),PdfRefusal> {
    let normal=|b:[f64;4]|[b[0].min(b[2]),b[1].min(b[3]),b[0].max(b[2]),b[1].max(b[3])];
    let media=normal(program.media_box);
    let crop=program.crop_box.map_or(media,normal);
    let [x0,y0,x1,y1]=[crop[0].max(media[0]),crop[1].max(media[1]),crop[2].min(media[2]),crop[3].min(media[3])];
    let u=if program.user_unit.is_finite() && program.user_unit>0.0 {program.user_unit} else {1.0};
    let (width,height)=((x1-x0)*u,(y1-y0)*u);
    if !(width>0.0 && height>0.0 && width.is_finite() && height.is_finite()) || program.rotate%90!=0 {return Err(PdfRefusal::PageBox);}
    Ok(match program.rotate.rem_euclid(360) {
        90=>([0.0,u,u,0.0,-y0*u,-x0*u],[height,width]),
        180=>([-u,0.0,0.0,u,x1*u,-y0*u],[width,height]),
        270=>([0.0,-u,-u,0.0,y1*u,x1*u],[height,width]),
        _=>([u,0.0,0.0,-u,-x0*u,y1*u],[width,height]),
    })
}

/// 🏗️ One page import with retained progress; refusals leave no partial drawing behind.
pub struct PdfImportJob {
    program:Arc<PdfPageProgram>,limits:PdfImportLimits,report:PdfImportReport,
    states:Vec<State>,state:State,frames:Vec<Frame>,marked:Vec<Option<Arc<Scope>>>,
    path:Vec<PathSegment>,current:Option<Point>,start:Point,clip:Option<bool>,
    text_matrix:Matrix,line_matrix:Matrix,glyphs:Option<Glyphs>,
    open:Vec<Open>,serial:u64,layers:usize,segments:usize,completed:usize,pixels:u64,
    picture:Option<Picture>,assets:BTreeMap<(String,[u8;3]),(String,[u32;2])>,
    root:String,page:[f64;2],document:Option<DrawingSnapshot>,failed:Option<PdfRefusal>,
}

impl PdfImportJob {
    pub fn new(program:PdfPageProgram,id:&str,limits:PdfImportLimits)->Result<Self,PdfRefusal> {Self::rooted(program,id,ROOT,limits)}
    /// 🌱️ Imports with `root` as the prefix of every layer and asset id, for content that joins an existing drawing.
    pub fn rooted(program:PdfPageProgram,id:&str,root:&str,limits:PdfImportLimits)->Result<Self,PdfRefusal> {
        if program.encrypted {return Err(PdfRefusal::Encrypted);}
        if id.is_empty() || root.is_empty() {return Err(PdfRefusal::Unavailable);}
        if program.operators.len()>limits.operators {return Err(PdfRefusal::TooManyOperators);}
        let (matrix,page)=pdf_page_frame(&program)?;
        let black=Colour {space:device("gray"),values:vec![0.0],pattern:None};
        let state=State {ctm:matrix,fill:black.clone(),stroke:black,fill_alpha:1.0,stroke_alpha:1.0,blend:"normal",width:1.0,cap:StrokeCap::Butt,join:StrokeJoin::Miter,miter:10.0,dash:Vec::new(),phase:0.0,clips:Vec::new(),text:TextState {scale:1.0,..Default::default()}};
        let title=program.title.as_deref().map_or_else(||"PDF".to_owned(),|title|clipped_name(title,"PDF"));
        let document=DrawingSnapshot {id:id.into(),title:Some(title.as_str().into()),layers:semio_framework_value_persistent::list::PagedList::new(),artboard:Some(DrawingArtboard {width:page[0],height:page[1]}),..Default::default()};
        let mut report=PdfImportReport {pages:program.pages,page:program.page,dropped:Default::default()};
        if program.annotations>0 {report.dropped.insert(Dropped::Annotation,program.annotations);}
        if program.group.isolated {report.dropped.insert(Dropped::IsolatedGroup,1);}
        if program.group.knockout {report.dropped.insert(Dropped::Knockout,1);}
        Ok(Self {program:Arc::new(program),limits,report,states:Vec::new(),state,frames:vec![Frame {form:None,at:0,states:0,marked:0,scope:None,base:matrix}],marked:Vec::new(),path:Vec::new(),current:None,start:[0.0;2],clip:None,text_matrix:IDENTITY,line_matrix:IDENTITY,glyphs:None,open:Vec::new(),serial:0,layers:0,segments:0,completed:0,pixels:0,picture:None,assets:BTreeMap::new(),root:root.to_owned(),page,document:Some(document),failed:None})
    }

    pub fn report(&self)->&PdfImportReport {&self.report}
    /// ⚖️ What the import has cost so far, in the units of its limits.
    pub fn usage(&self)->PdfImportLimits {PdfImportLimits {operators:self.completed,layers:self.layers,segments:self.segments,form_depth:0,image_pixels:self.pixels}}
    pub fn cancel(&mut self) {self.release(PdfRefusal::Cancelled);}
    fn release(&mut self,refusal:PdfRefusal) {
        self.failed=Some(refusal);
        self.frames.clear();self.states.clear();self.open.clear();self.glyphs=None;self.picture=None;self.document=None;self.path=Vec::new();self.assets.clear();
    }
    fn remaining(&self)->usize {
        self.frames.iter().map(|frame|self.operators(frame.form.as_deref()).len().saturating_sub(frame.at)).sum::<usize>()+usize::from(self.picture.is_some())
    }
    fn operators(&self,form:Option<&str>)->&[PdfOperator] {
        match form {None=>&self.program.operators,Some(name)=>self.program.resources.forms.get(name).map_or(&[] as &[PdfOperator],|form|form.operators.as_slice())}
    }
    /// ⏭️ Runs at most `maximum` operators or image turns.
    pub fn advance(&mut self,maximum:usize)->Result<PdfImportProgress,PdfRefusal> {
        if let Some(refusal)=self.failed {return Err(refusal);}
        if maximum==0 || self.document.is_none() {return Err(PdfRefusal::Unavailable);}
        for _ in 0..maximum {
            if self.frames.is_empty() {break;}
            if let Err(refusal)=self.turn() {self.release(refusal);return Err(refusal);}
            if self.picture.as_ref().is_some_and(|picture|!matches!(picture.stage,PictureStage::Converting(_))) {break;}
        }
        Ok(PdfImportProgress {completed:self.completed,pending:self.remaining(),done:self.frames.is_empty()})
    }
    /// 📤️ The finished drawing and what was left out.
    pub fn take(&mut self)->Result<(DrawingSnapshot,PdfImportReport),PdfRefusal> {
        if let Some(refusal)=self.failed {return Err(refusal);}
        if !self.frames.is_empty() {return Err(PdfRefusal::Unavailable);}
        let document=self.document.take().ok_or(PdfRefusal::Unavailable)?;
        Ok((document,std::mem::take(&mut self.report)))
    }

    fn count(&mut self,kind:Dropped) {*self.report.dropped.entry(kind).or_insert(0)+=1;}

    fn turn(&mut self)->Result<(),PdfRefusal> {
        if self.picture.is_some() {return self.convert();}
        let program=self.program.clone();
        let Some(frame)=self.frames.last_mut() else {return Ok(());};
        let at=frame.at;
        frame.at+=1;
        let operators=match frame.form.as_deref() {None=>program.operators.as_slice(),Some(name)=>program.resources.forms.get(name).map_or(&[] as &[PdfOperator],|form|form.operators.as_slice())};
        let Some(operator)=operators.get(at) else {return self.leave();};
        self.completed+=1;
        if self.completed>self.limits.operators {return Err(PdfRefusal::TooManyOperators);}
        self.execute(&program,operator)
    }

    fn leave(&mut self)->Result<(),PdfRefusal> {
        self.flush()?;
        let Some(frame)=self.frames.pop() else {return Ok(());};
        self.path.clear();self.current=None;self.clip=None;
        if self.frames.is_empty() {
            while !self.open.is_empty() {self.close()?;}
            return Ok(());
        }
        if self.states.len()>frame.states {
            self.states.truncate(frame.states+1);
            if let Some(state)=self.states.pop() {self.state=state;}
        }
        self.marked.truncate(frame.marked);
        Ok(())
    }

    fn chain(&mut self)->Vec<Arc<Scope>> {
        let mut chain=self.frames.iter().filter_map(|frame|frame.scope.clone()).chain(self.marked.iter().flatten().cloned()).chain(self.state.clips.iter().cloned()).collect::<Vec<_>>();
        chain.sort_by_key(|scope|scope.serial);
        if chain.len()>MAXIMUM_NESTING {chain.truncate(MAXIMUM_NESTING);self.count(Dropped::GroupDepth);}
        chain
    }
    fn scope(&mut self,name:String,visible:bool,opacity:f64,blend:&'static str,isolation:bool,clip:Option<(Vec<PathSegment>,bool)>,limit:Option<Vec<PathSegment>>)->Arc<Scope> {
        self.serial+=1;
        Arc::new(Scope {serial:self.serial,name,visible,opacity,blend,isolation,clip,limit})
    }
    fn count_layer(&mut self)->Result<(),PdfRefusal> {
        self.layers+=1;
        if self.layers>self.limits.layers {return Err(PdfRefusal::TooManyLayers);}
        Ok(())
    }
    fn count_segments(&mut self,count:usize)->Result<(),PdfRefusal> {
        self.segments=self.segments.saturating_add(count);
        if self.segments>self.limits.segments {return Err(PdfRefusal::TooManySegments);}
        Ok(())
    }
    fn next_id(&self)->String {
        match self.open.last() {
            Some(group)=>format!("{}.{}",group.id,group.children.len()),
            None=>format!("{}.{}",self.root,self.document.as_ref().map_or(0,|document|document.layers.len())),
        }
    }
    fn append(&mut self,layer:DrawingLayerNode) {
        if let Some(group)=self.open.last_mut() {group.children.push(layer);} else if let Some(document)=self.document.as_mut() {document.layers.push(layer);}
    }
    fn close(&mut self)->Result<(),PdfRefusal> {
        let Some(group)=self.open.pop() else {return Ok(());};
        let Open {scope,id,children,exceeded}=group;
        let mask=scope.clip.as_ref().map(|(segments,even_odd)|(segments,*even_odd)).or_else(||scope.limit.as_ref().filter(|_|exceeded).map(|segments|(segments,false)));
        let mut base=base(&id,&scope.name,IDENTITY);
        base.visible=scope.visible;base.opacity=scope.opacity;base.blend_mode=scope.blend.into();
        let mut members=Vec::with_capacity(children.len()+1);
        if let Some((segments,even_odd))=mask {
            self.count_layer()?;
            let mut path=self::base(&format!("{id}.clip"),"clip",IDENTITY);
            path.attributes=DrawingAttributes {fill_rule:if even_odd {FillRule::Evenodd} else {FillRule::Nonzero},fill:Some(FillStyle::Solid {color:[0.0,0.0,0.0,1.0]}),stroke:None,compositing:None};
            members.push(DrawingLayerNode::Path(DrawingPathBody {base:path,segments:segments.iter().cloned().collect()}));
            base.attributes.compositing=Some(DrawingCompositing {mask:Some(DrawingMask {mode:DrawingMaskMode::Clip,source:None}),blur:None,shadow:None});
        }
        members.extend(children);
        self.append(DrawingLayerNode::Group(DrawingGroupBody {base,isolation:scope.isolation,children:members.into_iter().collect()}));
        Ok(())
    }
    fn enter(&mut self,chain:&[Arc<Scope>],bounds:[f64;4])->Result<String,PdfRefusal> {
        let shared=self.open.iter().zip(chain).take_while(|(group,scope)|group.scope.serial==scope.serial).count();
        while self.open.len()>shared {self.close()?;}
        for scope in &chain[shared..] {
            self.count_layer()?;
            let id=self.next_id();
            self.open.push(Open {scope:scope.clone(),id,children:Vec::new(),exceeded:false});
        }
        for group in &mut self.open {
            if let Some(limit)=&group.scope.limit {
                let box_=extent(limit);
                let corners=limit.iter().flat_map(points).all(|p|(p[0]==box_[0]||p[0]==box_[2])&&(p[1]==box_[1]||p[1]==box_[3]));
                if !corners || bounds[0]<box_[0]-1e-6 || bounds[1]<box_[1]-1e-6 || bounds[2]>box_[2]+1e-6 || bounds[3]>box_[3]+1e-6 {group.exceeded=true;}
            }
        }
        self.count_layer()?;
        Ok(self.next_id())
    }

    fn gradient(&mut self,program:&PdfPageProgram,name:&str,matrix:Matrix,alpha:f64)->Option<Ink> {
        let Some(shade)=program.resources.shadings.get(name) else {self.count(Dropped::MissingResource);return None;};
        let expected=match shade.kind {2=>4,3=>6,_=>{self.count(Dropped::MeshShading);return None;}};
        if shade.coords.len()!=expected || shade.coords.iter().any(|value|!value.is_finite()) {self.count(Dropped::InvalidGeometry);return None;}
        let Some(found)=paint::shading_stops(shade).filter(|stops|!stops.is_empty()) else {self.count(Dropped::ColourFunction);return None;};
        if !(shade.extend[0]&&shade.extend[1]) {self.count(Dropped::ShadingExtend);}
        if shade.bbox.is_some() {self.count(Dropped::ShadingBox);}
        let mut stops=found.into_iter().map(|(offset,c)|(offset,[c[0],c[1],c[2],alpha])).collect::<Vec<_>>();
        if shade.kind==2 {return Some(Ink::Gradient {radial:false,coords:shade.coords.clone(),stops,matrix});}
        let c=&shade.coords;
        let (r0,r1)=(c[2].max(0.0),c[5].max(0.0));
        let outer=r0.max(r1);
        if outer<=0.0 {return stops.last().map(|stop|Ink::Solid(stop.1));}
        if (c[3]-c[0]).hypot(c[4]-c[1])>1e-6*outer {self.count(Dropped::RadialFocal);}
        for stop in &mut stops {stop.0=((r0+stop.0*(r1-r0))/outer).clamp(0.0,1.0);}
        if r1<r0 {stops.reverse();}
        let centre=if r1>=r0 {[c[3],c[4]]} else {[c[0],c[1]]};
        Some(Ink::Gradient {radial:true,coords:vec![centre[0],centre[1],outer],stops,matrix})
    }
    fn ink(&mut self,program:&PdfPageProgram,colour:&Colour,alpha:f64)->Option<Ink> {
        if colour.space.family=="pattern" {
            let name=colour.pattern.as_deref()?;
            let Some(tile)=program.resources.patterns.get(name) else {self.count(Dropped::MissingResource);return None;};
            let gray=Ink::Solid([0.5,0.5,0.5,alpha]);
            if tile.kind!=2 {self.count(Dropped::TilingPattern);return Some(gray);}
            let base=self.frames.last().map_or(IDENTITY,|frame|frame.base);
            return Some(self.gradient(program,&tile.shading,multiply(base,tile.matrix.unwrap_or(IDENTITY)),alpha).unwrap_or(gray));
        }
        let found=paint::rgb(&colour.space,&colour.values);
        if found.is_none() {self.count(if matches!(colour.space.family.as_str(),"separation"|"devicen") {Dropped::ColourFunction} else {Dropped::ColourSpace});}
        let c=found.unwrap_or([0.0;3]);
        Some(Ink::Solid([c[0],c[1],c[2],alpha]))
    }
    fn style(&mut self,program:&PdfPageProgram,fill:Option<bool>,stroke:bool)->Style {
        let fill=fill.and_then(|even_odd|{
            let (colour,alpha)=(self.state.fill.clone(),self.state.fill_alpha);
            self.ink(program,&colour,alpha).map(|ink|(ink,even_odd))
        });
        let line=if stroke {
            let (colour,alpha)=(self.state.stroke.clone(),self.state.stroke_alpha);
            self.ink(program,&colour,alpha).map(|ink|Line {ink,width:self.state.width,cap:self.state.cap,join:self.state.join,miter:self.state.miter,dash:self.state.dash.clone(),phase:self.state.phase})
        } else {None};
        Style {chain:self.chain(),fill,line,ctm:self.state.ctm,blend:self.state.blend}
    }

    fn resolved(ink:&Ink,local:Matrix)->FillStyle {
        match ink {
            Ink::Solid(color)=>FillStyle::Solid {color:*color},
            Ink::Gradient {radial,coords,stops,matrix}=>{
                let last=FillStyle::Solid {color:stops.last().map_or([0.0,0.0,0.0,1.0],|stop|stop.1)};
                let Some(h)=invert(local).map(|inverse|multiply(inverse,*matrix)) else {return last;};
                let stops=stops.iter().map(|(offset,color)|GradientStop {offset:*offset,color:*color}).collect();
                if *radial {
                    let c=apply(h,[coords[0],coords[1]]);
                    return FillStyle::RadialGradient {cx:c[0],cy:c[1],r:coords[2]*scale_of(h),stops};
                }
                let (dx,dy)=(coords[2]-coords[0],coords[3]-coords[1]);
                let length=dx*dx+dy*dy;
                let determinant=h[0]*h[3]-h[1]*h[2];
                if length==0.0 || determinant==0.0 {return last;}
                let g=[(h[3]*dx-h[1]*dy)/determinant/length,(-h[2]*dx+h[0]*dy)/determinant/length];
                let size=g[0]*g[0]+g[1]*g[1];
                let start=apply(h,[coords[0],coords[1]]);
                FillStyle::LinearGradient {x1:start[0],y1:start[1],x2:start[0]+g[0]/size,y2:start[1]+g[1]/size,stops}
            }
        }
    }

    /// 🖌️ Places one painted geometry, `geometry` mapping its points to the page; one layer unless fill and stroke need different spaces.
    fn emit(&mut self,style:&Style,segments:&[PathSegment],geometry:Matrix,name:&str)->Result<(),PdfRefusal> {
        let fill_space=style.fill.as_ref().and_then(|(ink,_)|own_space(ink));
        let line_space=style.line.as_ref().and_then(|line|if similar(style.ctm) {own_space(&line.ink)} else {Some(style.ctm)});
        if style.fill.is_some() && style.line.is_some() && fill_space.is_some() && fill_space!=line_space {
            let mut only=style.clone();only.line=None;
            self.emit(&only,segments,geometry,name)?;
            let mut only=style.clone();only.fill=None;
            return self.emit(&only,segments,geometry,name);
        }
        if style.fill.is_none() && style.line.is_none() {return Ok(());}
        let space=fill_space.or(line_space);
        let to_page=transformed(segments,geometry);
        if to_page.iter().flat_map(points).any(|p|!p[0].is_finite()||!p[1].is_finite()) {self.count(Dropped::InvalidGeometry);return Ok(());}
        let local=space.unwrap_or(IDENTITY);
        let segments=match space {
            None=>to_page.clone(),
            Some(space) if space==geometry=>segments.to_vec(),
            Some(space)=>match invert(space) {Some(inverse)=>transformed(&to_page,inverse),None=>segments.to_vec()},
        };
        self.count_segments(segments.len())?;
        let stroke=style.line.as_ref().map(|line|{
            let factor=scale_of(style.ctm)/scale_of(local);
            let factor=if factor.is_finite() && factor>0.0 {factor} else {1.0};
            let mut width=line.width*factor;
            if width==0.0 {self.count(Dropped::Hairline);width=0.25;}
            let dash=line.dash.iter().map(|value|value*factor).collect::<Vec<_>>();
            let paint=Self::resolved(&line.ink,local);
            let color=match &line.ink {Ink::Solid(color)=>*color,Ink::Gradient {stops,..}=>stops.first().map_or([0.0,0.0,0.0,1.0],|stop|stop.1)};
            let miter=line.miter.clamp(1.0,MAX_MITER_LIMIT);
            StrokeStyle {color,width,cap:line.cap,join:line.join,dash:dash.iter().any(|value|*value>0.0).then(||dash.iter().copied().collect()),miter_limit:(miter!=DEFAULT_MITER_LIMIT).then_some(miter),dash_offset:(line.phase!=0.0).then_some(line.phase*factor),align:None,start_arrow:None,end_arrow:None,paint:matches!(line.ink,Ink::Gradient {..}).then_some(paint)}
        });
        let fill=style.fill.as_ref().map(|(ink,_)|Self::resolved(ink,local));
        let id=self.enter(&style.chain,extent(&to_page))?;
        let mut base=base(&id,name,local);
        base.blend_mode=style.blend.into();
        base.attributes=DrawingAttributes {fill_rule:if style.fill.as_ref().is_some_and(|(_,even_odd)|*even_odd) {FillRule::Evenodd} else {FillRule::Nonzero},fill,stroke,compositing:None};
        self.append(DrawingLayerNode::Path(DrawingPathBody {base,segments:segments.into_iter().collect()}));
        Ok(())
    }

    fn flush(&mut self)->Result<(),PdfRefusal> {
        let Some(glyphs)=self.glyphs.take() else {return Ok(());};
        let name=clipped_name(&glyphs.content,"text");
        self.emit(&glyphs.style,&glyphs.segments,IDENTITY,&name)
    }

    fn convert(&mut self)->Result<(),PdfRefusal> {
        let program=self.program.clone();
        let Some(mut picture)=self.picture.take() else {return Ok(());};
        match picture.stage.turn(&program.resources,picture.layer.size) {
            Ok(None)=>{self.picture=Some(picture);Ok(())}
            Err(kind)=>{self.count(kind);Ok(())}
            Ok(Some(stored))=>{
                let Picture {key,layer,..}=picture;
                let asset=asset_name(&self.root,self.assets.len(),&stored);
                if let Some(document)=self.document.as_mut() {document.assets.insert(asset.clone(),stored);}
                self.assets.insert(key,(asset.clone(),layer.size));
                self.place(layer,&asset)
            }
        }
    }
    fn place(&mut self,placed:Placed,asset:&str)->Result<(),PdfRefusal> {
        let [width,height]=placed.size.map(f64::from);
        let corners=[apply(placed.matrix,[0.0,0.0]),apply(placed.matrix,[width,0.0]),apply(placed.matrix,[width,height]),apply(placed.matrix,[0.0,height])];
        let bounds=extent(&corners.map(|to|PathSegment::Line {to}));
        let id=self.enter(&placed.chain,bounds)?;
        let mut base=base(&id,&placed.name,placed.matrix);
        base.opacity=placed.opacity;base.blend_mode=placed.blend.into();base.visible=placed.visible;
        self.append(DrawingLayerNode::Image(DrawingImageBody {base,image_key:asset.into(),width,height,crop:None}));
        Ok(())
    }
    fn picture(&mut self,program:&PdfPageProgram,name:&str)->Result<(),PdfRefusal> {
        let Some(raster)=program.resources.images.get(name) else {self.count(Dropped::MissingResource);return Ok(());};
        let mut stencil=[0u8;3];
        let mut key=(name.to_owned(),stencil);
        if raster.image_mask {
            let (colour,alpha)=(self.state.fill.clone(),self.state.fill_alpha);
            if colour.space.family=="pattern" {self.count(Dropped::TilingPattern);stencil=[128;3];}
            else if let Some(Ink::Solid(c))=self.ink(program,&colour,alpha) {stencil=[c[0],c[1],c[2]].map(|channel|(channel.clamp(0.0,1.0)*255.0).round() as u8);}
            key.1=stencil;
        }
        if raster.soft_mask.as_ref().or(raster.mask.as_ref()).is_some_and(|mask|program.resources.images.get(mask).is_none_or(|mask|!mask.encoding.is_empty())) {self.count(Dropped::SoftMask);}
        if raster.soft_mask.as_ref().and_then(|mask|program.resources.images.get(mask)).is_some_and(|mask|mask.matte) {self.count(Dropped::Matte);}
        let size=[raster.width,raster.height];
        let flip=[1.0/f64::from(size[0].max(1)),0.0,0.0,-1.0/f64::from(size[1].max(1)),0.0,1.0];
        let visible=raster.ocg.as_ref().and_then(|ocg|program.resources.ocgs.get(ocg)).is_none_or(|group|group.visible);
        let layer=Placed {chain:self.chain(),name:clipped_name(name,"image"),matrix:multiply(self.state.ctm,flip),opacity:self.state.fill_alpha,blend:self.state.blend,visible,size};
        if let Some((asset,_))=self.assets.get(&key).cloned() {return self.place(layer,&asset);}
        if let Err(kind)=admit_raster(raster,self.limits.image_pixels.saturating_sub(self.pixels)) {self.count(kind);return Ok(());}
        let stage=match original_jpeg(raster) {
            Some(job)=>PictureStage::Admitting(Box::new(job)),
            None=>match RasterConversion::new(name.to_owned(),raster,stencil) {
                Ok(conversion)=>PictureStage::Converting(Box::new(conversion)),
                Err(kind)=>{self.count(kind);return Ok(());}
            },
        };
        self.pixels+=u64::from(size[0])*u64::from(size[1]);
        self.picture=Some(Picture {stage,key,layer});
        Ok(())
    }

    fn form(&mut self,program:&PdfPageProgram,name:&str)->Result<(),PdfRefusal> {
        let Some(form)=program.resources.forms.get(name) else {self.count(Dropped::MissingResource);return Ok(());};
        if self.frames.len()>self.limits.form_depth || self.states.len()>=STATE_DEPTH {self.count(Dropped::FormDepth);return Ok(());}
        let saved=self.states.len();
        self.states.push(self.state.clone());
        self.state.ctm=multiply(self.state.ctm,form.matrix.unwrap_or(IDENTITY));
        let (mut opacity,mut blend)=(1.0,"normal");
        if form.transparency {
            (opacity,blend)=(self.state.fill_alpha,self.state.blend);
            self.state.fill_alpha=1.0;self.state.stroke_alpha=1.0;self.state.blend="normal";
            if form.knockout {self.count(Dropped::Knockout);}
        }
        let group=form.ocg.as_ref().and_then(|ocg|program.resources.ocgs.get(ocg));
        let [x0,y0,x1,y1]=form.bbox;
        let limit=transformed(&rectangle(x0.min(x1),y0.min(y1),(x1-x0).abs(),(y1-y0).abs()),self.state.ctm);
        let label=group.map_or_else(||clipped_name(name,"form"),|group|clipped_name(&group.name,"form"));
        let scope=self.scope(label,group.is_none_or(|group|group.visible),opacity,blend,form.transparency&&form.isolated,None,Some(limit));
        self.frames.push(Frame {form:Some(name.to_owned()),at:0,states:saved,marked:self.marked.len(),scope:Some(scope),base:self.state.ctm});
        Ok(())
    }

    fn colour_space(&mut self,program:&PdfPageProgram,name:&str)->Option<Colour> {
        let space=match name {
            "DeviceGray"=>PdfSpace {family:"gray".into(),..Default::default()},
            "DeviceRGB"=>PdfSpace {family:"rgb".into(),..Default::default()},
            "DeviceCMYK"=>PdfSpace {family:"cmyk".into(),..Default::default()},
            "Pattern"=>PdfSpace {family:"pattern".into(),..Default::default()},
            _=>match program.resources.color_spaces.get(name) {Some(space)=>space.clone(),None=>{self.count(Dropped::MissingResource);return None;}},
        };
        if matches!(space.family.as_str(),"calgray"|"calrgb") {self.count(Dropped::CalibratedColour);}
        let values=paint::initial(&space);
        Some(Colour {space:Arc::new(space),values,pattern:None})
    }

    fn graphics_state(&mut self,program:&PdfPageProgram,name:&str) {
        let Some(entry)=program.resources.ext_g_states.get(name) else {self.count(Dropped::MissingResource);return;};
        if let Some(alpha)=entry.fill_alpha {self.state.fill_alpha=alpha.clamp(0.0,1.0);}
        if let Some(alpha)=entry.stroke_alpha {self.state.stroke_alpha=alpha.clamp(0.0,1.0);}
        if !entry.blend_mode.is_empty() {
            match entry.blend_mode.iter().find_map(|name|blend_of(name)) {Some(blend)=>self.state.blend=blend,None=>{self.state.blend="normal";self.count(Dropped::BlendMode);}}
        }
        if let Some(width)=entry.line_width {self.state.width=width.max(0.0);}
        if let Some(cap)=entry.line_cap {self.state.cap=cap_of(cap);}
        if let Some(join)=entry.line_join {self.state.join=join_of(join);}
        if let Some(limit)=entry.miter_limit {self.state.miter=limit;}
        if let Some((dash,phase))=&entry.dash {self.set_dash(dash.clone(),*phase);}
        if entry.soft_mask {self.count(Dropped::SoftMask);}
        if entry.overprint {self.count(Dropped::Overprint);}
        if let Some(intent)=&entry.intent {self.intent(intent);}
        if let Some(flatness)=entry.flatness {self.flatness(flatness);}
        let named=|value:&Option<String>,default:&str|value.as_deref().is_some_and(|value|value!=default);
        for (changed,kind) in [
            (entry.smoothness.is_some_and(|value|value!=0.0),Dropped::Smoothness),(entry.stroke_adjust,Dropped::StrokeAdjustment),(entry.alpha_is_shape,Dropped::AlphaIsShape),
            (entry.text_knockout==Some(false),Dropped::TextKnockout),(named(&entry.transfer,"Identity")&&named(&entry.transfer,"Default"),Dropped::TransferFunction),
            (named(&entry.halftone,"Default"),Dropped::Halftone),(named(&entry.black_generation,"Default"),Dropped::BlackGeneration),(named(&entry.undercolor_removal,"Default"),Dropped::UndercolorRemoval),
        ] {if changed {self.count(kind);}}
        if let Some((font,size))=&entry.font {self.state.text.font=font.clone();self.state.text.size=*size;}
    }
    fn intent(&mut self,name:&str) {if name!="RelativeColorimetric" {self.count(Dropped::RenderingIntent);}}
    /// 🥞️ Both the initial tolerance 1 and the device's own, 0, leave curves as they are.
    fn flatness(&mut self,value:f64) {if value!=0.0 && value!=1.0 {self.count(Dropped::Flatness);}}
    fn set_dash(&mut self,dash:Vec<f64>,phase:f64) {
        if dash.len()>MAXIMUM_DASHES || dash.iter().any(|value|*value<0.0) {self.count(Dropped::InvalidOperator);return;}
        self.state.dash=dash;self.state.phase=phase;
    }

    fn segment(&mut self,segment:PathSegment) {
        if self.current.is_none() {self.count(Dropped::InvalidGeometry);return;}
        if let Some(to)=points(&segment).last() {self.current=Some(*to);}
        self.path.push(segment);
    }
    fn begin(&mut self,to:Point) {
        if matches!(self.path.last(),Some(PathSegment::Move {..})) {self.path.pop();}
        self.path.push(PathSegment::Move {to});
        self.current=Some(to);self.start=to;
    }
    fn close_path(&mut self) {
        if self.current.is_some() && !matches!(self.path.last(),Some(PathSegment::Close|PathSegment::Move {..})) {
            self.path.push(PathSegment::Close);
            self.current=Some(self.start);
        }
    }
    fn finish_path(&mut self,program:&PdfPageProgram,fill:Option<bool>,stroke:bool)->Result<(),PdfRefusal> {
        self.flush()?;
        let mut segments=std::mem::take(&mut self.path);
        if matches!(segments.last(),Some(PathSegment::Move {..})) {segments.pop();}
        self.current=None;
        let geometry=self.state.ctm;
        if drawable(&segments) && (fill.is_some()||stroke) {
            let style=self.style(program,fill,stroke);
            self.emit(&style,&segments,geometry,"path")?;
        }
        if let Some(even_odd)=self.clip.take() {
            if self.state.clips.len()>=MAXIMUM_NESTING {self.count(Dropped::GroupDepth);return Ok(());}
            self.count_segments(segments.len())?;
            let scope=self.scope("clip".into(),true,1.0,"normal",false,Some((transformed(&segments,geometry),even_odd)),None);
            self.state.clips.push(scope);
        }
        Ok(())
    }
    fn shade(&mut self,program:&PdfPageProgram,name:&str)->Result<(),PdfRefusal> {
        self.flush()?;
        let alpha=self.state.fill_alpha;
        let Some(ink)=self.gradient(program,name,self.state.ctm,alpha) else {return Ok(());};
        let area=self.state.clips.last().and_then(|scope|scope.clip.clone()).unwrap_or_else(||(rectangle(0.0,0.0,self.page[0],self.page[1]),false));
        let style=Style {chain:self.chain(),fill:Some((ink,area.1)),line:None,ctm:self.state.ctm,blend:self.state.blend};
        self.emit(&style,&area.0,IDENTITY,"shading")
    }

    fn text_move(&mut self,tx:f64,ty:f64) {
        self.line_matrix=multiply(self.line_matrix,[1.0,0.0,0.0,1.0,tx,ty]);
        self.text_matrix=self.line_matrix;
    }
    fn advance_text(&mut self,tx:f64) {self.text_matrix=multiply(self.text_matrix,[1.0,0.0,0.0,1.0,tx,0.0]);}

    fn show(&mut self,program:&PdfPageProgram,items:&[PdfArg])->Result<(),PdfRefusal> {
        let Some(face)=program.resources.fonts.get(&self.state.text.font) else {self.count(Dropped::MissingResource);return Ok(());};
        let text=self.state.text.clone();
        let mode=if text.mode>7 {0} else {text.mode};
        if mode>=4 && mode<7 {self.count(Dropped::TextClip);}
        if face.vertical {self.count(Dropped::VerticalText);}
        let codes=items.iter().flat_map(|item|match item {PdfArg::List(codes)=>codes.as_slice(),_=>&[]}).filter_map(|code|match code {PdfArg::Number(code) if *code>=0.0=>Some(*code as u32),_=>None});
        let outlined=codes.clone().all(|code|face.glyphs.get(&code).is_some_and(|glyph|glyph.space||glyph.outline.is_some()));
        let visible=mode!=3 && mode!=7;
        let start=self.text_matrix;
        let mut content=String::new();
        let mut segments=Vec::new();
        for item in items {
            match item {
                PdfArg::Number(adjust)=>self.advance_text(-adjust/1000.0*text.size*text.scale),
                PdfArg::List(codes)=>for code in codes {
                    let PdfArg::Number(code)=code else {continue;};
                    let Some(glyph)=face.glyphs.get(&(*code as u32)) else {self.count(Dropped::MissingResource);continue;};
                    content.push_str(glyph.text.as_deref().unwrap_or("\u{fffd}"));
                    if visible && outlined {
                        if let Some(outline)=&glyph.outline {
                            let em=[text.size*text.scale,0.0,0.0,text.size,0.0,text.rise];
                            self.count_segments(outline.len())?;
                            segments.extend(transformed(outline,multiply(multiply(self.state.ctm,self.text_matrix),em)));
                        }
                    }
                    let spacing=text.char_spacing+if glyph.space {text.word_spacing} else {0.0};
                    self.advance_text((glyph.width/1000.0*text.size+spacing)*text.scale);
                },
                PdfArg::Name(_)=>self.count(Dropped::InvalidOperator),
            }
        }
        if !visible {self.count(Dropped::InvisibleText);return Ok(());}
        let paint=mode%4;
        let style=self.style(program,(paint==0||paint==2).then_some(false),paint==1||paint==2);
        if outlined {
            if !drawable(&segments) {return Ok(());}
            if let Some(pending)=self.glyphs.as_mut().filter(|pending|pending.style.matches(&style)) {
                pending.segments.extend(segments);pending.content.push_str(&content);
            } else {
                self.flush()?;
                self.glyphs=Some(Glyphs {style,segments,content});
            }
            return Ok(());
        }
        self.flush()?;
        if content.trim().is_empty() || text.size==0.0 {return Ok(());}
        self.count(if face.type3 {Dropped::Type3Font} else {Dropped::FontWithoutOutlines});
        let sign=text.size.signum();
        let size=text.size.abs();
        let matrix=multiply(multiply(self.state.ctm,start),[text.scale*sign,0.0,0.0,-sign,0.0,text.rise]);
        let ink=style.fill.as_ref().map(|(ink,_)|ink).or_else(||style.line.as_ref().map(|line|&line.ink));
        let Some(ink)=ink else {return Ok(());};
        let fill=Self::resolved(ink,matrix);
        let corners=[apply(matrix,[0.0,-size]),apply(matrix,[0.0,0.0])];
        let id=self.enter(&style.chain,extent(&corners.map(|to|PathSegment::Line {to})))?;
        let mut base=base(&id,&clipped_name(&content,"text"),matrix);
        base.blend_mode=style.blend.into();
        base.attributes=DrawingAttributes {fill_rule:FillRule::Nonzero,fill:Some(fill),stroke:None,compositing:None};
        self.append(DrawingLayerNode::Text(DrawingTextBody {base,x:0.0,y:-size,content:content.as_str().into(),size,font_family:DrawingFontFamily::Anta,typography:None,path:None}));
        Ok(())
    }

    fn execute(&mut self,program:&PdfPageProgram,operator:&PdfOperator)->Result<(),PdfRefusal> {
        let args=operator.args.as_slice();
        let op=operator.op.as_str();
        macro_rules! take {($n:literal)=>{match numbers::<{$n}>(args) {Some(values)=>values,None=>{self.count(Dropped::InvalidOperator);return Ok(());}}}}
        macro_rules! name {($at:expr)=>{match name_at(args,$at) {Some(name)=>name,None=>{self.count(Dropped::InvalidOperator);return Ok(());}}}}
        let floor=self.frames.last().map_or(0,|frame|frame.states+usize::from(frame.form.is_some()));
        match op {
            "q"=>if self.states.len()<STATE_DEPTH {self.states.push(self.state.clone());} else {self.count(Dropped::InvalidOperator);},
            "Q"=>if self.states.len()>floor {if let Some(state)=self.states.pop() {self.state=state;}} else {self.count(Dropped::InvalidOperator);},
            "cm"=>{let m=take!(6);self.state.ctm=multiply(self.state.ctm,m);}
            "w"=>{let [w]=take!(1);self.state.width=w.max(0.0);}
            "J"=>{let [cap]=take!(1);self.state.cap=cap_of(cap as u32);}
            "j"=>{let [join]=take!(1);self.state.join=join_of(join as u32);}
            "M"=>{let [limit]=take!(1);self.state.miter=limit;}
            "d"=>match args {[dash @ PdfArg::List(_),PdfArg::Number(phase)]=>{let dash=number_list(dash);self.set_dash(dash,*phase);}_=>self.count(Dropped::InvalidOperator)},
            "gs"=>{let name=name!(0);self.graphics_state(program,name);}
            "m"=>{let p=take!(2);self.begin(p);}
            "l"=>{let to=take!(2);self.segment(PathSegment::Line {to});}
            "c"=>{let v=take!(6);self.segment(PathSegment::Cubic {ctrl1:[v[0],v[1]],ctrl2:[v[2],v[3]],to:[v[4],v[5]]});}
            "v"=>{let v=take!(4);let ctrl1=self.current.unwrap_or_default();self.segment(PathSegment::Cubic {ctrl1,ctrl2:[v[0],v[1]],to:[v[2],v[3]]});}
            "y"=>{let v=take!(4);self.segment(PathSegment::Cubic {ctrl1:[v[0],v[1]],ctrl2:[v[2],v[3]],to:[v[2],v[3]]});}
            "h"=>self.close_path(),
            "re"=>{
                let [x,y,w,h]=take!(4);
                if matches!(self.path.last(),Some(PathSegment::Move {..})) {self.path.pop();}
                self.path.extend(rectangle(x,y,w,h));
                self.current=Some([x,y]);self.start=[x,y];
            }
            "S"=>self.finish_path(program,None,true)?,
            "s"=>{self.close_path();self.finish_path(program,None,true)?;}
            "f"|"F"=>self.finish_path(program,Some(false),false)?,
            "f*"=>self.finish_path(program,Some(true),false)?,
            "B"=>self.finish_path(program,Some(false),true)?,
            "B*"=>self.finish_path(program,Some(true),true)?,
            "b"=>{self.close_path();self.finish_path(program,Some(false),true)?;}
            "b*"=>{self.close_path();self.finish_path(program,Some(true),true)?;}
            "n"=>self.finish_path(program,None,false)?,
            "W"=>self.clip=Some(false),
            "W*"=>self.clip=Some(true),
            "CS"|"cs"=>{
                let name=name!(0);
                if let Some(colour)=self.colour_space(program,name) {if op=="CS" {self.state.stroke=colour;} else {self.state.fill=colour;}}
            }
            "SC"|"SCN"|"sc"|"scn"=>{
                let values=args.iter().filter_map(|arg|match arg {PdfArg::Number(value)=>Some(*value),_=>None}).take(MAXIMUM_OPERANDS).collect::<Vec<_>>();
                let pattern=args.iter().find_map(|arg|match arg {PdfArg::Name(name)=>Some(name.clone()),_=>None});
                let colour=if op.starts_with('S') {&mut self.state.stroke} else {&mut self.state.fill};
                colour.values=values;colour.pattern=pattern;
            }
            "G"|"g"|"RG"|"rg"|"K"|"k"=>{
                let (family,count)=match op {"G"|"g"=>("gray",1),"RG"|"rg"=>("rgb",3),_=>("cmyk",4)};
                let values=args.iter().filter_map(|arg|match arg {PdfArg::Number(value) if value.is_finite()=>Some(*value),_=>None}).collect::<Vec<_>>();
                if values.len()!=count {self.count(Dropped::InvalidOperator);return Ok(());}
                let colour=Colour {space:device(family),values,pattern:None};
                if op.starts_with(|c:char|c.is_ascii_uppercase()) {self.state.stroke=colour;} else {self.state.fill=colour;}
            }
            "sh"=>{let name=name!(0);self.shade(program,name)?;}
            "Do"=>{
                let name=name!(0);
                self.flush()?;
                if program.resources.forms.contains_key(name) {self.form(program,name)?;} else {self.picture(program,name)?;}
            }
            "BI"=>{let name=name!(0);self.flush()?;self.picture(program,name)?;}
            "BT"=>{self.text_matrix=IDENTITY;self.line_matrix=IDENTITY;}
            "ET"=>self.flush()?,
            "Tc"=>{let [value]=take!(1);self.state.text.char_spacing=value;}
            "Tw"=>{let [value]=take!(1);self.state.text.word_spacing=value;}
            "Tz"=>{let [value]=take!(1);self.state.text.scale=value/100.0;}
            "TL"=>{let [value]=take!(1);self.state.text.leading=value;}
            "Ts"=>{let [value]=take!(1);self.state.text.rise=value;}
            "Tr"=>{let [value]=take!(1);self.state.text.mode=value.max(0.0) as u32;}
            "Tf"=>match args {[PdfArg::Name(font),PdfArg::Number(size)]=>{self.state.text.font=font.clone();self.state.text.size=*size;}_=>self.count(Dropped::InvalidOperator)},
            "Td"=>{let [x,y]=take!(2);self.text_move(x,y);}
            "TD"=>{let [x,y]=take!(2);self.state.text.leading=-y;self.text_move(x,y);}
            "Tm"=>{let m=take!(6);self.text_matrix=m;self.line_matrix=m;}
            "T*"=>{let leading=self.state.text.leading;self.text_move(0.0,-leading);}
            "Tj"=>self.show(program,args)?,
            "TJ"=>match args {[PdfArg::List(items)]=>self.show(program,items)?,_=>self.count(Dropped::InvalidOperator)},
            "'"=>{let leading=self.state.text.leading;self.text_move(0.0,-leading);self.show(program,args)?;}
            "\""=>match args {
                [PdfArg::Number(word),PdfArg::Number(character),shown]=>{
                    self.state.text.word_spacing=*word;self.state.text.char_spacing=*character;
                    let leading=self.state.text.leading;self.text_move(0.0,-leading);
                    self.show(program,std::slice::from_ref(shown))?;
                }
                _=>self.count(Dropped::InvalidOperator),
            },
            "BMC"|"BDC"=>{
                if self.marked.len()>=MARKED_DEPTH {self.count(Dropped::InvalidOperator);return Ok(());}
                let mut scope=None;
                if op=="BDC" && name_at(args,0)==Some("OC") {
                    match name_at(args,1).and_then(|name|program.resources.properties.get(name)) {
                        Some(property) if property.membership=>self.count(Dropped::Membership),
                        Some(property)=>if let Some(group)=property.ocg.as_ref().and_then(|ocg|program.resources.ocgs.get(ocg)) {
                            scope=Some(self.scope(clipped_name(&group.name,"layer"),group.visible,1.0,"normal",false,None,None));
                        } else {self.count(Dropped::MissingResource);},
                        None=>self.count(Dropped::MissingResource),
                    }
                }
                self.marked.push(scope);
            }
            "EMC"=>if self.marked.len()>self.frames.last().map_or(0,|frame|frame.marked) {self.marked.pop();} else {self.count(Dropped::InvalidOperator);},
            "MP"|"DP"|"BX"|"EX"=>{}
            "ri"=>{let name=name!(0);self.intent(name);}
            "i"=>{let [value]=take!(1);self.flatness(value);}
            _=>self.count(Dropped::UnknownOperator),
        }
        Ok(())
    }
}

/// 🏷️ The one place an imported picture gets its asset key.
fn asset_name(root:&str,ordinal:usize,picture:&DrawingImageAsset)->String {let _=(root,ordinal);semio_s_artifact_draw_drawing_model::picture_pixels::asset_name(picture)}
fn cap_of(value:u32)->StrokeCap {match value {1=>StrokeCap::Round,2=>StrokeCap::Square,_=>StrokeCap::Butt}}
fn join_of(value:u32)->StrokeJoin {match value {1=>StrokeJoin::Round,2=>StrokeJoin::Bevel,_=>StrokeJoin::Miter}}
fn base(id:&str,name:&str,matrix:Matrix)->DrawingLayerBase {
    DrawingLayerBase {id:id.into(),name:name.into(),visible:true,locked:false,opacity:1.0,blend_mode:"normal".into(),transform:drawing_matrix_to_transform(matrix),attributes:DrawingAttributes {fill_rule:FillRule::Nonzero,fill:None,stroke:None,compositing:None}}
}

#[cfg(test)]
#[path="🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
