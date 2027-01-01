//! 📄️ Incremental SVG hierarchy construction with retained progress and cancellation; what Draw cannot represent is left out and counted.
use std::collections::{BTreeMap,BTreeSet};
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_s_artifact_draw_drawing_model::picture_pixels::AdmissionJob;
use semio_s_artifact_draw_drawing_model::typography::{DrawingTextTypography, TextAlignment};
use semio_s_artifact_draw_drawing_model::{DrawingLayerNode, DrawingLayerBase, DrawingGroupBody, DrawingPathBody, DrawingTextBody, DrawingImageBody, DrawingImageAsset, DrawingAttributes, FillStyle, StrokeStyle, PathSegment};
use semio_s_artifact_draw_drawing_model::font_family::DrawingFontFamily;
use semio_s_artifact_draw_drawing_model::text_path::{DrawingTextPath,DrawingTextPathSide};
use semio_s_artifact_draw_drawing_model::affine::{drawing_matrix_to_transform,drawing_transform_to_matrix};
use semio_s_artifact_draw_drawing_geometry::multiply;
use semio_s_artifact_draw_drawing_model::fill_rule::FillRule;
use semio_s_artifact_stdio_svg::standards::v1_1::subsets::base::schema::snapshot::{SvgNode,SvgAttr,SvgAttributeValue};
use semio_s_artifact_stdio_svg::standards::v1_1::subsets::base::io::text::snapshot::parse_svg_xml_with_max_depth;
use semio_s_artifact_stdio_svg::standards::v1_1::subsets::base::io::text::snapshot::attributes::{path_data_prefix,points_prefix,print_svg_attribute};
use semio_s_artifact_draw_drawing_model::stroke::StrokeCap;
use semio_s_artifact_draw_drawing_model::stroke::StrokeJoin;
use semio_s_artifact_draw_drawing_model::stroke::{DEFAULT_MITER_LIMIT,MAX_MITER_LIMIT};
#[path="🧾️source/🦀️.rs"]
pub mod source;
#[path="🎨️style/🦀️.rs"]
pub mod style;
#[path="📢️report/🦀️.rs"]
pub mod report;
use report::{SvgDropped,SvgDroppedKind as Dropped};
use semio_s_artifact_draw_drawing_model::compositing::{DrawingCompositing,DrawingDropShadow,DrawingMask,DrawingMaskMode,MAX_EFFECT_BLUR,MAX_SHADOW_OFFSET};
use source::{admit_svg_source,DEPTH,ELEMENTS,IMAGE_PIXELS};
use style::{svg_color,svg_declared_style,svg_fraction,svg_length,svg_number,svg_stylesheet,SvgElement,SvgRule,SvgStyle};
const INHERITED:&[&str]=&["fill","fill-rule","fill-opacity","stroke","stroke-width","stroke-opacity","stroke-linecap","stroke-linejoin","stroke-dasharray","stroke-dashoffset","stroke-miterlimit","clip-rule","visibility","font-size","font-family","font-weight","font-style","letter-spacing","word-spacing","text-anchor","color","marker","marker-start","marker-mid","marker-end","paint-order"];
const SKIPPED:&[&str]=&["title","desc","metadata","defs","linearGradient","radialGradient","stop","style","clipPath","mask","filter","pattern","marker","symbol","view","cursor","color-profile","font","font-face"];
const ANIMATIONS:&[&str]=&["animate","animateMotion","animateTransform","set"];
const SHAPES:&[&str]=&["path","rect","circle","ellipse","line","polyline","polygon"];
const IDENTITY:[f64;6]=[1.0,0.0,0.0,1.0,0.0,0.0];
type Rgba=[f64;4];
enum Child {Element(usize),Text(String)}
struct Node {name:String,attrs:Vec<SvgAttr>,children:Vec<Child>,parent:Option<usize>,previous:Option<usize>,svg_namespace:bool,xlink_href:Option<usize>}
#[derive(Clone,Copy)]
struct Place<'a> {nodes:&'a [Node],index:usize}
impl PartialEq for Place<'_> {fn eq(&self,other:&Self)->bool {self.index==other.index}}
impl Eq for Place<'_> {}
impl std::hash::Hash for Place<'_> {fn hash<H:std::hash::Hasher>(&self,state:&mut H){self.index.hash(state);}}
impl SvgElement for Place<'_> {
    fn tag(&self)->&str {self.nodes[self.index].tag()}
    fn attribute(&self,name:&str)->Option<String> {self.nodes[self.index].raw(name)}
    fn parent(&self)->Option<Self> {self.nodes[self.index].parent.map(|index|Self {index,..*self})}
    fn previous(&self)->Option<Self> {self.nodes[self.index].previous.map(|index|Self {index,..*self})}
}
impl Node {
    fn typed(&self,key:&str)->Option<&SvgAttributeValue> {self.attrs.iter().find(|item|item.name==key).map(|item|&item.value)}
    fn raw(&self,key:&str)->Option<String> {self.typed(key).map(print_svg_attribute)}
    fn tag(&self)->&str {local(&self.name)}
    fn foreign(&self)->bool {!self.svg_namespace}
    fn reference(&self)->String {self.raw("href").or_else(||self.xlink_href.and_then(|index|self.attrs.get(index)).map(|item|print_svg_attribute(&item.value))).unwrap_or_default().trim().to_owned()}
    fn elements(&self)->impl Iterator<Item=usize>+'_ {self.children.iter().filter_map(|child|match child{Child::Element(index)=>Some(*index),Child::Text(_)=>None})}
}
fn svg_namespace(name:&str,attrs:&[SvgAttr],mut parent:Option<usize>,nodes:&[Node])->bool {
    let prefix=name.split_once(':').map(|(prefix,_)|prefix);let key=prefix.map_or_else(||"xmlns".to_owned(),|prefix|format!("xmlns:{prefix}"));
    let value=|attrs:&[SvgAttr]|attrs.iter().find(|item|item.name==key).map(|item|print_svg_attribute(&item.value));
    let mut binding=value(attrs);if binding.is_none(){if let Some(index)=parent{if nodes[index].name.split_once(':').map(|(prefix,_)|prefix)==prefix{return nodes[index].svg_namespace;}}}while binding.is_none(){let Some(index)=parent else{break;};binding=value(&nodes[index].attrs);parent=nodes[index].parent;}
    match binding {Some(uri)=>uri=="http://www.w3.org/2000/svg",None=>prefix.is_none()&&nodes.first().is_none_or(|root|!root.name.contains(':'))}
}
fn xlink_href(attrs:&[SvgAttr],parent:Option<usize>,nodes:&[Node])->Option<usize> {
    attrs.iter().enumerate().find_map(|(index,item)|{let (prefix,local)=item.name.split_once(':')?;if local!="href"{return None;}let key=format!("xmlns:{prefix}");let binding=|attrs:&[SvgAttr]|attrs.iter().find(|item|item.name==key).map(|item|print_svg_attribute(&item.value));let mut value=binding(attrs);let mut ancestor=parent;while value.is_none(){let Some(at)=ancestor else{break;};value=binding(&nodes[at].attrs);ancestor=nodes[at].parent;}value.as_deref().filter(|uri|*uri=="http://www.w3.org/1999/xlink").map(|_|index)})
}
struct Definitions {nodes:Vec<Node>,ids:BTreeMap<String,usize>,rules:Vec<SvgRule>}
impl Definitions {
    fn declared(&self,index:usize)->SvgStyle {svg_declared_style(Place {nodes:&self.nodes,index},&self.rules)}
    fn target(&self,id:&str)->Option<usize> {self.ids.get(id).copied().filter(|index|!self.nodes[*index].foreign())}
}
fn local(name:&str)->&str {name.rsplit(':').next().unwrap_or(name)}
fn count(dropped:&mut SvgDropped,kind:Dropped) {*dropped.entry(kind).or_insert(0)+=1;}
/// 🫥️ The style without its paint-server references, which `painted` resolves once the geometry is known.
fn tile_state(style:&SvgStyle,parent:(bool,bool))->(bool,bool) {let visibility=style.get("visibility").map(|value|value.to_ascii_lowercase());let display=style.get("display").map(|value|value.to_ascii_lowercase());(match visibility.as_deref(){Some("hidden"|"collapse")=>false,Some("visible"|"initial")=>true,_=>parent.0},match display.as_deref(){Some("none")=>false,Some("inherit")=>parent.1,_=>true})}
fn tile_parent_state(definitions:&Definitions,index:usize)->(bool,bool) {let mut ancestors=Vec::new();let mut node=definitions.nodes[index].parent;while let Some(index)=node{ancestors.push(index);node=definitions.nodes[index].parent;}ancestors.into_iter().rev().fold((true,true),|state,index|tile_state(&definitions.declared(index),state))}
fn unreferenced(style:&SvgStyle)->SvgStyle {
    let mut plain=style.clone();
    for key in ["fill","stroke"] {if plain.get(key).is_some_and(|value|url_body(value).is_some()){plain.insert(key.into(),"none".into());}}
    plain
}
fn drawable(definitions:&Definitions,index:usize)->Vec<usize> {
    definitions.nodes[index].elements().filter(|child|{let child=&definitions.nodes[*child];!child.foreign()&&!["title","desc","metadata"].contains(&child.tag())&&!ANIMATIONS.contains(&child.tag())}).collect()
}
/// ↗️ A transform list as its matrix; one `matrix()` is taken word for word, so a written pattern placement returns unchanged.
fn placement(source:&str)->Option<[f64;6]> {
    let single=source.trim().strip_prefix("matrix").and_then(|rest|rest.trim_start().strip_prefix('(')).and_then(|rest|rest.strip_suffix(')'));
    if let Some(values)=single.and_then(|inside|words(inside).map(svg_number).collect::<Option<Vec<_>>>()).and_then(|values|<[f64;6]>::try_from(values).ok()).filter(|values|values.iter().all(|value|value.is_finite())){return Some(values);}
    super::transform::parse_editable_svg_transform(source).ok().map(|operations|drawing_transform_to_matrix(&operations))
}
fn bounding_box(segments:&[PathSegment])->[f64;4] {
    let (mut current,mut start,mut min,mut max)=([0.0;2],[0.0;2],[f64::INFINITY;2],[f64::NEG_INFINITY;2]);
    for segment in segments {
        if let PathSegment::Move {to}=segment {current=*to;start=*to;continue;}
        let bounds=semio_s_artifact_draw_drawing_geometry::segment_bounds(segment,current,start,IDENTITY);
        for axis in 0..2{min[axis]=min[axis].min(bounds[axis]);max[axis]=max[axis].max(bounds[axis]+bounds[axis+2]);}
        current=match segment{PathSegment::Move {to}|PathSegment::Line {to}|PathSegment::Quad {to,..}|PathSegment::Cubic {to,..}|PathSegment::Arc {to,..}=>*to,PathSegment::Close=>start};
    }
    [min[0],min[1],max[0]-min[0],max[1]-min[1]]
}
const CONIC_SOURCE_BYTES:usize=8192;
const CONIC_STOPS:usize=64;
/// 🥧️ The exact conic gradient the export states on its wedge pattern as `cx cy angle;offset r g b a;…`; anything outside that form is refused.
fn conic_fill(source:&str,alpha:f64)->Option<FillStyle> {
    if source.len()>CONIC_SOURCE_BYTES{return None;}
    let mut rows=source.split(';').map(|part|part.split_ascii_whitespace().map(svg_number).collect::<Option<Vec<_>>>());
    let head=rows.next()??;
    let &[cx,cy,angle]=head.as_slice() else{return None;};
    if ![cx,cy,angle].iter().all(|value|value.is_finite()){return None;}
    let (mut stops,mut last)=(Vec::new(),0.0);
    for row in rows {
        let row=row?;
        let &[offset,red,green,blue,opacity]=row.as_slice() else{return None;};
        if stops.len()==CONIC_STOPS||offset<last||![offset,red,green,blue,opacity].iter().all(|value|(0.0..=1.0).contains(value)){return None;}
        last=offset;stops.push(semio_s_artifact_draw_drawing_model::GradientStop {offset,color:[red,green,blue,opacity*alpha]});
    }
    (!stops.is_empty()).then(||FillStyle::ConicGradient {cx,cy,angle,stops:stops.into_iter().collect()})
}
fn words(value:&str)->impl Iterator<Item=&str> {value.split(|ch:char|ch==','||ch.is_ascii_whitespace()).filter(|value|!value.is_empty())}
fn number(style:&SvgStyle,key:&str,fallback:f64)->f64 {style.get(key).and_then(|value|value.parse().ok()).unwrap_or(fallback)}
/// 🪢️ The computed style: inherited properties, the element's own declarations, and every value brought to a form Draw can hold.
fn computed(definitions:&Definitions,index:usize,parent:&SvgStyle,viewport:[f64;2],dropped:&mut SvgDropped)->SvgStyle {
    let mut style:SvgStyle=parent.iter().filter(|(key,_)|INHERITED.contains(&key.as_str())).map(|(key,value)|(key.clone(),value.clone())).collect();
    for (key,value) in definitions.declared(index) {
        let keyword=value.to_ascii_lowercase();if key=="white-space"&&(keyword=="initial"||keyword=="inherit"||keyword=="unset"){style.insert(key,if keyword=="initial"{"normal"}else{"inherit"}.into());}else if key=="overflow"&&(keyword=="initial"||keyword=="unset"){style.insert(key,"visible".into());}else if keyword=="initial"||keyword=="unset"&&!INHERITED.contains(&key.as_str()){style.remove(&key);}else if keyword=="inherit"||keyword=="unset"{if let Some(value)=parent.get(&key){style.insert(key,value.clone());}else{style.remove(&key);}}else{style.insert(key,value);}
    }
    style.entry("overflow".into()).or_insert_with(||if matches!(definitions.nodes[index].tag(),"svg"|"symbol"){"hidden".into()}else{"visible".into()});
    let diagonal=viewport[0].hypot(viewport[1])/std::f64::consts::SQRT_2;
    let size=number(parent,"font-size",16.0);
    let mut refuse=|style:&mut SvgStyle,key:&str|{style.remove(key);if INHERITED.contains(&key){if let Some(value)=parent.get(key){style.insert(key.into(),value.clone());}}count(dropped,Dropped::Style);};
    if let Some(source)=style.get("font-size").filter(|value|Some(*value)!=parent.get("font-size")).cloned() {
        match svg_length(&source,size,size).filter(|value|*value>=0.0){Some(value)=>{style.insert("font-size".into(),value.to_string());},None=>refuse(&mut style,"font-size")}
    }
    if style.get("letter-spacing").is_some_and(|value|value=="normal"){style.insert("letter-spacing".into(),"0".into());}
    for (key,minimum,maximum) in [("letter-spacing",f64::NEG_INFINITY,f64::INFINITY),("stroke-width",0.0,f64::INFINITY),("stroke-dashoffset",f64::NEG_INFINITY,f64::INFINITY),("stroke-miterlimit",1.0,MAX_MITER_LIMIT)] {
        let Some(source)=style.get(key) else{continue;};
        match svg_length(source,diagonal,number(&style,"font-size",16.0)).filter(|value|(minimum..=maximum).contains(value)){Some(value)=>{style.insert(key.into(),value.to_string());},None=>refuse(&mut style,key)}
    }
    if let Some(source)=style.get("stroke-dasharray").filter(|value|*value!="none") {
        let font=number(&style,"font-size",16.0);
        match words(source).map(|value|svg_length(value,diagonal,font).filter(|value|*value>=0.0)).collect::<Option<Vec<_>>>() {
            Some(dashes)=>{let value=if dashes.iter().any(|value|*value>0.0){dashes.iter().map(f64::to_string).collect::<Vec<_>>().join(" ")}else{"none".into()};style.insert("stroke-dasharray".into(),value);},
            None=>refuse(&mut style,"stroke-dasharray")
        }
    }
    for key in ["opacity","fill-opacity","stroke-opacity"] {
        let Some(source)=style.get(key) else{continue;};
        match svg_fraction(source){Some(value)=>{style.insert(key.into(),value.to_string());},None=>refuse(&mut style,key)}
    }
    for (key,valid) in [("stroke-linecap",&["butt","round","square"][..]),("stroke-linejoin",&["miter","round","bevel"][..]),("fill-rule",&["nonzero","evenodd"][..])] {
        if style.get(key).is_some_and(|value|!valid.contains(&value.as_str())){refuse(&mut style,key);}
    }
    if style.get("color").is_some_and(|value|svg_color(value,1.0).is_none()){refuse(&mut style,"color");}
    style
}
fn blend_mode(value:&str)->Option<&str> {
    Some(match value {
        "color-dodge"=>"colorDodge","color-burn"=>"colorBurn","hard-light"=>"hardLight","soft-light"=>"softLight",
        "normal"|"multiply"|"screen"|"overlay"|"darken"|"lighten"|"difference"|"exclusion"|"hue"|"saturation"|"color"|"luminosity"=>value,
        _=>return None,
    })
}
fn current_color<'a>(value:&'a str,style:&'a SvgStyle)->&'a str {if value.eq_ignore_ascii_case("currentcolor"){style.get("color").map_or("black",String::as_str)}else{value}}
enum Paint {None,Color(Rgba),Server {id:String,fallback:Option<Rgba>}}
/// 🖌️ A paint value: nothing, a colour, or a local paint server with its optional fallback colour.
fn paint(source:&str,style:&SvgStyle,alpha:f64,dropped:&mut SvgDropped)->Paint {
    if source=="none"{return Paint::None;}
    let mut plain=|value:&str,dropped:&mut SvgDropped|{if value.is_empty()||value=="none"{return None;}let color=svg_color(current_color(value,style),alpha);if color.is_none(){count(dropped,Dropped::Style);}color};
    if let Some((target,tail))=url_body(source).and_then(|value|value.split_once(')')) {
        let target=target.trim().trim_matches(['"','\'']);
        return match target.strip_prefix('#') {
            Some(id)=>Paint::Server {id:id.into(),fallback:plain(tail.trim(),dropped)},
            None=>{count(dropped,Dropped::ExternalReference);plain(tail.trim(),dropped).map_or(Paint::None,Paint::Color)}
        };
    }
    Paint::Color(plain(source,dropped).unwrap_or([0.0,0.0,0.0,alpha]))
}
/// 🛑️ The first stop colour of a gradient chain: what stands in where a paint server cannot be kept.
fn stop_color(definitions:&Definitions,id:&str,alpha:f64)->Option<Rgba> {
    let mut seen=std::collections::BTreeSet::new();let mut current=definitions.target(id);
    while let Some(index)=current.filter(|index|seen.insert(*index)) {
        let node=&definitions.nodes[index];
        if let Some(stop)=node.elements().find(|child|definitions.nodes[*child].tag()=="stop") {
            let style=stop_style(definitions,stop,&mut None,&mut BTreeMap::new());
            return svg_color(current_color(style.get("stop-color").map_or("black",String::as_str),&style),alpha*style.get("stop-opacity").and_then(|value|svg_fraction(value)).unwrap_or(1.0));
        }
        current=node.reference().strip_prefix('#').and_then(|id|definitions.target(id));
    }
    None
}
fn stroke_style(style:&SvgStyle,color:Rgba)->Result<StrokeStyle,String> {
    let value=|key:&str|style.get(key).map(String::as_str);
    let dash=match value("stroke-dasharray"){None|Some("none")=>None,Some(source)=>Some(words(source).map(|value|svg_number(value).ok_or("drawing.import.invalid-svg-dash")).collect::<Result<semio_framework_value_persistent::list::PagedList<f64,{usize::MAX}>,_>>()?)};
    let miter_limit=number(style,"stroke-miterlimit",DEFAULT_MITER_LIMIT);let dash_offset=number(style,"stroke-dashoffset",0.0);
    Ok(StrokeStyle {color,width:number(style,"stroke-width",1.0),miter_limit:(miter_limit!=DEFAULT_MITER_LIMIT).then_some(miter_limit),dash_offset:(dash_offset!=0.0).then_some(dash_offset),align:None,start_arrow:None,end_arrow:None,paint:None,cap:StrokeCap::parse(value("stroke-linecap").unwrap_or("butt")).map_err(str::to_owned)?,join:StrokeJoin::parse(value("stroke-linejoin").unwrap_or("miter")).map_err(str::to_owned)?,dash})
}
fn attributes(style:&SvgStyle,dropped:&mut SvgDropped)->Result<DrawingAttributes,String> {
    let value=|key:&str|style.get(key).map(String::as_str);
    let fill_rule=FillRule::parse(value("fill-rule").unwrap_or("nonzero")).map_err(str::to_owned)?;
    let fill=match paint(value("fill").unwrap_or("black"),style,number(style,"fill-opacity",1.0),dropped) {Paint::Color(color)=>Some(FillStyle::Solid {color}),_=>None};
    let alpha=number(style,"stroke-opacity",1.0);
    let line=match value("stroke").map(|source|paint(source,style,alpha,dropped)) {Some(Paint::Color(color))=>Some(color),_=>None};
    let stroke=line.map(|color|stroke_style(style,color)).transpose()?;
    Ok(DrawingAttributes {fill_rule,fill,stroke,compositing:None})
}
fn url_body(value:&str)->Option<&str> {value.get(..4).filter(|prefix|prefix.eq_ignore_ascii_case("url("))?;value.get(4..)}
fn local_reference(value:&str)->Option<&str> {value.strip_prefix("url(")?.split_once(')')?.0.trim().trim_matches(['"','\'']).strip_prefix('#')}
/// ✂️ The clip path and mask an element names, outermost first; what Draw cannot mask with is counted.
fn masks(definitions:&Definitions,style:&SvgStyle,uses:&[usize],top:bool,dropped:&mut SvgDropped)->Vec<(usize,DrawingMaskMode)> {
    let mut found=Vec::new();
    for (key,tag,units,kind) in [("clip-path","clipPath","clipPathUnits",Dropped::ClipPath),("mask","mask","maskContentUnits",Dropped::Mask)] {
        let Some(value)=style.get(key).filter(|value|*value!="none") else{continue;};
        let target=local_reference(value).and_then(|id|definitions.target(id)).filter(|index|{
            let node=&definitions.nodes[*index];
            !top&&node.tag()==tag&&!uses.contains(index)&&node.raw(units).is_none_or(|value|value!="objectBoundingBox")&&!(tag=="clipPath"&&definitions.declared(*index).contains_key("clip-path"))
        });
        let Some(index)=target else{count(dropped,kind);continue;};
        let mode=if tag=="clipPath"{DrawingMaskMode::Clip}else if definitions.declared(index).get("mask-type").is_some_and(|value|value=="alpha"){DrawingMaskMode::Alpha}else{DrawingMaskMode::Luminance};
        found.push((index,mode));
    }
    found
}
/// ✨️ The blur and drop shadow a filter states; a filter doing anything else is counted, never guessed.
fn effects(definitions:&Definitions,value:&str,dropped:&mut SvgDropped)->(Option<f64>,Option<DrawingDropShadow>) {
    let chain=local_reference(value).and_then(|id|definitions.target(id)).filter(|index|definitions.nodes[*index].tag()=="filter").and_then(|index|filter_chain(definitions,index));
    let Some((blur,shadow))=chain else{count(dropped,Dropped::Filter);return (None,None);};
    let bounded=blur.map(|blur|blur.min(MAX_EFFECT_BLUR));
    let kept=shadow.map(|shadow|DrawingDropShadow {dx:shadow.dx.clamp(-MAX_SHADOW_OFFSET,MAX_SHADOW_OFFSET),dy:shadow.dy.clamp(-MAX_SHADOW_OFFSET,MAX_SHADOW_OFFSET),blur:shadow.blur.min(MAX_EFFECT_BLUR),color:shadow.color});
    if bounded!=blur||kept!=shadow{count(dropped,Dropped::Filter);}
    (bounded,kept)
}
/// ⛓️ A blur, a drop shadow, or the offset, blur and merge chain that design tools write for one.
fn filter_chain(definitions:&Definitions,index:usize)->Option<(Option<f64>,Option<DrawingDropShadow>)> {
    let filter=&definitions.nodes[index];
    if filter.raw("primitiveUnits").is_some_and(|value|value=="objectBoundingBox"){return None;}
    let (mut blurs,mut drops,mut offsets,mut matrices,mut floods)=(Vec::new(),Vec::new(),Vec::new(),Vec::new(),Vec::new());
    let (mut merged,mut alpha)=(false,false);
    for child in filter.elements() {
        let primitive=&definitions.nodes[child];
        if primitive.foreign()||["title","desc"].contains(&primitive.tag()){continue;}
        alpha|=primitive.raw("in").is_some_and(|value|value=="SourceAlpha");
        match primitive.tag() {
            "feGaussianBlur"=>blurs.push(child),"feDropShadow"=>drops.push(child),"feOffset"=>offsets.push(child),"feColorMatrix"=>matrices.push(child),"feFlood"=>floods.push(child),
            "feMerge"|"feBlend"=>merged=true,
            "feComposite"=>if primitive.raw("operator").is_some_and(|value|value=="arithmetic"){return None;},
            _=>return None
        }
    }
    if blurs.len()>if offsets.is_empty(){1}else{2}||drops.len()+offsets.len()>1{return None;}
    let number=|index:usize,key:&str,fallback:f64|definitions.nodes[index].raw(key).map_or(Some(fallback),|value|svg_number(value.trim())).filter(|value|value.is_finite());
    let deviation=|index:usize,fallback:f64|->Option<f64>{
        let Some(source)=definitions.nodes[index].raw("stdDeviation") else{return Some(fallback);};
        let values=words(&source).map(svg_number).collect::<Option<Vec<_>>>()?;
        match values[..]{[value]=>Some(value),[x,y] if x==y=>Some(x),_=>None}.filter(|value|value.is_finite()&&*value>=0.0)
    };
    let flood=|index:usize|{
        let style=definitions.declared(index);
        svg_color(current_color(style.get("flood-color").map_or("black",String::as_str),&style),style.get("flood-opacity").and_then(|value|svg_fraction(value)).unwrap_or(1.0))
    };
    let tint=floods.iter().filter_map(|index|flood(*index)).filter(|color|color[3]>0.0).last();
    let Some(&offset)=offsets.first() else{
        if !matrices.is_empty()||tint.is_some()&&drops.is_empty(){return None;}
        let blur=match blurs.first(){Some(&index)=>{if definitions.nodes[index].raw("in").is_some_and(|value|value=="SourceAlpha"){return None;}Some(deviation(index,0.0)?)},None=>None};
        let shadow=match drops.first(){Some(&index)=>Some(DrawingDropShadow {dx:number(index,"dx",2.0)?,dy:number(index,"dy",2.0)?,blur:deviation(index,2.0)?,color:flood(index)?}),None=>None};
        return (blur.is_some()||shadow.is_some()).then_some((blur,shadow));
    };
    if !merged{return None;}
    let mut color=None;
    for &matrix in &matrices {
        let values=words(&definitions.nodes[matrix].raw("values")?).map(svg_number).collect::<Option<Vec<_>>>()?;
        if values.len()!=20{return None;}
        if values[18]>1.0{continue;}
        let constant=[0,1,2,3,5,6,7,8,10,11,12,13,15,16,17,19].iter().all(|at|values[*at]==0.0);
        let next=[values[4],values[9],values[14],values[18]];
        if !constant||!next.iter().all(|value|(0.0..=1.0).contains(value)){return None;}
        color=Some(next);
    }
    let color=color.or(tint).or_else(||alpha.then_some([0.0,0.0,0.0,1.0]))?;
    let mut object=None;
    if let [own,_]=blurs[..]{
        let result=definitions.nodes[own].raw("result")?;
        let reads=|index:usize|definitions.nodes[index].raw("in").as_ref()==Some(&result);
        let merges=filter.elements().any(|child|definitions.nodes[child].tag()=="feMerge"&&definitions.nodes[child].elements().any(reads));
        if definitions.nodes[own].raw("in").is_some_and(|value|value!="SourceGraphic")||!matrices.iter().any(|index|reads(*index))||!merges{return None;}
        object=Some(deviation(own,0.0)?);
    }
    let blur=match blurs.last(){Some(&index)=>deviation(index,0.0)?,None=>0.0};
    Some((object,Some(DrawingDropShadow {dx:number(offset,"dx",0.0)?,dy:number(offset,"dy",0.0)?,blur,color})))
}
/// 📐️ One length of an element against its viewport; axis 2 is the diagonal.
fn extent(node:&Node,style:&SvgStyle,viewport:[f64;2],key:&str,axis:usize,fallback:f64)->Result<f64,String> {
    let Some(source)=node.raw(key).filter(|value|!matches!(value.trim(),""|"auto")) else{return Ok(fallback);};
    let reference=if axis==2{viewport[0].hypot(viewport[1])/std::f64::consts::SQRT_2}else{viewport[axis]};
    svg_length(&source,reference,number(style,"font-size",16.0)).ok_or_else(||"drawing.import.invalid-svg-length".into())
}
fn nonnegative(value:f64)->Result<f64,String> {if value.is_finite()&&value>=0.0 {Ok(value)}else{Err("drawing.import.invalid-svg-dimension".into())}}
fn geometry(node:&Node,style:&SvgStyle,viewport:[f64;2])->Result<Vec<PathSegment>,String> {
    let tag=node.tag();let n=|key:&str,axis:usize|extent(node,style,viewport,key,axis,0.0);
    let m=|x,y|PathSegment::Move {to:[x,y]};let l=|x,y|PathSegment::Line {to:[x,y]};
    match tag {
        "path"=>match node.typed("d"){None=>Ok(Vec::new()),Some(SvgAttributeValue::PathData(commands))=>super::path::editable_svg_path_commands(commands),Some(SvgAttributeValue::Text(source))=>super::path::editable_svg_path_commands(&path_data_prefix(source)),_=>Err("SVG path requires decoded commands".into())},
        "line"=>Ok(vec![m(n("x1",0)?,n("y1",1)?),l(n("x2",0)?,n("y2",1)?)]),
        "rect"=>{
            let (x,y,w,h)=(n("x",0)?,n("y",1)?,nonnegative(n("width",0)?)?,nonnegative(n("height",1)?)?);
            if w==0.0||h==0.0{return Ok(Vec::new());}
            let auto=|key:&str|node.raw(key).is_none_or(|value|value.trim()=="auto");
            let rx=nonnegative(if auto("rx"){n("ry",1)?}else{n("rx",0)?})?.min(w/2.0);let ry=nonnegative(if auto("ry"){n("rx",0)?}else{n("ry",1)?})?.min(h/2.0);
            if rx==0.0||ry==0.0{return Ok(vec![m(x,y),l(x+w,y),l(x+w,y+h),l(x,y+h),PathSegment::Close]);}
            let a=|x,y|PathSegment::Arc {rx,ry,rotation:0.0,large_arc:false,sweep:true,to:[x,y]};
            Ok(vec![m(x+rx,y),l(x+w-rx,y),a(x+w,y+ry),l(x+w,y+h-ry),a(x+w-rx,y+h),l(x+rx,y+h),a(x,y+h-ry),l(x,y+ry),a(x+rx,y),PathSegment::Close])
        },
        "circle"|"ellipse"=>{
            let (x,y)=(n("cx",0)?,n("cy",1)?);
            let (rx,ry)=if tag=="circle"{let r=nonnegative(n("r",2)?)?;(r,r)}else{(nonnegative(n("rx",0)?)?,nonnegative(n("ry",1)?)?)};
            if rx==0.0||ry==0.0{return Ok(Vec::new());}
            let a=|x|PathSegment::Arc {rx,ry,rotation:0.0,large_arc:false,sweep:true,to:[x,y]};Ok(vec![m(x+rx,y),a(x-rx),a(x+rx),PathSegment::Close])
        },
        _=>{
            let points=match node.typed("points"){None=>Vec::new(),Some(SvgAttributeValue::Points(points))=>points.iter().map(|point|(point.x,point.y)).collect(),Some(SvgAttributeValue::Text(source))=>points_prefix(source),_=>return Err("SVG polygon requires decoded points".into())};
            if points.iter().any(|(x,y)|!x.is_finite()||!y.is_finite()){return Err("drawing.import.nonfinite-svg-points".into());}
            let mut segments=points.into_iter().enumerate().map(|(index,(x,y))|if index==0{m(x,y)}else{l(x,y)}).collect::<Vec<_>>();
            if tag=="polygon"&&!segments.is_empty(){segments.push(PathSegment::Close);}Ok(segments)
        }
    }
}
fn view_box(node:&Node)->Result<Option<[f64;4]>,String> {
    match node.typed("viewBox") {
        None=>Ok(None),
        Some(SvgAttributeValue::ViewBox(value))=>{let value=[value.min_x,value.min_y,value.width,value.height];if value.iter().all(|value|value.is_finite())&&value[2]>0.0&&value[3]>0.0{Ok(Some(value))}else{Err("drawing.import.svg-viewbox-needs-positive-width-and-height".into())}},
        _=>Err("SVG viewport requires decoded view box".into())
    }
}
/// 🖼️ `preserveAspectRatio` as the matrix that places `bounds` into a `width` by `height` viewport.
fn fit(source:Option<String>,bounds:[f64;4],width:f64,height:f64)->Result<[f64;6],String> {
    let (mut sx,mut sy,mut dx,mut dy)=(width/bounds[2],height/bounds[3],0.0,0.0);
    let source=source.unwrap_or_else(||"xMidYMid meet".into());let source=source.trim();
    let parts=source.strip_prefix("defer ").unwrap_or(source).split_ascii_whitespace().collect::<Vec<_>>();
    let align=parts.first().copied().unwrap_or("xMidYMid");let mode=parts.get(1).copied().unwrap_or("meet");
    if parts.len()>2||!["meet","slice"].contains(&mode){return Err("drawing.import.invalid-svg-aspect-ratio".into());}
    if align!="none" {
        let valid=["xMinYMin","xMidYMin","xMaxYMin","xMinYMid","xMidYMid","xMaxYMid","xMinYMax","xMidYMax","xMaxYMax"];
        if !valid.contains(&align){return Err("drawing.import.invalid-svg-aspect-ratio".into());}
        sx=if mode=="slice"{sx.max(sy)}else{sx.min(sy)};sy=sx;
        let part=|value|match value{"Min"=>0.0,"Mid"=>0.5,_=>1.0};dx=(width-bounds[2]*sx)*part(&align[1..4]);dy=(height-bounds[3]*sy)*part(&align[5..]);
    }
    Ok([sx,0.0,0.0,sy,dx-bounds[0]*sx,dy-bounds[1]*sy])
}
struct CropView {key:String,crop:Option<semio_s_artifact_draw_drawing_model::image_crop::DrawingImageCrop>,size:[f64;2]}
struct Viewport {width:f64,height:f64,inner:[f64;2],matrix:[f64;6]}
fn viewport(root:&Node)->Result<Viewport,String> {
    let bounds=view_box(root)?;
    let side=|key:&str,fallback:f64|nonnegative(match root.raw(key).filter(|value|!value.trim().is_empty()){None=>fallback,Some(source)=>svg_length(&source,fallback,16.0).ok_or("drawing.import.invalid-svg-length")?});
    let width=side("width",bounds.map_or(300.0,|value|value[2]))?;let height=side("height",bounds.map_or(150.0,|value|value[3]))?;
    Ok(Viewport {width,height,inner:bounds.map_or([width,height],|value|[value[2],value[3]]),matrix:match bounds{Some(bounds)=>fit(root.raw("preserveAspectRatio"),bounds,width,height)?,None=>IDENTITY}})
}
/// 🎨️ Resolves a definition ancestor color only when a stop needs currentColor.
fn inherited_stop_color(definitions:&Definitions,mut current:Option<usize>)->String {
    while let Some(at)=current {
        let style=definitions.declared(at);
        if let Some(value)=style.get("color").filter(|value|*value!="inherit"&&*value!="unset"&&!value.eq_ignore_ascii_case("currentcolor")) {return if value=="initial"{"black".into()}else{value.clone()};}
        current=definitions.nodes[at].parent;
    }
    "black".into()
}
fn inherited_stop_paint(definitions:&Definitions,mut current:Option<usize>,key:&str)->String {
    let fallback=if key=="stop-color"{"black"}else{"1"};while let Some(at)=current{let style=definitions.declared(at);match style.get(key){Some(value) if value.eq_ignore_ascii_case("inherit")=>current=definitions.nodes[at].parent,Some(value) if !value.eq_ignore_ascii_case("initial")&&!value.eq_ignore_ascii_case("unset")=>return if key=="stop-color"&&value.eq_ignore_ascii_case("currentcolor"){inherited_stop_color(definitions,Some(at))}else{value.clone()},_=>return fallback.into()}}fallback.into()
}
fn stop_style(definitions:&Definitions,index:usize,parent_color:&mut Option<String>,parent_paint:&mut BTreeMap<String,String>)->SvgStyle {
    let mut result=definitions.declared(index);
    for key in ["stop-color","stop-opacity"]{if result.get(key).is_some_and(|value|value.eq_ignore_ascii_case("inherit")){let value=parent_paint.entry(key.into()).or_insert_with(||inherited_stop_paint(definitions,definitions.nodes[index].parent,key)).clone();result.insert(key.into(),value);}else if result.get(key).is_some_and(|value|value.eq_ignore_ascii_case("initial")||value.eq_ignore_ascii_case("unset")){result.remove(key);}}
    if !result.get("stop-color").is_some_and(|value|value.eq_ignore_ascii_case("currentcolor")){return result;}
    let color=match result.get("color"){Some(value) if value=="initial"=>"black".into(),Some(value) if value!="inherit"&&value!="unset"&&!value.eq_ignore_ascii_case("currentcolor")=>value.clone(),_=>parent_color.get_or_insert_with(||inherited_stop_color(definitions,definitions.nodes[index].parent)).clone()};
    result.insert("color".into(),color);result
}
/// 🌈️ A referenced paint server as a Draw fill; `Err` asks for the fallback colour, `Ok(None)` paints nothing.
fn gradient_fill(definitions:&Definitions,id:&str,segments:Option<&[PathSegment]>,viewport:[f64;2],alpha:f64,dropped:&mut SvgDropped)->Result<Option<FillStyle>,()> {
    let Some(mut index)=definitions.target(id) else{count(dropped,Dropped::Reference);return Err(());};
    let tag=definitions.nodes[index].tag();
    if tag!="linearGradient"&&tag!="radialGradient"{count(dropped,Dropped::Reference);return Err(());}
    let radial=tag=="radialGradient";
    let (mut values,mut sources,mut seen,mut interpolated)=(BTreeMap::<String,String>::new(),Vec::new(),std::collections::BTreeSet::new(),true);
    loop {
        if !seen.insert(index){count(dropped,Dropped::Reference);return Err(());}
        let node=&definitions.nodes[index];
        if definitions.declared(index).get("color-interpolation").is_some_and(|value|!["sRGB","auto"].contains(&value.as_str())){interpolated=false;}
        for item in &node.attrs {values.entry(item.name.clone()).or_insert_with(||print_svg_attribute(&item.value));}
        if sources.is_empty(){sources=node.elements().filter(|child|definitions.nodes[*child].tag()=="stop").collect();}
        let href=node.reference();if href.is_empty(){break;}
        match href.strip_prefix('#').and_then(|id|definitions.target(id)) {Some(next)=>index=next,None=>{count(dropped,if href.starts_with('#'){Dropped::Reference}else{Dropped::ExternalReference});break;}}
    }
    let mut stops=Vec::<(f64,Rgba)>::new();let mut last:f64=0.0;let mut parent_color=None;let mut parent_paint=BTreeMap::new();
    for stop in sources {
        let style=stop_style(definitions,stop,&mut parent_color,&mut parent_paint);
        last=last.max(definitions.nodes[stop].raw("offset").and_then(|value|svg_fraction(&value)).unwrap_or(0.0));
        let opacity=alpha*style.get("stop-opacity").and_then(|value|svg_fraction(value)).unwrap_or(1.0);
        let color=svg_color(current_color(style.get("stop-color").map_or("black",String::as_str),&style),opacity);
        if color.is_none(){count(dropped,Dropped::Style);}
        stops.push((last,color.unwrap_or([0.0,0.0,0.0,opacity])));
    }
    let Some(&(_,first))=stops.first() else{return Ok(None);};
    let solid=Ok(Some(FillStyle::Solid {color:first}));
    if stops.len()==1{return solid;}
    if !interpolated||values.get("spreadMethod").is_some_and(|value|value!="pad"){count(dropped,Dropped::Gradient);}
    let unit=values.get("gradientUnits").map_or("objectBoundingBox",String::as_str);
    if !["objectBoundingBox","userSpaceOnUse"].contains(&unit){count(dropped,Dropped::Gradient);return solid;}
    let bounds=if unit=="objectBoundingBox"{let Some(segments)=segments else{count(dropped,Dropped::Gradient);return solid;};Some(bounding_box(segments))}else{None};
    let Ok(operations)=super::transform::parse_editable_svg_transform(values.get("gradientTransform").map_or("",String::as_str)) else{count(dropped,Dropped::Gradient);return solid;};
    let mut matrix=drawing_transform_to_matrix(&operations);
    if let Some([x,y,w,h])=bounds{if !(w>0.0&&h>0.0){return Ok(None);}matrix=multiply([w,0.0,0.0,h,x,y],matrix);}
    if radial{
        let bounding=unit=="objectBoundingBox";
        let measure=|key:&str,fallback:&str,reference:f64|{
            let source=values.get(key).map_or(fallback,String::as_str).trim();
            let parsed=if source.ends_with('%'){svg_length(source,if bounding{1.0}else{reference},16.0)}else if bounding{svg_number(source)}else{svg_length(source,reference,16.0)};
            parsed.unwrap_or(f64::NAN)
        };
        let (cx,cy,r)=(measure("cx","50%",viewport[0]),measure("cy","50%",viewport[1]),measure("r","50%",viewport[0].hypot(viewport[1])/std::f64::consts::SQRT_2));
        let fx=if values.contains_key("fx"){measure("fx","50%",viewport[0])}else{cx};let fy=if values.contains_key("fy"){measure("fy","50%",viewport[1])}else{cy};let fr=measure("fr","0%",viewport[0].hypot(viewport[1])/std::f64::consts::SQRT_2);
        if r==0.0{return Ok(Some(FillStyle::Solid {color:stops[stops.len()-1].1}));}
        let [a,b,c,d,e,f]=matrix;let scale=a*a+b*b;let round=(a*c+b*d).abs()<=1e-9*scale&&(scale-c*c-d*d).abs()<=1e-9*scale;
        let (x,y,radius)=(a*cx+c*cy+e,b*cx+d*cy+f,r*scale.sqrt());
        if !round||fx!=cx||fy!=cy||!(radius>0.0)||!fr.is_finite()||fr<0.0||fr>=r||![x,y,radius].iter().all(|value|value.is_finite()){count(dropped,Dropped::RadialGradient);return solid;}
        let inner=fr/r;return Ok(Some(FillStyle::RadialGradient {cx:x,cy:y,r:radius,stops:stops.into_iter().map(|(offset,color)|semio_s_artifact_draw_drawing_model::GradientStop {offset:inner+offset*(1.0-inner),color}).collect()}));
    }
    let coordinate=|key:&str,fallback:&str,axis:usize|{
        let source=values.get(key).map_or(fallback,String::as_str).trim();
        let bounding=unit=="objectBoundingBox";
        let parsed=if source.ends_with('%'){svg_length(source,if bounding{1.0}else{viewport[axis]},16.0)}else if bounding{svg_number(source)}else{svg_length(source,viewport[axis],16.0)};
        parsed.unwrap_or(f64::NAN)
    };
    let (x,y)=(coordinate("x1","0%",0),coordinate("y1","0%",1));let (vx,vy)=(coordinate("x2","100%",0)-x,coordinate("y2","0%",1)-y);
    if vx==0.0&&vy==0.0{return Ok(Some(FillStyle::Solid {color:stops[stops.len()-1].1}));}
    let [a,b,c,d,e,f]=matrix;let det=a*d-b*c;let len=vx*vx+vy*vy;
    let (nx,ny)=((d*vx-b*vy)/det/len,(-c*vx+a*vy)/det/len);let norm=nx*nx+ny*ny;
    let (x1,y1)=(a*x+c*y+e,b*x+d*y+f);let (x2,y2)=(x1+nx/norm,y1+ny/norm);
    if det==0.0||![x1,y1,x2,y2].iter().all(|value|value.is_finite()){count(dropped,Dropped::Gradient);return solid;}
    Ok(Some(FillStyle::LinearGradient {x1,y1,x2,y2,stops:stops.into_iter().map(|(offset,color)|semio_s_artifact_draw_drawing_model::GradientStop {offset,color}).collect()}))
}
struct Run {x:f64,y:f64,style:SvgStyle,content:String,preserve:bool,chunks:Vec<(usize,usize,bool)>,absolute:bool}
/// 📝️ Text and `tspan` content as positioned runs: a run starts wherever the source states a new position.
fn preserve_space(definitions:&Definitions,start:usize)->bool {let mut ancestor=Some(start);while let Some(index)=ancestor{let node=&definitions.nodes[index];match node.raw("xml:space").as_deref(){Some("preserve")=>return true,Some("default")=>return false,_=>ancestor=node.parent}}false}
fn text_space(node:&Node,style:&SvgStyle,inherited:u8,dropped:&mut SvgDropped)->u8 {let mut mode=inherited;match node.raw("xml:space").as_deref(){Some("preserve")=>mode=1,Some("default")=>mode=0,_=>{}}match style.get("white-space").map(|value|value.to_ascii_lowercase()){None=>mode,Some(value) if value=="pre"=>2,Some(value) if value=="normal"||value=="nowrap"=>0,Some(value) if value=="inherit"=>inherited,Some(_)=>{count(dropped,Dropped::TextFormatting);mode}}}
fn text_styles_equal(a:&SvgStyle,b:&SvgStyle)->bool {a.iter().filter(|(key,_)|key.as_str()!="white-space").eq(b.iter().filter(|(key,_)|key.as_str()!="white-space"))}
fn runs(definitions:&Definitions,root:usize,style:&SvgStyle,viewport:[f64;2],dropped:&mut SvgDropped)->Result<Vec<Run>,String> {
    let first=|index:usize,key:&str,axis:usize,font_size:f64,dropped:&mut SvgDropped|->Result<Option<f64>,String>{
        let Some(source)=definitions.nodes[index].raw(key).filter(|value|!value.trim().is_empty()) else{return Ok(None);};
        let mut parts=words(&source);let head=parts.next().unwrap_or("");
        if parts.next().is_some(){count(dropped,Dropped::TextFormatting);}
        svg_length(head,viewport[axis],font_size).map(Some).ok_or_else(||"drawing.import.invalid-svg-length".into())
    };
    let root_node=&definitions.nodes[root];
    let root_mode=text_space(root_node,style,u8::from(preserve_space(definitions,root)),dropped);let mut current=Run {x:first(root,"x",0,number(style,"font-size",16.0),dropped)?.unwrap_or(0.0),y:first(root,"y",1,number(style,"font-size",16.0),dropped)?.unwrap_or(0.0),style:style.clone(),content:String::new(),preserve:root_mode!=0,chunks:Vec::new(),absolute:true};
    current.x+=first(root,"dx",0,number(style,"font-size",16.0),dropped)?.unwrap_or(0.0);current.y+=first(root,"dy",1,number(style,"font-size",16.0),dropped)?.unwrap_or(0.0);
    let mut result=Vec::new();
    let styles=std::cell::RefCell::new(vec![style.clone()]);
    let mut stack=root_node.children.iter().rev().map(|child|(child,0usize,1usize,root_mode)).collect::<Vec<_>>();
    while let Some((child,owner,depth,inherited_mode))=stack.pop() {
        let index=match child {
            Child::Text(text)=>{
                let preserve=inherited_mode!=0;if inherited_mode==2&&(text.contains(char::from(9))||text.contains(char::from(10))||text.contains(char::from(13))){count(dropped,Dropped::TextFormatting);}if text.trim().is_empty()&&current.content.is_empty()&&!preserve{continue;}
                let inherited=&styles.borrow()[owner];
                if current.content.is_empty(){current.style=inherited.clone();}else if !text.trim().is_empty()&&!text_styles_equal(&current.style,inherited){count(dropped,Dropped::TextFormatting);}
                let start=current.content.len();current.content.push_str(text);current.chunks.push((start,current.content.len(),preserve));continue;
            },
            Child::Element(index)=>*index,
        };
        let node=&definitions.nodes[index];
        if node.foreign()||["title","desc","metadata"].contains(&node.tag()){continue;}
        if !["tspan","a","textPath"].contains(&node.tag()){count(dropped,Dropped::Element);continue;}
        if node.tag()=="textPath"{count(dropped,Dropped::Element);}
        if depth>DEPTH{return Err("drawing.import.svg-nesting-exceeds-the-depth-limit".into());}
        let own=computed(definitions,index,&styles.borrow()[owner],viewport,dropped);let mode=text_space(node,&own,inherited_mode,dropped);
        if own.get("display").is_some_and(|value|value=="none"){continue;}
        let font_size=number(&own,"font-size",16.0);let (x,y,dx,dy)=(first(index,"x",0,font_size,dropped)?,first(index,"y",1,font_size,dropped)?,first(index,"dx",0,font_size,dropped)?.unwrap_or(0.0),first(index,"dy",1,font_size,dropped)?.unwrap_or(0.0));
        if x.is_some()||y.is_some()||dy!=0.0 {
            let next=Run {x:x.unwrap_or(current.x)+dx,y:y.unwrap_or(current.y)+dy,style:own.clone(),content:String::new(),preserve:mode!=0,chunks:Vec::new(),absolute:x.is_some()};
            let previous=std::mem::replace(&mut current,next);
            if !previous.content.trim().is_empty()||previous.preserve&&!previous.content.is_empty(){result.push(previous);}
        }else{if current.content.is_empty(){current.preserve=mode!=0;}if dx!=0.0{if current.content.trim().is_empty(){current.x+=dx;}else{count(dropped,Dropped::TextFormatting);}}}
        let owner=styles.borrow().len();styles.borrow_mut().push(own);
        stack.extend(node.children.iter().rev().map(|child|(child,owner,depth+1,mode)));
    }
    result.push(current);
    let last=result.len()-1;
    for index in 0..result.len() {
        let next_absolute=result.get(index+1).is_some_and(|run|run.absolute);let run=&mut result[index];let mut output=String::with_capacity(run.content.len());let(mut first_default,mut last_default)=(false,false);
        for &(start,end,preserve) in &run.chunks{for ch in run.content[start..end].chars(){let ch=if [9,10,13].contains(&(ch as u32)){char::from(32)}else{ch};if !preserve&&ch==char::from(32)&&last_default{continue;}if output.is_empty(){first_default=!preserve&&ch==char::from(32);}output.push(ch);last_default=!preserve&&ch==char::from(32);}}
        if (index==0||run.absolute)&&first_default{output.remove(0);}if (index==last||next_absolute)&&last_default{output.pop();}run.content=output;
    }
    if result.len()>1{result.retain(|run|!run.content.is_empty());}
    Ok(result)
}
/// ⚖️ Whether the style asks for bold in a family that ships a bold face.
fn bold(style:&SvgStyle)->bool {
    let mut missing=false;
    matches!(style.get("font-weight").map(String::as_str),Some("bold"|"700"))&&family(style.get("font-family"),&mut missing).has_face(700,false)
}
fn formatted(style:&SvgStyle)->bool {
    let other=|key:&str,plain:&[&str]|style.get(key).is_some_and(|value|!plain.contains(&value.as_str()));
    other("text-anchor",&["start","middle","end"])||other("font-weight",&["normal","400"])&&!bold(style)||other("font-style",&["normal","italic"])||other("word-spacing",&["normal","0"])||other("text-decoration",&["none"])
}
fn family(value:Option<&String>,missing:&mut bool)->DrawingFontFamily {
    let Some(value)=value else{return DrawingFontFamily::Anta;};
    for name in std::iter::once(value.as_str()).chain(value.split(',')) {
        if let Ok(family)=DrawingFontFamily::from_catalog_family(name.trim().trim_matches(['"','\''])){return family;}
    }
    *missing=true;DrawingFontFamily::Anta
}
/// 🧩️ Base64 characters one turn decodes; a multiple of four.
const PICTURE_TEXT_STEP:usize=65_536;

/// 📷️ The embedded pictures of one source, admitted a bounded turn at a time before the elements that show them are built.
#[derive(Default)]
struct Pictures {queue:Vec<String>,reading:Option<(String,Vec<u8>,usize)>,admitting:Option<(String,AdmissionJob)>,admitted:BTreeMap<String,DrawingImageAsset>}

impl Pictures {
    fn of(nodes:&[Node])->Self {
        let mut queue=nodes.iter().filter(|node|node.tag()=="image"&&!node.foreign()).map(|node|node.reference().split_ascii_whitespace().collect::<String>()).filter(|data|data.starts_with("data:image/png;base64,")||data.starts_with("data:image/jpeg;base64,")).collect::<Vec<_>>();
        queue.sort_unstable();queue.dedup();
        Self {queue,..Default::default()}
    }
    fn left(&self)->usize {self.queue.len()+usize::from(self.reading.is_some())+usize::from(self.admitting.is_some())}
    /// 👣️ One turn: a run of base64 or one admission step; `None` once no picture is left, `true` when this turn finished one.
    fn turn(&mut self)->Option<bool> {
        if let Some((data,mut job))=self.admitting.take() {
            return Some(match job.advance() {
                Ok(None)=>{self.admitting=Some((data,job));false}
                Ok(Some(asset))=>{self.admitted.insert(data,asset);true}
                Err(_)=>true
            });
        }
        if let Some((data,mut bytes,at))=self.reading.take() {
            let body=data.split_once(',').map_or("",|(_,body)|body).as_bytes();
            let end=body.len().min(at+PICTURE_TEXT_STEP);
            let Ok(run)=base64_codec::base64_standard_decode(&body[at..end]) else {return Some(true);};
            bytes.extend_from_slice(&run);
            if end<body.len() {self.reading=Some((data,bytes,end));return Some(false);}
            return Some(match AdmissionJob::new(bytes) {Ok(job)=>{self.admitting=Some((data,job));false}Err(_)=>true});
        }
        let data=self.queue.pop()?;
        self.reading=Some((data,Vec::new(),0));
        Some(false)
    }
}
struct Element {node:usize,style:SvgStyle,id:String,depth:usize,viewport:[f64;2],uses:Vec<usize>,used:Option<[Option<String>;2]>,wrapped:usize,clip:bool}
/// ✂️ The content of a referenced clip path or mask, placed in the user space of the element that names it.
struct Source {node:usize,mode:DrawingMaskMode,id:String,matrix:[f64;6],depth:usize,viewport:[f64;2],uses:Vec<usize>}
/// 🛤️ A path layer whose data is still being converted, one command per turn.
struct PathWork {cursor:super::path::EditableSvgPathCursor,base:DrawingLayerBase,style:SvgStyle,viewport:[f64;2],id:String,malformed:bool}
enum Work {Element(Box<Element>),Source(Box<Source>),Path(Box<PathWork>),FinishGroup}
/// 🎁️ Drops a root layer that only wraps one group, folding its transform into that group, so one ungroup reaches the shapes. A group without a name takes the root's; the result says whether the group kept a name of its own.
fn unwrap_lone_group(document:&mut DrawingSnapshot,anonymous:&BTreeSet<String>)->bool {
    let (lifted,named)={
        let (1,Some(DrawingLayerNode::Group(root)))=(document.layers.len(),document.layers.get(0)) else{return false;};
        let (1,Some(DrawingLayerNode::Group(child)))=(root.children.len(),root.children.get(0)) else{return false;};
        let base=&root.base;
        if !base.visible||root.isolation||base.opacity!=1.0||base.blend_mode.to_string_owner()!="normal"||base.attributes.compositing.is_some(){return false;}
        let matrix=drawing_transform_to_matrix(&base.transform);
        let mut child=child.clone();
        if matrix!=IDENTITY{child.base.transform=drawing_matrix_to_transform(multiply(matrix,drawing_transform_to_matrix(&child.base.transform)));}
        let named=!anonymous.contains(&child.base.id.to_string_owner());
        if !named{child.base.name=base.name.clone();}
        (child,named)
    };
    document.layers=std::iter::once(DrawingLayerNode::Group(lifted)).collect();
    named
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct SvgImportProgress {pub completed:usize,pub pending:usize,pub done:bool}
pub struct SvgImportJob {definitions:Definitions,root_id:String,dropped:SvgDropped,images:BTreeMap<String,(String,[u32;2])>,pictures:Pictures,pixels:u64,pending:Vec<Work>,groups:Vec<DrawingGroupBody>,completed:usize,document:Option<DrawingSnapshot>,cancelled:bool,failed:bool,anonymous:BTreeSet<String>,keeps_group_name:bool}
impl SvgImportJob {
    pub fn new(source:&str,id:&str)->Result<Self,String> {Self::rooted(source,id,"svg")}
    /// 🌱️ Imports with `root_id` as the root layer id, for content that joins an existing document.
    pub fn rooted(source:&str,id:&str,root_id:&str)->Result<Self,String> {
        if id.is_empty()||root_id.is_empty(){return Err("SVG import needs a document id".into());}
        let root=parse_svg_xml_with_max_depth(&admit_svg_source(source)?,DEPTH).map_err(|error|if error=="XML element depth exceeds limit"{"drawing.import.svg-nesting-exceeds-the-depth-limit".to_owned()}else{error})?.root.ok_or("drawing.import.invalid-svg-document")?;
        let mut nodes=Vec::<Node>::new();let mut ids=BTreeMap::new();let mut css=String::new();
        let mut walk=vec![(root,None::<usize>,1usize)];let mut failure=None;
        while let Some((node,parent,depth))=walk.pop() {
            match node {
                SvgNode::Element {name,attrs,children}=>{
                    if failure.is_none(){if nodes.len()>=ELEMENTS{failure=Some("drawing.import.svg-has-too-many-elements");}else if depth>DEPTH{failure=Some("drawing.import.svg-nesting-exceeds-the-depth-limit");}}
                    let index=nodes.len();
                    let exact=local(&name)=="pattern"&&attrs.iter().any(|item|item.name=="data-semio-conic");
                    if failure.is_none(){
                        let previous=parent.and_then(|parent|nodes[parent].children.iter().rev().find_map(|child|match child{Child::Element(index)=>Some(*index),Child::Text(_)=>None}));
                        let svg_namespace=svg_namespace(&name,&attrs,parent,&nodes);let xlink_href=xlink_href(&attrs,parent,&nodes);nodes.push(Node {name,attrs,children:Vec::new(),parent,previous,svg_namespace,xlink_href});
                        if let Some(parent)=parent{nodes[parent].children.push(Child::Element(index));}
                        if let Some(id)=nodes[index].raw("id"){ids.entry(id).or_insert(index);}
                    }
                    if !exact{walk.extend(children.into_iter().rev().map(|child|(child,Some(index),depth+1)));}
                },
                SvgNode::Text {text}|SvgNode::CData {text}=>if let Some(parent)=parent.filter(|_|failure.is_none()){
                    if nodes[parent].tag()=="style"&&!nodes[parent].foreign(){css.push_str(&text);}
                    nodes[parent].children.push(Child::Text(text));
                },
                _=>{}
            }
        }
        if let Some(failure)=failure{return Err(failure.into());}
        let Some(root)=nodes.first().filter(|node|node.tag()=="svg") else{return Err("drawing.import.invalid-svg-document".into());};
        let frame=viewport(root)?;
        let title=root.elements().map(|index|&nodes[index]).find(|node|node.tag()=="title").map(|node|node.children.iter().filter_map(|child|match child{Child::Text(text)=>Some(text.as_str()),Child::Element(_)=>None}).collect::<String>().trim().to_owned()).filter(|value|!value.is_empty()).unwrap_or_else(||"SVG".into());
        let document=DrawingSnapshot {id:id.into(),title:Some(title.as_str().into()),layers:semio_framework_value_persistent::list::PagedList::new(),artboard:Some(semio_s_artifact_draw_drawing_model::DrawingArtboard {width:frame.width,height:frame.height}),..Default::default()};
        let mut dropped=SvgDropped::new();
        let rules=svg_stylesheet(&css,&mut ||count(&mut dropped,Dropped::Style))?;
        let pending=vec![Work::Element(Box::new(Element {node:0,style:SvgStyle::new(),id:root_id.into(),depth:1,viewport:frame.inner,uses:Vec::new(),used:None,wrapped:0,clip:false}))];
        let pictures=Pictures::of(&nodes);
        Ok(Self {definitions:Definitions {nodes,ids,rules},root_id:root_id.into(),dropped,pictures,images:BTreeMap::new(),pixels:0,pending,groups:Vec::new(),completed:0,document:Some(document),cancelled:false,failed:false,anonymous:BTreeSet::new(),keeps_group_name:false})
    }
    /// 🏷️ Whether the taken root layer carries the name of the file's one group, which a caller must not overwrite.
    pub fn keeps_group_name(&self)->bool {self.keeps_group_name}
    /// 📢️ What the source holds that the built drawing does not, counted by kind.
    pub fn dropped(&self)->&SvgDropped {&self.dropped}
    fn release(&mut self){self.pending.clear();self.groups.clear();self.definitions.nodes.clear();self.definitions.ids.clear();self.images.clear();self.pictures=Pictures::default();}
    pub fn cancel(&mut self){self.cancelled=true;self.release();self.document=None;}
    pub fn step(&mut self,budget:usize)->Result<SvgImportProgress,String> {
        if self.cancelled||self.failed||self.document.is_none(){return Err("SVG import is not available".into());}
        if budget==0{return Err("SVG import budget must be positive".into());}
        for _ in 0..budget {
            if let Some(admitted)=self.pictures.turn(){self.completed+=usize::from(admitted);break;}
            let Some(work)=self.pending.pop() else{break;};
            if let Err(error)=self.visit(work){self.failed=true;self.release();self.document=None;return Err(error);}
        }
        Ok(SvgImportProgress {completed:self.completed,pending:self.pending.len()+self.pictures.left(),done:self.pending.is_empty()})
    }
    pub fn take(&mut self)->Result<DrawingSnapshot,String> {
        if self.cancelled||self.failed||!self.pending.is_empty(){return Err("SVG import is incomplete".into());}
        self.release();
        let mut document=self.document.take().ok_or_else(||String::from("SVG import is incomplete"))?;
        self.keeps_group_name=unwrap_lone_group(&mut document,&self.anonymous);
        Ok(document)
    }
    fn append(&mut self,layer:DrawingLayerNode){if let Some(group)=self.groups.last_mut(){group.children.push(layer);}else if let Some(document)=self.document.as_mut(){document.layers.push(layer);}}
    /// 🧱️ An element that cannot be drawn as written is left out and counted; only hostile sizes and structure fail the import.
    fn visit(&mut self,work:Work)->Result<(),String> {
        let element=match work {
            Work::Element(element)=>element,
            Work::Source(source)=>{self.count_element()?;return self.source(*source);},
            Work::Path(path)=>{let root=path.id==self.root_id;return match self.path(path) {Err(error) if root||error.contains("limit")||error.contains("too many")=>Err(error),Err(_)=>{count(&mut self.dropped,Dropped::InvalidGeometry);Ok(())},Ok(())=>Ok(())};},
            Work::FinishGroup=>{let group=self.groups.pop().ok_or("Missing SVG group")?;self.append(DrawingLayerNode::Group(group));return Ok(());}
        };
        self.count_element()?;
        let root=element.id==self.root_id;
        match self.build(*element) {
            Err(error) if root||error.contains("limit")||error.contains("too many")=>Err(error),
            Err(_)=>{count(&mut self.dropped,Dropped::InvalidGeometry);Ok(())},
            Ok(())=>Ok(())
        }
    }
    fn count_element(&mut self)->Result<(),String> {
        self.completed+=1;
        if self.completed>ELEMENTS{return Err("drawing.import.svg-references-expand-to-too-many-elements".into());}
        Ok(())
    }
    fn source(&mut self,source:Source)->Result<(),String> {
        let Source {node:index,mode,id,mut matrix,depth,viewport,uses}=source;
        if depth>DEPTH{return Err("drawing.import.svg-nesting-exceeds-the-depth-limit".into());}
        let style=computed(&self.definitions,index,&SvgStyle::new(),viewport,&mut self.dropped);
        let node=&self.definitions.nodes[index];
        if let Some(SvgAttributeValue::Transform(operations))=node.typed("transform"){matrix=multiply(matrix,drawing_transform_to_matrix(&super::transform::editable_svg_transform_operations(operations)?));}
        let name=node.raw("id").filter(|value|!value.is_empty()).unwrap_or_else(||node.tag().to_owned());
        let mut base=DrawingLayerBase {id:id.as_str().into(),name:name.as_str().into(),visible:true,locked:false,opacity:1.0,blend_mode:"normal".into(),transform:drawing_matrix_to_transform(matrix),attributes:attributes(&SvgStyle::new(),&mut self.dropped)?};
        let mut first=Vec::new();
        if mode!=DrawingMaskMode::Clip&&node.raw("maskUnits").as_deref()==Some("userSpaceOnUse"){
            let defaults=["-10%","-10%","120%","120%"];let region=["x","y","width","height"].iter().enumerate().map(|(at,key)|svg_length(&node.raw(key).unwrap_or_else(||defaults[at].into()),viewport[at%2],16.0)).collect::<Option<Vec<_>>>();
            if let Some(region)=region.filter(|region|region[2]>=0.0&&region[3]>=0.0){let (x,y,w,h)=(region[0],region[1],region[2],region[3]);base.attributes.compositing=Some(DrawingCompositing {mask:Some(DrawingMask {mode:DrawingMaskMode::Clip,source:None}),blur:None,shadow:None});let mask_id=format!("{id}.region");let mask=DrawingLayerBase {id:mask_id.as_str().into(),name:"mask region".into(),visible:true,locked:false,opacity:1.0,blend_mode:"normal".into(),transform:drawing_matrix_to_transform(IDENTITY),attributes:DrawingAttributes {fill_rule:FillRule::Nonzero,fill:Some(FillStyle::Solid {color:[1.0;4]}),stroke:None,compositing:None}};first.push(DrawingLayerNode::Path(DrawingPathBody {base:mask,segments:vec![PathSegment::Move {to:[x,y]},PathSegment::Line {to:[x+w,y]},PathSegment::Line {to:[x+w,y+h]},PathSegment::Line {to:[x,y+h]},PathSegment::Close].into()}));}else{count(&mut self.dropped,Dropped::Mask);}
        }else if mode!=DrawingMaskMode::Clip&&["x","y","width","height"].iter().any(|key|node.raw(key).is_some()){count(&mut self.dropped,Dropped::Mask);}
        let children=node.elements().enumerate().map(|(at,child)|Element {node:child,style:style.clone(),id:format!("{id}.{at}"),depth:depth+1,viewport,uses:uses.clone(),used:None,wrapped:0,clip:mode==DrawingMaskMode::Clip}).collect::<Vec<_>>();
        self.groups.push(DrawingGroupBody {isolation:false,base,children:first.into_iter().collect()});self.pending.push(Work::FinishGroup);
        self.pending.extend(children.into_iter().rev().map(|child|Work::Element(Box::new(child))));
        Ok(())
    }
    fn build(&mut self,element:Element)->Result<(),String> {
        let Element {node:index,style:parent,id,depth,viewport:outer,uses,used,wrapped,clip}=element;
        let before=self.dropped.clone();
        let view=if used.is_none(){self.crop_view(index,&id,outer,&parent)?}else{None};
        let node=&self.definitions.nodes[index];let tag=node.tag();
        if node.foreign(){return Ok(());}
        if ANIMATIONS.contains(&tag){count(&mut self.dropped,Dropped::Animation);return Ok(());}
        if SKIPPED.contains(&tag)&&!(tag=="symbol"&&used.is_some()){return Ok(());}
        let group=["g","svg","a","symbol","switch","use"].contains(&tag);let shape=SHAPES.contains(&tag);
        if !group&&!shape&&tag!="text"&&tag!="image"{count(&mut self.dropped,Dropped::Element);return Ok(());}
        if depth>DEPTH{return Err("drawing.import.svg-nesting-exceeds-the-depth-limit".into());}
        let mut style=computed(&self.definitions,index,&parent,outer,&mut self.dropped);
        if clip {
            let rule=style.get("clip-rule").cloned().unwrap_or_else(||"nonzero".into());
            for (key,value) in [("fill","#000000"),("fill-opacity","1"),("stroke","none"),("opacity","1")] {style.insert(key.into(),value.into());}
            style.insert("fill-rule".into(),rule);
        }
        let value=|key:&str|style.get(key).map(String::as_str);
        let top=id==self.root_id;
        let masks=masks(&self.definitions,&style,&uses,top,&mut self.dropped);
        if shape&&["marker","marker-start","marker-mid","marker-end"].iter().any(|key|value(key).is_some_and(|value|value!="none")){count(&mut self.dropped,Dropped::Marker);}
        if shape&&(value("vector-effect").is_some_and(|value|value!="none")||value("paint-order").is_some_and(|value|value!="normal")){count(&mut self.dropped,Dropped::Style);}
        let name=match node.raw("inkscape:label").filter(|value|!value.is_empty()).or_else(||node.raw("id").filter(|value|!value.is_empty())){Some(value)=>value,None if top=>self.document.as_ref().and_then(|document|document.title.as_ref()).map_or_else(||tag.to_owned(),|title|title.to_string_owner()),None=>tag.to_owned()};
        if depth==2&&(group||tag=="text")&&["inkscape:label","id"].iter().all(|key|node.raw(key).is_none_or(|value|value.is_empty())){self.anonymous.insert(id.clone());}
        let operations=match node.typed("transform"){None=>super::transform::editable_svg_transform_operations(&[])?,Some(SvgAttributeValue::Transform(operations))=>super::transform::editable_svg_transform_operations(operations)?,_=>return Err("SVG transform requires decoded operations".into())};
        let mut matrix=drawing_transform_to_matrix(&operations);let mut inner=outer;let mut viewport_clip=None;
        let length=|key:&str,axis:usize|extent(node,&style,outer,key,axis,0.0);
        if top{let frame=viewport(node)?;matrix=multiply(matrix,frame.matrix);}
        else if tag=="svg"||tag=="symbol" {
            let side=|at:usize,key:&str|->Result<f64,String>{let source=used.as_ref().and_then(|used|used[at].clone()).or_else(||node.raw(key)).unwrap_or_else(||"100%".into());nonnegative(svg_length(&source,outer[at],16.0).ok_or("drawing.import.invalid-svg-length")?)};
            let (width,height)=(side(0,"width")?,side(1,"height")?);let bounds=view_box(node)?;
            if width==0.0||height==0.0{return Ok(());}
            matrix=multiply(matrix,[1.0,0.0,0.0,1.0,length("x",0)?,length("y",1)?]);
            let placement=match bounds.filter(|_|view.is_none()){Some(bounds)=>fit(node.raw("preserveAspectRatio"),bounds,width,height)?,None=>IDENTITY};if bounds.is_some()&&view.is_none(){matrix=multiply(matrix,placement);}
            if view.is_none()&&value("overflow")!=Some("visible"){let [sx,_,_,sy,dx,dy]=placement;let clip=[-dx/sx,-dy/sy,width/sx,height/sy];if !clip.iter().all(|value|value.is_finite()){return Err("drawing.import.invalid-svg-viewport".into());}viewport_clip=Some(clip);}
            inner=bounds.map_or([width,height],|bounds|[bounds[2],bounds[3]]);
        }else if tag=="use"{matrix=multiply(matrix,[1.0,0.0,0.0,1.0,length("x",0)?,length("y",1)?]);}
        let blend=blend_mode(value("mix-blend-mode").unwrap_or("normal"));
        if blend.is_none(){count(&mut self.dropped,Dropped::Style);}
        let isolation=value("isolation").unwrap_or("auto");
        if isolation!="auto"&&isolation!="isolate"{count(&mut self.dropped,Dropped::Style);}
        let opacity=if wrapped>0{1.0}else{number(&style,"opacity",1.0)};
        let blending=if wrapped>0{"normal"}else{blend.unwrap_or("normal")};
        if let Some(&(source,mode))=masks.get(wrapped) {
            self.dropped=before;
            let mut inside=uses.clone();inside.push(source);
            let mut attributes=attributes(&SvgStyle::new(),&mut self.dropped)?;
            attributes.compositing=Some(DrawingCompositing {mask:Some(DrawingMask {mode,source:None}),blur:None,shadow:None});
            let base=DrawingLayerBase {id:id.as_str().into(),name:name.as_str().into(),visible:true,locked:false,opacity,blend_mode:blending.into(),transform:drawing_matrix_to_transform(IDENTITY),attributes};
            self.groups.push(DrawingGroupBody {isolation:false,base,children:semio_framework_value_persistent::list::PagedList::new()});self.pending.push(Work::FinishGroup);
            self.pending.push(Work::Element(Box::new(Element {node:index,style:parent,id:format!("{id}.0"),depth:depth+1,viewport:outer,uses,used,wrapped:wrapped+1,clip})));
            self.pending.push(Work::Source(Box::new(Source {node:source,mode,id:format!("{id}.mask"),matrix,depth:depth+1,viewport:inner,uses:inside})));
            return Ok(());
        }
        let mut base=DrawingLayerBase {id:id.as_str().into(),name:name.as_str().into(),visible:value("display")!=Some("none")&&(group||!matches!(value("visibility"),Some("hidden"|"collapse"))),locked:false,opacity,blend_mode:blending.into(),transform:drawing_matrix_to_transform(matrix),attributes:attributes(&unreferenced(&style),&mut self.dropped)?};
        if let Some(source)=value("filter").filter(|value|*value!="none") {
            let (blur,shadow)=effects(&self.definitions,source,&mut self.dropped);
            base.attributes.compositing=DrawingCompositing {mask:None,blur,shadow}.canonical();
        }
        if let Some(CropView {key,crop,size:[width,height]})=view {
            base.attributes=DrawingAttributes {fill_rule:FillRule::Nonzero,fill:None,stroke:None,compositing:base.attributes.compositing};
            self.append(DrawingLayerNode::Image(DrawingImageBody {base,image_key:key.as_str().into(),width,height,crop}));
            return Ok(());
        }
        if group {
            let mut children=Vec::new();
            if tag=="use" {
                let href=node.reference();
                match href.strip_prefix('#').map(|id|self.definitions.target(id)) {
                    None=>count(&mut self.dropped,Dropped::ExternalReference),
                    Some(Some(target)) if target!=index&&!uses.contains(&target)=>{let mut uses=uses.clone();uses.push(target);children.push(Element {node:target,style:style.clone(),id:format!("{id}.0"),depth:depth+1,viewport:inner,uses,used:Some([node.raw("width"),node.raw("height")]),wrapped:0,clip});},
                    Some(_)=>count(&mut self.dropped,Dropped::Reference)
                }
            }else{
                let chosen=(tag=="switch").then(||node.elements().position(|child|{let child=&self.definitions.nodes[child];!child.foreign()&&child.tag()!="foreignObject"&&child.typed("requiredExtensions").is_none()}));
                children.extend(node.elements().enumerate().filter(|(at,_)|chosen.is_none_or(|chosen|chosen==Some(*at))).map(|(at,child)|Element {node:child,style:style.clone(),id:format!("{id}.{at}"),depth:depth+1,viewport:inner,uses:uses.clone(),used:None,wrapped:0,clip}));
            }
            let mut first=Vec::new();
            if let Some([x,y,w,h])=viewport_clip{let mut compositing=base.attributes.compositing.take().unwrap_or(DrawingCompositing {mask:None,blur:None,shadow:None});compositing.mask=Some(DrawingMask {mode:DrawingMaskMode::Clip,source:None});base.attributes.compositing=Some(compositing);let mask_id=format!("{id}.viewport");let mask=DrawingLayerBase {id:mask_id.as_str().into(),name:"viewport".into(),visible:true,locked:false,opacity:1.0,blend_mode:"normal".into(),transform:drawing_matrix_to_transform(IDENTITY),attributes:DrawingAttributes {fill_rule:FillRule::Nonzero,fill:Some(FillStyle::Solid {color:[1.0;4]}),stroke:None,compositing:None}};first.push(DrawingLayerNode::Path(DrawingPathBody {base:mask,segments:vec![PathSegment::Move {to:[x,y]},PathSegment::Line {to:[x+w,y]},PathSegment::Line {to:[x+w,y+h]},PathSegment::Line {to:[x,y+h]},PathSegment::Close].into()}));}
            self.groups.push(DrawingGroupBody {isolation:isolation=="isolate",base,children:first.into_iter().collect()});self.pending.push(Work::FinishGroup);
            self.pending.extend(children.into_iter().rev().map(|child|Work::Element(Box::new(child))));
            return Ok(());
        }
        if tag=="image"{return self.image(index,&style,base,matrix,outer);}
        if tag=="text"{return self.text(index,&style,base,outer);}
        let malformed=matches!(node.typed(if tag=="path"{"d"}else{"points"}),Some(SvgAttributeValue::Text(_)))&&["path","polyline","polygon"].contains(&tag);
        if tag=="path" {
            let commands=match node.typed("d"){None=>Vec::new(),Some(SvgAttributeValue::PathData(commands))=>commands.to_vec(),Some(SvgAttributeValue::Text(source))=>path_data_prefix(source),_=>return Err("SVG path requires decoded commands".into())};
            self.pending.push(Work::Path(Box::new(PathWork {cursor:super::path::EditableSvgPathCursor::new(commands),base,style,viewport:outer,id,malformed})));
            return Ok(());
        }
        let segments=geometry(node,&style,outer)?;
        self.outline(base,&style,segments,outer,&id,malformed)
    }
    fn path(&mut self,mut path:Box<PathWork>)->Result<(),String> {
        if !path.cursor.advance(1)? {self.pending.push(Work::Path(path));return Ok(());}
        let segments=path.cursor.finish()?;
        let PathWork {base,style,viewport,id,malformed,..}=*path;
        self.outline(base,&style,segments,viewport,&id,malformed)
    }
    fn outline(&mut self,mut base:DrawingLayerBase,style:&SvgStyle,segments:Vec<PathSegment>,viewport:[f64;2],id:&str,malformed:bool)->Result<(),String> {
        if malformed{count(&mut self.dropped,Dropped::InvalidGeometry);if segments.is_empty(){return Ok(());}}
        self.painted(&mut base.attributes,style,Some(&segments),viewport,id)?;
        self.append(DrawingLayerNode::Path(DrawingPathBody {base,segments:segments.into()}));
        Ok(())
    }
    /// 🎨️ Resolves the referenced paint servers of one element; without `segments` there is no bounding box to resolve against.
    fn painted(&mut self,attributes:&mut DrawingAttributes,style:&SvgStyle,segments:Option<&[PathSegment]>,viewport:[f64;2],id:&str)->Result<(),String> {
        if let Some(source)=style.get("fill").filter(|value|url_body(value).is_some()) {
            let alpha=number(style,"fill-opacity",1.0);
            match paint(source,style,alpha,&mut self.dropped) {
                Paint::Server {id:server,fallback}=>match self.server(&server,segments,viewport,alpha,format!("{id}.fill")){Ok(fill)=>attributes.fill=fill,Err(())=>attributes.fill=fallback.map(|color|FillStyle::Solid {color})},
                Paint::Color(color)=>attributes.fill=Some(FillStyle::Solid {color}),
                Paint::None=>{}
            }
        }
        if let Some(source)=style.get("stroke").filter(|value|url_body(value).is_some()) {
            let alpha=number(style,"stroke-opacity",1.0);
            let resolved=match paint(source,style,alpha,&mut self.dropped) {
                Paint::Server {id:server,fallback}=>match self.server(&server,segments,viewport,alpha,format!("{id}.stroke")){
                    Ok(Some(FillStyle::Solid {color}))=>Some((color,None)),
                    Ok(Some(kept))=>{
                        let stand=match &kept{FillStyle::ConicGradient {stops,..}=>stops.get(0).map(|stop|stop.color),_=>stop_color(&self.definitions,&server,alpha).or(fallback)};
                        Some((stand.unwrap_or([0.0,0.0,0.0,alpha]),Some(kept)))
                    },
                    Ok(None)=>None,
                    Err(())=>fallback.map(|color|(color,None))
                },
                Paint::Color(color)=>Some((color,None)),
                Paint::None=>None
            };
            if let Some((color,kept))=resolved{attributes.stroke=Some(StrokeStyle {paint:kept,..stroke_style(style,color)?});}
        }
        Ok(())
    }
    /// 🌈️ A referenced paint server as a Draw paint; `Err` asks for the fallback colour, `Ok(None)` paints nothing.
    fn server(&mut self,id:&str,segments:Option<&[PathSegment]>,viewport:[f64;2],alpha:f64,key:String)->Result<Option<FillStyle>,()> {
        let Some(index)=self.definitions.target(id).filter(|index|self.definitions.nodes[*index].tag()=="pattern") else{return gradient_fill(&self.definitions,id,segments,viewport,alpha,&mut self.dropped);};
        let exact=self.definitions.nodes[index].raw("data-semio-conic");
        let resolved=match exact{Some(source)=>conic_fill(&source,alpha),None=>self.tile(index,segments,viewport,alpha,key)};
        let Some(resolved)=resolved else{count(&mut self.dropped,Dropped::Pattern);return Err(());};
        Ok(Some(resolved))
    }
    /// 🧩️ A `pattern` that covers its whole tile with exactly one embedded PNG, directly or through one `use`; `None` for anything else.
    fn tile(&mut self,pattern:usize,segments:Option<&[PathSegment]>,viewport:[f64;2],alpha:f64,key:String)->Option<FillStyle> {
        let definitions=&self.definitions;
        let (mut values,mut content,mut seen)=(BTreeMap::<String,String>::new(),Vec::new(),std::collections::BTreeSet::new());
        let mut current=Some(pattern);
        while let Some(index)=current.filter(|index|definitions.nodes[*index].tag()=="pattern"&&seen.insert(*index)) {
            let node=&definitions.nodes[index];
            for item in &node.attrs {values.entry(item.name.clone()).or_insert_with(||print_svg_attribute(&item.value));}
            if content.is_empty(){content=drawable(definitions,index);}
            current=node.reference().strip_prefix('#').and_then(|id|definitions.target(id));
        }
        let units=values.get("patternUnits").map_or("objectBoundingBox",String::as_str);
        let content_units=values.get("patternContentUnits").map_or("userSpaceOnUse",String::as_str);
        let view=values.get("viewBox");
        if content.len()!=1||![units,content_units].iter().all(|unit|["objectBoundingBox","userSpaceOnUse"].contains(unit)){return None;}
        let relative=units=="objectBoundingBox";let scaled=content_units=="objectBoundingBox"&&view.is_none();
        let bounds=if relative||scaled{bounding_box(segments?)}else{[0.0,0.0,1.0,1.0]};
        if !(bounds[2]>0.0&&bounds[3]>0.0){return None;}
        let side=|name:&str,axis:usize|{
            let source=values.get(name).map_or("0",String::as_str).trim();
            let value=if !relative{svg_length(source,viewport[axis],16.0)}else if source.ends_with('%'){svg_length(source,1.0,16.0)}else{svg_number(source)}.unwrap_or(f64::NAN);
            if relative{value*bounds[axis+2]}else{value}
        };
        let (x,y)=(side("x",0)+if relative{bounds[0]}else{0.0},side("y",1)+if relative{bounds[1]}else{0.0});
        let (width,height)=(side("width",0),side("height",1));
        if ![x,y,width,height].iter().all(|value|value.is_finite())||!(width>0.0&&height>0.0&&width<=1e9&&height<=1e9){return None;}
        let transform=multiply(placement(values.get("patternTransform").map_or("",String::as_str))?,[1.0,0.0,0.0,1.0,x,y]);
        if !transform.iter().all(|value|value.is_finite())||transform[0]*transform[3]-transform[1]*transform[2]==0.0{return None;}
        let style=SvgStyle::new();
        let mut image=content[0];let mut placed=IDENTITY;let mut opacity=alpha;let mut state=tile_parent_state(definitions,image);let mut use_displayed=true;
        if definitions.nodes[image].tag()=="use" {
            let use_style=definitions.declared(image);state=tile_state(&use_style,state);use_displayed=state.1;let own_opacity=use_style.get("opacity").cloned().unwrap_or_else(||"1".into());if own_opacity.eq_ignore_ascii_case("inherit"){return None;}
            opacity*=svg_fraction(&own_opacity).unwrap_or(1.0);
            let node=&definitions.nodes[image];
            let target=node.reference().strip_prefix('#').and_then(|id|definitions.target(id))?;
            let at=|key:&str,axis:usize|extent(node,&style,[width,height],key,axis,0.0).ok();
            placed=multiply(placement(&node.raw("transform").unwrap_or_default())?,[1.0,0.0,0.0,1.0,at("x",0)?,at("y",1)?]);
            image=target;
        }
        let node=&definitions.nodes[image];
        if node.tag()!="image"||node.foreign(){return None;}
        let image_style=definitions.declared(image);state=tile_state(&image_style,state);if !state.0||!state.1||!use_displayed{opacity=0.0;}
        let image_opacity=image_style.get("opacity").cloned().unwrap_or_else(||"1".into());if image_opacity.eq_ignore_ascii_case("inherit"){return None;}
        opacity*=svg_fraction(&image_opacity).unwrap_or(1.0);
        let inside=match view {
            Some(view)=>{
                let frame=<[f64;4]>::try_from(words(view).map(svg_number).collect::<Option<Vec<_>>>()?).ok()?;
                if !(frame[2]>0.0&&frame[3]>0.0){return None;}
                fit(values.get("preserveAspectRatio").cloned(),frame,width,height).ok()?
            },
            None if scaled=>[bounds[2],0.0,0.0,bounds[3],0.0,0.0],
            None=>IDENTITY
        };
        let matrix=multiply(inside,multiply(placed,placement(&node.raw("transform").unwrap_or_default())?));
        if matrix[1].abs()>1e-9||matrix[2].abs()>1e-9||!(matrix[0]>0.0&&matrix[3]>0.0){return None;}
        let data=node.reference().split_ascii_whitespace().collect::<String>();
        if !data.starts_with("data:"){return None;}
        let space=if scaled{[1.0,1.0]}else{[width,height]};
        let n=|key:&str,axis:usize,fallback:f64|extent(node,&style,space,key,axis,fallback).ok();
        let (wide,high)=(n("width",0,f64::NAN)?,n("height",1,f64::NAN)?);
        let (left,top)=(n("x",0,0.0)?,n("y",1,0.0)?);
        let aspect=node.raw("preserveAspectRatio");
        let (asset,_)=self.asset(data,key,|size|{
            let natural=[f64::from(size[0]),f64::from(size[1])];
            let wide=if wide.is_nan(){natural[0]}else{wide};let high=if high.is_nan(){natural[1]}else{high};
            if !(wide>=0.0&&high>=0.0&&wide.is_finite()&&high.is_finite()){return false;}
            let Ok([sx,_,_,sy,dx,dy])=fit(aspect.clone(),[0.0,0.0,natural[0],natural[1]],wide,high) else{return false;};
            if aspect.as_deref().is_some_and(|value|value.contains("slice"))&&(sx*natural[0]-wide).abs()+(sy*natural[1]-high).abs()>1e-6*(wide+high){return false;}
            let drawn=[matrix[0]*(left+dx)+matrix[4],matrix[3]*(top+dy)+matrix[5],matrix[0]*sx*natural[0],matrix[3]*sy*natural[1]];
            drawn.iter().zip([0.0,0.0,width,height]).all(|(drawn,tile)|(drawn-tile).abs()<=1e-6*width.max(height))
        })?;
        Some(FillStyle::Pattern {asset:asset.as_str().into(),width,height,transform,opacity:(opacity!=1.0).then_some(opacity)})
    }
    fn image(&mut self,index:usize,style:&SvgStyle,mut base:DrawingLayerBase,matrix:[f64;6],outer:[f64;2])->Result<(),String> {
        let node=&self.definitions.nodes[index];
        let data=node.reference().split_ascii_whitespace().collect::<String>();
        if !data.starts_with("data:"){count(&mut self.dropped,Dropped::ExternalReference);return Ok(());}
        let Some((key,size))=self.asset(data,base.id.to_string_owner(),|_|true) else{count(&mut self.dropped,Dropped::Image);return Ok(());};
        let node=&self.definitions.nodes[index];
        let natural=[f64::from(size[0]),f64::from(size[1])];
        let width=nonnegative(extent(node,style,outer,"width",0,natural[0])?)?;let height=nonnegative(extent(node,style,outer,"height",1,natural[1])?)?;
        let (x,y)=(extent(node,style,outer,"x",0,0.0)?,extent(node,style,outer,"y",1,0.0)?);
        if width==0.0||height==0.0{return Ok(());}
        let aspect=node.raw("preserveAspectRatio");
        let sliced=aspect.as_deref().is_some_and(|value|{let parts:Vec<_>=value.split_ascii_whitespace().filter(|part|*part!="defer").collect();parts.first()!=Some(&"none")&&parts.contains(&"slice")});
        let [sx,_,_,sy,dx,dy]=fit(aspect,[0.0,0.0,natural[0],natural[1]],width,height)?;
        let crop=sliced.then(||semio_s_artifact_draw_drawing_model::image_crop::DrawingImageCrop{x:(-dx/sx).max(0.0),y:(-dy/sy).max(0.0),width:(width/sx).min(natural[0]),height:(height/sy).min(natural[1])});
        let (x,y,width,height)=if sliced{(x,y,width,height)}else{(x+dx,y+dy,natural[0]*sx,natural[1]*sy)};
        base.transform=drawing_matrix_to_transform(multiply(matrix,[1.0,0.0,0.0,1.0,x,y]));
        base.attributes=DrawingAttributes {fill_rule:FillRule::Nonzero,fill:None,stroke:None,compositing:base.attributes.compositing.take()};
        self.append(DrawingLayerNode::Image(DrawingImageBody {base,image_key:key.as_str().into(),width,height,crop}));
        Ok(())
    }
    /// 🗃️ The stored asset of one embedded PNG, kept only when `accept` takes its size; every decode is charged against the pixel budget.
    fn asset(&mut self,data:String,_fresh:String,accept:impl Fn([u32;2])->bool)->Option<(String,[u32;2])> {
        if let Some(found)=self.images.get(&data){return accept(found.1).then(||found.clone());}
        let asset=self.pictures.admitted.get(&data).filter(|asset|u64::from(asset.width)*u64::from(asset.height)<=IMAGE_PIXELS-self.pixels)?.clone();
        self.pixels+=u64::from(asset.width)*u64::from(asset.height);
        if !accept([asset.width,asset.height]){return None;}
        let found=(semio_s_artifact_draw_drawing_model::picture_pixels::asset_name(&asset),[asset.width,asset.height]);
        if let Some(document)=self.document.as_mut(){document.assets.insert(found.0.clone(),asset);}
        self.images.insert(data,found.clone());
        Some(found)
    }
    /// ✂️ A nested `svg` that only windows one stretched image is a cropped image, as the export writes it.
    fn crop_view(&mut self,index:usize,id:&str,outer:[f64;2],parent:&SvgStyle)->Result<Option<CropView>,String> {
        let node=&self.definitions.nodes[index];
        let stretched=|node:&Node|node.raw("preserveAspectRatio").is_some_and(|value|value.trim()=="none");
        if index==0||node.foreign()||node.tag()!="svg"||!stretched(node)||self.definitions.declared(index).get("overflow").is_some_and(|value|["visible","initial","unset","inherit"].iter().any(|keyword|value.eq_ignore_ascii_case(keyword))){return Ok(None);}
        let own=self.definitions.declared(index);if parent.contains_key("font-size")||own.contains_key("font-size")||parent.get("visibility").is_some_and(|value|value!="visible")||own.get("visibility").is_some_and(|value|value!="visible"){return Ok(None);}
        let mut children=node.elements();
        let (Some(child),None)=(children.next(),children.next()) else{return Ok(None);};
        drop(children);
        let image=&self.definitions.nodes[child];
        if image.foreign()||image.tag()!="image"||!stretched(image)||image.attrs.iter().any(|attr|!["x","y","width","height","preserveAspectRatio","href","xlink:href"].contains(&attr.name.as_str()))||!self.definitions.declared(child).is_empty(){return Ok(None);}
        let Some(bounds)=view_box(node)? else{return Ok(None);};
        let style=SvgStyle::new();
        let width=nonnegative(extent(node,&style,outer,"width",0,outer[0])?)?;let height=nonnegative(extent(node,&style,outer,"height",1,outer[1])?)?;
        let inner=[bounds[2],bounds[3]];
        let placed=[extent(image,&style,inner,"x",0,0.0)?,extent(image,&style,inner,"y",1,0.0)?];
        let spread=[extent(image,&style,inner,"width",0,0.0)?,extent(image,&style,inner,"height",1,0.0)?];
        let data=image.reference().split_ascii_whitespace().collect::<String>();
        if width==0.0||height==0.0||!(spread[0]>0.0&&spread[1]>0.0)||!data.starts_with("data:"){return Ok(None);}
        let Some((key,size))=self.asset(data,format!("{id}.0"),|_|true) else{return Ok(None);};
        let asset=[f64::from(size[0]),f64::from(size[1])];
        let scale=[asset[0]/spread[0],asset[1]/spread[1]];
        let crop=[(bounds[0]-placed[0])*scale[0],(bounds[1]-placed[1])*scale[1],bounds[2]*scale[0],bounds[3]*scale[1]];
        let slack=1e-6*asset[0].max(asset[1]);
        if !(0..2).all(|axis|crop[axis]>=-slack&&crop[axis]+crop[axis+2]<=asset[axis]+slack){return Ok(None);}
        let crop=[crop[0].max(0.0),crop[1].max(0.0),crop[2].min(asset[0]),crop[3].min(asset[1])];
        let whole=[0.0,0.0,asset[0],asset[1]];
        Ok(Some(CropView {key,crop:(crop!=whole).then(||semio_s_artifact_draw_drawing_model::image_crop::DrawingImageCrop::from_rectangle(crop)),size:[width,height]}))
    }
    fn text(&mut self,index:usize,style:&SvgStyle,base:DrawingLayerBase,outer:[f64;2])->Result<(),String> {
        let on_path=self.definitions.nodes[index].elements().find(|child|self.definitions.nodes[*child].tag()=="textPath");
        if let Some(child)=on_path {
            if self.text_on_path(index,child,style,&base,outer)?{return Ok(());}
        }
        let mut parts=runs(&self.definitions,index,style,outer,&mut self.dropped)?;
        if formatted(style)||parts.iter().any(|run|formatted(&run.style)){count(&mut self.dropped,Dropped::TextFormatting);}
        let root=&self.definitions.nodes[index];
        let line_height=root.raw("data-line-height").filter(|_|parts.iter().all(|run|run.x==parts[0].x)).map(|value|svg_number(&value).ok_or("drawing.import.invalid-svg-line-height")).transpose()?;
        let box_width=match root.raw("data-box-width").filter(|_|line_height.is_some()){Some(value)=>svg_length(&value,outer[0],16.0).ok_or("drawing.import.invalid-svg-text-box")?,None=>0.0};
        if line_height.is_some()&&root.elements().any(|child|self.definitions.nodes[child].tag()=="tspan") {
            let lines=root.elements().map(|child|&self.definitions.nodes[child]).filter(|child|child.tag()=="tspan").collect::<Vec<_>>();
            let mut content=String::new();
            for (at,line) in lines.iter().enumerate() {
                for child in &line.children {if let Child::Text(text)=child{content.push_str(text);}}
                if at+1<lines.len(){content.push_str(match line.raw("data-join").as_deref(){Some("space")=>" ",Some("none")=>"",_=>"\n"});}
            }
            let coordinate=|key:&str,axis:usize|extent(lines[0],style,outer,key,axis,0.0);
            let first=Run {x:coordinate("x",0)?,y:coordinate("y",1)?,style:parts.first().map_or_else(||style.clone(),|run|run.style.clone()),content,preserve:true,chunks:Vec::new(),absolute:true};
            parts=vec![first];
        }
        let mut missing=false;let mut layers=Vec::with_capacity(parts.len());
        let single=parts.len()==1;
        for (at,run) in parts.into_iter().enumerate() {
            let size=number(&run.style,"font-size",16.0);
            let mut attributes=attributes(&unreferenced(&run.style),&mut self.dropped)?;
            let layer_id=if single{base.id.to_string_owner()}else{format!("{}.{at}",base.id.to_string_owner())};
            self.painted(&mut attributes,&run.style,None,outer,&layer_id)?;
            if single{attributes.compositing=base.attributes.compositing.clone();}
            let own=if single {DrawingLayerBase {visible:style.get("display").is_none_or(|value|value!="none")&&!run.style.get("visibility").is_some_and(|value|value=="hidden"||value=="collapse"),attributes,..base.clone()}}else{
                let name=run.content.trim().chars().take(64).collect::<String>();
                DrawingLayerBase {id:layer_id.as_str().into(),name:if name.is_empty(){"text".into()}else{name.as_str().into()},visible:!run.style.get("visibility").is_some_and(|value|value=="hidden"||value=="collapse"),locked:false,opacity:1.0,blend_mode:"normal".into(),transform:drawing_matrix_to_transform(IDENTITY),attributes}
            };
            let align=match run.style.get("text-anchor").map(String::as_str){Some("middle")=>Some(TextAlignment::Center),Some("end")=>Some(TextAlignment::End),_=>None};
            let letter_spacing=run.style.get("letter-spacing").and_then(|value|svg_length(value,outer[0],size));
            let italic=run.style.get("font-style").is_some_and(|value|value=="italic").then_some(true);
            let typography=DrawingTextTypography {align,box_width:(box_width>0.0).then_some(box_width),line_height,letter_spacing,italic,weight:bold(&run.style).then_some(700)}.canonical();
            if typography.is_some_and(|typography|!typography.valid()){return Err("drawing.import.invalid-svg-aspect-ratio".into());}
            let mut content=semio_framework_value::paged::PagedUtf8::default();content.try_push_str(&run.content).map_err(|error|error.into_message())?;
            layers.push(DrawingLayerNode::Text(DrawingTextBody {font_family:family(run.style.get("font-family"),&mut missing),base:own,x:run.x-box_width*align.unwrap_or_default().factor(),y:run.y-size,content,size,typography,path:None}));
        }
        if missing{count(&mut self.dropped,Dropped::Font);}
        if single{for layer in layers{self.append(layer);}}else{let mut base=base;base.visible=style.get("display").is_none_or(|value|value!="none");self.append(DrawingLayerNode::Group(DrawingGroupBody {isolation:false,base,children:layers.into_iter().collect()}));}
        Ok(())
    }
    /// 🧵️ A `textPath` becomes a text that follows an unpainted path layer of the referenced geometry; `false` when the reference has none.
    fn text_on_path(&mut self,index:usize,child:usize,style:&SvgStyle,base:&DrawingLayerBase,outer:[f64;2])->Result<bool,String> {
        let target=self.definitions.nodes[child].reference().strip_prefix('#').and_then(|id|self.definitions.target(id)).filter(|target|SHAPES.contains(&self.definitions.nodes[*target].tag()));
        let Some(target)=target else{count(&mut self.dropped,Dropped::Reference);return Ok(false);};
        let own=computed(&self.definitions,child,style,outer,&mut self.dropped);
        let shape=computed(&self.definitions,target,&SvgStyle::new(),outer,&mut self.dropped);
        let source=&self.definitions.nodes[target];
        let segments=geometry(source,&shape,outer)?;
        if segments.is_empty(){count(&mut self.dropped,Dropped::InvalidGeometry);return Ok(false);}
        let operations=match source.typed("transform"){None=>super::transform::editable_svg_transform_operations(&[])?,Some(SvgAttributeValue::Transform(operations))=>super::transform::editable_svg_transform_operations(operations)?,_=>return Err("SVG transform requires decoded operations".into())};
        let span=&self.definitions.nodes[child];
        let root_mode=text_space(&self.definitions.nodes[index],style,u8::from(preserve_space(&self.definitions,index)),&mut self.dropped);
        let mode=text_space(span,&own,root_mode,&mut self.dropped);
        let content:String=span.children.iter().filter_map(|child|match child{Child::Text(text)=>Some(text.as_str()),Child::Element(_)=>None}).collect();
        if mode==2&&(content.contains(char::from(9))||content.contains(char::from(10))||content.contains(char::from(13))){count(&mut self.dropped,Dropped::TextFormatting);}
        let content=content.replace(['\t','\r','\n']," ");
        let content=if mode!=0{content}else{let mut output=String::with_capacity(content.len());let mut pending=false;for ch in content.chars(){if ch==' '{pending=!output.is_empty();}else{if pending{output.push(' ');pending=false;}output.push(ch);}}output};
        let size=number(&own,"font-size",16.0);
        let offset=span.raw("startOffset").and_then(|value|if value.trim().ends_with('%'){None}else{svg_length(&value,outer[0],size)});
        if offset.is_none()&&span.raw("startOffset").is_some(){count(&mut self.dropped,Dropped::TextFormatting);}
        let side=span.raw("side").and_then(|value|DrawingTextPathSide::parse(value.trim()).ok()).unwrap_or_default();
        let root=&self.definitions.nodes[index];
        let x=extent(root,style,outer,"x",0,0.0)?;let y=extent(root,style,outer,"y",1,0.0)?-size;
        let align=match own.get("text-anchor").map(String::as_str){Some("middle")=>Some(TextAlignment::Center),Some("end")=>Some(TextAlignment::End),_=>None};
        let letter_spacing=own.get("letter-spacing").and_then(|value|svg_length(value,outer[0],size));
        let italic=own.get("font-style").is_some_and(|value|value=="italic").then_some(true);
        let typography=DrawingTextTypography {align,box_width:None,line_height:None,letter_spacing,italic,weight:bold(&own).then_some(700)}.canonical();
        if typography.is_some_and(|typography|!typography.valid()){return Err("drawing.import.invalid-svg-aspect-ratio".into());}
        let mut missing=false;
        let font_family=family(own.get("font-family"),&mut missing);
        if missing{count(&mut self.dropped,Dropped::Font);}
        let mut attributes=attributes(&unreferenced(&own),&mut self.dropped)?;
        let baseline=format!("{}.path",base.id.to_string_owner());
        let matrix=multiply(drawing_transform_to_matrix(&base.transform),drawing_transform_to_matrix(&operations));
        let mut unpainted=attributes.clone();unpainted.fill=None;unpainted.stroke=None;
        self.painted(&mut attributes,&own,None,outer,&base.id.to_string_owner())?;
        if base.attributes.compositing.is_some(){attributes.compositing=base.attributes.compositing.clone();}
        let guide=DrawingLayerBase {id:baseline.as_str().into(),name:"path".into(),visible:true,locked:false,opacity:1.0,blend_mode:"normal".into(),transform:drawing_matrix_to_transform(matrix),attributes:unpainted};
        self.append(DrawingLayerNode::Path(DrawingPathBody {base:guide,segments:segments.into()}));
        let mut text=semio_framework_value::paged::PagedUtf8::default();text.try_push_str(&content).map_err(|error|error.into_message())?;
        let path=Some(DrawingTextPath {layer_id:baseline.as_str().into(),start_offset:offset.unwrap_or(0.0),side});
        self.append(DrawingLayerNode::Text(DrawingTextBody {base:DrawingLayerBase {visible:style.get("display").is_none_or(|value|value!="none")&&own.get("display").is_none_or(|value|value!="none")&&!own.get("visibility").is_some_and(|value|value=="hidden"||value=="collapse"),attributes,..base.clone()},x,y,content:text,size,font_family,typography,path}));
        Ok(true)
    }
}
#[cfg(test)]
#[path="🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
#[cfg(test)]
#[path="🧪️tests/🔬️unit/🧵️path-cursor.rs"]
mod path_cursor_tests;
