//! 🔗️ The typed `stdio.pdf` document as a page program: resources are collected as operators name them and text becomes glyph codes with outlines.
use std::collections::{BTreeMap,BTreeSet};
use semio_s_artifact_draw_drawing_model::PathSegment;
use semio_s_artifact_stdio_pdf::standards::v1_7::subsets::base::io::foreign_artifacts::{NativePdfArtifactResources,PdfArtifactResourcePort};
use semio_s_artifact_stdio_pdf::standards::v1_7::subsets::base::io::import::decode_pdf;
use semio_s_artifact_stdio_pdf::standards::v1_7::subsets::base::modules::fonts::{truetype::TrueTypeOutlineSegment,FontCodec};
use semio_s_artifact_stdio_pdf::standards::v1_7::subsets::base::modules::xref::normalize_pdf_object;
use semio_s_artifact_stdio_pdf::standards::v1_7::subsets::base::schema::snapshot::{
    PdfCMap,PdfColorSpace,PdfDictEntry,PdfFontKind,PdfFunction as SourceFunction,PdfImage,PdfImageBody,PdfImageMask,PdfLineCap,PdfLineJoin,PdfObject,PdfOp,PdfPatternKind,PdfPropertyList,PdfShadingKind,PdfSnapshot,PdfSoftMask,PdfStreamFilter,PdfTextArrayItem,PdfTextString,
};
use crate::deserializers::artifacts::pdf::v1_7::any::document::program::{
    PdfArg,PdfFace,PdfForm,PdfFunction,PdfGlyph,PdfLayerGroup,PdfOperator,PdfPageGroup,PdfPageProgram,PdfProperty,PdfRaster,PdfRefusal,PdfResources,PdfShade,PdfSpace,PdfState,PdfTile,FUNCTION_ARRAY,
};

const FORM_DEPTH:usize=16;
const SPACE_DEPTH:usize=8;
const OPERATORS:usize=1_000_000;
/// 🌳️ Most function nodes converted for one colour, and for one page altogether.
const FUNCTION_NODES:usize=4_096;
const PAGE_FUNCTION_NODES:usize=65_536;
/// ⛓️ Longest chain of soft and stencil masks followed from one image.
const MASK_CHAIN:usize=4;
const PDF_FUNCTION_FAN:usize=32;

/// 🧮️ A function within the node budget; anything beyond it becomes unevaluable and is counted as such.
fn function(spec:&SourceFunction,depth:usize,nodes:&mut usize)->PdfFunction {
    if depth>SPACE_DEPTH || *nodes==0 {return PdfFunction {kind:4,..Default::default()};}
    *nodes-=1;
    let mut children=|list:&[SourceFunction]|list.iter().take(PDF_FUNCTION_FAN).map(|child|function(child,depth+1,nodes)).collect::<Vec<_>>();
    match spec {
        SourceFunction::Sampled {domain,range,size,bits_per_sample,encode,decode,samples,..}=>PdfFunction {kind:0,domain:domain.clone(),range:range.clone(),size:size.clone(),bits:*bits_per_sample,encode:encode.clone().unwrap_or_default(),decode:decode.clone().unwrap_or_default(),samples:samples.clone(),..Default::default()},
        SourceFunction::Exponential {domain,range,c0,c1,n}=>PdfFunction {kind:2,domain:domain.clone(),range:range.clone().unwrap_or_default(),c0:c0.clone(),c1:c1.clone(),n:*n,..Default::default()},
        SourceFunction::Stitching {domain,range,functions,bounds,encode}=>PdfFunction {kind:3,domain:domain.clone(),range:range.clone().unwrap_or_default(),functions:children(functions),bounds:bounds.clone(),encode:encode.clone(),..Default::default()},
        SourceFunction::PostScript {..}=>PdfFunction {kind:4,..Default::default()},
        SourceFunction::Array {functions}=>PdfFunction {kind:FUNCTION_ARRAY,functions:children(functions),..Default::default()},
    }
}

/// 🎚️ One colour's function, charged to the page's budget.
fn colour_function(spec:&SourceFunction,page:&mut usize)->PdfFunction {
    let granted=(*page).min(FUNCTION_NODES);
    let mut left=granted;
    let converted=function(spec,0,&mut left);
    *page-=granted-left;
    converted
}

fn space(snapshot:&PdfSnapshot,source:&PdfColorSpace,depth:usize,nodes:&mut usize)->PdfSpace {
    let family=|name:&str,components:u32|PdfSpace {family:name.into(),components,..Default::default()};
    if depth>SPACE_DEPTH {return family("unsupported",0);}
    let child=|source:&PdfColorSpace,nodes:&mut usize|Box::new(space(snapshot,source,depth+1,nodes));
    match source {
        PdfColorSpace::DeviceGray=>family("gray",1),
        PdfColorSpace::DeviceRgb=>family("rgb",3),
        PdfColorSpace::DeviceCmyk=>family("cmyk",4),
        PdfColorSpace::CalGray {..}=>family("calgray",1),
        PdfColorSpace::CalRgb {..}=>family("calrgb",3),
        PdfColorSpace::Lab {range,..}=>PdfSpace {range:range.map(|range|range.to_vec()).unwrap_or_default(),..family("lab",3)},
        PdfColorSpace::IccBased {components,..}=>family("icc",*components),
        PdfColorSpace::Indexed {base,hival,palette}=>PdfSpace {base:Some(child(base,nodes)),hival:*hival,lookup:palette.clone(),..family("indexed",1)},
        PdfColorSpace::Separation {alternate,tint_transform,..}=>PdfSpace {alternate:Some(child(alternate,nodes)),tint:Some(colour_function(tint_transform,nodes)),..family("separation",1)},
        PdfColorSpace::DeviceN {names,alternate,tint_transform,..}=>PdfSpace {alternate:Some(child(alternate,nodes)),tint:Some(colour_function(tint_transform,nodes)),..family("devicen",names.len() as u32)},
        PdfColorSpace::Pattern {base}=>PdfSpace {base:base.as_deref().map(|base|child(base,nodes)),..family("pattern",0)},
        PdfColorSpace::Named {name}=>match snapshot.color_spaces.iter().find(|entry|entry.name==*name) {
            Some(entry)=>space(snapshot,&entry.color_space,depth+1,nodes),
            None=>match name.as_str() {"DeviceGray"=>family("gray",1),"DeviceRGB"=>family("rgb",3),"DeviceCMYK"=>family("cmyk",4),"Pattern"=>family("pattern",0),_=>family("unsupported",0)},
        },
    }
}

fn outline(segments:Vec<TrueTypeOutlineSegment>,units:f64)->Vec<PathSegment> {
    let p=|point:[f64;2]|[point[0]/units,point[1]/units];
    segments.into_iter().map(|segment|match segment {
        TrueTypeOutlineSegment::MoveTo(to)=>PathSegment::Move {to:p(to)},
        TrueTypeOutlineSegment::LineTo(to)=>PathSegment::Line {to:p(to)},
        TrueTypeOutlineSegment::QuadraticTo {control,to}=>PathSegment::Quad {ctrl:p(control),to:p(to)},
        TrueTypeOutlineSegment::CubicTo {first,second,to}=>PathSegment::Cubic {ctrl1:p(first),ctrl2:p(second),to:p(to)},
        TrueTypeOutlineSegment::Close=>PathSegment::Close,
    }).collect()
}

fn operator(op:&str,args:Vec<PdfArg>)->PdfOperator {PdfOperator {op:op.into(),args}}
fn numbers(op:&str,values:&[f64])->PdfOperator {operator(op,values.iter().copied().map(PdfArg::Number).collect())}
fn named(op:&str,name:&str)->PdfOperator {operator(op,vec![PdfArg::Name(name.into())])}
fn colour(op:&str,components:&[f64],pattern:Option<&String>)->PdfOperator {
    let mut out=numbers(op,components);
    out.args.extend(pattern.map(|name|PdfArg::Name(name.clone())));
    out
}

/// 🎚️ A device-dependent graphics-state entry: its name, or `function` for anything authored.
fn setting(entries:&[PdfDictEntry],key:&str)->Option<String> {
    entries.iter().find(|entry|entry.key==key).map(|entry|entry.value.as_name().unwrap_or("function").to_owned())
}

#[derive(Default)]
struct Collected {codecs:BTreeMap<String,Option<FontCodec>>,resources:PdfResources,active:BTreeSet<String>,converted:usize,inline:usize,function_nodes_used:usize}
struct Walk<'a,'s> {snapshot:&'a PdfSnapshot,artifacts:NativePdfArtifactResources<'a>,collected:&'s mut Collected}
/// 🥞️ One content stream being converted: the page, or a form it paints.
struct Source {form:Option<String>,at:usize,font:String,saved:Vec<String>,out:Vec<PdfOperator>}

impl Walk<'_,'_> {
    fn raster_body(&self,body:&PdfImageBody)->(Vec<u8>,String) {
        let reference=match body {PdfImageBody::Samples {packed}=>return (packed.clone(),String::new()),PdfImageBody::Artifact {reference}=>reference};
        let unresolved=||(Vec::new(),"unresolved".to_owned());
        let Ok(mut object)=self.artifacts.resolve(reference) else {return unresolved();};
        if let PdfObject::Stream {dict,filters,..}=&object {
            if filters.is_empty() && dict.iter().any(|entry|entry.key=="Filter") {
                let Ok(normal)=normalize_pdf_object(object) else {return unresolved();};
                object=normal;
            }
        }
        let PdfObject::Stream {data,filters,..}=&object else {return unresolved();};
        let encoding=filters.iter().find_map(|filter|match filter {
            PdfStreamFilter::Dct {..}=>Some("jpeg"),PdfStreamFilter::Jpx=>Some("jpx"),PdfStreamFilter::Ccitt {..}=>Some("ccitt"),PdfStreamFilter::Jbig2 {..}=>Some("jbig2"),_=>None,
        }).unwrap_or("");
        (data.to_vec_owner(),encoding.to_owned())
    }

    /// 🖼️ Collects an image and the masks it names, along a chain of bounded length.
    fn image(&mut self,id:&str) {
        let snapshot=self.snapshot;
        let mut pending=vec![(id.to_owned(),0)];
        while let Some((id,link))=pending.pop() {
            if link>MASK_CHAIN || self.collected.resources.images.contains_key(&id) {continue;}
            let Some(image)=snapshot.image(&id) else {continue;};
            let PdfImage {width,height,color_space,bits_per_component,image_mask,decode,body,soft_mask,mask,optional_content,..}=image;
            let (data,encoding)=self.raster_body(body);
            let (stencil,color_key)=match mask {Some(PdfImageMask::Stencil {image})=>(Some(image.clone()),Vec::new()),Some(PdfImageMask::ColorKey {ranges})=>(None,ranges.clone()),None=>(None,Vec::new())};
            let color_space=color_space.as_ref().map(|source|self.space(source));
            let raster=PdfRaster {width:*width,height:*height,bits:*bits_per_component,color_space,image_mask:*image_mask,decode:decode.clone(),data,encoding,soft_mask:soft_mask.clone(),mask:stencil.clone(),color_key,matte:image.matte.is_some(),ocg:optional_content.clone()};
            self.collected.resources.images.insert(id,raster);
            if let Some(group)=optional_content {self.group(group);}
            pending.extend(soft_mask.iter().chain(&stencil).map(|mask|(mask.clone(),link+1)));
        }
    }
    fn space(&mut self,source:&PdfColorSpace)->PdfSpace {
        let mut nodes=PAGE_FUNCTION_NODES.saturating_sub(self.collected.function_nodes_used);
        let before=nodes;
        let converted=space(self.snapshot,source,0,&mut nodes);
        self.collected.function_nodes_used+=before-nodes;
        converted
    }

    fn group(&mut self,id:&str) {
        if self.collected.resources.ocgs.contains_key(id) {return;}
        let Some(content)=&self.snapshot.optional_content else {return;};
        let Some(group)=content.groups.iter().find(|group|group.id==id) else {return;};
        let listed=|list:&[String]|list.iter().any(|entry|entry==id);
        let visible=if content.base_state_off {listed(&content.on)} else {!listed(&content.off)};
        self.collected.resources.ocgs.insert(id.to_owned(),PdfLayerGroup {name:group.name.clone(),visible});
    }

    /// 📦️ The source of a form not converted yet and not already open.
    fn enter(&mut self,id:&str,font:&str,depth:usize)->Option<Source> {
        if depth>=FORM_DEPTH || self.collected.active.contains(id) || self.collected.resources.forms.contains_key(id) || self.snapshot.form(id).is_none() {return None;}
        self.collected.active.insert(id.to_owned());
        Some(Source {form:Some(id.to_owned()),at:0,font:font.to_owned(),saved:Vec::new(),out:Vec::new()})
    }
    fn leave(&mut self,id:&str,operators:Vec<PdfOperator>) {
        self.collected.active.remove(id);
        let snapshot=self.snapshot;
        let Some(form)=snapshot.form(id) else {return;};
        if let Some(group)=&form.optional_content {self.group(group);}
        let group=form.group.as_ref();
        self.collected.resources.forms.insert(id.to_owned(),PdfForm {matrix:Some(form.matrix),bbox:form.bbox,operators,ocg:form.optional_content.clone(),transparency:group.is_some(),isolated:group.is_some_and(|group|group.isolated),knockout:group.is_some_and(|group|group.knockout)});
    }

    fn ext_g_state(&mut self,id:&str,font:&mut String) {
        let snapshot=self.snapshot;
        let Some(state)=snapshot.ext_g_state(id) else {return;};
        if let Some((name,_))=&state.font {*font=name.clone();}
        if self.collected.resources.ext_g_states.contains_key(id) {return;}
        self.collected.resources.ext_g_states.insert(id.to_owned(),PdfState {
            fill_alpha:state.fill_alpha,stroke_alpha:state.stroke_alpha,blend_mode:state.blend_mode.clone().unwrap_or_default(),line_width:state.line_width,
            line_cap:state.line_cap.map(|cap|match cap {PdfLineCap::Butt=>0,PdfLineCap::Round=>1,PdfLineCap::Square=>2}),
            line_join:state.line_join.map(|join|match join {PdfLineJoin::Miter=>0,PdfLineJoin::Round=>1,PdfLineJoin::Bevel=>2}),
            miter_limit:state.miter_limit,dash:state.dash.clone(),soft_mask:matches!(state.soft_mask,Some(PdfSoftMask::Alpha {..}|PdfSoftMask::Luminosity {..})),
            overprint:state.overprint_stroke==Some(true)||state.overprint_fill==Some(true),font:state.font.clone(),
            intent:state.rendering_intent.clone(),flatness:state.flatness,smoothness:state.smoothness,stroke_adjust:state.stroke_adjust==Some(true),alpha_is_shape:state.alpha_is_shape==Some(true),text_knockout:state.text_knockout,
            transfer:setting(&state.extra,"TR2").or_else(||setting(&state.extra,"TR")),halftone:setting(&state.extra,"HT"),
            black_generation:setting(&state.extra,"BG2").or_else(||setting(&state.extra,"BG")),undercolor_removal:setting(&state.extra,"UCR2").or_else(||setting(&state.extra,"UCR")),
        });
    }

    fn shading(&mut self,id:&str) {
        if self.collected.resources.shadings.contains_key(id) {return;}
        let snapshot=self.snapshot;
        let Some(shading)=snapshot.shadings.iter().find(|shading|shading.id==id) else {return;};
        let color_space=self.space(&shading.color_space);
        let nodes=&mut PAGE_FUNCTION_NODES.saturating_sub(self.collected.function_nodes_used);
        let before=*nodes;
        let (kind,coords,domain,spec,extend)=match &shading.kind {
            PdfShadingKind::Axial {coords,domain,function:spec,extend}=>(2,coords.to_vec(),domain.map(|d|d.to_vec()),Some(colour_function(spec,nodes)),*extend),
            PdfShadingKind::Radial {coords,domain,function:spec,extend}=>(3,coords.to_vec(),domain.map(|d|d.to_vec()),Some(colour_function(spec,nodes)),*extend),
            PdfShadingKind::FunctionBased {..}=>(1,Vec::new(),None,None,[false;2]),
            PdfShadingKind::Mesh {shading_type,..}=>(*shading_type,Vec::new(),None,None,[false;2]),
        };
        self.collected.function_nodes_used+=before-*nodes;
        self.collected.resources.shadings.insert(id.to_owned(),PdfShade {kind,color_space,coords,domain:domain.unwrap_or_default(),function:spec,extend,bbox:shading.bbox});
    }

    fn pattern(&mut self,id:&str) {
        if self.collected.resources.patterns.contains_key(id) {return;}
        let snapshot=self.snapshot;
        let Some(pattern)=snapshot.patterns.iter().find(|pattern|pattern.id==id) else {return;};
        let (kind,shading)=match &pattern.kind {PdfPatternKind::Shading {shading,..}=>(2,shading.clone()),PdfPatternKind::Tiling {..}=>(1,String::new())};
        if kind==2 {self.shading(&shading);}
        self.collected.resources.patterns.insert(id.to_owned(),PdfTile {kind,shading,matrix:Some(pattern.matrix)});
    }

    fn codec(&mut self,id:&str)->Option<&FontCodec> {
        if !self.collected.codecs.contains_key(id) {
            let codec=self.snapshot.font(id).and_then(|font|FontCodec::new(font,&self.artifacts).ok());
            self.collected.codecs.insert(id.to_owned(),codec);
        }
        self.collected.codecs.get(id)?.as_ref()
    }

    /// 🔤️ Turns one shown string into codes and records their glyphs in the font's face.
    fn codes(&mut self,id:&str,text:Option<&str>,codes:&[u32])->PdfArg {
        let snapshot=self.snapshot;
        let Some(font)=snapshot.font(id) else {return PdfArg::List(Vec::new());};
        let (type3,unit,vertical)=match &font.kind {
            PdfFontKind::Type3 {font_matrix,..}=>(true,font_matrix[0]*1000.0,false),
            PdfFontKind::Type0 {cmap,..}=>(false,1.0,match cmap {PdfCMap::Predefined {name}=>name.ends_with("-V"),PdfCMap::Embedded {cmap}=>cmap.vertical}),
            _=>(false,1.0,false),
        };
        let mut known=self.collected.resources.fonts.get(id).map(|face|face.glyphs.keys().copied().collect::<BTreeSet<_>>()).unwrap_or_default();
        let mut glyphs=Vec::new();
        if let Some(codec)=self.codec(id) {
            let decoded=match text {Some(text)=>codec.encode(text).map(|bytes|codec.decode(&bytes)),None=>Some(codec.decode_codes(codes))};
            match decoded {
                Some(decoded)=>for glyph in decoded {
                    let shape=match (type3,glyph.glyph_id,codec.outline_units()) {
                        (false,Some(gid),Some(units)) if units>0 && known.insert(glyph.code)=>codec.glyph_outline(gid).map(|segments|outline(segments,f64::from(units))),
                        _=>None,
                    };
                    glyphs.push((glyph.code,PdfGlyph {width:glyph.width*unit,text:glyph.text,space:glyph.is_space_char,outline:shape}));
                },
                None=>for character in text.unwrap_or_default().chars() {
                    glyphs.push((0x8000_0000|character as u32,PdfGlyph {width:500.0,text:Some(character.to_string()),space:character==' ',outline:None}));
                },
            }
        }
        let face=self.collected.resources.fonts.entry(id.to_owned()).or_insert_with(||PdfFace {type3,vertical,glyphs:BTreeMap::new()});
        let mut out=Vec::with_capacity(glyphs.len());
        for (code,glyph) in glyphs {
            out.push(PdfArg::Number(f64::from(code)));
            face.glyphs.entry(code).or_insert(glyph);
        }
        PdfArg::List(out)
    }
    fn string(&mut self,font:&str,value:&PdfTextString)->PdfArg {
        match value {PdfTextString::Text {text}=>self.codes(font,Some(text),&[]),PdfTextString::Codes {codes}=>self.codes(font,None,codes)}
    }

    /// ✒️ One operator in PDF notation; the resources it names are collected on the way.
    fn convert(&mut self,op:&PdfOp,font:&mut String,fonts:&mut Vec<String>)->PdfOperator {
        let snapshot=self.snapshot;
        match op {
                PdfOp::Save=>{fonts.push(font.clone());operator("q",Vec::new())}
                PdfOp::Restore=>{if let Some(saved)=fonts.pop() {*font=saved;} operator("Q",Vec::new())}
                PdfOp::Transform {matrix}=>numbers("cm",matrix),
                PdfOp::SetLineWidth {width}=>numbers("w",&[*width]),
                PdfOp::SetLineCap {cap}=>numbers("J",&[match cap {PdfLineCap::Butt=>0.0,PdfLineCap::Round=>1.0,PdfLineCap::Square=>2.0}]),
                PdfOp::SetLineJoin {join}=>numbers("j",&[match join {PdfLineJoin::Miter=>0.0,PdfLineJoin::Round=>1.0,PdfLineJoin::Bevel=>2.0}]),
                PdfOp::SetMiterLimit {limit}=>numbers("M",&[*limit]),
                PdfOp::SetDash {array,phase}=>operator("d",vec![PdfArg::List(array.iter().copied().map(PdfArg::Number).collect()),PdfArg::Number(*phase)]),
                PdfOp::SetRenderingIntent {intent}=>named("ri",intent),
                PdfOp::SetFlatness {flatness}=>numbers("i",&[*flatness]),
                PdfOp::SetExtGState {name}=>{self.ext_g_state(name,font);named("gs",name)}
                PdfOp::MoveTo {x,y}=>numbers("m",&[*x,*y]),
                PdfOp::LineTo {x,y}=>numbers("l",&[*x,*y]),
                PdfOp::CurveTo {x1,y1,x2,y2,x3,y3}=>numbers("c",&[*x1,*y1,*x2,*y2,*x3,*y3]),
                PdfOp::CurveToInitial {x2,y2,x3,y3}=>numbers("v",&[*x2,*y2,*x3,*y3]),
                PdfOp::CurveToFinal {x1,y1,x3,y3}=>numbers("y",&[*x1,*y1,*x3,*y3]),
                PdfOp::ClosePath=>operator("h",Vec::new()),
                PdfOp::Rectangle {x,y,width,height}=>numbers("re",&[*x,*y,*width,*height]),
                PdfOp::Stroke=>operator("S",Vec::new()),
                PdfOp::CloseStroke=>operator("s",Vec::new()),
                PdfOp::Fill=>operator("f",Vec::new()),
                PdfOp::FillEvenOdd=>operator("f*",Vec::new()),
                PdfOp::FillStroke=>operator("B",Vec::new()),
                PdfOp::FillStrokeEvenOdd=>operator("B*",Vec::new()),
                PdfOp::CloseFillStroke=>operator("b",Vec::new()),
                PdfOp::CloseFillStrokeEvenOdd=>operator("b*",Vec::new()),
                PdfOp::EndPath=>operator("n",Vec::new()),
                PdfOp::Clip=>operator("W",Vec::new()),
                PdfOp::ClipEvenOdd=>operator("W*",Vec::new()),
                PdfOp::BeginText=>operator("BT",Vec::new()),
                PdfOp::EndText=>operator("ET",Vec::new()),
                PdfOp::SetCharSpacing {spacing}=>numbers("Tc",&[*spacing]),
                PdfOp::SetWordSpacing {spacing}=>numbers("Tw",&[*spacing]),
                PdfOp::SetHorizontalScale {scale}=>numbers("Tz",&[*scale]),
                PdfOp::SetLeading {leading}=>numbers("TL",&[*leading]),
                PdfOp::SetFont {name,size}=>{*font=name.clone();operator("Tf",vec![PdfArg::Name(name.clone()),PdfArg::Number(*size)])}
                PdfOp::SetTextRenderingMode {mode}=>numbers("Tr",&[f64::from(*mode)]),
                PdfOp::SetTextRise {rise}=>numbers("Ts",&[*rise]),
                PdfOp::MoveText {tx,ty}=>numbers("Td",&[*tx,*ty]),
                PdfOp::MoveTextSetLeading {tx,ty}=>numbers("TD",&[*tx,*ty]),
                PdfOp::SetTextMatrix {matrix}=>numbers("Tm",matrix),
                PdfOp::NextLine=>operator("T*",Vec::new()),
                PdfOp::ShowText {text}=>{let codes=self.string(font,text);operator("Tj",vec![codes])}
                PdfOp::ShowTextArray {items}=>{
                    let items=items.iter().map(|item|match item {
                        PdfTextArrayItem::Text {text}=>self.codes(font,Some(text),&[]),
                        PdfTextArrayItem::Codes {codes}=>self.codes(font,None,codes),
                        PdfTextArrayItem::Adjust {amount}=>PdfArg::Number(*amount),
                    }).collect();
                    operator("TJ",vec![PdfArg::List(items)])
                }
                PdfOp::NextLineShowText {text}=>{let codes=self.string(font,text);operator("'",vec![codes])}
                PdfOp::NextLineShowTextSpaced {word_spacing,char_spacing,text}=>{let codes=self.string(font,text);operator("\"",vec![PdfArg::Number(*word_spacing),PdfArg::Number(*char_spacing),codes])}
                PdfOp::SetGlyphWidth {..}=>operator("d0",Vec::new()),
                PdfOp::SetGlyphWidthAndBox {..}=>operator("d1",Vec::new()),
                PdfOp::SetStrokeColorSpace {name}|PdfOp::SetFillColorSpace {name}=>{
                    if let Some(entry)=snapshot.color_spaces.iter().find(|entry|entry.name==*name).filter(|_|!self.collected.resources.color_spaces.contains_key(name)) {
                        let converted=self.space(&entry.color_space);
                        self.collected.resources.color_spaces.insert(name.clone(),converted);
                    }
                    named(if matches!(op,PdfOp::SetStrokeColorSpace {..}) {"CS"} else {"cs"},name)
                }
                PdfOp::SetStrokeColor {components}=>colour("SC",components,None),
                PdfOp::SetFillColor {components}=>colour("sc",components,None),
                PdfOp::SetStrokeColorN {components,pattern}|PdfOp::SetFillColorN {components,pattern}=>{
                    if let Some(name)=pattern {self.pattern(name);}
                    colour(if matches!(op,PdfOp::SetStrokeColorN {..}) {"SCN"} else {"scn"},components,pattern.as_ref())
                }
                PdfOp::SetStrokeGray {gray}=>numbers("G",&[*gray]),
                PdfOp::SetFillGray {gray}=>numbers("g",&[*gray]),
                PdfOp::SetStrokeRgb {r,g,b}=>numbers("RG",&[*r,*g,*b]),
                PdfOp::SetFillRgb {r,g,b}=>numbers("rg",&[*r,*g,*b]),
                PdfOp::SetStrokeCmyk {c,m,y,k}=>numbers("K",&[*c,*m,*y,*k]),
                PdfOp::SetFillCmyk {c,m,y,k}=>numbers("k",&[*c,*m,*y,*k]),
                PdfOp::PaintShading {name}=>{self.shading(name);named("sh",name)}
                PdfOp::PaintXObject {name}=>{
                    if snapshot.form(name).is_none() {self.image(name);}
                    named("Do",name)
                }
                PdfOp::InlineImage {image}=>{
                    self.collected.inline+=1;
                    let name=format!("inline.{}",self.collected.inline);
                    let (data,encoding)=self.raster_body(&image.body);
                    let color_space=image.color_space.as_ref().map(|source|self.space(source));
                    self.collected.resources.images.insert(name.clone(),PdfRaster {width:image.width,height:image.height,bits:image.bits_per_component,color_space,image_mask:image.image_mask,decode:image.decode.clone(),data,encoding,..Default::default()});
                    named("BI",&name)
                }
                PdfOp::MarkedContentPoint {..}|PdfOp::MarkedContentPointWithProperties {..}=>operator("MP",Vec::new()),
                PdfOp::BeginMarkedContent {tag}=>named("BMC",tag),
                PdfOp::BeginMarkedContentWithProperties {tag,properties}=>match properties {
                    PdfPropertyList::Named {name}=>{
                        if let Some(entry)=snapshot.properties.iter().find(|entry|entry.name==*name).filter(|_|!self.collected.resources.properties.contains_key(name)) {
                            let value=|key:&str|entry.entries.iter().find(|entry|entry.key==key).and_then(|entry|entry.value.as_name());
                            let property=PdfProperty {ocg:value("OCG").map(str::to_owned),membership:value("Type")==Some("OCMD")};
                            if let Some(group)=&property.ocg {self.group(group);}
                            self.collected.resources.properties.insert(name.clone(),property);
                        }
                        operator("BDC",vec![PdfArg::Name(tag.clone()),PdfArg::Name(name.clone())])
                    }
                    PdfPropertyList::Inline {..}=>operator("BDC",vec![PdfArg::Name(tag.clone())]),
                },
                PdfOp::EndMarkedContent=>operator("EMC",Vec::new()),
                PdfOp::BeginCompatibility=>operator("BX",Vec::new()),
                PdfOp::EndCompatibility=>operator("EX",Vec::new()),
                PdfOp::Unknown {operator:name,..}=>operator(name,Vec::new()),
        }
    }
}

/// ⏳️ The conversion of one page of a decoded document, resumable between operators.
pub struct PdfPageMapping {snapshot:std::sync::Arc<PdfSnapshot>,number:usize,sources:Vec<Source>,collected:Collected,operators:Vec<PdfOperator>}

impl PdfPageMapping {
    /// 📄️ Admits the 1-based `page`, the first page when none is chosen.
    pub fn new(snapshot:impl Into<std::sync::Arc<PdfSnapshot>>,page:Option<usize>)->Result<Self,PdfRefusal> {
        let snapshot:std::sync::Arc<PdfSnapshot>=snapshot.into();
        if snapshot.encryption.is_some() {return Err(PdfRefusal::Encrypted);}
        let number=page.unwrap_or(1);
        if number==0 || number>snapshot.pages.len() {return Err(PdfRefusal::PageOutOfRange);}
        Ok(Self {snapshot,number,sources:vec![Source {form:None,at:0,font:String::new(),saved:Vec::new(),out:Vec::new()}],collected:Collected::default(),operators:Vec::new()})
    }

    /// ⏭️ Converts at most `maximum` operators; `true` once the page and its forms are done.
    pub fn advance(&mut self,maximum:usize)->Result<bool,PdfRefusal> {
        let snapshot=&*self.snapshot;
        let Some(page)=snapshot.pages.get(self.number-1) else {return Err(PdfRefusal::PageOutOfRange);};
        let mut walk=Walk {snapshot,artifacts:NativePdfArtifactResources::from_objects(&snapshot.objects),collected:&mut self.collected};
        for _ in 0..maximum {
            let depth=self.sources.len();
            let Some(source)=self.sources.last_mut() else {break;};
            let op=match &source.form {None=>page.content.get(source.at),Some(id)=>snapshot.form(id).and_then(|form|form.content.get(source.at))};
            let Some(op)=op else {
                if let Some(done)=self.sources.pop() {
                    match done.form {Some(id)=>walk.leave(&id,done.out),None=>self.operators=done.out}
                }
                continue;
            };
            source.at+=1;
            walk.collected.converted+=1;
            if walk.collected.converted>OPERATORS {return Err(PdfRefusal::TooManyOperators);}
            let converted=walk.convert(op,&mut source.font,&mut source.saved);
            source.out.push(converted);
            if let PdfOp::PaintXObject {name}=op {
                if let Some(child)=walk.enter(name,&source.font,depth) {self.sources.push(child);}
            }
        }
        Ok(self.sources.is_empty())
    }

    /// 📤️ The finished page program.
    pub fn finish(self)->Result<PdfPageProgram,PdfRefusal> {
        if !self.sources.is_empty() {return Err(PdfRefusal::Unavailable);}
        let Some(source)=self.snapshot.pages.get(self.number-1) else {return Err(PdfRefusal::PageOutOfRange);};
        Ok(PdfPageProgram {pages:self.snapshot.pages.len(),page:self.number,encrypted:false,title:self.snapshot.info.title.clone(),media_box:source.media_box,crop_box:source.crop_box,rotate:source.rotate,user_unit:source.user_unit.unwrap_or(1.0),annotations:source.annotations.len(),group:source.group.as_ref().map_or_else(PdfPageGroup::default,|group|PdfPageGroup {isolated:group.isolated,knockout:group.knockout}),operators:self.operators,resources:self.collected.resources})
    }
}

/// 📥️ Reads PDF bytes through the `stdio.pdf` reader, for the IO deserializer and tests; the command reads resumably. The typed decode is one call, `checkpoint` runs between the mapping turns.
pub fn read_pdf_page_program(bytes:&[u8],page:Option<usize>,mut checkpoint:impl FnMut()->Result<(),PdfRefusal>)->Result<PdfPageProgram,PdfRefusal> {
    let snapshot=decode_pdf(bytes).map_err(|error|if error.to_string().contains("encrypt") {PdfRefusal::Encrypted} else {PdfRefusal::Unreadable})?;
    let mut mapping=PdfPageMapping::new(snapshot,page)?;
    while !mapping.advance(64)? {checkpoint()?;}
    mapping.finish()
}
