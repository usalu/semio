//! 🧪️ Shared editable document fixtures and incremental cancellation.
#[test]
fn svg_documents_preserve_owned_hierarchy_and_paint() {
    let fixtures:serde_json::Value=serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    for case in fixtures.as_array().unwrap(){
        let load=||->Result<semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot,String>{let mut job=super::SvgImportJob::new(case["source"].as_str().unwrap(),"import")?;while !job.step(1)?.done{}job.take()};
        if case["after"].is_null(){assert!(load().is_err(),"{}",case["name"]);continue;}
        assert_eq!(load().unwrap(),serde_json::from_value::<semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot>(case["after"].clone()).unwrap(),"{}",case["name"]);
    }
}
/// ⏱️ Embedded pictures are admitted a bounded turn at a time: reading, cleaning and keeping one takes steps in proportion to its size.
#[test]
fn svg_pictures_are_admitted_a_bounded_turn_at_a_time(){
    let images=(0..3_u32).map(|at|{
        let pixels=(0..65_536_u32).map(|pixel|{let noise=(pixel+at*65_536+1).wrapping_mul(2_654_435_761);[noise as u8,(noise>>8) as u8,(noise>>16) as u8,255]}).collect();
        let asset=semio_s_artifact_draw_drawing_model::picture_pixels::picture_of(256,256,pixels).unwrap();
        format!("<image href=\"{}\" width=\"10\" height=\"10\"/>",semio_s_artifact_draw_drawing_model::picture_pixels::data_uri(&asset))
    }).collect::<String>();
    let mut job=super::SvgImportJob::new(&format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"100\" height=\"100\">{images}</svg>"),"pictures").unwrap();
    let mut steps=0;
    while !job.step(64).unwrap().done {steps+=1;}
    assert!((3*9..=3*18).contains(&steps),"{steps} steps");
    assert_eq!(job.take().unwrap().assets.len(),3);
}
#[test]
fn svg_import_cancels_without_a_partial_document(){
    let source=format!("<svg>{}</svg>","<path d=\"M0 0L1 1\"/>".repeat(100));
    let mut job=super::SvgImportJob::new(&source,"cancelled").unwrap();
    let progress=job.step(2).unwrap();assert!(!progress.done);assert_eq!(progress.completed,2);assert!(job.take().is_err());
    job.cancel();assert!(job.step(1).is_err());assert!(job.take().is_err());
}

#[semio_framework_async_macros::async_test]
async fn registered_svg_deserializer_accepts_text_and_utf8_bytes() {
    use semio_os_kernel::io::io_mechanism::Deserializer;
    use semio_framework::io_schema::IoPayload;
    use crate::deserializers::artifacts::svg::v1_1::any::SvgIntoDraw;
    let source="<svg><g><path d=\"M0 0L2 3\"/></g></svg>";
    let grant=semio_framework_value::RetainedCloneGrant{maximum_items:1<<20,maximum_copy_bytes:16<<20,maximum_capacity_bytes:16<<20,maximum_release_bytes:16<<20,maximum_depth:512};
    let (mut receive,mut publish)=(|_| true,|_| true);
    let mut decode=semio_framework_value::NativeDecodeControl::new_retained(&mut receive);
    let mut encode=semio_framework_value::NativeEncodeControl::new_retained(&mut publish);
    let mut control=semio_os_kernel::io::io_mechanism::IoRunControl::new(&mut decode,&mut encode,grant);
    let text=SvgIntoDraw::deserialize(&IoPayload::Text(source.into()),&mut control).await.unwrap().value;
    let bytes=SvgIntoDraw::deserialize(&IoPayload::Binary(source.as_bytes().to_vec()),&mut control).await.unwrap().value;
    assert_eq!(text,bytes);assert_eq!(text.layers.len(),1);
    assert!(SvgIntoDraw::deserialize(&IoPayload::Binary(vec![255]),&mut control).await.is_err());
}

#[test]
fn svg_route_runs_a_multi_batch_document_through_the_actual_io_entry() {
    use semio_framework::io_schema::IoPayload;
    let declaration=semio_s_artifact_draw_drawing::io();
    let entry=declaration.entries.iter().find(|entry|entry.from.artifact_kind=="s.stdio.svg"&&entry.into.artifact_kind=="s.draw.drawing").expect("registered SVG import");
    let source=format!("<svg>{}</svg>","<path d=\"M0 0L1 1\"/>".repeat(100));
    let grant=semio_framework_value::RetainedCloneGrant{maximum_items:1<<20,maximum_copy_bytes:16<<20,maximum_capacity_bytes:16<<20,maximum_release_bytes:16<<20,maximum_depth:512};
    let (mut receive,mut publish)=(|_| true,|_| true);
    let mut decode=semio_framework_value::NativeDecodeControl::new_retained(&mut receive);
    let mut encode=semio_framework_value::NativeEncodeControl::new_retained(&mut publish);
    let mut control=semio_os_kernel::io::io_mechanism::IoRunControl::new(&mut decode,&mut encode,grant);
    assert!((entry.run)(&IoPayload::Text(source),&mut control).is_ok());
}

#[test]
fn svg_import_normalizes_css_blends_and_accepts_exported_isolation() {
    let cases:serde_json::Value=serde_json::from_str(include_str!("../../../../../../../../../../🧪️tests/🧫️fixtures/🎬️scene/🧩️compositing/🔣️.json")).unwrap();
    for case in cases.as_array().unwrap() {
        let nodes:Vec<semio_s_artifact_draw_drawing_model::DrawingSceneNode>=semio_framework_pack_json::from_json_str(&case["nodes"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        use semio_s_artifact_draw_drawing_scene::preparation::{DocumentSceneContent,DocumentSceneNode,DocumentScenePlan};
        use semio_s_artifact_draw_drawing_write::serializers::artifacts::svg::v1_1::any::write::{SvgWriteJob,SvgWriteLimits};
        let plan=DocumentScenePlan{assets:Vec::new(),nodes:nodes.iter().map(|node|DocumentSceneNode{source_path:vec![0],locked_ancestors:0,id:node.id.clone(),groups:node.groups.clone(),transform:node.transform,opacity:node.opacity,blend_mode:node.blend_mode.clone(),visible:node.visible,content:DocumentSceneContent::Path{segments:node.segments.clone(),fill_rule:if node.fill_rule.as_deref()==Some("evenodd"){semio_s_artifact_draw_drawing_model::fill_rule::FillRule::Evenodd}else{semio_s_artifact_draw_drawing_model::fill_rule::FillRule::Nonzero},fill:node.fill.clone(),stroke:node.stroke.clone()}}).collect()};
        let mut writer=SvgWriteJob::new(plan,SvgWriteLimits{view_box:[0.0,0.0,24.0,16.0],max_output_bytes:1<<24,max_work:1_000_000_000});
        while !writer.advance(4096).unwrap().done {}
        let source=String::from_utf8(writer.result().unwrap().iter().flatten().copied().collect()).unwrap();
        let mut job=super::SvgImportJob::new(&source,"roundtrip").unwrap();while !job.step(3).unwrap().done {}
        let document=job.take().unwrap();
        let output=semio_s_artifact_draw_drawing_scene::preparation::testkit::scene_nodes(&document);
        assert_eq!(output.len(),nodes.len(),"{}",case["name"]);
        let authored=nodes.iter().flat_map(|node|node.groups.iter().map(|group|group.blend_mode.as_str()).chain(std::iter::once(node.blend_mode.as_str()))).filter(|mode|*mode!="normal").collect::<std::collections::BTreeSet<_>>();
        let imported=output.iter().flat_map(|node|node.groups.iter().map(|group|group.blend_mode.as_str()).chain(std::iter::once(node.blend_mode.as_str()))).filter(|mode|*mode!="normal").collect::<std::collections::BTreeSet<_>>();
        assert_eq!(authored,imported,"{}",case["name"]);
    }
}

#[test]
fn svg_features_match_the_shared_outline_and_dropped_counts() {
    let rows:serde_json::Value=serde_json::from_str(include_str!("../🧫️fixtures/🧰️features.json")).unwrap();
    for row in rows.as_array().unwrap(){
        let load=||->Result<_,String>{let mut job=super::SvgImportJob::new(row["source"].as_str().unwrap(),"import")?;while !job.step(7)?.done{}let dropped=job.dropped().iter().map(|(kind,count)|(kind.key().to_owned(),serde_json::Value::from(*count))).collect::<serde_json::Map<_,_>>();Ok((job.take()?,dropped))};
        if row["outline"].is_null(){assert!(load().is_err(),"{}",row["name"]);continue;}
        let (document,dropped)=load().unwrap();
        let mut lines=Vec::new();outline(&serde_json::to_value(&document).unwrap()["layers"],&mut lines);
        assert_eq!(serde_json::Value::from(lines),row["outline"],"{}",row["name"]);
        assert_eq!(serde_json::Value::Object(dropped),row["dropped"],"{}",row["name"]);
    }
}
#[test]
fn svg_paint_survives_export_and_import(){
    use semio_s_artifact_draw_drawing_model::{DrawingLayerNode,FillStyle};
    use semio_s_artifact_draw_drawing_model::affine::drawing_transform_to_matrix;
    use semio_s_artifact_draw_drawing_scene::preparation::{DocumentSceneContent,DocumentSceneNode,DocumentScenePlan};
    use semio_s_artifact_draw_drawing_scene::raster::RasterSceneAsset;
    use semio_s_artifact_draw_drawing_write::serializers::artifacts::svg::v1_1::any::write::{SvgWriteJob,SvgWriteLimits};
    let paints=|source:&str|{
        let mut job=super::SvgImportJob::new(source,"import").unwrap();while !job.step(3).unwrap().done {}
        let document=job.take().unwrap();
        let mut layers=document.layers.iter().collect::<Vec<_>>();let mut at=0;
        let (mut nodes,mut assets,mut settled)=(Vec::new(),Vec::<RasterSceneAsset>::new(),Vec::new());
        while at<layers.len(){
            match layers[at]{
                DrawingLayerNode::Group(group)=>layers.extend(group.children.iter()),
                DrawingLayerNode::Path(body)=>{
                    let attributes=&body.base.attributes;
                    let mut value=serde_json::json!({"fill":attributes.fill,"stroke":attributes.stroke});
                    for (pointer,paint) in [("/fill",attributes.fill.as_ref()),("/stroke/paint",attributes.stroke.as_ref().and_then(|stroke|stroke.paint.as_ref()))]{
                        let Some(FillStyle::Pattern {asset,..})=paint else{continue;};
                        let key=asset.to_string_owner();let stored=document.assets.get(&key).unwrap();
                        value.pointer_mut(pointer).unwrap()["asset"]=serde_json::to_value(stored).unwrap();
                        if !assets.iter().any(|asset|asset.id==key){assets.push(RasterSceneAsset {id:key,image:semio_s_artifact_draw_drawing_scene::preparation::testkit::paged_raster_fixture(semio_framework_pixels::decode_png(stored.bytes()).unwrap()),picture:None});}
                    }
                    settled.push(value);
                    nodes.push(DocumentSceneNode {source_path:vec![0],locked_ancestors:0,id:body.base.id.to_string_owner(),groups:Vec::new(),transform:drawing_transform_to_matrix(&body.base.transform),opacity:body.base.opacity,blend_mode:"normal".into(),visible:body.base.visible,content:DocumentSceneContent::Path {segments:body.segments.iter().cloned().collect(),fill_rule:attributes.fill_rule,fill:attributes.fill.clone(),stroke:attributes.stroke.clone()}});
                },
                _=>{}
            }
            at+=1;
        }
        (DocumentScenePlan {assets,nodes},settled)
    };
    let rows:serde_json::Value=serde_json::from_str(include_str!("../🧫️fixtures/🧰️features.json")).unwrap();
    for row in rows.as_array().unwrap().iter().filter(|row|row["roundTrip"]==true){
        let (plan,first)=paints(row["source"].as_str().unwrap());
        let mut writer=SvgWriteJob::new(plan,SvgWriteLimits {view_box:[0.0,0.0,20.0,20.0],max_output_bytes:1<<24,max_work:1_000_000_000});
        while !writer.advance(4096).unwrap().done {}
        let source=String::from_utf8(writer.result().unwrap().iter().flatten().copied().collect()).unwrap();
        assert_eq!(paints(&source).1,first,"{}",row["name"]);
    }
}
/// 🧾️ The one-line-per-layer outline the TypeScript twin also produces.
fn outline(layers:&serde_json::Value,lines:&mut Vec<String>) {
    use semio_s_artifact_draw_drawing_model::affine::drawing_transform_to_matrix;
    let text=|value:&serde_json::Value|value.as_str().unwrap_or_default().to_owned();
    let number=|value:f64|((value*1000.0).round()/1000.0+0.0).to_string();
    let hex=|value:&serde_json::Value|value.as_array().unwrap().iter().map(|channel|format!("{:02x}",(channel.as_f64().unwrap()*255.0).round() as u8)).collect::<String>();
    let paint=|paint:&serde_json::Value|match paint["kind"].as_str().unwrap(){
        "solid"=>format!("#{}",hex(&paint["color"])),
        "pattern"=>format!("pattern({}x{}@{}):{}",number(paint["width"].as_f64().unwrap()),number(paint["height"].as_f64().unwrap()),paint["transform"].as_array().unwrap().iter().map(|value|number(value.as_f64().unwrap())).collect::<Vec<_>>().join(","),text(&paint["asset"])),
        kind=>format!("{}({})",kind.trim_end_matches("Gradient"),paint["stops"].as_array().unwrap().len())
    };
    for layer in layers.as_array().into_iter().flatten(){
        let kind=text(&layer["kind"]);
        let transform:semio_s_artifact_draw_drawing_model::DrawingTransform=serde_json::from_value(layer["transform"].clone()).unwrap();
        let matrix=drawing_transform_to_matrix(&transform).map(number).join(" ");
        let mut line=format!("{} {kind} {}",text(&layer["id"]),text(&layer["name"]));
        if layer["visible"]==false{line.push_str(" hidden");}
        if matrix!="1 0 0 1 0 0"{line.push_str(&format!(" m={matrix}"));}
        if let Some(opacity)=layer["opacity"].as_f64().filter(|opacity|*opacity!=1.0){line.push_str(&format!(" o={}",number(opacity)));}
        if let Some(blend)=layer["blendMode"].as_str().filter(|blend|*blend!="normal"){line.push_str(&format!(" blend={blend}"));}
        if kind=="path"||kind=="text"{
            let fill=&layer["attributes"]["fill"];let stroke=&layer["attributes"]["stroke"];
            if fill.is_object(){line.push_str(&format!(" fill={}",paint(fill)));}
            if stroke.is_object(){let kept=if stroke["paint"].is_object(){format!("{}:",paint(&stroke["paint"]))}else{String::new()};line.push_str(&format!(" stroke={kept}#{}/{}",hex(&stroke["color"]),number(stroke["width"].as_f64().unwrap())));}
        }
        let compositing=&layer["attributes"]["compositing"];
        if let Some(mode)=compositing["mask"]["mode"].as_str(){line.push_str(&format!(" mask={mode}"));}
        if let Some(blur)=compositing["blur"].as_f64(){line.push_str(&format!(" blur={}",number(blur)));}
        let shadow=&compositing["shadow"];
        if shadow.is_object(){let [dx,dy,blur]=["dx","dy","blur"].map(|key|number(shadow[key].as_f64().unwrap()));line.push_str(&format!(" shadow={dx},{dy},{blur},#{}",hex(&shadow["color"])));}
        if kind=="path"{
            let segments=layer["segments"].as_array().unwrap().iter().map(|segment|{
                let letter=match segment["kind"].as_str().unwrap(){"move"=>"M","line"=>"L","quad"=>"Q","cubic"=>"C","arc"=>"A",_=>return "Z".to_owned()};
                format!("{letter} {}",segment["to"].as_array().unwrap().iter().map(|value|number(value.as_f64().unwrap())).collect::<Vec<_>>().join(" "))
            }).collect::<Vec<_>>().join(" ");
            line.push_str(&format!(" d={segments}"));
        }
        if kind=="text"{line.push_str(&format!(" text={},{} {} {}",number(layer["x"].as_f64().unwrap()),number(layer["y"].as_f64().unwrap()),number(layer["size"].as_f64().unwrap()),layer["content"]));}
        if kind=="image"{line.push_str(&format!(" image={}x{}:{}",number(layer["width"].as_f64().unwrap()),number(layer["height"].as_f64().unwrap()),text(&layer["imageKey"])));}
        if !layer["crop"].is_null(){line.push_str(&format!(" crop={}",["x","y","width","height"].map(|key|number(layer["crop"][key].as_f64().unwrap())).join(",")));}
        lines.push(line);
        if kind=="group"{outline(&layer["children"],lines);}
    }
}
#[test]
fn svg_import_notice_is_counted_in_both_languages() {
    let mut job=super::SvgImportJob::new("<svg><rect width=\"4\" height=\"4\" filter=\"url(#f)\"/><foreignObject/></svg>","notice").unwrap();
    while !job.step(4).unwrap().done {}
    assert_eq!(super::report::svg_import_notice(job.dropped(),false),"Not imported from the SVG: filters ×1, unsupported elements ×1.");
    assert_eq!(super::report::svg_import_notice(job.dropped(),true),"Nicht aus dem SVG übernommen: Filter ×1, nicht unterstützte Elemente ×1.");
}

#[test]
fn svg_text_on_a_path_imports_as_a_text_that_follows_an_unpainted_layer(){
    use semio_s_artifact_draw_drawing_model::DrawingLayerNode;
    let law:serde_json::Value=serde_json::from_str(include_str!("../🧫️fixtures/🧵️text-path/🔣️.json")).unwrap();
    let part=|key:&str|law[key].as_str().unwrap().to_string();
    let source=format!("<svg xmlns=\"http://www.w3.org/2000/svg\" xmlns:xlink=\"http://www.w3.org/1999/xlink\"><g>{}{}{}{}{}</svg>",part("head"),part("data"),part("text"),part("paint"),part("tail"));
    let mut job=super::SvgImportJob::new(&source,"import").unwrap();while !job.step(1).unwrap().done{}let document=job.take().unwrap();
    let mut layers=document.layers.iter().collect::<Vec<_>>();let mut at=0;
    while at<layers.len(){if let DrawingLayerNode::Group(group)=layers[at]{layers.extend(group.children.iter());}at+=1;}
    let guide=layers.iter().find_map(|layer|match layer{DrawingLayerNode::Path(body)=>Some(body),_=>None}).expect("baseline layer");
    let text=layers.iter().find_map(|layer|match layer{DrawingLayerNode::Text(body)=>Some(body),_=>None}).expect("text layer");
    assert!(guide.base.attributes.fill.is_none()&&guide.base.attributes.stroke.is_none());
    let path=text.path.as_ref().unwrap();
    assert_eq!(path.layer_id,guide.base.id);
    assert_eq!((path.start_offset,path.side.as_str()),(law["startOffset"].as_f64().unwrap(),law["side"].as_str().unwrap()));
    assert_eq!(text.content.to_string_owner(),law["content"].as_str().unwrap());
    assert_eq!((text.x,text.y,text.size),(law["x"].as_f64().unwrap(),law["y"].as_f64().unwrap(),law["size"].as_f64().unwrap()));
}

#[test]
fn gradient_stops_inherit_color_from_definition_tree(){
 let row:serde_json::Value=serde_json::from_str(include_str!("../🧫️fixtures/🌈️inherited-stops.json")).unwrap();
 for (source,first) in [("source","first"),("hrefSource","hrefFirst")] {
  let mut job=super::SvgImportJob::new(row[source].as_str().unwrap(),"paint").unwrap();while !job.step(4).unwrap().done{}let document=job.take().unwrap();
  let semio_s_artifact_draw_drawing_model::DrawingLayerNode::Group(group)=document.layers.get(0).unwrap() else{panic!("root group expected")};
  let base=semio_s_artifact_draw_drawing_model::layer_base(group.children.get(0).unwrap());
  let Some(semio_s_artifact_draw_drawing_model::FillStyle::LinearGradient{stops,..})=&base.attributes.fill else{panic!("gradient expected")};
  assert_eq!(stops.get(0).unwrap().color,serde_json::from_value::<[f64;4]>(row[first].clone()).unwrap());
 }

}

#[test]
fn svg_image_pattern_fill_and_stroke_keep_independent_opacity(){
 let row:serde_json::Value=serde_json::from_str(include_str!("../🧫️fixtures/🌈️pattern-opacity.json")).unwrap();
 let mut job=super::SvgImportJob::new(row["source"].as_str().unwrap(),"opacity").unwrap();while !job.step(8).unwrap().done{}let document=job.take().unwrap();
 let semio_s_artifact_draw_drawing_model::DrawingLayerNode::Group(root)=document.layers.get(0).unwrap() else{panic!("root expected")};
 let first=root.children.get(0).unwrap();let node=match first{semio_s_artifact_draw_drawing_model::DrawingLayerNode::Group(group)=>group.children.get(0).unwrap(),other=>other};
 let attributes=&semio_s_artifact_draw_drawing_model::layer_base(node).attributes;
 let Some(semio_s_artifact_draw_drawing_model::FillStyle::Pattern{asset:fill_asset,opacity:fill,..})=&attributes.fill else{panic!("pattern fill expected")};
 let Some(semio_s_artifact_draw_drawing_model::FillStyle::Pattern{asset:stroke_asset,opacity:stroke,..})=attributes.stroke.as_ref().and_then(|stroke|stroke.paint.as_ref()) else{panic!("pattern stroke expected")};
 assert_eq!(*fill,Some(0.25));assert_eq!(*stroke,Some(0.75));assert_eq!(fill_asset,stroke_asset);
}


#[test]
fn svg_image_slice_keeps_the_shared_viewport_and_crop(){
 use semio_s_artifact_draw_drawing_model::DrawingLayerNode;
 let rows:serde_json::Value=serde_json::from_str(include_str!("../🧫️fixtures/🖼️slice.json")).unwrap();
 for row in rows.as_array().unwrap(){
  let mut job=super::SvgImportJob::new(row["source"].as_str().unwrap(),"slice").unwrap();while !job.step(4).unwrap().done{}
  assert!(!job.dropped().iter().any(|(kind,_)|kind.key()=="clip-path"));
  let document=job.take().unwrap();let DrawingLayerNode::Group(group)=document.layers.get(0).unwrap() else{panic!("root group expected")};
  let DrawingLayerNode::Image(image)=group.children.get(0).unwrap() else{panic!("image expected")};
  let expected:Vec<f64>=serde_json::from_value(row["crop"].clone()).unwrap();assert_eq!(image.crop.unwrap().rectangle().as_slice(),expected.as_slice(),"{}",row["name"]);
  assert_eq!([image.width,image.height],[20.0,20.0]);assert_eq!([image.base.transform.x,image.base.transform.y],[5.0,6.0]);
  let board=document.artboard.unwrap();assert_eq!([board.width,board.height],[32.0,32.0]);
 }
}

#[test]
fn svg_hsl_angle_units_match_shared_colors(){
 let rows:serde_json::Value=serde_json::from_str(include_str!("../🧫️fixtures/🌈️hue.json")).unwrap();
 for row in rows.as_array().unwrap(){let color=row["color"].as_str().unwrap();let actual=super::style::svg_color(color,1.0).unwrap();for (value,expected) in actual.iter().zip(row["rgba"].as_array().unwrap()){assert!((value-expected.as_f64().unwrap()).abs()<1e-12,"{color}");}}
}

#[test]
fn svg_css_wide_paint_keywords_match_shared_colors(){
 use semio_s_artifact_draw_drawing_model::{DrawingLayerNode,FillStyle,layer_base};
 let rows:serde_json::Value=serde_json::from_str(include_str!("../🧫️fixtures/🌈️wide.json")).unwrap();
 for row in rows.as_array().unwrap(){let source=format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"1\" height=\"1\"><g fill=\"red\" fill-opacity=\"0.5\"><rect width=\"1\" height=\"1\" style=\"{}\"/></g></svg>",row["declaration"].as_str().unwrap());let mut job=super::SvgImportJob::new(&source,"wide").unwrap();while !job.step(4).unwrap().done{}assert!(job.dropped().is_empty());let document=job.take().unwrap();let mut node=document.layers.get(0).unwrap();while let DrawingLayerNode::Group(group)=node{node=group.children.get(0).unwrap();}let Some(FillStyle::Solid{color})=&layer_base(node).attributes.fill else{panic!("solid fill expected")};assert_eq!(*color,serde_json::from_value::<[f64;4]>(row["rgba"].clone()).unwrap());}
}

#[test]
fn svg_gradient_stop_css_wide_keywords_keep_shared_colors(){
 use semio_s_artifact_draw_drawing_model::{DrawingLayerNode,FillStyle,layer_base};
 let row:serde_json::Value=serde_json::from_str(include_str!("../🧫️fixtures/🌈️stop-wide.json")).unwrap();let mut job=super::SvgImportJob::new(row["source"].as_str().unwrap(),"wide-stop").unwrap();while !job.step(4).unwrap().done{}assert!(job.dropped().is_empty());let document=job.take().unwrap();let DrawingLayerNode::Group(root)=document.layers.get(0).unwrap() else{panic!("root expected")};let Some(FillStyle::LinearGradient{stops,..})=&layer_base(root.children.get(0).unwrap()).attributes.fill else{panic!("gradient expected")};for (actual,expected) in stops.iter().zip(row["stops"].as_array().unwrap()){assert_eq!(actual.offset,expected["offset"].as_f64().unwrap());assert_eq!(actual.color,serde_json::from_value::<[f64;4]>(expected["color"].clone()).unwrap());}
}

#[test]
fn nested_svg_slice_uses_shared_viewport_mask(){
 use semio_s_artifact_draw_drawing_model::{DrawingLayerNode,PathSegment,layer_base,compositing::DrawingMaskMode};
 let rows:serde_json::Value=serde_json::from_str(include_str!("../🧫️fixtures/🪟️viewport.json")).unwrap();for row in rows.as_array().unwrap(){let source=format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"40\" height=\"40\"><svg id=\"window\" x=\"10\" y=\"10\" width=\"20\" height=\"20\" viewBox=\"0 0 20 10\" preserveAspectRatio=\"xMidYMid slice\" {}><rect width=\"20\" height=\"10\" fill=\"red\"/></svg></svg>",row["extra"].as_str().unwrap());let mut job=super::SvgImportJob::new(&source,"window").unwrap();while !job.step(4).unwrap().done{}let document=job.take().unwrap();let mut nodes=document.layers.iter().collect::<Vec<_>>();let mut found=None;while let Some(node)=nodes.pop(){if layer_base(node).name.to_string_owner()=="window"{found=Some(node);break;}if let DrawingLayerNode::Group(group)=node{nodes.extend(group.children.iter());}}let DrawingLayerNode::Group(group)=found.unwrap() else{panic!("viewport group expected")};let mask=group.base.attributes.compositing.as_ref().and_then(|value|value.mask.as_ref());assert_eq!(mask.is_some(),row["clip"].as_bool().unwrap());if let Some(mask)=mask{assert!(matches!(mask.mode,DrawingMaskMode::Clip));let DrawingLayerNode::Path(path)=group.children.get(0).unwrap() else{panic!("clip path expected")};assert_eq!(path.segments.len(),5);assert!(matches!(path.segments.get(0),Some(PathSegment::Move{to}) if *to==[5.0,0.0]));assert!(matches!(path.segments.get(2),Some(PathSegment::Line{to}) if *to==[15.0,10.0]));}}
}

#[test]
fn visible_overflow_image_viewport_is_not_folded_into_crop(){
 use semio_s_artifact_draw_drawing_model::{DrawingLayerNode,layer_base};let rows:serde_json::Value=serde_json::from_str(include_str!("../🧫️fixtures/🖼️slice.json")).unwrap();let data=rows[0]["data"].as_str().unwrap();let source=format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"40\" height=\"40\"><svg id=\"window\" x=\"10\" y=\"10\" width=\"20\" height=\"20\" viewBox=\"1 0 2 2\" preserveAspectRatio=\"none\" overflow=\"visible\"><image width=\"4\" height=\"2\" preserveAspectRatio=\"none\" href=\"data:image/png;base64,{data}\"/></svg></svg>");let mut job=super::SvgImportJob::new(&source,"visible").unwrap();while !job.step(4).unwrap().done{}let document=job.take().unwrap();let mut nodes=document.layers.iter().collect::<Vec<_>>();let mut found=None;while let Some(node)=nodes.pop(){if layer_base(node).name.to_string_owner()=="window"{found=Some(node);break;}if let DrawingLayerNode::Group(group)=node{nodes.extend(group.children.iter());}}let DrawingLayerNode::Group(group)=found.unwrap() else{panic!("viewport group expected")};assert!(group.base.attributes.compositing.as_ref().and_then(|value|value.mask.as_ref()).is_none());assert!(matches!(group.children.get(0),Some(DrawingLayerNode::Image(_))));
}

#[test]
fn cropped_image_viewport_preserves_shared_presentation(){
 use semio_s_artifact_draw_drawing_model::{DrawingLayerNode,layer_base};let rows:serde_json::Value=serde_json::from_str(include_str!("../🧫️fixtures/🖼️crop-style.json")).unwrap();let images:serde_json::Value=serde_json::from_str(include_str!("../🧫️fixtures/🖼️slice.json")).unwrap();let data=images[0]["data"].as_str().unwrap();for row in rows.as_array().unwrap(){let source=format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"40\" height=\"40\">{}<g {}><svg id=\"window\" x=\"10\" y=\"10\" width=\"20\" height=\"20\" viewBox=\"1 0 2 2\" preserveAspectRatio=\"none\"><image width=\"{}\" height=\"2\" preserveAspectRatio=\"none\" href=\"data:image/png;base64,{data}\" {}/></svg></g></svg>",row["style"].as_str().unwrap(),row["visibility"].as_str().unwrap(),row["size"].as_str().unwrap_or("4"),row["image"].as_str().unwrap());let mut job=super::SvgImportJob::new(&source,"crop-style").unwrap();while !job.step(4).unwrap().done{}let document=job.take().unwrap();let mut nodes=document.layers.iter().collect::<Vec<_>>();let mut found=None;while let Some(node)=nodes.pop(){if layer_base(node).name.to_string_owner()=="window"{found=Some(node);break;}if let DrawingLayerNode::Group(group)=node{nodes.extend(group.children.iter());}}let node=found.unwrap();assert_eq!(matches!(node,DrawingLayerNode::Image(_)),row["folded"].as_bool().unwrap(),"{}",row["name"]);}
}

#[test]
fn nested_viewport_inherits_shared_parent_overflow(){
 use semio_s_artifact_draw_drawing_model::{DrawingLayerNode,layer_base};let rows:serde_json::Value=serde_json::from_str(include_str!("../🧫️fixtures/🪟️inherit.json")).unwrap();for row in rows.as_array().unwrap(){let source=if row["symbol"].as_bool().unwrap_or(false){format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"40\" height=\"40\"><defs><symbol id=\"window\" viewBox=\"0 0 20 10\" preserveAspectRatio=\"xMidYMid slice\" {}><rect width=\"20\" height=\"10\" fill=\"red\"/></symbol></defs><use href=\"#window\" x=\"10\" y=\"10\" width=\"20\" height=\"20\" {}/></svg>",row["extra"].as_str().unwrap(),row["use"].as_str().unwrap())}else{format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"40\" height=\"40\">{}<svg id=\"window\" x=\"10\" y=\"10\" width=\"20\" height=\"20\" viewBox=\"0 0 20 10\" preserveAspectRatio=\"xMidYMid slice\" overflow=\"inherit\"><rect width=\"20\" height=\"10\" fill=\"red\"/></svg>{}</svg>",row["open"].as_str().unwrap(),row["close"].as_str().unwrap())};let mut job=super::SvgImportJob::new(&source,"inherit-overflow").unwrap();while !job.step(4).unwrap().done{}let document=job.take().unwrap();let mut nodes=document.layers.iter().collect::<Vec<_>>();let mut found=None;while let Some(node)=nodes.pop(){if layer_base(node).name.to_string_owner()=="window"{found=Some(node);break;}if let DrawingLayerNode::Group(group)=node{nodes.extend(group.children.iter());}}let DrawingLayerNode::Group(group)=found.unwrap() else{panic!("viewport group expected")};let mask=group.base.attributes.compositing.as_ref().and_then(|value|value.mask.as_ref());assert_eq!(mask.is_some(),row["clip"].as_bool().unwrap(),"{}",row["name"]);}
}

#[test]
fn svg_text_inherits_shared_xml_whitespace_mode(){
 use semio_s_artifact_draw_drawing_model::DrawingLayerNode;let rows:serde_json::Value=serde_json::from_str(include_str!("../🧫️fixtures/📝️space.json")).unwrap();for row in rows.as_array().unwrap(){let source=format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"200\" height=\"30\" {}><g {}><text x=\"0\" y=\"20\" font-family=\"monospace\" font-size=\"16\">{}</text></g></svg>",row["root"].as_str().unwrap(),row["group"].as_str().unwrap(),row["text"].as_str().unwrap());let mut job=super::SvgImportJob::new(&source,"spaces").unwrap();while !job.step(4).unwrap().done{}let document=job.take().unwrap();let mut nodes=document.layers.iter().collect::<Vec<_>>();let mut found=None;while let Some(node)=nodes.pop(){match node{DrawingLayerNode::Text(text)=>{found=Some(text);break;},DrawingLayerNode::Group(group)=>nodes.extend(group.children.iter()),_=>{}}}assert_eq!(found.unwrap().content.to_string_owner(),row["expected"].as_str().unwrap(),"{}",row["name"]);}
}

#[test]
fn svg_tspan_positions_use_shared_computed_font_size(){
 use semio_s_artifact_draw_drawing_model::DrawingLayerNode;let rows:serde_json::Value=serde_json::from_str(include_str!("../🧫️fixtures/📝️span-units.json")).unwrap();for row in rows.as_array().unwrap(){let source=format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"100\" height=\"60\"><text font-family=\"monospace\" font-size=\"{}\">{}<tspan {}>Hi</tspan>{}</text></svg>",row["rootSize"],row["outer"].as_str().map(|value|format!("<tspan {value}>")).unwrap_or_default(),row["span"].as_str().unwrap(),if row["outer"].is_string(){"</tspan>"}else{""});let mut job=super::SvgImportJob::new(&source,"span-units").unwrap();while !job.step(4).unwrap().done{}let document=job.take().unwrap();let mut nodes=document.layers.iter().collect::<Vec<_>>();let mut found=None;while let Some(node)=nodes.pop(){match node{DrawingLayerNode::Text(text)=>{found=Some(text);break;},DrawingLayerNode::Group(group)=>nodes.extend(group.children.iter()),_=>{}}}let text=found.unwrap();let size=row["size"].as_f64().unwrap();assert_eq!([text.x,text.y,text.size],[row["x"].as_f64().unwrap(),row["baseline"].as_f64().unwrap()-size,size],"{}",row["name"]);}
}

#[test]
fn positioned_svg_spans_keep_shared_whitespace_modes(){
 use semio_s_artifact_draw_drawing_model::DrawingLayerNode;let row:serde_json::Value=serde_json::from_str(include_str!("../🧫️fixtures/📝️span-space.json")).unwrap();let spans=row["spans"].as_array().unwrap();let body=spans.iter().map(|s|format!("<tspan x=\"{}\" y=\"{}\" xml:space=\"{}\">{}</tspan>",s["x"],s["y"],s["space"].as_str().unwrap(),s["text"].as_str().unwrap())).collect::<String>();let source=format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"200\" height=\"60\"><text font-family=\"monospace\" font-size=\"16\">{body}</text></svg>");let mut job=super::SvgImportJob::new(&source,"span-space").unwrap();while !job.step(4).unwrap().done{}let document=job.take().unwrap();let mut nodes=document.layers.iter().collect::<Vec<_>>();nodes.reverse();let mut actual=Vec::new();while let Some(node)=nodes.pop(){match node{DrawingLayerNode::Text(text)=>actual.push(text.content.to_string_owner()),DrawingLayerNode::Group(group)=>{let mut children=group.children.iter().collect::<Vec<_>>();children.reverse();nodes.extend(children)},_=>{}}}let expected=spans.iter().map(|s|s["expected"].as_str().unwrap().to_owned()).collect::<Vec<_>>();assert_eq!(actual,expected);
}

#[test]
fn svg_text_path_normalizes_shared_whitespace_mode(){
 use semio_s_artifact_draw_drawing_model::DrawingLayerNode;let rows:serde_json::Value=serde_json::from_str(include_str!("../🧫️fixtures/📝️path-space.json")).unwrap();for row in rows.as_array().unwrap(){let source=format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"200\" height=\"50\" {}><defs><path id=\"p\" d=\"M0 25 H200\"/></defs><text font-family=\"monospace\" font-size=\"16\"><textPath href=\"#p\" {}>{}</textPath></text></svg>",row["root"].as_str().unwrap(),row["span"].as_str().unwrap(),row["text"].as_str().unwrap());let mut job=super::SvgImportJob::new(&source,"path-space").unwrap();while !job.step(4).unwrap().done{}let document=job.take().unwrap();let mut nodes=document.layers.iter().collect::<Vec<_>>();let mut found=None;while let Some(node)=nodes.pop(){match node{DrawingLayerNode::Text(text)=>{found=Some(text);break;},DrawingLayerNode::Group(group)=>nodes.extend(group.children.iter()),_=>{}}}let text=found.unwrap();assert!(text.path.is_some());assert_eq!(text.content.to_string_owner(),row["expected"].as_str().unwrap(),"{}",row["name"]);}
}

#[test]
fn svg_tspan_inherits_shared_computed_letter_spacing(){
 use semio_s_artifact_draw_drawing_model::DrawingLayerNode;let rows:serde_json::Value=serde_json::from_str(include_str!("../🧫️fixtures/📝️spacing.json")).unwrap();for row in rows.as_array().unwrap(){let child=row["childSpacing"].as_str().unwrap();let child=if child.is_empty(){String::new()}else{format!("letter-spacing=\"{child}\"")};let source=format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"120\" height=\"50\"><text font-family=\"monospace\" font-size=\"{}\" letter-spacing=\"{}\"><tspan font-size=\"{}\" x=\"10\" y=\"30\" {child}>AB</tspan></text></svg>",row["parentSize"],row["parentSpacing"].as_str().unwrap(),row["childSize"]);let mut job=super::SvgImportJob::new(&source,"spacing").unwrap();while !job.step(4).unwrap().done{}let document=job.take().unwrap();let mut nodes=document.layers.iter().collect::<Vec<_>>();let mut found=None;while let Some(node)=nodes.pop(){match node{DrawingLayerNode::Text(text)=>{found=Some(text);break;},DrawingLayerNode::Group(group)=>nodes.extend(group.children.iter()),_=>{}}}let text=found.unwrap();let spacing=text.typography.as_ref().and_then(|typography|typography.letter_spacing).unwrap_or(0.0);assert_eq!(spacing,row["expected"].as_f64().unwrap(),"{}",row["name"]);}
}

#[test]
fn unpositioned_svg_spans_keep_shared_mixed_whitespace_in_one_run(){
 use semio_s_artifact_draw_drawing_model::DrawingLayerNode;let rows:serde_json::Value=serde_json::from_str(include_str!("../🧫️fixtures/📝️mixed-space.json")).unwrap();for row in rows.as_array().unwrap(){let source=format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"300\" height=\"30\"><text x=\"0\" y=\"20\" font-family=\"monospace\" font-size=\"16\" {}>{}</text></svg>",row["root"].as_str().unwrap(),row["body"].as_str().unwrap());let mut job=super::SvgImportJob::new(&source,"mixed-space").unwrap();while !job.step(4).unwrap().done{}let document=job.take().unwrap();let mut nodes=document.layers.iter().collect::<Vec<_>>();let mut texts=Vec::new();while let Some(node)=nodes.pop(){match node{DrawingLayerNode::Text(text)=>texts.push(text.content.to_string_owner()),DrawingLayerNode::Group(group)=>nodes.extend(group.children.iter()),_=>{}}}assert_eq!(texts,vec![row["expected"].as_str().unwrap().to_owned()],"{}",row["name"]);}
}

#[test]
fn svg_text_and_spans_keep_shared_css_whitespace_modes(){
 use semio_s_artifact_draw_drawing_model::DrawingLayerNode;let rows:serde_json::Value=serde_json::from_str(include_str!("../🧫️fixtures/📝️css-space.json")).unwrap();for row in rows.as_array().unwrap(){let source=format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"300\" height=\"30\">{}<text x=\"0\" y=\"20\" font-family=\"monospace\" font-size=\"16\" {}>{}</text></svg>",row["defs"].as_str().unwrap(),row["root"].as_str().unwrap(),row["body"].as_str().unwrap());let mut job=super::SvgImportJob::new(&source,"css-space").unwrap();while !job.step(4).unwrap().done{}let document=job.take().unwrap();let mut nodes=document.layers.iter().collect::<Vec<_>>();let mut texts=Vec::new();while let Some(node)=nodes.pop(){match node{DrawingLayerNode::Text(text)=>texts.push(text.content.to_string_owner()),DrawingLayerNode::Group(group)=>nodes.extend(group.children.iter()),_=>{}}}assert_eq!(texts,vec![row["expected"].as_str().unwrap().to_owned()],"{}",row["name"]);}
}

#[test]
fn svg_paint_server_function_names_are_ascii_case_insensitive(){
 use semio_s_artifact_draw_drawing_model::{DrawingLayerNode,FillStyle,layer_base};let rows:serde_json::Value=serde_json::from_str(include_str!("../🧫️fixtures/🌈️url-case.json")).unwrap();for row in rows.as_array().unwrap(){let property=row["property"].as_str().unwrap();let value=row["value"].as_str().unwrap();let source=format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"40\" height=\"20\"><defs><linearGradient id=\"paint\" gradientUnits=\"userSpaceOnUse\" x2=\"40\"><stop stop-color=\"red\"/><stop offset=\"1\" stop-color=\"blue\"/></linearGradient></defs><rect x=\"2\" y=\"2\" width=\"36\" height=\"16\" fill=\"none\" stroke-width=\"4\" style=\"{property}:{value}\"/></svg>");let mut job=super::SvgImportJob::new(&source,"url-case").unwrap();while !job.step(4).unwrap().done{}let document=job.take().unwrap();let mut nodes=document.layers.iter().collect::<Vec<_>>();let mut found=false;while let Some(node)=nodes.pop(){match node{DrawingLayerNode::Group(group)=>nodes.extend(group.children.iter()),DrawingLayerNode::Path(_)=>{let attributes=&layer_base(node).attributes;let paint=if property=="fill"{attributes.fill.as_ref()}else{attributes.stroke.as_ref().and_then(|stroke|stroke.paint.as_ref())};assert!(matches!(paint,Some(FillStyle::LinearGradient{..})),"{}",row["name"]);found=true;},_=>{}}}assert!(found,"{}",row["name"]);}
}

#[test]
fn svg_image_pattern_tile_opacity_composes_with_paint_opacity(){
 use semio_s_artifact_draw_drawing_model::{DrawingLayerNode,FillStyle,layer_base};let fixture:serde_json::Value=serde_json::from_str(include_str!("../🧫️fixtures/🌈️pattern-tile-opacity.json")).unwrap();let image=fixture["image"].as_str().unwrap();for row in fixture["rows"].as_array().unwrap(){let property=row["property"].as_str().unwrap();let image_opacity=row["imageOpacity"].as_f64().unwrap();let use_opacity=row["useOpacity"].as_f64().unwrap();let paint_opacity=row["paintOpacity"].as_f64().unwrap();let image_element=format!("<image width=\"4\" height=\"4\" preserveAspectRatio=\"none\" opacity=\"{image_opacity}\" href=\"{image}\"/>");let child=if row["kind"]=="direct"{image_element}else{format!("<use href=\"#tileImage\" opacity=\"{use_opacity}\"/>")};let fill=if property=="stroke"{"fill=\"none\""}else{""};let source=format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"16\" height=\"16\"><defs><image id=\"tileImage\" width=\"4\" height=\"4\" preserveAspectRatio=\"none\" opacity=\"{image_opacity}\" href=\"{image}\"/><pattern id=\"tile\" patternUnits=\"userSpaceOnUse\" width=\"4\" height=\"4\">{child}</pattern></defs><rect x=\"2\" y=\"2\" width=\"12\" height=\"12\" {fill} stroke-width=\"4\" {property}=\"url(#tile)\" {property}-opacity=\"{paint_opacity}\"/></svg>");let mut job=super::SvgImportJob::new(&source,"tile-opacity").unwrap();while !job.step(4).unwrap().done{}let document=job.take().unwrap();let mut nodes=document.layers.iter().collect::<Vec<_>>();let mut found=false;while let Some(node)=nodes.pop(){match node{DrawingLayerNode::Group(group)=>nodes.extend(group.children.iter()),DrawingLayerNode::Path(_)=>{let attributes=&layer_base(node).attributes;let paint=if property=="fill"{attributes.fill.as_ref()}else{attributes.stroke.as_ref().and_then(|stroke|stroke.paint.as_ref())};let Some(FillStyle::Pattern{opacity,..})=paint else{panic!("{}",row["name"])};assert_eq!(opacity.unwrap_or(1.0),row["expected"].as_f64().unwrap(),"{}",row["name"]);found=true;},_=>{}}}assert!(found,"{}",row["name"]);}
}

#[test]
fn svg_concentric_focal_radius_preserves_shared_radial_paint(){
 use semio_s_artifact_draw_drawing_model::{DrawingLayerNode,FillStyle,layer_base};let rows:serde_json::Value=serde_json::from_str(include_str!("../🧫️fixtures/🌈️focal-radius.json")).unwrap();for row in rows.as_array().unwrap(){let source=format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"100\" height=\"100\"><defs>{}</defs><rect width=\"100\" height=\"100\" fill=\"url(#g)\"/></svg>",row["definitions"].as_str().unwrap());let mut job=super::SvgImportJob::new(&source,"focal-radius").unwrap();while !job.step(4).unwrap().done{}let document=job.take().unwrap();let mut nodes=document.layers.iter().collect::<Vec<_>>();let mut found=false;while let Some(node)=nodes.pop(){match node{DrawingLayerNode::Group(group)=>nodes.extend(group.children.iter()),DrawingLayerNode::Path(_)=>{let Some(FillStyle::RadialGradient{stops,..})=&layer_base(node).attributes.fill else{panic!("{}",row["name"])};for (stop,expected) in stops.iter().zip(row["offsets"].as_array().unwrap()){assert!((stop.offset-expected.as_f64().unwrap()).abs()<1e-10,"{}",row["name"]);}assert_eq!(stops.len(),row["offsets"].as_array().unwrap().len());found=true;},_=>{}}}assert!(found,"{}",row["name"]);}
}

#[test]
fn svg_unsupported_focal_radius_is_reported(){let source="<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"100\" height=\"100\"><defs><radialGradient id=\"g\" fr=\"75%\"><stop stop-color=\"red\"/><stop offset=\"1\" stop-color=\"blue\"/></radialGradient></defs><rect width=\"100\" height=\"100\" fill=\"url(#g)\"/></svg>";let mut job=super::SvgImportJob::new(source,"focal-radius").unwrap();while !job.step(4).unwrap().done{}assert!(job.dropped().iter().any(|(kind,count)|kind.key()=="radial-gradient"&&*count==1));}

#[test]
fn svg_user_space_mask_region_clips_shared_contents(){
 use semio_s_artifact_draw_drawing_model::{DrawingLayerNode,PathSegment};use semio_s_artifact_draw_drawing_model::compositing::DrawingMaskMode;let rows:serde_json::Value=serde_json::from_str(include_str!("../🧫️fixtures/✂️mask-region.json")).unwrap();for row in rows.as_array().unwrap(){let source=format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"40\" height=\"40\"><defs><mask id=\"m\" maskUnits=\"userSpaceOnUse\" {}><rect width=\"40\" height=\"40\" fill=\"white\"/></mask></defs><g {}><rect width=\"40\" height=\"40\" fill=\"red\" mask=\"url(#m)\"/></g></svg>",row["region"].as_str().unwrap(),row["transform"].as_str().unwrap());let mut job=super::SvgImportJob::new(&source,"mask-region").unwrap();while !job.step(4).unwrap().done{}let document=job.take().unwrap();let mut nodes=document.layers.iter().collect::<Vec<_>>();let mut found=false;while let Some(node)=nodes.pop(){if let DrawingLayerNode::Group(group)=node{if group.base.name.to_string_owner()=="m"{let mask=group.base.attributes.compositing.as_ref().and_then(|value|value.mask.as_ref()).unwrap();assert_eq!(mask.mode,DrawingMaskMode::Clip);let DrawingLayerNode::Path(region)=group.children.get(0).unwrap() else{panic!("region path expected")};let rect=row["rect"].as_array().unwrap();let (x,y,w,h)=(rect[0].as_f64().unwrap(),rect[1].as_f64().unwrap(),rect[2].as_f64().unwrap(),rect[3].as_f64().unwrap());assert!(matches!(region.segments.get(0),Some(PathSegment::Move{to}) if *to==[x,y]));assert!(matches!(region.segments.get(2),Some(PathSegment::Line{to}) if *to==[x+w,y+h]));found=true;}nodes.extend(group.children.iter());}}assert!(found,"{}",row["name"]);}
}

#[test]
fn svg_object_bounding_box_mask_region_reports_approximation(){let source="<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"40\" height=\"40\"><defs><mask id=\"m\" x=\"0\" width=\".5\"><rect width=\"40\" height=\"40\" fill=\"white\"/></mask></defs><rect width=\"40\" height=\"40\" mask=\"url(#m)\"/></svg>";let mut job=super::SvgImportJob::new(source,"mask-region").unwrap();while !job.step(4).unwrap().done{}assert!(job.dropped().iter().any(|(kind,count)|kind.key()=="mask"&&*count==1));}

#[test]
fn svg_image_pattern_preserves_shared_inherited_visibility(){
 use semio_s_artifact_draw_drawing_model::{DrawingLayerNode,FillStyle,layer_base};let rows:serde_json::Value=serde_json::from_str(include_str!("../🧫️fixtures/🌈️tile-visibility.json")).unwrap();let fixture:serde_json::Value=serde_json::from_str(include_str!("../🧫️fixtures/🌈️pattern-tile-opacity.json")).unwrap();let image=fixture["image"].as_str().unwrap();for row in rows.as_array().unwrap(){let image_attrs=row["image"].as_str().unwrap();let use_attrs=row["use"].as_str().unwrap();let pattern=row["pattern"].as_str().unwrap();let ancestor=row["ancestor"].as_str().unwrap_or("");let child=if row["kind"]=="direct"{format!("<image width=\"4\" height=\"4\" preserveAspectRatio=\"none\" href=\"{image}\" {image_attrs}/>")}else{format!("<use href=\"#tileImage\" {use_attrs}/>")};let source=format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"16\" height=\"16\"><defs {ancestor}><image id=\"tileImage\" width=\"4\" height=\"4\" preserveAspectRatio=\"none\" href=\"{image}\" {image_attrs}/><pattern id=\"tile\" patternUnits=\"userSpaceOnUse\" width=\"4\" height=\"4\" {pattern}>{child}</pattern></defs><rect width=\"16\" height=\"16\" fill=\"url(#tile)\"/></svg>");let mut job=super::SvgImportJob::new(&source,"tile-visibility").unwrap();while !job.step(4).unwrap().done{}let document=job.take().unwrap();let mut nodes=document.layers.iter().collect::<Vec<_>>();let mut found=false;while let Some(node)=nodes.pop(){match node{DrawingLayerNode::Group(group)=>nodes.extend(group.children.iter()),DrawingLayerNode::Path(_)=>{let Some(FillStyle::Pattern{opacity,..})=&layer_base(node).attributes.fill else{panic!("{}",row["name"])};assert_eq!(opacity.unwrap_or(1.0),row["expected"].as_f64().unwrap(),"{}",row["name"]);found=true;},_=>{}}}assert!(found,"{}",row["name"]);}
}
