//! 🧫️ Shared glyph scenes retain authored semantic owners and match independent font contours.
use semio_s_artifact_draw_drawing_scene::preparation::testkit::{effect_turn, physical_turn};
#[allow(unused_imports)] use {semio_s_artifact_draw_drawing_scene::{booleans::*,identity::*,preparation::*,raster::*,retirement::*,text::*,trace::*,view::*},semio_s_artifact_draw_drawing_scene_paint::{*,picking::*,placement::*}};
#[allow(unused_imports)] use semio_s_artifact_draw_drawing_model::fill_rule::FillRule;
use semio_framework_2d_text_font_catalog::FONT_SOURCES;
use semio_framework_test_fixtures::fixture_text;
use semio_framework_value_persistent::work::RetainedWorkLedger;

#[allow(unused_imports)] use semio_s_artifact_draw_drawing_model::PathSegment;
#[allow(unused_imports)] use semio_s_artifact_draw_drawing_scene::preparation::{DocumentScenePlan, DocumentSceneContent, DocumentSceneError};
#[allow(unused_imports)] use semio_framework_value::retirement::{RetireOwned, RetirementCursor};
#[allow(unused_imports)] use semio_framework_value_persistent::list::PagedList;
#[allow(unused_imports)] use semio_s_artifact_draw_drawing_scene::text::*;
use semio_s_artifact_draw_drawing_model::FillStyle;
use semio_s_artifact_draw_drawing_scene::preparation::DocumentSceneNode;
use semio_framework_value::{retirement::controlled::ControlledRetirement,retained_clone::RetainedCloneGrant};
fn close<T:RetireOwned>(value:T){let mut owner=ControlledRetirement::new(value).unwrap_or_else(|(error,_)|panic!("{error}"));let mut denied=[false;5];for _ in 0..2_000_000{if owner.terminal_is_empty(){break;}let copy=owner.next_copy_byte_demand().unwrap();let release=owner.next_release_byte_demand().unwrap();let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:copy,maximum_capacity_bytes:owner.next_capacity_byte_demand(if copy==0{release}else{copy}).unwrap(),maximum_release_bytes:release,maximum_depth:owner.next_depth_demand().unwrap()};for axis in 0..5{let mut under=grant;let field=match axis{0=>&mut under.maximum_items,1=>&mut under.maximum_copy_bytes,2=>&mut under.maximum_capacity_bytes,3=>&mut under.maximum_release_bytes,_=>&mut under.maximum_depth};if denied[axis]||*field==0{continue;}*field-=1;let(result,physical)=semio_framework_trace::observe_heap_allocations_on_this_thread(||physical_turn(under, |effect| owner.step(under.maximum_copy_bytes, effect)));let zero=result;assert!(!physical.overflowed);assert_eq!((physical.requested_bytes,physical.released_bytes),(0,0));assert_eq!(zero.progress(),Default::default());denied[axis]=true;}let(step,physical)=semio_framework_trace::observe_heap_allocations_on_this_thread(||physical_turn(grant, |effect| owner.step(grant.maximum_copy_bytes, effect)));assert!(!physical.overflowed);assert!(step.progress().fits(grant));assert_eq!(physical.requested_bytes,step.progress().retained_capacity_bytes);assert_eq!(physical.released_bytes,step.progress().released_bytes);}assert!(owner.terminal_is_empty());assert!(denied[3],"genuine release denial must execute");let(_,physical)=semio_framework_trace::observe_heap_allocations_on_this_thread(||drop(owner));assert_eq!((physical.requested_bytes,physical.released_bytes),(0,0));}
fn plan(row:&serde_json::Value)->DocumentScenePlan{DocumentScenePlan{assets:Vec::new(),nodes:vec![DocumentSceneNode{source_path:vec![0],locked_ancestors:0,id:row["name"].as_str().unwrap().into(),groups:Vec::new(),transform:serde_json::from_value(row["transform"].clone()).unwrap(),opacity:1.0,blend_mode:"normal".into(),visible:true,content:DocumentSceneContent::Text{path:None,font_family:semio_s_artifact_draw_drawing_model::font_family::DrawingFontFamily::parse(row["fontFamily"].as_str().unwrap()).unwrap(),content:row["content"].as_str().unwrap().into(),x:row["x"].as_f64().unwrap(),y:row["y"].as_f64().unwrap(),size:row["size"].as_f64().unwrap(),fill_rule:FillRule::Nonzero,fill:Some(serde_json::from_value::<FillStyle>(row["fill"].clone()).unwrap()),stroke:None,typography:None}}]}}
struct Oracle<'a>{path:&'a mut tiny_skia::PathBuilder,origin:[f64;2],scale:f64}
struct Count(usize);
impl ttf_parser::OutlineBuilder for Count{fn move_to(&mut self,_:f32,_:f32){self.0+=1;}fn line_to(&mut self,_:f32,_:f32){self.0+=1;}fn quad_to(&mut self,_:f32,_:f32,_:f32,_:f32){self.0+=1;}fn curve_to(&mut self,_:f32,_:f32,_:f32,_:f32,_:f32,_:f32){self.0+=1;}fn close(&mut self){self.0+=1;}}
#[test]
fn document_text_aggregate_segments_refuse_partial_scene_publication(){let contract:serde_json::Value=serde_json::from_str(fixture_text!("../../../../../../🧪️tests/🧫️fixtures/🎬️scene/🔤️text/📏️limits/🔣️.json")).unwrap();let rows:serde_json::Value=serde_json::from_str(fixture_text!("../../../../../../🧪️tests/🧫️fixtures/🎬️scene/🔤️text/🔣️.json")).unwrap();let mut row=rows[0].clone();let text=contract["content"].as_str().unwrap().repeat(contract["repetitions"].as_u64().unwrap()as usize);row["content"]=text.clone().into();let font=FONT_SOURCES.iter().find(|source|source.family=="Anta"&&source.id=="latin").unwrap();let parser=ttf_parser::Face::parse(font.bytes.0,0).unwrap();let mut count=Count(0);for scalar in text.chars(){parser.outline_glyph(parser.glyph_index(scalar).unwrap(),&mut count);}let nodes=contract["nodes"].as_u64().unwrap()as usize;let limit=contract["maxSegments"].as_u64().unwrap()as usize;assert!(count.0<limit);assert!(count.0*nodes>limit);let mut source=DocumentScenePlan{assets:Vec::new(),nodes:Vec::new()};for _ in 0..nodes{source.nodes.extend(plan(&row).nodes);}let mut job=DocumentTextJob::new(source,1000000000);let mut published=0;loop{match text_turn(&mut job,1){Ok(progress)=>{assert!(!progress.done,"Aggregate scene overflow must refuse");published=progress.nodes;},Err(error)=>{assert!(error.to_string().contains("Text scene segment limit exceeded"));break;}}}assert!(published>0);assert!(published<nodes);assert!(job.result().is_err());let(retirement,output)=job.into_retirement();assert!(output.is_none());close(retirement);}
impl Oracle<'_>{fn map(&self,x:f32,y:f32)->[f32;2]{[(self.origin[0]+f64::from(x)*self.scale)as f32,(self.origin[1]-f64::from(y)*self.scale)as f32]}}
impl ttf_parser::OutlineBuilder for Oracle<'_>{fn move_to(&mut self,x:f32,y:f32){let p=self.map(x,y);self.path.move_to(p[0],p[1]);}fn line_to(&mut self,x:f32,y:f32){let p=self.map(x,y);self.path.line_to(p[0],p[1]);}fn quad_to(&mut self,a:f32,b:f32,x:f32,y:f32){let c=self.map(a,b);let p=self.map(x,y);self.path.quad_to(c[0],c[1],p[0],p[1]);}fn curve_to(&mut self,a:f32,b:f32,c:f32,d:f32,x:f32,y:f32){let a=self.map(a,b);let b=self.map(c,d);let p=self.map(x,y);self.path.cubic_to(a[0],a[1],b[0],b[1],p[0],p[1]);}fn close(&mut self){self.path.close();}}
fn render(path:Option<tiny_skia::Path>,row:&serde_json::Value)->tiny_skia::Pixmap{let mut pixels=tiny_skia::Pixmap::new(row["width"].as_u64().unwrap()as u32,row["height"].as_u64().unwrap()as u32).unwrap();let matrix:[f64;6]=serde_json::from_value(row["transform"].clone()).unwrap();if let Some(path)=path{pixels.fill_path(&path,&tiny_skia::Paint::default(),tiny_skia::FillRule::Winding,tiny_skia::Transform::from_row(matrix[0]as f32,matrix[1]as f32,matrix[2]as f32,matrix[3]as f32,matrix[4]as f32,matrix[5]as f32),None);}pixels}
#[test]
fn document_text_shared_original_glyphs_match_independent_contours(){let rows:serde_json::Value=serde_json::from_str(fixture_text!("../../../../../../🧪️tests/🧫️fixtures/🎬️scene/🔤️text/🔣️.json")).unwrap();for row in rows.as_array().unwrap(){let family=semio_s_artifact_draw_drawing_model::font_family::DrawingFontFamily::parse(row["fontFamily"].as_str().unwrap()).unwrap();let source=FONT_SOURCES.iter().find(|source|source.family==family.catalog_family()&&if let Some(id)=row["oracleFace"].as_str(){source.id==id}else{row["content"].as_str().unwrap().chars().filter(|scalar|!matches!(scalar,'\r'|'\n')).all(|scalar|ttf_parser::Face::parse(source.bytes.0,0).unwrap().glyph_index(scalar).is_some())}).unwrap().bytes.0;let parser=ttf_parser::Face::parse(source,0).unwrap();let shaper=rustybuzz::Face::from_slice(source,0).unwrap();let text=row["oracleText"].as_str().unwrap_or(row["content"].as_str().unwrap()).replace("\r\n","\n").replace('\r',"\n");let size=row["size"].as_f64().unwrap();let scale=size/f64::from(parser.units_per_em());let mut reference=tiny_skia::PathBuilder::new();for(line,text)in text.split('\n').enumerate(){let mut buffer=rustybuzz::UnicodeBuffer::new();buffer.push_str(text);buffer.guess_segment_properties();if row["oracleDirection"].as_str()==Some("rtl"){buffer.set_direction(rustybuzz::Direction::RightToLeft);}let shaped=rustybuzz::shape(&shaper,&[],buffer);let mut x=row["x"].as_f64().unwrap();let y=row["y"].as_f64().unwrap()+size+line as f64*size*1.2;for(info,position)in shaped.glyph_infos().iter().zip(shaped.glyph_positions()){parser.outline_glyph(ttf_parser::GlyphId(info.glyph_id as u16),&mut Oracle{path:&mut reference,origin:[x+f64::from(position.x_offset)*scale,y-f64::from(position.y_offset)*scale],scale});x+=f64::from(position.x_advance)*scale;}}let expected=render(reference.finish(),row);for grant in [1,7,4096]{let input=plan(row);let DocumentSceneContent::Text{content,..}=&input.nodes[0].content else{panic!()};let pointer=content.as_ptr();let mut job=DocumentTextJob::new(input,1000000000);let mut work=0;while !job.result().is_ok(){let progress=text_turn(&mut job,grant).unwrap();assert!(progress.work-work<=grant as u64);work=progress.work;}let(mut retirement,output)=job.into_retirement();let output=output.unwrap();let DocumentSceneContent::Glyphs{content,segments,..}=&output.nodes[0].content else{panic!("resolved glyph path required")};assert_eq!(content.as_ptr(),pointer);assert_eq!(content,row["content"].as_str().unwrap());let views=semio_s_artifact_draw_drawing_scene::view::nodes(&output,None).unwrap();assert_eq!(views[0].segments.as_ptr(),segments.as_ptr());assert!(views[0].bounds().is_some());let mut actual=tiny_skia::PathBuilder::new();for segment in segments{match segment{PathSegment::Move{to}=>actual.move_to(to[0]as f32,to[1]as f32),PathSegment::Line{to}=>actual.line_to(to[0]as f32,to[1]as f32),PathSegment::Quad{ctrl,to}=>actual.quad_to(ctrl[0]as f32,ctrl[1]as f32,to[0]as f32,to[1]as f32),PathSegment::Close=>actual.close(),_=>panic!("true quadratic glyph required")}}let actual=render(actual.finish(),row);assert!(actual.data().iter().zip(expected.data()).all(|(a,b)|a.abs_diff(*b)<=1));semio_s_artifact_draw_drawing_scene::draw_scene_physical_close!(retirement,1);close(retirement);close(output);}}}
#[test]
fn document_text_cancelled_public_phases_keep_original_private_owners(){let rows:serde_json::Value=serde_json::from_str(fixture_text!("../../../../../../🧪️tests/🧫️fixtures/🎬️scene/🔤️text/🔣️.json")).unwrap();for phase in ["nodes","fonts","run","geometryAdmission","geometry","publishing","complete"]{let mut job=DocumentTextJob::new(plan(&rows[0]),1000000000);for _ in 0..1_000_000{let progress=text_turn(&mut job,1).unwrap();if progress.phase==phase{break;}}job.cancel();assert!(job.result().is_err());let(retirement,output)=job.into_retirement();assert!(output.is_none());close(retirement);}}


fn text_grant(job:&DocumentTextJob,items:usize)->RetainedCloneGrant{let d=job.next_work_demand();RetainedCloneGrant{maximum_items:items,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth}}
fn text_observe(job:&mut DocumentTextJob,items:usize,work:&mut RetainedWorkLedger, effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<DocumentTextProgress,DocumentSceneError>{let before=work.receipt();let (result,physical)=semio_framework_trace::observe_heap_allocations_on_this_thread(||job.advance(items,work,effect));let used=work.receipt();assert!(!physical.overflowed);assert_eq!(physical.requested_bytes,used.retained_capacity_bytes-before.retained_capacity_bytes,"text turn {result:?}, next demand {:?}",job.next_work_demand());assert_eq!(physical.released_bytes,used.released_bytes-before.released_bytes,"text turn {result:?}, next demand {:?}",job.next_work_demand());assert!(job.last_turn_work()<=items as u64);result}
fn text_turn(job:&mut DocumentTextJob,items:usize)->Result<DocumentTextProgress,DocumentSceneError>{let grant=text_grant(job,items);let mut work=RetainedWorkLedger::new(grant);let result=effect_turn(grant,|effect|text_observe(job,items,&mut work,effect));assert!(work.receipt().fits(grant));result}
#[path="work.rs"]
mod work;

/// 📐️ Wrapped, aligned and spaced lines shift the plain glyph outlines by the advances an independent parser states.
#[test]
fn document_text_typography_wraps_aligns_and_spaces_lines(){
 let law:serde_json::Value=serde_json::from_str(fixture_text!("../../../../../../🧪️tests/🧫️fixtures/🎬️scene/🔤️text/📐️layout/🔣️.json")).unwrap();
 let font=FONT_SOURCES.iter().find(|source|source.family=="Share Tech Mono"&&source.id=="latin").unwrap();let parser=ttf_parser::Face::parse(font.bytes.0,0).unwrap();
 let (size,x,y)=(law["size"].as_f64().unwrap(),law["x"].as_f64().unwrap(),law["y"].as_f64().unwrap());
 let advance=f64::from(parser.glyph_hor_advance(parser.glyph_index(' ').unwrap()).unwrap())*size/f64::from(parser.units_per_em());
 for row in law["cases"].as_array().unwrap(){
  let typography=semio_s_artifact_draw_drawing_model::typography::DrawingTextTypography{align:Some(semio_s_artifact_draw_drawing_model::typography::TextAlignment::parse(row["align"].as_str().unwrap()).unwrap()),box_width:row["columns"].as_f64().map(|columns|columns*(advance+row["letterSpacing"].as_f64().unwrap())+0.01),line_height:Some(row["lineHeight"].as_f64().unwrap()),letter_spacing:Some(row["letterSpacing"].as_f64().unwrap()),italic:None,weight:None};
  let content=row["content"].as_str().unwrap();
  let mut job=DocumentTextJob::new(DocumentScenePlan{assets:Vec::new(),nodes:vec![DocumentSceneNode{source_path:vec![0],locked_ancestors:0,id:"text".into(),groups:Vec::new(),transform:[1.0,0.0,0.0,1.0,0.0,0.0],opacity:1.0,blend_mode:"normal".into(),visible:true,content:DocumentSceneContent::Text{content:content.into(),x,y,size,font_family:semio_s_artifact_draw_drawing_model::font_family::DrawingFontFamily::parse(law["family"].as_str().unwrap()).unwrap(),typography:Some(typography),path:None,fill_rule:FillRule::Nonzero,fill:None,stroke:None}}]},1000000000);
  for _ in 0..4_000_000{if text_turn(&mut job,1).unwrap().done{break;}}
  let (retirement,output)=job.into_retirement();let output=output.expect("completed text scene");
  let DocumentSceneContent::Glyphs{lines,segments,..}=&output.nodes[0].content else{panic!("unresolved text")};
  let resolved:Vec<&str>=lines.iter().map(|[start,end]|content[*start..*end].trim_end()).collect();
  let expected:Vec<&str>=row["lines"].as_array().unwrap().iter().map(|line|line.as_str().unwrap()).collect();
  assert_eq!(resolved,expected,"{}",row["name"]);
  let spacing=row["letterSpacing"].as_f64().unwrap();
  let left=segments.iter().take_while(|segment|!matches!(segment,PathSegment::Close)).filter_map(|segment|match segment{PathSegment::Move{to}|PathSegment::Line{to}|PathSegment::Quad{to,..}=>Some(to[0]),_=>None}).fold(f64::INFINITY,f64::min);
  let bounds=parser.glyph_bounding_box(parser.glyph_index(expected[0].chars().next().unwrap()).unwrap()).unwrap();
  let width=expected[0].chars().count() as f64*(advance+spacing);let factor=typography.alignment().factor();
  let origin=x+typography.box_width.map_or(-width*factor,|limit|(limit-width)*factor);
  let lsb=f64::from(bounds.x_min)*size/f64::from(parser.units_per_em());
  assert!((left-(origin+lsb)).abs()<1e-3,"{}: {left} {}",row["name"],origin+lsb);
  close(retirement);close(output);
 }
}

/// 📍️ Line offsets of the glyph scene are UTF-8 byte offsets of the authored source.
#[test]
fn document_text_line_offsets_address_utf8_source(){
 let law:serde_json::Value=serde_json::from_str(fixture_text!("../../../../../../🧪️tests/🧫️fixtures/🎬️scene/🔤️text/📐️layout/🔣️.json")).unwrap();
 for row in law["offsets"].as_array().unwrap(){
  let typography=semio_s_artifact_draw_drawing_model::typography::DrawingTextTypography{align:Some(semio_s_artifact_draw_drawing_model::typography::TextAlignment::Center),..Default::default()};
  let mut job=DocumentTextJob::new(DocumentScenePlan{assets:Vec::new(),nodes:vec![DocumentSceneNode{source_path:vec![0],locked_ancestors:0,id:"text".into(),groups:Vec::new(),transform:[1.0,0.0,0.0,1.0,0.0,0.0],opacity:1.0,blend_mode:"normal".into(),visible:true,content:DocumentSceneContent::Text{content:row["content"].as_str().unwrap().into(),x:0.0,y:0.0,size:20.0,font_family:semio_s_artifact_draw_drawing_model::font_family::DrawingFontFamily::parse(row["family"].as_str().unwrap()).unwrap(),typography:Some(typography),path:None,fill_rule:FillRule::Nonzero,fill:None,stroke:None}}]},1000000000);
  for _ in 0..4_000_000{if text_turn(&mut job,1).unwrap().done{break;}}
  let (retirement,output)=job.into_retirement();let output=output.expect("completed text scene");
  let DocumentSceneContent::Glyphs{lines,..}=&output.nodes[0].content else{panic!("unresolved text")};
  assert_eq!(*lines,serde_json::from_value::<Vec<[usize;2]>>(row["utf8"].clone()).unwrap(),"{}",row["name"]);
  close(retirement);close(output);
 }
}

/// 📏️ A text without any glyph keeps the zero-area caret an independent parser's font metrics state.
#[test]
fn document_text_blank_lines_keep_a_caret_from_font_metrics(){
 let law:serde_json::Value=serde_json::from_str(fixture_text!("../../../../../../🧪️tests/🧫️fixtures/🎬️scene/🔤️text/📐️layout/🔣️.json")).unwrap();
 let font=FONT_SOURCES.iter().find(|source|source.family=="Share Tech Mono"&&source.id=="latin").unwrap();let parser=ttf_parser::Face::parse(font.bytes.0,0).unwrap();
 let (size,x,y)=(law["size"].as_f64().unwrap(),law["x"].as_f64().unwrap(),law["y"].as_f64().unwrap());
 let scale=size/f64::from(parser.units_per_em());
 for row in law["blank"].as_array().unwrap(){
  let mut job=DocumentTextJob::new(DocumentScenePlan{assets:Vec::new(),nodes:vec![DocumentSceneNode{source_path:vec![0],locked_ancestors:0,id:"text".into(),groups:Vec::new(),transform:[1.0,0.0,0.0,1.0,0.0,0.0],opacity:1.0,blend_mode:"normal".into(),visible:true,content:DocumentSceneContent::Text{content:row["content"].as_str().unwrap().into(),x,y,size,font_family:semio_s_artifact_draw_drawing_model::font_family::DrawingFontFamily::ShareTechMono,typography:None,path:None,fill_rule:FillRule::Nonzero,fill:None,stroke:None}}]},1000000000);
  for _ in 0..4_000_000{if text_turn(&mut job,1).unwrap().done{break;}}
  let (retirement,output)=job.into_retirement();let output=output.expect("completed text scene");
  let DocumentSceneContent::Glyphs{segments,..}=&output.nodes[0].content else{panic!("unresolved text")};
  let baseline=y+size;
  let bottom=baseline+(row["lines"].as_f64().unwrap()-1.0)*1.2*size-f64::from(parser.descender())*scale;
  assert_eq!(*segments,vec![PathSegment::Move{to:[x,baseline-f64::from(parser.ascender())*scale]},PathSegment::Line{to:[x,bottom]},PathSegment::Close],"{}",row["name"]);
  close(retirement);close(output);
 }
}

/// 🧵️ On a horizontal path the glyphs are the straight layout shifted by the start offset onto the path; without the referenced layer they stay straight.
#[test]
fn document_text_follows_a_referenced_path_and_stays_straight_without_it(){
 let law:serde_json::Value=serde_json::from_str(fixture_text!("../../../../../../🧪️tests/🧫️fixtures/🎬️scene/🔤️text/📐️layout/🔣️.json")).unwrap();
 let (size,x,y)=(law["size"].as_f64().unwrap(),law["x"].as_f64().unwrap(),law["y"].as_f64().unwrap());
 let row=&law["path"];let number=|value:&serde_json::Value|value.as_f64().unwrap();
 let glyphs=|path:Option<semio_s_artifact_draw_drawing_scene::preparation::SceneTextPath>,guide:bool|->Vec<PathSegment>{
  let node=|id:&str,content|DocumentSceneNode{source_path:vec![0],locked_ancestors:0,id:id.into(),groups:Vec::new(),transform:[1.0,0.0,0.0,1.0,0.0,0.0],opacity:1.0,blend_mode:"normal".into(),visible:true,content};
  let mut nodes=vec![node("text",DocumentSceneContent::Text{content:row["content"].as_str().unwrap().into(),x,y,size,font_family:semio_s_artifact_draw_drawing_model::font_family::DrawingFontFamily::ShareTechMono,typography:None,path,fill_rule:FillRule::Nonzero,fill:None,stroke:None})];
  if guide{nodes.push(node("guide",DocumentSceneContent::Path{segments:vec![PathSegment::Move{to:[number(&row["from"][0]),number(&row["from"][1])]},PathSegment::Line{to:[number(&row["to"][0]),number(&row["to"][1])]}],fill_rule:FillRule::Nonzero,fill:None,stroke:None}));}
  let mut job=DocumentTextJob::new(DocumentScenePlan{assets:Vec::new(),nodes},1000000000);
  for _ in 0..4_000_000{if text_turn(&mut job,1).unwrap().done{break;}}
  let (retirement,output)=job.into_retirement();let output=output.expect("completed text scene");
  let DocumentSceneContent::Glyphs{segments,..}=&output.nodes[0].content else{panic!("unresolved text")};
  let segments=segments.clone();close(retirement);close(output);segments
 };
 let follow=Some(semio_s_artifact_draw_drawing_scene::preparation::SceneTextPath{layer_id:"guide".into(),start_offset:number(&row["startOffset"]),side:semio_s_artifact_draw_drawing_model::text_path::DrawingTextPathSide::Left,matrix:[1.0,0.0,0.0,1.0,0.0,0.0],segments:Vec::new()});
 let straight=glyphs(None,true);
 assert_eq!(glyphs(follow.clone(),false),straight);
 let followed=glyphs(follow,true);
 let shift=[number(&row["from"][0])+number(&row["startOffset"])-x,number(&row["from"][1])-(y+size)];
 let points=|segments:&[PathSegment]|segments.iter().flat_map(|segment|match *segment{PathSegment::Move{to}|PathSegment::Line{to}=>vec![to],PathSegment::Quad{ctrl,to}=>vec![ctrl,to],PathSegment::Cubic{ctrl1,ctrl2,to}=>vec![ctrl1,ctrl2,to],_=>Vec::new()}).collect::<Vec<_>>();
 let (expected,actual)=(points(&straight),points(&followed));
 assert!(!expected.is_empty());assert_eq!(expected.len(),actual.len());
 for (before,after) in expected.iter().zip(actual){for axis in 0..2{assert!((before[axis]+shift[axis]-after[axis]).abs()<number(&row["tolerance"]));}}
}

/// 🧵️ The sampled baseline stands glyphs where an independent curve library states on an ellipse, a cubic and a closed path.
#[test]
fn document_text_path_sampling_places_glyphs_like_an_independent_curve_library(){
 use semio_s_artifact_draw_drawing_model::text_path::{measure_vertex,DrawingTextPath,DrawingTextPathSide,GlyphPlacement};
 let law:serde_json::Value=serde_json::from_str(fixture_text!("../../../../../📝️text/🧵️path/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
 let law=&law["curves"];
 let point=|value:&serde_json::Value|->[f64;2]{[value[0].as_f64().unwrap(),value[1].as_f64().unwrap()]};
 let segment=|row:&serde_json::Value|match row["kind"].as_str().unwrap(){
  "move"=>PathSegment::Move{to:point(&row["to"])},
  "line"=>PathSegment::Line{to:point(&row["to"])},
  "cubic"=>PathSegment::Cubic{ctrl1:point(&row["ctrl1"]),ctrl2:point(&row["ctrl2"]),to:point(&row["to"])},
  "arc"=>PathSegment::Arc{rx:row["rx"].as_f64().unwrap(),ry:row["ry"].as_f64().unwrap(),rotation:row["rotation"].as_f64().unwrap(),large_arc:row["largeArc"].as_bool().unwrap(),sweep:row["sweep"].as_bool().unwrap(),to:point(&row["to"])},
  _=>PathSegment::Close,
 };
 let baseline=point(&law["baseline"]);
 for row in law["cases"].as_array().unwrap(){
  let (mut line,mut pen,mut start)=(Vec::new(),[0.0,0.0],[0.0,0.0]);
  for piece in law["paths"][row["path"].as_str().unwrap()].as_array().unwrap(){
   let piece=segment(piece);let mut at=0;
   loop{let(pieces,to,tangent,jump)=path_pieces(&piece,pen,start,at);let vertex=measure_vertex(&line,to,jump,tangent);line.push(vertex);at+=1;if at>=pieces{pen=match piece{PathSegment::Close=>start,_=>to};if matches!(piece,PathSegment::Move{..}){start=to;}break;}}
  }
  let path=DrawingTextPath{layer_id:"path".into(),start_offset:row["startOffset"].as_f64().unwrap(),side:DrawingTextPathSide::parse(row["side"].as_str().unwrap()).unwrap()};
  for (glyph,expected) in law["glyphs"].as_array().unwrap().iter().zip(row["placements"].as_array().unwrap()){
   let [x,advance]=point(glyph);let placement=GlyphPlacement::on(&line,&path,baseline,x,advance);
   let Some(values)=expected.as_array()else{assert!(placement.is_none(),"{}",row["name"]);continue;};
   let placement=placement.unwrap();let at=placement.apply([x+advance/2.0,baseline[1]]);let along=placement.apply([x+advance/2.0+1.0,baseline[1]]);
   let values:Vec<f64>=values.iter().map(|value|value.as_f64().unwrap()).collect();
   for axis in 0..2{
    assert!((at[axis]-values[axis]).abs()<law["pointTolerance"].as_f64().unwrap(),"{}: {at:?} {values:?}",row["name"]);
    assert!((along[axis]-at[axis]-values[axis+2]).abs()<law["tangentTolerance"].as_f64().unwrap(),"{}: tangent {values:?}",row["name"]);
   }
  }
 }
}

/// 🧵️ The layout a start-offset drag paints is the glyph scene the released reference resolves to.
#[test]
fn a_dragged_start_offset_paints_the_glyphs_the_commit_resolves_to(){
 use semio_s_artifact_draw_drawing_model::text_path::{DrawingTextPath,DrawingTextPathSide};
 let baseline=vec![PathSegment::Move{to:[0.0,50.0]},PathSegment::Cubic{ctrl1:[0.0,150.0],ctrl2:[200.0,150.0],to:[200.0,50.0]}];
 let node=|id:&str,content:DocumentSceneContent|DocumentSceneNode{source_path:vec![0],locked_ancestors:0,id:id.into(),groups:Vec::new(),transform:[1.0,0.0,0.0,1.0,0.0,0.0],opacity:1.0,blend_mode:"normal".into(),visible:true,content};
 let reference=semio_s_artifact_draw_drawing_scene::preparation::SceneTextPath{layer_id:"base".into(),start_offset:30.0,side:DrawingTextPathSide::Left,matrix:[1.0,0.0,0.0,1.0,0.0,0.0],segments:Vec::new()};
 let text=DocumentSceneContent::Text{content:"Drag".into(),x:10.0,y:20.0,size:20.0,font_family:semio_s_artifact_draw_drawing_model::font_family::DrawingFontFamily::ShareTechMono,typography:None,path:Some(reference),fill_rule:Default::default(),fill:None,stroke:None};
 let mut job=DocumentTextJob::new(DocumentScenePlan{assets:Vec::new(),nodes:vec![node("base",DocumentSceneContent::Path{segments:baseline.clone(),fill_rule:Default::default(),fill:None,stroke:None}),node("t",text)]},1_000_000_000);
 for _ in 0..4_000_000{if text_turn(&mut job,1).unwrap().done{break;}}
 let (retirement,output)=job.into_retirement();let output=output.expect("completed text scene");
 let DocumentSceneContent::Glyphs{segments,..}=&output.nodes[1].content else{panic!("unresolved text")};
 let line=measure_path(&baseline,[1.0,0.0,0.0,1.0,0.0,0.0]);
 let path=DrawingTextPath{layer_id:"base".into(),start_offset:30.0,side:DrawingTextPathSide::Left};
 let painted=layout_path_text("Drag",semio_s_artifact_draw_drawing_model::font_family::DrawingFontFamily::ShareTechMono,None,[10.0,20.0],20.0,&line,&path).unwrap();
 let points=|segments:&[PathSegment]|segments.iter().filter_map(|segment|match segment{PathSegment::Move{to}|PathSegment::Line{to}|PathSegment::Quad{to,..}|PathSegment::Cubic{to,..}=>Some(*to),_=>None}).collect::<Vec<_>>();
 let (expected,actual)=(points(segments),points(&painted));
 assert!(!expected.is_empty());assert_eq!(expected.len(),actual.len());
 for (a,b) in expected.iter().zip(&actual){assert!((a[0]-b[0]).abs()<1e-6&&(a[1]-b[1]).abs()<1e-6,"{a:?} {b:?}");}
 close(retirement);close(output);
}
