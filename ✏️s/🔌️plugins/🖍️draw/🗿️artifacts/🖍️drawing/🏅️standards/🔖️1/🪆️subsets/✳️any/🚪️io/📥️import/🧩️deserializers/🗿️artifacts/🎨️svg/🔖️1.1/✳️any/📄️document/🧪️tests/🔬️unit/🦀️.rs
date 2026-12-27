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
