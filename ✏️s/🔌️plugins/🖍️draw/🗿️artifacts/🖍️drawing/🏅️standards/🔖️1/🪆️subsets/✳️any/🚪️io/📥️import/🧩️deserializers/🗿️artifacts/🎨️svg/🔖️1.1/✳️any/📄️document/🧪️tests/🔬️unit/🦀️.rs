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
