use super::*;
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use semio_s_artifact_raster_raster_model::{RasterLayerNode, RasterTransform};
use semio_s_artifact_stdio_semio_image::schema::snapshot::{SemioColorspace, SemioImageFrame, STDIO_SEMIOIMAGE_DOCUMENT_SCHEMA};

#[semio_framework_async_macros::async_test]
async fn raster_image_layer_and_asset_builds_a_pixel_layer_and_matching_asset() {
    let pixels = [10,20,30,255];
    let image = semio_s_artifact_raster_raster_model::semio_image_from_rgba8(1,1,pixels.to_vec());
    let bytes = png_bytes_from_semio_image(&image).unwrap();
    let source = semio_framework_io_base64::base64_standard_encode(&bytes);
    let (asset_id, asset, layer) = raster_image_layer_and_asset(&source).unwrap();
    assert_eq!(asset.frames[0].rgba8, pixels);
    assert!(raster_image_layer_and_asset("aGVsbG8=").is_err());
    let RasterLayerNode::Pixel { image_key, .. } = &layer else { panic!("expected pixel layer") };
    assert_eq!(image_key.as_deref(), Some(asset_id.as_str()));
}

/// 🧹️ Every fixture document below owns a populated asset pool (one `semio/image` child minted
/// through the real png funnel), so it must reach the artifact's own retirement seam instead of
/// `RasterOwnedMap`'s fail-closed `Drop`.
fn retire(document: RasterSnapshot) {
    semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(document);
}

/// 🧪️ Builds a real one-pixel-layer document whose asset child carries genuinely PNG-encoded
/// content (through the same `mint_raster_asset_child` funnel every mutation uses), so the
/// composite tests below exercise the real materialization path and never a fabricated handle.
fn document_with_solid_layer(red: u8, green: u8, blue: u8, alpha: u8, width: u32, height: u32) -> RasterSnapshot {
    let pixel_count = width as usize * height as usize;
    let mut rgba8 = Vec::with_capacity(pixel_count * 4);
    for _ in 0..pixel_count {
        rgba8.extend_from_slice(&[red, green, blue, alpha]);
    }
    let image = SemioImageSnapshot { schema: STDIO_SEMIOIMAGE_DOCUMENT_SCHEMA.into(), width, height, colorspace: SemioColorspace::Rgba, bit_depth: 8, frames: vec![SemioImageFrame { delay_ms: 0, rgba8 }], icc: None, metadata: Vec::new() };
    raster_document_from_semio_image(image, "fixture", "Fixture").expect("fixture document")
}

#[semio_framework_async_macros::async_test]
async fn composite_applies_persisted_mask_assets_and_linked_transforms() {
    let fixture:serde_json::Value=serde_json::from_str(runtime_fixture_text("../../../🧪️tests/🧫️fixtures/🔬️contract/🎭️mask/🔣️.json")).unwrap();
    let pixels:Vec<u8>=fixture["maskImage"]["pixels"].as_array().unwrap().iter().map(|v|v.as_u64().unwrap() as u8).collect();
    let image=SemioImageSnapshot {schema:STDIO_SEMIOIMAGE_DOCUMENT_SCHEMA.into(),width:3,height:1,colorspace:SemioColorspace::Rgba,bit_depth:8,frames:vec![SemioImageFrame {delay_ms:0,rgba8:pixels}],icc:None,metadata:Vec::new()};
    let bytes=png_bytes_from_semio_image(&image).unwrap();
    for case in fixture["compositing"].as_array().unwrap() {
        let mut document=document_with_solid_layer(255,0,0,255,3,1);
        let asset=crate::mint_raster_asset_child("mask-alpha",&RasterImageAsset {mime:"image/png".into(),data:bytes.clone()});
        document.assets.insert("mask-alpha".into(),asset).unwrap();
        let mask=semio_s_artifact_raster_raster_model::RasterLayerMask {enabled:case["enabled"].as_bool().unwrap(),linked:case["linked"].as_bool().unwrap(),invert:case["invert"].as_bool().unwrap(),width:Some(3),height:Some(1),image_key:Some("mask-alpha".into()),transform:RasterTransform {x:case["maskX"].as_f64().unwrap(),..RasterTransform::default()}};
        document.canvas=semio_s_artifact_raster_raster_model::RasterCanvas {x:-1.5+case["layerX"].as_f64().unwrap(),..semio_s_artifact_raster_raster_model::RasterCanvas::centered(3,1)};
        if case["group"].as_bool().unwrap() {
            let mut children=std::mem::take(&mut document.layers);let mut second=children[0].clone();if let RasterLayerNode::Pixel {id,..}=&mut second{id.push_str("-second");}children.push(second);
            let mut group=semio_s_artifact_raster_raster_model::create_layer_of_kind("group").expect("a layer kind");
            if let RasterLayerNode::Group {children:target,mask:target_mask,transform,opacity,..}=&mut group {*target=children;*target_mask=Some(mask);transform.x=case["layerX"].as_f64().unwrap();*opacity=case["opacity"].as_f64().unwrap() as f32;}
            document.layers.push(group);
        }else if let RasterLayerNode::Pixel {mask:target,transform,opacity,..}=&mut document.layers[0] {*target=Some(mask);transform.x=case["layerX"].as_f64().unwrap();*opacity=case["opacity"].as_f64().unwrap() as f32;}
        let mut job=raster_composite_job(&document).unwrap();let mut preparation=advance_stack(&mut job,1).unwrap();
        assert!(preparation.completed<=1&&!preparation.done,"one unit of budget never finishes preparation");
        for _ in 0..10_000 {if preparation.done{break;}let next=advance_stack(&mut job,1).unwrap();assert!(next.completed>=preparation.completed&&next.completed-preparation.completed<=1&&next.completed<=next.total);preparation=next;}
        job.cancel();
        let result=raster_composite_image(&document);retire(document);
        assert!(preparation.done);assert_eq!(preparation.completed,preparation.total);
        assert_eq!(preparation.total,if case["group"].as_bool().unwrap(){3+15}else{1+6}+usize::from(case["enabled"].as_bool().unwrap()),"planned nodes, one mask chunk and every composited pixel belong to the bounded export job");
        let alpha:Vec<u8>=result.unwrap().frames[0].rgba8.chunks_exact(4).map(|p|p[3]).collect();
        let expected:Vec<u8>=case["alpha"].as_array().unwrap().iter().map(|v|v.as_u64().unwrap() as u8).collect();
        assert_eq!(alpha,expected,"{}",case["name"]);
    }
}

#[semio_framework_async_macros::async_test]
async fn composite_flattens_a_pixel_layer_back_to_its_own_canvas() {
    let document = document_with_solid_layer(10, 20, 30, 255, 4, 2);
    let composite = raster_composite_image(&document).expect("composite");
    assert_eq!((composite.width, composite.height), (4, 2));
    let frame = composite.frames.first().expect("one frame");
    assert_eq!(frame.rgba8.len(), 4 * 2 * 4);
    assert_eq!(&frame.rgba8[..4], &[10, 20, 30, 255]);
    retire(document);
}

#[semio_framework_async_macros::async_test]
async fn composite_preserves_centered_pixels_at_negative_coordinates() {
    let mut document=document_with_solid_layer(12,34,56,255,3,2);
    if let RasterLayerNode::Pixel {transform,..}=&mut document.layers[0] {transform.x=-40.0;transform.y=-20.0;}
    document.canvas=semio_s_artifact_raster_raster_model::RasterCanvas {x:-41.5,y:-21.0,width:3,height:2};
    let composite=raster_composite_image(&document).unwrap();
    assert_eq!((composite.width,composite.height),(3,2));
    assert_eq!(composite.frames[0].rgba8,[12,34,56,255].repeat(6));
    semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(document);
}

#[semio_framework_async_macros::async_test]
async fn composite_applies_a_visible_brightness_adjustment() {
    let mut document = document_with_solid_layer(64, 64, 64, 255, 2, 2);
    let mut adjustment=semio_s_artifact_raster_raster_model::create_layer_of_kind("adjustment").expect("a layer kind");
    if let RasterLayerNode::Adjustment {params,..}=&mut adjustment {if let Some(mut entry)=params.remove_entry("brightness") {drop(entry.take());}params.insert("brightness".into(),semio_framework_value::DslValue::float(0.2)).unwrap();}
    document.layers.push(adjustment);
    let result=raster_composite_image(&document);
    retire(document);
    assert_eq!(result.expect("adjusted composite").frames[0].rgba8,[115,115,115,255].repeat(4));
}

#[semio_framework_async_macros::async_test]
async fn composite_applies_group_opacity_once_after_overlapping_children() {
    let mut document=document_with_solid_layer(255,0,0,255,2,2);
    let mut children=std::mem::take(&mut document.layers);
    let mut second=children[0].clone();if let RasterLayerNode::Pixel {id,..}=&mut second{id.push_str("-second");}children.push(second);
    let mut group=semio_s_artifact_raster_raster_model::create_layer_of_kind("group").expect("a layer kind");
    if let RasterLayerNode::Group {children:target,opacity,..}=&mut group {*target=children;*opacity=0.5;}
    document.layers.push(group);
    let result=raster_composite_image(&document);
    retire(document);
    assert_eq!(result.unwrap().frames[0].rgba8,[255,0,0,128].repeat(4));
}

#[semio_framework_async_macros::async_test]
async fn composite_refuses_a_document_with_nothing_to_flatten() {
    let error = raster_composite_image(&semio_s_artifact_raster_raster_model::io::text::snapshot::snapshot_wire_codec::empty_raster_snapshot()).expect_err("an empty document has no composite");
    assert!(error.contains("nothing to flatten"), "{error}");
}

#[semio_framework_async_macros::async_test]
async fn composite_exports_a_blank_pixel_layer_as_transparent() {
    let document=semio_s_artifact_raster_raster_model::io::text::snapshot::snapshot_wire_codec::empty_raster_document();
    let result=raster_composite_image(&document);
    retire(document);
    let image=result.unwrap();
    assert_eq!((image.width,image.height),(512,512));
    assert!(image.frames[0].rgba8.iter().all(|v|*v==0));
}

/// 🧪️ The two advertised-kind lists must name only formats a leaf really encodes/decodes —
/// `negotiate_wire_format` picks workflow wires straight out of them.
#[semio_framework_async_macros::async_test]
async fn advertised_stdio_kinds_exclude_every_declined_hop() {
    assert!(!export_stdio_kinds().contains(&"stdio.dwg"), "dwg export is declined");
    assert!(!import_stdio_kinds().contains(&"stdio.pdf"), "pdf import is declined");
    assert!(!import_stdio_kinds().contains(&"stdio.dwg") && !import_stdio_kinds().contains(&"stdio.svg"), "vector import needs the native host");
    for kind in ["stdio.bmp", "stdio.gif", "stdio.jpg", "stdio.json", "stdio.png", "stdio.tiff"] {
        assert!(export_stdio_kinds().contains(&kind), "{kind} export is real");
        assert!(import_stdio_kinds().contains(&kind), "{kind} import is real");
    }
    assert!(export_stdio_kinds().contains(&"stdio.svg"), "svg export is real");
    assert!(export_stdio_kinds().contains(&"stdio.pdf"), "pdf export is real");
    assert_eq!(crate::artifact_kind().export_stdio_kinds, export_stdio_kinds().to_vec());
    assert_eq!(crate::artifact_kind().import_stdio_kinds, import_stdio_kinds().to_vec());
}

#[semio_framework_async_macros::async_test]
async fn composite_source_preparation_copies_unique_images_in_bounded_grants() {
    let fixture:serde_json::Value=serde_json::from_str(runtime_fixture_text("../../🧪️tests/🧫️fixtures/🧱️preparation/🔣️.json")).unwrap();
    let pixel:Vec<u8>=fixture["pixel"].as_array().unwrap().iter().map(|v|v.as_u64().unwrap() as u8).collect();
    let width=fixture["width"].as_u64().unwrap() as u32;let height=fixture["height"].as_u64().unwrap() as u32;
    let mut document=document_with_solid_layer(pixel[0],pixel[1],pixel[2],pixel[3],width,height);
    let mut duplicate=document.layers[0].clone();if let RasterLayerNode::Pixel {id,..}=&mut duplicate {id.push_str("-copy");}document.layers.push(duplicate);
    let mut preparation=RasterStackPreparation::new(&document).unwrap();
    assert_eq!(preparation.images.len(),fixture["uniqueImages"].as_u64().unwrap() as usize);
    assert!(preparation.images.values().all(|image|image.pixels.is_empty()));
    assert!(!preparation.advance(&document,0).unwrap());
    for expected in fixture["completedPixels"].as_array().unwrap() {
        let expected=expected.as_u64().unwrap() as usize;
        let done=preparation.advance(&document,usize::MAX).unwrap();
        assert_eq!(preparation.images.values().map(|image|image.pixels.len()/4).sum::<usize>(),expected);
        assert_eq!(done,expected==(width*height) as usize);
    }
    let mut job=preparation.into_job(None,&mut ||Ok(())).unwrap();while !advance_stack(&mut job,32768).unwrap().done {}
    assert_eq!(job.into_result(&mut semio_framework_pixels::BlockingTurns::new(65536)).unwrap().image.pixels,pixel.repeat((width*height) as usize));
    let mut cancelled=RasterStackPreparation::new(&document).unwrap();cancelled.advance(&document,1).unwrap();cancelled.cancel();
    assert!(cancelled.images.is_empty());assert!(cancelled.layers.is_empty());
    assert!(cancelled.advance(&document,1).is_err());assert!(cancelled.into_job(None,&mut ||Ok(())).is_err());
    let incomplete=RasterStackPreparation::new(&document).unwrap();assert!(incomplete.into_job(None,&mut ||Ok(())).is_err());
    retire(document);
}

fn runtime_fixture_text(relative: &str) -> &'static str {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(relative);
    Box::leak(std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("fixture {}: {error}", path.display())).into_boxed_str())
}
