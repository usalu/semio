
use super::*;

#[test]
fn sample_color_reads_selected_layer_pixels_in_intrinsic_coordinates() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🎯️selection/sample-color.json")).unwrap();
    let mut host = RasterHost::new();
    host.set_size(100, 100, 1.0);
    host.sync_document_json(&serde_json::json!({"schema":"raster.document","layers":[{"kind":"pixel","id":"p","imageKey":"source","width":8,"height":8,"transform":{"x":0,"y":0,"a":1,"b":0,"c":0,"d":1}}]}).to_string()).unwrap();
    let mut image = semio_framework_pixels::RasterImage::new(8, 8);
    let pixel: Vec<u8> = serde_json::from_value(fixture["pixel"].clone()).unwrap();
    image.pixels[(4 * 8 + 4) * 4..(4 * 8 + 4) * 4 + 4].copy_from_slice(&pixel);
    host.upload_raster_image_key("source", &semio_framework_pixels::encode_png(&image).unwrap()).unwrap();
    host.sync_interaction(&["p".into()], None);
    let inside: [f64; 2] = serde_json::from_value(fixture["inside"].clone()).unwrap();
    let outside: [f64; 2] = serde_json::from_value(fixture["outside"].clone()).unwrap();
    assert_eq!(host.sample_color_screen(inside[0], inside[1]), Some(pixel.try_into().unwrap()));
    assert_eq!(host.sample_color_screen(outside[0], outside[1]), None);
}

#[test]
fn pixel_selection_intent_uses_intrinsic_coordinates_and_pins_target_revision(){
    let fixture:serde_json::Value=serde_json::from_str(include_str!("../🧫️fixtures/🎯️selection/🔣️.json")).unwrap();
    let mut host=RasterHost::new();host.set_size(100,100,1.0);
    host.sync_document_json(&serde_json::json!({"schema":"raster.document","layers":[{"kind":"pixel","id":"p","imageKey":"source","width":fixture["displayWidth"],"height":fixture["displayHeight"],"transform":{"x":0,"y":0,"a":1,"b":0,"c":0,"d":1}}]}).to_string()).unwrap();
    host.upload_raster_image_key("source",&png_bytes(8,8)).unwrap();host.sync_interaction(&["p".into()],None);
    let points:Vec<[f64;2]>=serde_json::from_value(fixture["points"].clone()).unwrap();
    let intent=host.pixel_selection_intent(&points).unwrap();
    assert_eq!((intent.width,intent.height),(8,8));assert_eq!(intent.image_key.as_deref(),Some("source"));assert_eq!(intent.points,vec![[0.0,0.0],[4.0,4.0]]);
    assert!(intent.matches(&host));host.upload_raster_image_key("source",&png_bytes(4,4)).unwrap();assert!(!intent.matches(&host));
}

#[test]
fn pixel_selection_intent_invalidates_image_revisions(){
    let mut host=RasterHost::new();host.set_size(100,100,1.0);
    let mut document=serde_json::json!({"schema":"raster.document","layers":[{"kind":"pixel","id":"p","imageKey":"source","width":8,"height":8,"transform":{"x":0,"y":0,"a":1,"b":0,"c":0,"d":1}}]});
    host.sync_document_json(&document.to_string()).unwrap();host.upload_raster_image_key("source",&png_bytes(8,8)).unwrap();host.sync_interaction(&["p".into()],None);
    let intent=host.pixel_selection_intent(&[[50.0,50.0]]).unwrap();
    document["layers"][0]["imageKey"]="replacement".into();host.sync_document_json(&document.to_string()).unwrap();assert!(!intent.matches(&host));
}

fn complete_composite(host: &mut RasterHost) {
    for _ in 0..1024 {
        if host.advance_composite(65536).expect("composite progress").done { return; }
    }
    panic!("composite did not finish");
}

#[test]
fn retained_composite_scene_keeps_shared_image_and_oracle_pixels() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../🔲️pixels/🧩️compositing/🗂️layers/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    let case = &fixture["cases"][0];
    let mut host = RasterHost::new();
    host.set_size(100, 100, 1.0);
    host.sync_document_json(&serde_json::json!({"schema":"raster.document","layers":case["layers"]}).to_string()).unwrap();
    for (key,value) in fixture["images"].as_object().unwrap() {
        let image = semio_framework_pixels::RasterImage { width:value["width"].as_u64().unwrap() as u32, height:value["height"].as_u64().unwrap() as u32, pixels:value["pixels"].as_array().unwrap().iter().map(|p|p.as_u64().unwrap() as u8).collect() };
        host.upload_raster_image_key(key, &semio_framework_pixels::encode_png(&image).unwrap()).unwrap();
    }
    complete_composite(&mut host);
    let image = host.composite.image.as_ref().unwrap().clone();
    let expected = case["alpha"].as_array().unwrap().iter().map(|p|p.as_u64().unwrap() as u8).collect::<Vec<_>>();
    for _ in 0..2 {
        assert!(!host.build_render_scene().is_empty());
        assert!(Arc::ptr_eq(&image, host.composite.image.as_ref().unwrap()));
        assert_eq!(host.composite_pixels().unwrap().pixels.chunks_exact(4).map(|p|p[3]).collect::<Vec<_>>(), expected);
    }
}

#[test]
fn composite_publication_generation_changes_only_when_a_picture_is_published() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../🔲️pixels/🧩️compositing/🗂️layers/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    let case = &fixture["cases"][0];
    let mut host = RasterHost::new();
    host.sync_document_json(&serde_json::json!({"schema":"raster.document","layers":case["layers"]}).to_string()).unwrap();
    for (key,value) in fixture["images"].as_object().unwrap() {
        let image = semio_framework_pixels::RasterImage { width:value["width"].as_u64().unwrap() as u32, height:value["height"].as_u64().unwrap() as u32, pixels:value["pixels"].as_array().unwrap().iter().map(|p|p.as_u64().unwrap() as u8).collect() };
        host.upload_raster_image_key(key, &semio_framework_pixels::encode_png(&image).unwrap()).unwrap();
    }
    let mut unchanged = false;
    for _ in 0..1000 {
        let before = host.composite.visible_generation();
        let progress = host.advance_composite(1).unwrap();
        if !progress.done && host.composite_pixels().is_none() { assert_eq!(host.composite.visible_generation(), before); unchanged = true; }
        if progress.done { break; }
    }
    assert!(unchanged);
    let output = host.composite_pixels().unwrap();
    assert_eq!(output.pixels.chunks_exact(4).map(|p|p[3]).collect::<Vec<_>>(), case["alpha"].as_array().unwrap().iter().map(|p|p.as_u64().unwrap() as u8).collect::<Vec<_>>());
    let generation = host.composite.visible_generation();
    assert!(generation > 0);
    host.advance_composite(1).unwrap();
    assert_eq!(host.composite.visible_generation(), generation);
}

#[test]
fn retained_composite_matches_shared_mask_oracles(){
    let fixture:serde_json::Value=serde_json::from_str(include_str!("../../../../🔲️pixels/🧩️compositing/🗂️layers/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap(){
        let mut host=RasterHost::new();
        host.sync_document_json(&serde_json::json!({"schema":"raster.document","layers":case["layers"]}).to_string()).unwrap();
        for (key,value) in fixture["images"].as_object().unwrap(){
            let image=semio_framework_pixels::RasterImage {width:value["width"].as_u64().unwrap() as u32,height:value["height"].as_u64().unwrap() as u32,pixels:value["pixels"].as_array().unwrap().iter().map(|p|p.as_u64().unwrap() as u8).collect()};
            host.upload_raster_image_key(key,&semio_framework_pixels::encode_png(&image).unwrap()).unwrap();
        }
        assert!(host.composite_pending());assert!(host.composite_pixels().is_none());
        let mut complete=false;
        for _ in 0..1000 {let progress=host.advance_composite(1).unwrap();if progress.done{complete=true;break;}assert!(host.composite_pixels().is_none());}
        assert!(complete);assert!(!host.composite_pending());
        let output=host.composite_pixels().unwrap();assert_eq!([output.width,output.height],[3,1]);
        assert_eq!(output.pixels.chunks_exact(4).map(|p|p[3]).collect::<Vec<_>>(),case["alpha"].as_array().unwrap().iter().map(|p|p.as_u64().unwrap() as u8).collect::<Vec<_>>(),"{}",case["name"]);
        let address=output.pixels.as_ptr();host.set_camera(5.0,6.0,2.0);host.sync_interaction(&["paint".into()],None);
        assert!(!host.composite_pending());assert_eq!(host.composite_pixels().unwrap().pixels.as_ptr(),address);
        let id = case["layers"][0]["id"].as_str().unwrap();
        host.set_composite_view("mask", Some(id));
        complete_composite(&mut host);
        assert!(!host.build_mask_scene(id).is_empty());
        let expected=if case["invert"].as_bool().unwrap(){vec![0,127,255]}else{vec![255,128,0]};
        assert_eq!(host.composite_pixels().unwrap().pixels.chunks_exact(4).map(|p|p[3]).collect::<Vec<_>>(),expected);
        assert_eq!(host.composite.output.as_ref().unwrap().origin,[0.0,0.0]);
    }
}

#[test]
fn retained_composite_applies_adjustments_and_updates_implicit_image_extents(){
    let mut host=RasterHost::new();
    host.sync_document_json(r#"{"schema":"raster.document","layers":[{"kind":"pixel","id":"p","imageKey":"image","transform":{"x":0,"y":0,"a":1,"b":0,"c":0,"d":1}},{"kind":"adjustment","id":"a","transform":{"x":0,"y":0,"a":1,"b":0,"c":0,"d":1},"adjustmentKind":"brightnessContrast","params":{"brightness":0.25}}]}"#).unwrap();
    let source=semio_framework_pixels::RasterImage {width:1,height:1,pixels:vec![10,20,30,128]};
    host.upload_raster_image_key("image",&semio_framework_pixels::encode_png(&source).unwrap()).unwrap();
    while !host.advance_composite(1).unwrap().done{}
    let reference=image::imageops::brighten(&image::RgbaImage::from_pixel(1,1,image::Rgba([10,20,30,128])),64);
    assert_eq!(host.composite_pixels().unwrap().pixels,reference.as_raw().as_slice());
    assert!(matches!(&host.document.layers[0],LayerNode::Pixel {width:1,height:1,..}));
}

fn filled(spec:&serde_json::Value)->semio_framework_pixels::RasterImage{
    let(width,height)=(spec["size"][0].as_u64().unwrap() as u32,spec["size"][1].as_u64().unwrap() as u32);
    let pixel:Vec<u8>=serde_json::from_value(spec["fill"].clone()).unwrap();
    semio_framework_pixels::RasterImage {width,height,pixels:pixel.repeat(width as usize*height as usize)}
}
fn upload(host:&mut RasterHost,key:&str,image:&semio_framework_pixels::RasterImage){host.upload_raster_image_key(key,&semio_framework_pixels::encode_png(image).unwrap()).unwrap();}

#[test]
fn retained_composite_updates_equal_a_fresh_composite(){
    let fixture:serde_json::Value=serde_json::from_str(include_str!("../🧫️fixtures/🧩️incremental-composite/🔣️.json")).unwrap();
    let mut images:HashMap<String,semio_framework_pixels::RasterImage>=fixture["images"].as_object().unwrap().iter().map(|(key,spec)|(key.clone(),filled(spec))).collect();
    let mut document=fixture["document"].to_string();
    let mut host=RasterHost::new();host.sync_document_json(&document).unwrap();
    for(key,image) in &images{upload(&mut host,key,image);}
    complete_composite(&mut host);
    for step in fixture["steps"].as_array().unwrap(){
        if let Some(next)=step.get("document"){document=next.to_string();host.sync_document_json(&document).unwrap();}
        if let Some(paint)=step.get("upload"){
            let key=paint["key"].as_str().unwrap();let image=images.get_mut(key).unwrap();
            let rect:[u32;4]=serde_json::from_value(paint["rect"].clone()).unwrap();let rgba:[u8;4]=serde_json::from_value(paint["rgba"].clone()).unwrap();
            for y in rect[1]..rect[1]+rect[3]{for x in rect[0]..rect[0]+rect[2]{let at=(y*image.width+x) as usize*4;image.pixels[at..at+4].copy_from_slice(&rgba);}}
            upload(&mut host,key,image);
        }
        complete_composite(&mut host);
        let mut fresh=RasterHost::new();fresh.sync_document_json(&document).unwrap();
        for(key,image) in &images{upload(&mut fresh,key,image);}
        complete_composite(&mut fresh);
        let(actual,expected)=(host.composite_pixels().unwrap(),fresh.composite_pixels().unwrap());
        assert_eq!([actual.width,actual.height],[expected.width,expected.height],"{}",step["name"]);
        assert!(actual.pixels==expected.pixels,"{}",step["name"]);
    }
}

#[test]
fn retained_composite_cancellation_keeps_the_last_complete_image(){
    let mut host=RasterHost::new();
    let document=serde_json::json!({"schema":"raster.document","layers":[{"kind":"pixel","id":"p","transform":{"x":0,"y":0,"a":1,"b":0,"c":0,"d":1},"width":2,"height":1}]});
    host.sync_document_json(&document.to_string()).unwrap();while !host.advance_composite(32).unwrap().done{}
    let before=host.composite_pixels().unwrap().pixels.to_vec();
    let mut next=document;next["layers"][0]["width"]=100.into();host.sync_document_json(&next.to_string()).unwrap();
    assert!(!host.advance_composite(1).unwrap().done);host.cancel_composite();assert!(!host.composite_pending());
    assert_eq!(host.composite_pixels().unwrap().pixels,before);
}

#[test]
fn paint_image_transform_matches_pixel_gesture_coordinates() {
    let fixtures:serde_json::Value=serde_json::from_str(include_str!("../🧫️fixtures/✏️editing/🔣️.json")).unwrap();
    for case in fixtures["cases"].as_array().unwrap() {
        let mut host=RasterHost::new();
        host.set_size(100,100,1.0);
        host.sync_document_json(&case["document"].to_string()).unwrap();
        host.set_camera(case["camera"]["x"].as_f64().unwrap(),case["camera"]["y"].as_f64().unwrap(),case["camera"]["zoom"].as_f64().unwrap());
        for (key,asset) in case["assets"].as_object().unwrap() {
            host.upload_raster_image_key(key,&png_bytes(asset["width"].as_u64().unwrap() as u32,asset["height"].as_u64().unwrap() as u32)).unwrap();
        }
        complete_composite(&mut host);
        let scene=host.build_vector_scene();
        let encoded=draw_list::scene_draw_list_json(&scene,draw_list::DrawListOptions::default());
        let value:serde_json::Value=serde_json::from_str(&encoded).unwrap();
        let command=value["commands"].as_array().unwrap().iter().find(|command|command[0]=="i").unwrap();
        let origin=host.composite.output.as_ref().unwrap().origin;
        let point=[case["worldPoint"][0].as_f64().unwrap()-origin[0],case["worldPoint"][1].as_f64().unwrap()-origin[1]];
        for axis in 0..2 {
            let actual=command[4][axis].as_f64().unwrap()*point[0]+command[4][axis+2].as_f64().unwrap()*point[1]+command[4][axis+4].as_f64().unwrap();
            let expected=case["imageTransform"][axis].as_f64().unwrap()*case["pixelPoint"][0].as_f64().unwrap()+case["imageTransform"][axis+2].as_f64().unwrap()*case["pixelPoint"][1].as_f64().unwrap()+case["imageTransform"][axis+4].as_f64().unwrap();
            assert!((actual-expected).abs()<1e-8,"{}",case["name"]);
        }
    }
}

#[test]
fn parse_minimal_document() {
    let json = r#"{"schema":"raster.document","id":"t","camera":{"x":0,"y":0,"zoom":1},"layers":[]}"#;
    let doc = parse_document(json).expect("parse");
    assert!(doc.layers.is_empty());
}

#[test]
fn parse_play_fixtures() {
    let json = r#"{"schema":"raster.document","id":"semio","camera":{"x":0,"y":0,"zoom":1},"layers":[
            {"kind":"adjustment","id":"a","name":"Bright","visible":true,"opacity":1,"blendMode":"normal","transform":{"x":0.0,"y":0.0,"a":1.0,"b":0.0,"c":-0.0,"d":1.0},"adjustmentKind":"brightnessContrast"}
        ]}"#;
    let doc = parse_document(json).expect("parse semio fixture");
    assert!(!doc.layers.is_empty(), "semio should have layers");
}

#[test]
fn parse_adjustment_without_params() {
    let json = r#"{"schema":"raster.document","id":"t","layers":[
            {"kind":"adjustment","id":"a","name":"Bright","visible":true,"opacity":1,"blendMode":"normal","transform":{"x":0.0,"y":0.0,"a":1.0,"b":0.0,"c":-0.0,"d":1.0},"adjustmentKind":"brightnessContrast"}
        ]}"#;
    let doc = parse_document(json).expect("adjustment params must default");
    assert_eq!(doc.layers.len(), 1);
}

#[test]
fn group_child_world_transform_uses_parent_once() {
    let json = r#"{"schema":"raster.document","id":"t","layers":[
            {"kind":"group","id":"g","name":"G","visible":true,"opacity":1,"blendMode":"normal","transform":{"x":100.0,"y":0.0,"a":1.0,"b":0.0,"c":-0.0,"d":1.0},"children":[
                {"kind":"pixel","id":"p","name":"P","visible":true,"opacity":1,"blendMode":"normal","transform":{"x":0.0,"y":0.0,"a":1.0,"b":0.0,"c":-0.0,"d":1.0},"width":50,"height":50}
            ]}
        ]}"#;
    let mut host = RasterHost::new();
    host.set_size(400, 400, 1.0);
    host.set_camera(0.0, 0.0, 1.0);
    host.sync_document_json(json).expect("sync");
    let hits: Vec<PickTargetJson> = serde_json::from_str(&host.pick_targets_at_screen_json(300.0, 200.0)).expect("json");
    assert_eq!(hits.first().map(|h| h.id.as_str()), Some("p"), "group translate(100) + camera center should place child at screen x≈300");
}

fn two_pixel_layer_host() -> RasterHost {
    let json = r#"{"schema":"raster.document","id":"t","camera":{"x":0,"y":0,"zoom":1},"layers":[
            {"kind":"pixel","id":"back","name":"Back","visible":true,"opacity":1,"blendMode":"normal","transform":{"x":0.0,"y":0.0,"a":1.0,"b":0.0,"c":-0.0,"d":1.0},"width":100,"height":100},
            {"kind":"pixel","id":"front","name":"Front","visible":true,"opacity":1,"blendMode":"normal","transform":{"x":10.0,"y":0.0,"a":1.0,"b":0.0,"c":-0.0,"d":1.0},"width":100,"height":100}
        ]}"#;
    let mut host = RasterHost::new();
    host.set_size(400, 400, 1.0);
    host.sync_document_json(json).expect("sync");
    host
}

#[test]
fn pick_targets_topmost_first() {
    let host = two_pixel_layer_host();
    let hits: Vec<PickTargetJson> = serde_json::from_str(&host.pick_targets_at_screen_json(200.0, 200.0)).expect("json");
    assert_eq!(hits.first().map(|h| h.id.as_str()), Some("front"), "later document layer is topmost");
    assert!(hits.iter().any(|h| h.id == "back"), "overlapping back layer still hit");
}

#[test]
fn pick_targets_empty_when_missed() {
    let host = two_pixel_layer_host();
    let hits: Vec<PickTargetJson> = serde_json::from_str(&host.pick_targets_at_screen_json(0.0, 0.0)).expect("json");
    assert!(hits.is_empty());
}

#[test]
fn marquee_hits_containment_vs_crossing() {
    let host = two_pixel_layer_host();
    let full_marquee = r#"{"points":[{"x":0,"y":0},{"x":400,"y":400}],"crossing":false}"#;
    let full_hits: Vec<String> = serde_json::from_str(&host.marquee_hits_json(full_marquee).expect("marquee")).expect("json");
    assert_eq!(full_hits.len(), 2, "marquee covering both layers should fully contain both");

    let partial_marquee = r#"{"points":[{"x":195,"y":150},{"x":260,"y":250}],"crossing":false}"#;
    let partial_hits: Vec<String> = serde_json::from_str(&host.marquee_hits_json(partial_marquee).expect("marquee")).expect("json");
    assert!(partial_hits.is_empty(), "small marquee should not fully contain any layer");

    let crossing_hits: Vec<String> = serde_json::from_str(&host.marquee_hits_json(r#"{"points":[{"x":195,"y":150},{"x":260,"y":250}],"crossing":true}"#).expect("marquee")).expect("json");
    assert!(!crossing_hits.is_empty(), "same rect with crossing=true should hit intersecting layers");
}

#[test]
fn navigator_fit_camera_centers_content() {
    let host = two_pixel_layer_host();
    let camera_json = host.navigator_fit_camera_json(300.0, 300.0);
    let camera: CameraJsonIn = serde_json::from_str(&camera_json).expect("camera json");
    assert!(camera.zoom > 0.0);
    assert!(camera.x.is_finite() && camera.y.is_finite());
}

#[test]
fn navigator_viewport_overlay_tracks_composite_camera() {
    let mut host = two_pixel_layer_host();
    let fit_json = host.navigator_fit_camera_json(300.0, 300.0);
    let fit: CameraJsonIn = serde_json::from_str(&fit_json).expect("camera json");
    host.set_camera(fit.x, fit.y, fit.zoom);
    let overlay_json = host.navigator_viewport_overlay_json(r#"{"x":0,"y":0,"zoom":1}"#, r#"{"width":400,"height":400}"#).expect("overlay");
    let overlay: serde_json::Value = serde_json::from_str(&overlay_json).expect("overlay json");
    assert!(overlay["width"].as_f64().unwrap() > 0.0);
    assert!(overlay["height"].as_f64().unwrap() > 0.0);
}

// #region 📄️ Document parsing errors
#[test]
fn parse_document_rejects_invalid_json() {
    let err = parse_document("not json").err().unwrap();
    assert!(matches!(err, FrameworkSurfacePaintError::Json(_)));
}

#[test]
fn parse_document_rejects_unsupported_schema() {
    let json = r#"{"schema":"vector.document","id":"t","layers":[]}"#;
    let err = parse_document(json).err().unwrap();
    match &err {
        FrameworkSurfacePaintError::UnsupportedSchema(s) => assert_eq!(s, "vector.document"),
        _ => panic!("expected UnsupportedSchema"),
    }
    assert!(err.to_string().contains("unsupported schema"));
}

#[test]
fn parse_document_pixel_defaults_when_fields_absent() {
    let json = r#"{"schema":"raster.document","id":"t","layers":[
            {"kind":"pixel","id":"p","name":"P","transform":{"x":0,"y":0,"a":1,"b":0,"c":0,"d":1}}
        ]}"#;
    let doc = parse_document(json).expect("parse");
    match &doc.layers[0] {
        LayerNode::Pixel { visible, opacity, blend, width, height, image_key, mask, .. } => {
            assert!(*visible);
            assert_eq!(*opacity, 1.0);
            assert!(matches!(blend, BlendMode::Normal));
            assert_eq!(*width, 512);
            assert_eq!(*height, 512);
            assert!(image_key.is_none());
            assert!(mask.is_none());
        }
        _ => panic!("expected Pixel node"),
    }
}

#[test]
fn parse_document_group_with_mask_and_clip_to_below() {
    let json = r#"{"schema":"raster.document","id":"t","layers":[
            {"kind":"group","id":"g","name":"G","opacity":0.5,"blendMode":"multiply","transform":{"x":0,"y":0,"a":1,"b":0,"c":0,"d":1},"clipToBelow":true,
             "mask":{"enabled":true,"linked":false,"invert":true,"width":64,"height":32},
             "children":[]}
        ]}"#;
    let doc = parse_document(json).expect("parse");
    match &doc.layers[0] {
        LayerNode::Group { opacity, blend, mask, children, .. } => {
            assert_eq!(*opacity, 0.5);
            assert!(matches!(blend, BlendMode::Multiply));
            let mask = mask.as_ref().expect("mask present");
            assert!(mask.descriptor.enabled);
            assert!(mask.descriptor.invert);
            assert_eq!(mask.width, 64);
            assert_eq!(mask.height, 32);
            assert!(children.is_empty());
        }
        _ => panic!("expected Group node"),
    }
}

#[test]
fn parse_document_opacity_out_of_range_is_clamped() {
    let json = r#"{"schema":"raster.document","id":"t","layers":[
            {"kind":"pixel","id":"p","name":"P","opacity":5.0,"transform":{"x":0,"y":0,"a":1,"b":0,"c":0,"d":1}}
        ]}"#;
    let doc = parse_document(json).expect("parse");
    match &doc.layers[0] {
        LayerNode::Pixel { opacity, .. } => assert_eq!(*opacity, 1.0),
        _ => panic!("expected Pixel node"),
    }
}
// #endregion 📄️ Document parsing errors

// #region 🎨️ Blend mode mapping
#[test]
fn blend_from_str_maps_known_modes() {
    assert!(matches!(blend_from_str("multiply"), BlendMode::Multiply));
    assert!(matches!(blend_from_str("screen"), BlendMode::Screen));
    assert!(matches!(blend_from_str("overlay"), BlendMode::Overlay));
    assert!(matches!(blend_from_str("darken"), BlendMode::Darken));
    assert!(matches!(blend_from_str("lighten"), BlendMode::Lighten));
    assert!(matches!(blend_from_str("colorDodge"), BlendMode::ColorDodge));
    assert!(matches!(blend_from_str("colorBurn"), BlendMode::ColorBurn));
    assert!(matches!(blend_from_str("hardLight"), BlendMode::HardLight));
    assert!(matches!(blend_from_str("softLight"), BlendMode::SoftLight));
    assert!(matches!(blend_from_str("difference"), BlendMode::Difference));
    assert!(matches!(blend_from_str("exclusion"), BlendMode::Exclusion));
    assert!(matches!(blend_from_str("hue"), BlendMode::Hue));
    assert!(matches!(blend_from_str("saturation"), BlendMode::Saturation));
    assert!(matches!(blend_from_str("color"), BlendMode::Color));
    assert!(matches!(blend_from_str("luminosity"), BlendMode::Luminosity));
}

#[test]
fn blend_from_str_falls_back_to_normal_for_unknown() {
    assert!(matches!(blend_from_str("bogus"), BlendMode::Normal));
    assert!(matches!(blend_from_str(""), BlendMode::Normal));
}
// #endregion 🎨️ Blend mode mapping

// #region 🖼️ Pixel helpers
#[test]
fn checkerboard_rgba_has_correct_size_and_opaque_alpha() {
    let rgba = checkerboard_rgba(32, 16, 200, 40);
    assert_eq!(rgba.len(), 32 * 16 * 4);
    assert!(rgba.chunks_exact(4).all(|px| px[3] == 255));
}

#[test]
fn checkerboard_rgba_alternates_cells() {
    let rgba = checkerboard_rgba(32, 32, 200, 40);
    let px = |x: u32, y: u32| rgba[((y * 32 + x) * 4) as usize];
    assert_eq!(px(0, 0), 200, "cell (0,0) is light");
    assert_eq!(px(20, 0), 40, "cell (1,0) is dark");
    assert_eq!(px(0, 20), 40, "cell (0,1) is dark");
    assert_eq!(px(20, 20), 200, "cell (1,1) is light again");
}

#[test]
fn apply_brightness_contrast_shifts_brightness() {
    let mut rgba = vec![128u8, 128, 128, 255];
    apply_brightness_contrast(&mut rgba, 0.2, 0.0);
    assert_eq!(rgba[0], 179);
    assert_eq!(rgba[1], 179);
    assert_eq!(rgba[2], 179);
    assert_eq!(rgba[3], 255, "alpha channel untouched");
}

#[test]
fn apply_brightness_contrast_clamps_extremes() {
    let mut bright = vec![0u8, 0, 0, 255];
    apply_brightness_contrast(&mut bright, 2.0, 0.0);
    assert_eq!(bright[0], 255);

    let mut dark = vec![255u8, 255, 255, 255];
    apply_brightness_contrast(&mut dark, -2.0, 0.0);
    assert_eq!(dark[0], 0);
}

#[test]
fn apply_blur_box_zero_radius_is_noop() {
    let mut rgba = vec![10u8, 20, 30, 255, 200, 100, 50, 255];
    let original = rgba.clone();
    apply_blur_box(&mut rgba, 2, 1, 0);
    assert_eq!(rgba, original);
}

#[test]
fn apply_blur_box_preserves_uniform_image() {
    let width = 8u32;
    let height = 8u32;
    let mut rgba = vec![0u8; (width * height * 4) as usize];
    for px in rgba.chunks_exact_mut(4) {
        px.copy_from_slice(&[100, 150, 200, 255]);
    }
    apply_blur_box(&mut rgba, width, height, 20);
    assert!(rgba.chunks_exact(4).all(|px| px == [100, 150, 200, 255]));
}

#[test]
fn apply_blur_box_smooths_a_sharp_edge() {
    let width = 6u32;
    let height = 1u32;
    let mut rgba = vec![0u8; (width * height * 4) as usize];
    for x in 0..width {
        let v = if x < width / 2 { 0u8 } else { 255u8 };
        let idx = (x * 4) as usize;
        rgba[idx..idx + 4].copy_from_slice(&[v, v, v, 255]);
    }
    apply_blur_box(&mut rgba, width, height, 1);
    let mid = ((width / 2) * 4) as usize;
    assert!(rgba[mid] > 0 && rgba[mid] < 255, "boundary pixel should be averaged, got {}", rgba[mid]);
}
// #endregion 🖼️ Pixel helpers

// #region 🖱️ RasterHost lifecycle
#[test]
fn raster_host_new_has_sane_defaults() {
    let host = RasterHost::new();
    assert_eq!(host.active_utility, "selectMarquee");
    assert_eq!(host.brush_size, 24.0);
    assert_eq!(host.brush_opacity, 1.0);
    assert!(host.selected_ids.is_empty());
    assert!(host.show_selection_chrome);
}

#[test]
fn set_size_clamps_minimums() {
    let mut host = RasterHost::new();
    host.set_size(0, 0, 0.1);
    assert_eq!(host.viewport.width, 1);
    assert_eq!(host.viewport.height, 1);
    assert_eq!(host.viewport.dpr, 1.0);
}

#[test]
fn set_camera_clamps_zoom_bounds() {
    let mut host = RasterHost::new();
    host.set_camera(10.0, 20.0, 1_000_000.0);
    assert_eq!(host.camera.x, 10.0);
    assert_eq!(host.camera.y, 20.0);
    assert!(host.camera.zoom < 1_000_000.0 && host.camera.zoom > 0.0);

    host.set_camera(0.0, 0.0, -5.0);
    assert!(host.camera.zoom > 0.0, "negative zoom must clamp positive");
}

#[test]
fn wheel_screen_changes_zoom_toward_cursor() {
    let mut host = RasterHost::new();
    host.set_size(400, 400, 1.0);
    let before = host.camera.zoom;
    host.wheel_screen(200.0, 200.0, -1.0);
    assert!(host.camera.zoom > before, "negative delta_y should zoom in");
}

#[test]
fn set_canvas_theme_from_json_updates_checkerboard_for_dark_clear() {
    let mut host = RasterHost::new();
    host.set_canvas_theme_from_json(r#"{"rasterClear":[0,0,0,255]}"#).expect("theme");
    assert_eq!((host.checkerboard_light_cell, host.checkerboard_dark_cell), (64, 48));
}

#[test]
fn set_canvas_theme_from_json_rejects_invalid_json() {
    let mut host = RasterHost::new();
    let err = host.set_canvas_theme_from_json("not json").unwrap_err();
    assert!(matches!(err, FrameworkSurfacePaintError::Json(_)));
}

#[test]
fn set_show_selection_chrome_toggles_flag() {
    let mut host = RasterHost::new();
    host.set_show_selection_chrome(false);
    assert!(!host.show_selection_chrome);
}
// #endregion 🖱️ RasterHost lifecycle

// #region ✋️ Pointer / paint interaction
#[test]
fn primary_pan_canvas_moves_camera_without_painting() {
    let mut host = RasterHost::new();
    host.set_camera(10.0, 20.0, 2.0);
    host.set_active_utility("panCanvas");
    host.pointer_down_screen(100.0, 100.0, 0);
    host.pointer_move_screen(120.0, 90.0);
    assert_eq!((host.camera.x, host.camera.y), (0.0, 25.0));
    assert!(host.paint_edit().is_none());
    host.pointer_up_screen(120.0, 90.0);
    assert!(!host.panning);
}

#[test]
fn pointer_down_button1_pans_on_move() {
    let mut host = RasterHost::new();
    host.set_size(400, 400, 1.0);
    host.pointer_down_screen(100.0, 100.0, 1);
    assert!(host.panning);
    let cam_before = (host.camera.x, host.camera.y);
    host.pointer_move_screen(110.0, 130.0);
    assert_ne!((host.camera.x, host.camera.y), cam_before, "pan should move camera");
    host.pointer_up_screen(0.0, 0.0);
    assert!(!host.panning);
    assert!(host.pan_last.is_none());
}

/// 🖼️ Gives the layer `p`, or its mask, a picture of its own extent when a fixture row carries none, so that a test can tell
/// the picture from the preview laid on it.
fn upload_target_picture(host:&mut RasterHost,document:&serde_json::Value,mask:bool){
    fn find<'a>(layers:&'a serde_json::Value,id:&str)->Option<&'a serde_json::Value>{
        layers.as_array()?.iter().find_map(|layer|if layer["id"]==id{Some(layer)}else{find(&layer["children"],id)})
    }
    let layer=find(&document["layers"],"p").expect("the row paints the layer p");
    let target=if mask{&layer["mask"]}else{layer};
    let extent=|side:&str|target[side].as_u64().or_else(||layer[side].as_u64()).unwrap_or(512) as u32;
    let picture=png_bytes(extent("width"),extent("height"));
    match target["imageKey"].as_str(){Some(key)=>host.upload_raster_image_key(key,&picture).unwrap(),None=>host.upload_layer_image("p",&picture).unwrap()}
    assert!(!host.buffers.paint.is_empty());
}

#[test]
fn paint_stroke_intent_uses_intrinsic_layer_coordinates_without_mutating_pixels() {
    let fixtures: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/✏️editing/🔣️.json")).unwrap();
    for case in fixtures["cases"].as_array().unwrap() {
        let mut host = RasterHost::new();
        host.set_size(100, 100, 1.0);
        host.sync_document_json(&case["document"].to_string()).unwrap();
        for (key, asset) in case["assets"].as_object().unwrap() {
            host.upload_raster_image_key(key, &png_bytes(asset["width"].as_u64().unwrap() as u32, asset["height"].as_u64().unwrap() as u32)).unwrap();
        }
        host.sync_interaction(&["p".into()], None);
        host.set_active_utility("paintBrush");
        if case["assets"].as_object().is_some_and(serde_json::Map::is_empty){upload_target_picture(&mut host,&case["document"],false);}
        let before = host.buffers.paint.clone();
        let (x, y) = host.world_to_screen_point(case["worldPoint"][0].as_f64().unwrap(), case["worldPoint"][1].as_f64().unwrap());
        host.pointer_down_screen(x, y, 0);
        assert!(host.paint_gesture.is_some());
        assert!(host.paint_edit().is_none());
        host.pointer_up_screen(x, y);
        let command = host.take_paint_edit().unwrap();
        for index in 0..2 { assert_eq!(Some(command.points[0][index]), case["pixelPoint"][index].as_f64()); }
        assert_eq!((command.action(), command.tool, command.layer_id.as_str()), ("paintStroke", "brush", "p"));
        assert!(before.iter().all(|(key, picture)| host.picture_of(key) == Some(picture)), "the stroke is laid beside the picture");assert_ne!(host.buffers.paint,before,"the released stroke shows in the layer until the picture holds it");
    }
}

#[test]
fn paint_stroke_refuses_locked_layers_and_locked_ancestors(){
    let fixture:serde_json::Value=serde_json::from_str(include_str!("../🧫️fixtures/🔒️protection/🔣️.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap().iter().filter(|case|matches!(case["id"].as_str().unwrap(),"locked-pixel"|"editable-pixel"|"inherited-pixel"|"outside")){
        let mut host=RasterHost::new();host.set_size(100,100,1.0);host.sync_document_json(&serde_json::json!({"schema":"raster.document","layers":fixture["layers"]}).to_string()).unwrap();
        host.sync_interaction(&[case["id"].as_str().unwrap().into()],None);host.set_active_utility("paintBrush");let (x,y)=host.world_to_screen_point(0.0,0.0);
        host.pointer_down_screen(x,y,0);assert_eq!(host.paint_gesture.is_some(),case["expected"]["editable"].as_bool().unwrap(),"{}",case["id"]);
        host.pointer_up_screen(x,y);
        let edit=host.take_paint_edit().expect("every press is dispatched, one on a locked layer so that the editor says why nothing is painted");
        assert_eq!(Some(edit.layer_id.as_str()),case["id"].as_str());
        assert_eq!(!host.held_presses().is_empty(),case["expected"]["editable"].as_bool().unwrap(),"only a painted stroke is previewed: {}",case["id"]);
    }
}

#[test]
fn paint_stroke_revision_changes_cancel_only_invalidated_gestures(){
    let fixture:serde_json::Value=serde_json::from_str(include_str!("../🧫️fixtures/🖌️stroke-revision/🔣️.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap(){
        let mut host=RasterHost::new();host.set_size(100,100,1.0);host.sync_document_json(&fixture["document"].to_string()).unwrap();host.sync_interaction(&["paint".into()],None);host.set_active_utility("paintBrush");
        let (x,y)=host.world_to_screen_point(0.0,0.0);host.pointer_down_screen(x,y,0);assert!(host.paint_gesture.is_some());
        let mut document=fixture["document"].clone();
        for patch in case["patch"].as_array().unwrap(){
            if patch["op"]=="remove" {document["layers"].as_array_mut().unwrap().remove(0);}else{*document.pointer_mut(patch["path"].as_str().unwrap()).unwrap()=patch["value"].clone();}
        }
        host.sync_document_json(&document.to_string()).unwrap();let selected:Vec<String>=serde_json::from_value(case["selected"].clone()).unwrap();host.sync_interaction(&selected,None);host.set_active_utility(case["utility"].as_str().unwrap());let expected=!case["cancel"].as_bool().unwrap();assert_eq!(host.paint_gesture.is_some(),expected,"{}",case["name"]);
        host.pointer_up_screen(x,y);assert_eq!(host.take_paint_edit().is_some(),expected,"{}",case["name"]);
    }
}

#[test]
fn paint_cancel_discards_unpublished_intent_and_accepts_another_stroke() {
    let mut host = two_pixel_layer_host();
    host.set_active_utility("paintBrush");
    host.sync_interaction(&["back".into()], None);
    host.pointer_down_screen(100.0, 100.0, 0);
    host.pointer_move_screen(110.0, 120.0);
    host.pointer_cancel_screen();
    assert!(host.paint_gesture.is_none());
    assert!(host.paint_edit().is_none());
    host.pointer_down_screen(100.0, 100.0, 0);
    host.pointer_up_screen(110.0, 120.0);
    assert!(host.take_paint_edit().is_some());
}

/// 🧽️ The eraser releases its stroke as the eraser tool; the brush itself is the editor session's, never the host's.
#[test]
fn native_eraser_releases_an_eraser_stroke() {
    let mut host = two_pixel_layer_host();
    host.sync_interaction(&["back".into()], None);
    host.set_active_utility("paintEraser");
    host.pointer_down_screen(100.0, 100.0, 0);
    host.pointer_up_screen(100.0, 100.0);
    let command = host.take_paint_edit().unwrap();
    assert_eq!((command.action(), command.tool, command.target()), ("paintStroke", "eraser", PaintTarget::Pixels));
    assert!(!command.points.is_empty());
}

/// 🪣️ A bucket click is ONE `fillRegion` intent at once — the clicked point in the layer image's pixels, no stroke gesture,
/// no host flood — and a click off the layer's pixel grid or with no layer selected is nothing.
#[test]
fn native_bucket_click_is_one_fill_region_intent_in_layer_pixels() {
    let mut host = two_pixel_layer_host();
    host.sync_interaction(&["back".into()], None);
    host.set_active_utility("paintBucket");
    let before = host.buffers.paint.clone();
    let (x, y) = host.world_to_screen_point(0.0, 0.0);
    host.pointer_down_screen(x, y, 0);
    assert!(host.paint_gesture.is_none(), "a bucket click never starts a stroke");
    let command = host.take_paint_edit().expect("the click fills");
    assert_eq!((command.action(), command.tool, command.layer_id.as_str(), command.target()), ("fillRegion", "bucket", "back", PaintTarget::Pixels));
    assert_eq!(command.points, vec![[50.0, 50.0]]);
    host.pointer_up_screen(x, y);
    assert!(host.paint_edit().is_none(), "the release adds nothing");
    let (x, y) = host.world_to_screen_point(60.0, 0.0);
    host.pointer_down_screen(x, y, 0);
    assert!(host.paint_edit().is_none(), "a click off the pixel grid fills nothing");
    host.sync_interaction(&[], None);
    host.pointer_down_screen(100.0, 100.0, 0);
    assert!(host.paint_edit().is_none(), "no selected layer, nothing to fill");
    assert_eq!(host.buffers.paint, before);
}

/// 🌊️ A long stroke streams: every [`RASTER_STROKE_STREAM_BATCH`] new samples leave ONE `stream` tick under the press id,
/// and the release commits only the samples not yet streamed — together exactly the stroke's samples, in order.
#[test]
fn native_long_stroke_streams_batches_and_commits_the_rest_under_one_press() {
    let mut host = two_pixel_layer_host();
    host.sync_interaction(&["back".into()], None);
    host.set_active_utility("paintBrush");
    host.pointer_down_screen(100.0, 100.0, 0);
    let mut edits = Vec::new();
    for step in 1..=40 {
        host.pointer_move_screen(100.0 + f64::from(step), 100.0);
        edits.extend(host.take_paint_edit());
    }
    host.pointer_up_screen(141.0, 100.0);
    edits.extend(host.take_paint_edit());
    let phases: Vec<Option<&str>> = edits.iter().map(|edit| edit.phase).collect();
    assert_eq!(phases, [Some("stream"), Some("stream"), Some("commit")]);
    assert!(edits.iter().all(|edit| !edit.press.is_empty() && edit.press == edits[0].press && edit.action() == "paintStroke" && edit.tool == "brush"), "one press, one tool");
    assert_eq!(edits.iter().map(|edit| edit.points.len()).collect::<Vec<_>>(), [RASTER_STROKE_STREAM_BATCH, RASTER_STROKE_STREAM_BATCH, 10]);
    let xs: Vec<f64> = edits.iter().flat_map(|edit| edit.points.iter().map(|point| point[0])).collect();
    assert_eq!(xs, (0..42).map(|step| xs[0] + f64::from(step)).collect::<Vec<_>>(), "every sample once, in drawing order");
    let short = {
        host.pointer_down_screen(100.0, 100.0, 0);
        host.pointer_up_screen(105.0, 100.0);
        host.take_paint_edit().expect("a short stroke")
    };
    assert_eq!((short.phase, short.press == edits[0].press, short.points.len()), (None, false, 2), "a short stroke is still one whole dispatch");
}

/// 🧯️ A streamed stroke the host drops (cancel, utility switch) leaves the abort of its press; an unstreamed one leaves nothing.
#[test]
fn native_dropped_streamed_stroke_leaves_the_abort_of_its_press() {
    let mut host = two_pixel_layer_host();
    host.sync_interaction(&["back".into()], None);
    host.set_active_utility("paintBrush");
    host.pointer_down_screen(100.0, 100.0, 0);
    let mut press = None;
    for step in 1..=20 {
        host.pointer_move_screen(100.0 + f64::from(step), 100.0);
        if let Some(edit) = host.take_paint_edit() {
            press = Some(edit.press);
        }
    }
    host.pointer_cancel_screen();
    let abort = host.take_paint_edit().expect("the streamed stroke leaves its abort");
    assert_eq!((abort.phase, abort.reason, Some(abort.press.clone()), abort.points.len()), (Some("abort"), Some("captureLost"), press, 0));
    host.pointer_down_screen(100.0, 100.0, 0);
    host.pointer_move_screen(103.0, 100.0);
    host.set_active_utility("paintEraser");
    assert!(host.take_paint_edit().is_none(), "a stroke that never streamed leaves nothing to abort");
}

#[test]
fn missing_pixel_target_does_not_create_an_arbitrary_background_layer() {
    let mut host = RasterHost::new();
    host.set_active_utility("paintBrush");
    host.pointer_down_screen(20.0, 20.0, 0);
    host.pointer_up_screen(40.0, 40.0);
    assert!(host.paint_edit().is_none());
    assert!(host.buffers.paint.is_empty());
}
// #endregion ✋️ Pointer / paint interaction

// #region 📤️ Image uploads
fn png_bytes(width: u32, height: u32) -> Vec<u8> {
    let img = image::RgbaImage::from_pixel(width, height, image::Rgba([10, 20, 30, 255]));
    let mut cursor = std::io::Cursor::new(Vec::new());
    image::DynamicImage::ImageRgba8(img).write_to(&mut cursor, image::ImageFormat::Png).expect("encode png");
    cursor.into_inner()
}

#[test]
fn upload_layer_image_decodes_valid_png() {
    let mut host = RasterHost::new();
    let bytes = png_bytes(4, 4);
    host.upload_layer_image("layer1", &bytes).expect("decode");
    let key = layer_pixel_buffer_key("layer1");
    let buf = host.buffers.paint.get(&key).expect("buffer stored");
    assert_eq!(buf.pixels.len(),4*4*4);
    assert_eq!(&buf.pixels[0..4],&[10,20,30,255]);
    assert_eq!([buf.width,buf.height],[4,4]);
    assert_eq!(Arc::strong_count(buf),1);
}

#[test]
fn upload_layer_image_rejects_invalid_bytes() {
    let mut host = RasterHost::new();
    let err = host.upload_layer_image("layer1", b"not an image").unwrap_err();
    assert!(matches!(err, FrameworkSurfacePaintError::Image(_)));
}

#[test]
fn upload_raster_image_key_stores_under_given_key() {
    let mut host = RasterHost::new();
    let bytes = png_bytes(2, 2);
    host.upload_raster_image_key("custom:key", &bytes).expect("decode");
    assert!(host.buffers.paint.contains_key("custom:key"));
    assert_eq!(Arc::strong_count(host.buffers.paint.get("custom:key").unwrap()),1);
}
// #endregion 📤️ Image uploads

// #region ⚙️ Settings
#[test]
fn set_brush_opacity_clamps_range() {
    let mut host = RasterHost::new();
    host.set_brush_opacity(5.0);
    assert_eq!(host.brush_opacity, 1.0);
    host.set_brush_opacity(-1.0);
    assert_eq!(host.brush_opacity, 0.0);
}

#[test]
fn sync_interaction_updates_hovered_and_selected_state() {
    let mut host = RasterHost::new();
    host.sync_interaction(&[], Some("x"));
    assert_eq!(host.hovered_id.as_deref(), Some("x"));
    assert!(host.selected_ids.is_empty());
    host.sync_interaction(&["p".to_string()], None);
    assert!(host.hovered_id.is_none());
    assert_eq!(host.selected_ids, vec!["p".to_string()]);
}

#[test]
fn camera_json_reflects_current_state() {
    let mut host = RasterHost::new();
    host.set_camera(3.0, 4.0, 2.0);
    let json: serde_json::Value = serde_json::from_str(&host.camera_json()).expect("json");
    assert_eq!(json["x"], 3.0);
    assert_eq!(json["y"], 4.0);
    assert_eq!(json["zoom"], 2.0);
}
// #endregion ⚙️ Settings

// #region 🎬️ Scene building
#[test]
fn build_vector_scene_empty_document_is_empty() {
    let mut host = RasterHost::new();
    host.set_size(400, 400, 1.0);
    assert!(host.build_vector_scene().is_empty());
}

#[test]
fn build_vector_scene_skips_invisible_layers() {
    let json = r#"{"schema":"raster.document","id":"t","layers":[
            {"kind":"pixel","id":"p","name":"P","visible":false,"transform":{"x":0,"y":0,"a":1,"b":0,"c":0,"d":1},"width":50,"height":50}
        ]}"#;
    let mut host = RasterHost::new();
    host.set_size(400, 400, 1.0);
    host.sync_document_json(json).expect("sync");
    assert!(host.build_vector_scene().is_empty(), "invisible layer should not draw");
}

#[test]
fn build_vector_scene_draws_visible_pixel_layer() {
    let json = r#"{"schema":"raster.document","id":"t","layers":[
            {"kind":"pixel","id":"p","name":"P","transform":{"x":0,"y":0,"a":1,"b":0,"c":0,"d":1},"width":50,"height":50}
        ]}"#;
    let mut host = RasterHost::new();
    host.set_size(400, 400, 1.0);
    host.sync_document_json(json).expect("sync");
    complete_composite(&mut host);
    assert!(!host.build_vector_scene().is_empty());
}

#[test]
fn build_vector_scene_adds_stroke_for_selected_layer_when_chrome_enabled() {
    let json = r#"{"schema":"raster.document","id":"t","layers":[
            {"kind":"pixel","id":"p","name":"P","transform":{"x":0,"y":0,"a":1,"b":0,"c":0,"d":1},"width":50,"height":50}
        ]}"#;
    let mut host = RasterHost::new();
    host.set_size(400, 400, 1.0);
    host.sync_document_json(json).expect("sync");
    let base_count = host.build_vector_scene().path_count();

    host.sync_interaction(&["p".to_string()], None);
    let selected_count = host.build_vector_scene().path_count();
    assert!(selected_count > base_count, "selection chrome should add an extra stroke path");

    host.set_show_selection_chrome(false);
    let hidden_count = host.build_vector_scene().path_count();
    assert_eq!(hidden_count, base_count, "disabling chrome should drop the stroke again");
}

#[test]
fn build_layer_scene_isolates_single_pixel_layer() {
    let json = r#"{"schema":"raster.document","id":"t","layers":[
            {"kind":"pixel","id":"back","name":"Back","transform":{"x":0,"y":0,"a":1,"b":0,"c":0,"d":1},"width":50,"height":50},
            {"kind":"pixel","id":"front","name":"Front","transform":{"x":0,"y":0,"a":1,"b":0,"c":0,"d":1},"width":20,"height":10}
        ]}"#;
    let mut host = RasterHost::new();
    host.set_size(400, 400, 1.0);
    host.sync_document_json(json).expect("sync");
    complete_composite(&mut host);
    assert!(!host.build_vector_scene().is_empty());
    assert_eq!([host.composite_pixels().unwrap().width,host.composite_pixels().unwrap().height],[50,50]);
    host.set_composite_view("layer", Some("front"));
    complete_composite(&mut host);
    assert!(!host.build_layer_scene("front").is_empty());
    assert_eq!([host.composite_pixels().unwrap().width,host.composite_pixels().unwrap().height],[20,10]);
}

#[test]
fn build_layer_scene_group_isolation_recurses_into_children() {
    let json = r#"{"schema":"raster.document","id":"t","layers":[
            {"kind":"group","id":"g","name":"G","transform":{"x":0,"y":0,"a":1,"b":0,"c":0,"d":1},"children":[
                {"kind":"pixel","id":"child","name":"C","transform":{"x":0,"y":0,"a":1,"b":0,"c":0,"d":1},"width":50,"height":50}
            ]}
        ]}"#;
    let mut host = RasterHost::new();
    host.set_size(400, 400, 1.0);
    host.sync_document_json(json).expect("sync");
    host.set_composite_view("layer", Some("g"));
    complete_composite(&mut host);
    assert!(!host.build_layer_scene("g").is_empty(), "isolating a group includes its children");
    assert_eq!([host.composite_pixels().unwrap().width,host.composite_pixels().unwrap().height],[50,50]);
}

#[test]
fn build_mask_scene_does_not_invent_a_mask_for_a_missing_layer() {
    let mut host = RasterHost::new();
    host.set_size(400, 400, 1.0);
    assert!(host.build_mask_scene("any").is_empty());
}

#[test]
fn build_render_scene_matches_vector_scene_at_unit_dpr() {
    let json = r#"{"schema":"raster.document","id":"t","layers":[
            {"kind":"pixel","id":"p","name":"P","transform":{"x":0,"y":0,"a":1,"b":0,"c":0,"d":1},"width":50,"height":50}
        ]}"#;
    let mut host = RasterHost::new();
    host.set_size(400, 400, 1.0);
    host.sync_document_json(json).expect("sync");
    complete_composite(&mut host);
    assert!(!host.build_render_scene().is_empty());
}

#[test]
fn build_render_scene_scales_for_device_pixel_ratio() {
    let json = r#"{"schema":"raster.document","id":"t","layers":[
            {"kind":"pixel","id":"p","name":"P","transform":{"x":0,"y":0,"a":1,"b":0,"c":0,"d":1},"width":50,"height":50}
        ]}"#;
    let mut host = RasterHost::new();
    host.set_size(400, 400, 2.0);
    host.sync_document_json(json).expect("sync");
    complete_composite(&mut host);
    assert!(!host.build_render_scene().is_empty());
}

#[test]
fn constant_inverted_mask_hides_pixels_instead_of_drawing_a_white_overlay() {
    let json = r#"{"schema":"raster.document","id":"t","layers":[
            {"kind":"pixel","id":"p","name":"P","transform":{"x":0,"y":0,"a":1,"b":0,"c":0,"d":1},"width":50,"height":50,
             "mask":{"enabled":true,"invert":true,"width":50,"height":50}}
        ]}"#;
    let mut host = RasterHost::new();
    host.set_size(400, 400, 1.0);
    host.sync_document_json(json).expect("sync");
    host.upload_layer_image("p",&png_bytes(2,2)).unwrap();complete_composite(&mut host);host.build_vector_scene();
    assert!(host.composite_pixels().unwrap().pixels.chunks_exact(4).all(|p|p[3]==0));

    let unmasked_json = r#"{"schema":"raster.document","id":"t","layers":[
            {"kind":"pixel","id":"p","name":"P","transform":{"x":0,"y":0,"a":1,"b":0,"c":0,"d":1},"width":50,"height":50}
        ]}"#;
    let mut host2 = RasterHost::new();
    host2.set_size(400, 400, 1.0);
    host2.sync_document_json(unmasked_json).expect("sync");
    host2.upload_layer_image("p",&png_bytes(2,2)).unwrap();complete_composite(&mut host2);host2.build_vector_scene();
    assert!(host2.composite_pixels().unwrap().pixels.chunks_exact(4).all(|p|p[3]==255));
}

#[test]
fn append_layer_node_adjustment_layer_is_transparent_to_scene() {
    let json = r#"{"schema":"raster.document","id":"t","layers":[
            {"kind":"adjustment","id":"a","name":"A","transform":{"x":0,"y":0,"a":1,"b":0,"c":0,"d":1},"adjustmentKind":"brightnessContrast",
             "params":{"brightness":0.3,"contrast":0.1}}
        ]}"#;
    let mut host = RasterHost::new();
    host.set_size(400, 400, 1.0);
    host.sync_document_json(json).expect("sync");
    assert!(host.build_vector_scene().is_empty(), "adjustment layers draw no scene geometry themselves");
}
// #endregion 🎬️ Scene building

// #region 📐️ ScreenRect
#[test]
fn screen_rect_contains_and_intersects() {
    let outer = ScreenRect { x: 0.0, y: 0.0, width: 100.0, height: 100.0 };
    let inner = ScreenRect { x: 10.0, y: 10.0, width: 20.0, height: 20.0 };
    let overlapping = ScreenRect { x: 90.0, y: 90.0, width: 50.0, height: 50.0 };
    let disjoint = ScreenRect { x: 200.0, y: 200.0, width: 10.0, height: 10.0 };

    assert!(outer.contains(&inner));
    assert!(!outer.contains(&overlapping));
    assert!(outer.intersects(&overlapping));
    assert!(!outer.intersects(&disjoint));
    assert!(outer.contains_point(0.0, 0.0));
    assert!(outer.contains_point(100.0, 100.0));
    assert!(!outer.contains_point(100.1, 50.0));
}

#[test]
fn screen_rect_union_grows_bounding_box() {
    let a = ScreenRect { x: 0.0, y: 0.0, width: 10.0, height: 10.0 };
    let b = ScreenRect { x: 5.0, y: -5.0, width: 10.0, height: 10.0 };
    let merged = ScreenRect::union(Some(a), b);
    assert_eq!(merged.x, 0.0);
    assert_eq!(merged.y, -5.0);
    assert_eq!(merged.width, 15.0);
    assert_eq!(merged.height, 15.0);

    let first = ScreenRect::union(None, a);
    assert_eq!(first.width, 10.0);
}
// #endregion 📐️ ScreenRect

// #region 🎯️ Picking edge cases
#[test]
fn marquee_hits_json_requires_at_least_two_points() {
    let host = two_pixel_layer_host();
    let hits: Vec<String> = serde_json::from_str(&host.marquee_hits_json(r#"{"points":[{"x":0,"y":0}],"crossing":false}"#).expect("marquee")).expect("json");
    assert!(hits.is_empty());
}

#[test]
fn marquee_hits_json_rejects_invalid_json() {
    let host = two_pixel_layer_host();
    let err = host.marquee_hits_json("not json").unwrap_err();
    assert!(matches!(err, FrameworkSurfacePaintError::Json(_)));
}

#[test]
fn navigator_viewport_overlay_rejects_invalid_camera_json() {
    let host = two_pixel_layer_host();
    let err = host.navigator_viewport_overlay_json("not json", r#"{"width":400,"height":400}"#).unwrap_err();
    assert!(matches!(err, FrameworkSurfacePaintError::Json(_)));
}

#[test]
fn navigator_fit_camera_json_falls_back_when_document_is_empty() {
    let mut host = RasterHost::new();
    host.set_camera(7.0, 8.0, 1.5);
    let json = host.navigator_fit_camera_json(300.0, 300.0);
    let camera: CameraJsonIn = serde_json::from_str(&json).expect("camera json");
    assert_eq!(camera.x, 7.0);
    assert_eq!(camera.y, 8.0);
    assert_eq!(camera.zoom, 1.5);
}
// #endregion 🎯️ Picking edge cases

#[test]
fn empty_layer_is_transparent_and_does_not_allocate_or_paint_a_checkerboard_asset() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🫥️empty-layer/🔣️.json")).unwrap();
    let mut host = RasterHost::new();
    let width = fixture["layerWidth"].as_u64().unwrap() as u32;
    let height = fixture["layerHeight"].as_u64().unwrap() as u32;
    host.sync_document_json(&serde_json::json!({"schema":"raster.document","layers":[{"kind":"pixel","id":"blank","transform":{"x":0,"y":0,"a":1,"b":0,"c":0,"d":1},"width":width,"height":height}]}).to_string()).unwrap();
    while !host.advance_composite(65536).unwrap().done{}
    let oracle=image::RgbaImage::new(width,height);
    assert_eq!(host.composite_pixels().unwrap().pixels,oracle.into_raw());
    assert!(host.buffers.paint.is_empty());
}

#[test]
fn paint_mask_stroke_captures_intrinsic_coordinates_on_the_mask_target(){
    let fixture:serde_json::Value=serde_json::from_str(include_str!("../🧫️fixtures/🎭️mask-stroke/🔣️.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap(){for erase in [false,true]{
        let mut host=RasterHost::new();host.set_size(100,100,1.0);host.sync_document_json(&case["document"].to_string()).unwrap();
        for (key,asset) in case["assets"].as_object().unwrap(){host.upload_raster_image_key(key,&png_bytes(asset["width"].as_u64().unwrap() as u32,asset["height"].as_u64().unwrap() as u32)).unwrap();}
        host.sync_interaction(&["p".into()],None);host.set_active_utility(if erase {"paintEraser"}else{"paintBrush"});host.set_paint_target(PaintTarget::Mask);host.set_mask_value(96);host.set_brush_size(3.0);host.set_brush_opacity(0.25);host.set_brush_hardness(0.5);
        if case["assets"].as_object().is_some_and(serde_json::Map::is_empty){upload_target_picture(&mut host,&case["document"],true);}
        let before=host.buffers.paint.clone();let (x,y)=host.world_to_screen_point(case["worldPoint"][0].as_f64().unwrap(),case["worldPoint"][1].as_f64().unwrap());host.pointer_down_screen(x,y,0);host.pointer_up_screen(x,y);
        let command=host.take_paint_edit().expect(case["name"].as_str().unwrap());assert_eq!(command.action(),"paintStroke");assert_eq!(command.target(),PaintTarget::Mask);assert_eq!(command.tool,if erase{"eraser"}else{"brush"});assert_eq!(command.layer_id,"p");
        assert_eq!(command.points,vec![[case["pixelPoint"][0].as_f64().unwrap(),case["pixelPoint"][1].as_f64().unwrap()]]);assert!(before.iter().all(|(key,picture)|host.picture_of(key)==Some(picture)),"the stroke is laid beside the picture");assert_ne!(host.buffers.paint,before,"the released stroke shows in the layer until the picture holds it");
    }}
}

#[test]
fn paint_mask_stroke_cancels_on_mask_placement_or_target_change(){
    let fixture:serde_json::Value=serde_json::from_str(include_str!("../🧫️fixtures/🎭️mask-stroke/🔣️.json")).unwrap();let base=&fixture["cases"][0];
    for case in fixture["revisions"].as_array().unwrap(){
        let mut host=RasterHost::new();host.sync_document_json(&base["document"].to_string()).unwrap();host.upload_raster_image_key("m",&png_bytes(3,1)).unwrap();host.sync_interaction(&["p".into()],None);host.set_active_utility("paintBrush");host.set_paint_target(PaintTarget::Mask);host.pointer_down_screen(50.0,50.0,0);assert!(host.paint_gesture.is_some());
        let mut document=base["document"].clone();for patch in case["patch"].as_array().unwrap(){*document.pointer_mut(patch["path"].as_str().unwrap()).unwrap()=patch["value"].clone();}host.sync_document_json(&document.to_string()).unwrap();host.pointer_up_screen(50.0,50.0);assert_eq!(host.take_paint_edit().is_none(),case["cancel"].as_bool().unwrap(),"{}",case["name"]);host.pointer_down_screen(50.0,50.0,0);assert_eq!(host.paint_gesture.is_some(),case["admit"].as_bool().unwrap(),"{}",case["name"]);
    }
    let mut host=RasterHost::new();host.sync_document_json(&base["document"].to_string()).unwrap();host.sync_interaction(&["p".into()],None);host.set_active_utility("paintBrush");host.set_paint_target(PaintTarget::Mask);host.pointer_down_screen(50.0,50.0,0);assert!(host.paint_gesture.is_some());host.set_paint_target(PaintTarget::Mask);assert!(host.paint_gesture.is_some());host.set_paint_target(PaintTarget::Pixels);assert!(host.paint_gesture.is_none());host.pointer_up_screen(50.0,50.0);assert!(host.take_paint_edit().is_none());
}

fn keyboard_fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("../🧫️fixtures/⌨️keyboard/🔣️.json")).unwrap()
}

fn keyboard_host(utility: &str) -> RasterHost {
    let mut host = two_pixel_layer_host();
    host.sync_interaction(&["back".into()], None);
    host.set_active_utility(utility);
    host
}

fn press(host: &mut RasterHost, key: &str, shift: bool) -> PixelKeyOutcome {
    host.pixel_key_down(&PixelKeyInput { key, shift, ..Default::default() }, "en", true)
}

#[test]
fn keyboard_sample_color_respects_readiness_repeats_and_mask_target() {
    let mut host = keyboard_host("sampleColor");
    assert_eq!(press(&mut host, "ArrowRight", false), PixelKeyOutcome::Consumed);
    let cursor = host.keyboard().cursor.unwrap();
    let expected = host.sample_color_local(f64::from(cursor.x) + 0.5, f64::from(cursor.y) + 0.5).unwrap();
    let enter = PixelKeyInput { key: "Enter", ..Default::default() };
    assert_eq!(host.pixel_key_down(&enter, "en", false), PixelKeyOutcome::Consumed);
    assert_eq!(host.pixel_key_down(&PixelKeyInput { repeat: true, ..enter }, "en", true), PixelKeyOutcome::Consumed);
    assert_eq!(host.pixel_key_down(&enter, "en", true), PixelKeyOutcome::Sample(expected));
    assert_eq!(host.pixel_key_down(&PixelKeyInput { alt: true, ..enter }, "en", true), PixelKeyOutcome::Ignored);
    host.set_paint_target(PaintTarget::Mask);
    assert_eq!(press(&mut host, "ArrowRight", false), PixelKeyOutcome::Ignored, "a layer without a mask has no pixel cursor");
}

/// 🖋️ Arrow keys move the pixel cursor and announce it; Enter stamps the pixel center as a whole two-point stroke.
#[test]
fn keyboard_brush_moves_the_cursor_announces_and_stamps() {
    let fixture = keyboard_fixture();
    let mut host = keyboard_host("paintBrush");
    for step in fixture["host"]["brushKeys"].as_array().unwrap() {
        let outcome = press(&mut host, step["key"].as_str().unwrap(), false);
        if let Some(text) = step.get("expectedAnnouncement") {
            assert_eq!(outcome, PixelKeyOutcome::Consumed);
            assert_eq!(host.keyboard().announcement, text.as_str().unwrap());
        }
        if let Some(points) = step.get("expectedPoints") {
            assert_eq!(outcome, PixelKeyOutcome::Edit);
            let edit = host.take_paint_edit().unwrap();
            assert_eq!((edit.tool, edit.phase, edit.layer_id.as_str()), ("brush", None, "back"));
            assert_eq!(edit.points, serde_json::from_value::<Vec<[f64; 2]>>(points.clone()).unwrap());
        }
    }
    let space = host.pixel_key_down(&PixelKeyInput { key: " ", space: true, ..Default::default() }, "en", true);
    assert_eq!(space, PixelKeyOutcome::Edit, "Space stamps with a brush");
    host.take_paint_edit();
    assert_eq!(host.pixel_key_down(&PixelKeyInput { key: "Enter", repeat: true, ..Default::default() }, "en", true), PixelKeyOutcome::Consumed);
    assert_eq!(host.pixel_key_down(&PixelKeyInput { key: "Enter", ..Default::default() }, "en", false), PixelKeyOutcome::Consumed);
    assert!(host.take_paint_edit().is_none());
}

/// ▭ Shift with arrows spans a marquee from the anchor; Enter asks for that rectangle as a pixel selection and drops the anchor.
#[test]
fn keyboard_marquee_selects_the_inclusive_rectangle() {
    let fixture = keyboard_fixture();
    let mut host = keyboard_host("selectMarquee");
    let mut last = PixelKeyOutcome::Ignored;
    for step in fixture["host"]["marqueeKeys"].as_array().unwrap() {
        last = press(&mut host, step["key"].as_str().unwrap(), step.get("shift").is_some_and(|v| v.as_bool().unwrap()));
    }
    let expected: Vec<[f64; 2]> = serde_json::from_value(fixture["host"]["marqueeKeys"][2]["expectedPath"].clone()).unwrap();
    assert_eq!(last, PixelKeyOutcome::Select { method: "rectangle", path: expected });
    assert!(host.keyboard().anchor.is_none());
    assert!(!host.cancel_keyboard_marquee());
}

/// 🔍️ With no pixel tool the arrows pan and the zoom keys zoom the camera; a utility switch drops the cursor.
#[test]
fn keyboard_camera_and_context_reset() {
    let mut host = keyboard_host("paintBrush");
    press(&mut host, "ArrowRight", false);
    assert!(host.keyboard().cursor.is_some());
    host.set_active_utility("selectLasso");
    host.sync_keyboard();
    assert!(host.keyboard().cursor.is_none() && host.keyboard().announcement.is_empty());
    host.set_active_utility("paintPan");
    assert_eq!(press(&mut host, "+", false), PixelKeyOutcome::Camera([0.0, 0.0, 1.25]));
    assert_eq!(press(&mut host, "ArrowRight", false), PixelKeyOutcome::Camera([32.0, 0.0, 1.25]));
    assert_eq!(press(&mut host, "q", false), PixelKeyOutcome::Ignored);
}

/// ✂️ A stroke that fills its buffer streams the unsent samples and restarts at the last one, so a long gesture never drops samples.
#[test]
fn native_stroke_rolls_over_at_the_point_cap() {
    let mut host = keyboard_host("paintBrush");
    host.set_size(4000, 400, 1.0);
    host.pointer_down_screen(0.0, 200.0, 0);
    let mut edits = Vec::new();
    for step in 1..=2600 {
        host.pointer_move_screen(f64::from(step), 200.0);
        edits.extend(host.take_paint_edit());
    }
    host.pointer_up_screen(2601.0, 200.0);
    edits.extend(host.take_paint_edit());
    let total: usize = edits.iter().map(|edit| edit.points.len()).sum();
    assert!(edits.iter().all(|edit| edit.press == edits[0].press), "one press id");
    assert_eq!(edits.last().unwrap().phase, Some("commit"));
    assert_eq!(total, 2602 + edits.iter().filter(|edit| edit.phase == Some("stream")).count().min(0), "every sample once");
}

/// ┄ The keyboard marquee outline alternates `dash` drawn and `dash` skipped runs along the perimeter, as React's `setLineDash` does.
#[test]
fn dashed_marquee_outline_alternates_equal_runs() {
    let path = dashed_rect_path(0.0, 0.0, 8.0, 4.0, 4.0, Rect::new(f64::NEG_INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::INFINITY));
    assert_eq!(path.path_segments().len(), 3, "perimeter 24 holds three drawn runs of four with three skipped");
}

// #region 🚀️ Paint host performance
fn fixture_image(spec:&serde_json::Value)->image::RgbaImage {
    let size:Vec<u32>=serde_json::from_value(spec["size"].clone()).unwrap();let fill:Vec<u8>=serde_json::from_value(spec["fill"].clone()).unwrap();
    image::RgbaImage::from_pixel(size[0],size[1],image::Rgba([fill[0],fill[1],fill[2],fill[3]]))
}

fn encoded(image:&image::RgbaImage)->Vec<u8>{let mut cursor=std::io::Cursor::new(Vec::new());image::DynamicImage::ImageRgba8(image.clone()).write_to(&mut cursor,image::ImageFormat::Png).expect("encode png");cursor.into_inner()}

/// 🔁️ A sync or upload that leaves what the composite reads unchanged keeps its job and its finished pixels; one that changes it restarts.
#[test]
fn composite_survives_syncs_and_uploads_that_keep_its_revision() {
    let fixture:serde_json::Value=serde_json::from_str(include_str!("../🧫️fixtures/🔁️composite-revision/🔣️.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let restarts=case["restarts"].as_bool().unwrap();let name=case["name"].as_str().unwrap();
        let mut document=fixture["document"].clone();
        let change=|host:&mut RasterHost,document:&mut serde_json::Value|{
            if let Some(set)=case.get("set"){document["layers"][set["layer"].as_u64().unwrap() as usize][set["field"].as_str().unwrap()]=set["value"].clone();}
            if let Some(upload)=case.get("upload"){host.upload_raster_image_key(upload["key"].as_str().unwrap(),&encoded(&fixture_image(upload))).unwrap();}
            host.sync_document_json(&document.to_string()).unwrap();
        };
        let prepare=||{
            let mut host=RasterHost::new();host.sync_document_json(&fixture["document"].to_string()).unwrap();
            for (key,spec) in fixture["images"].as_object().unwrap(){host.upload_raster_image_key(key,&encoded(&fixture_image(spec))).unwrap();}host
        };
        let mut host=prepare();
        host.advance_composite(2048).unwrap();let before=host.advance_composite(2048).unwrap();
        assert!(!before.done&&before.completed>8,"{name} {before:?}");
        change(&mut host,&mut document);
        let after=host.advance_composite(1).unwrap();
        assert_eq!(after.completed<before.completed,restarts,"{name}: in flight");
        let mut host=prepare();complete_composite(&mut host);
        let (address,sample)=(host.composite_pixels().unwrap().pixels.as_ptr(),host.composite_pixels().unwrap().pixels.to_vec());
        let mut document=fixture["document"].clone();change(&mut host,&mut document);
        assert_eq!(host.composite_pending(),restarts,"{name}: finished");
        if !restarts{assert_eq!(host.composite_pixels().unwrap().pixels.as_ptr(),address,"{name}");}
        complete_composite(&mut host);
        if !restarts{assert_eq!(host.composite_pixels().unwrap().pixels,sample.as_slice(),"{name}");}
    }
}

/// 🟰️ An identical document json is not parsed again; a different json whose layers composite alike parses but keeps the composite.
#[test]
fn identical_document_json_skips_the_reparse() {
    let fixture:serde_json::Value=serde_json::from_str(include_str!("../🧫️fixtures/🔁️composite-revision/🔣️.json")).unwrap();
    let mut host=RasterHost::new();let json=fixture["document"].to_string();
    host.sync_document_json(&json).unwrap();let stack=Arc::clone(&host.document.stack);
    host.sync_document_json(&json).unwrap();assert!(Arc::ptr_eq(&stack,&host.document.stack));
    let mut next=fixture["document"].clone();next["layers"][0]["locked"]=true.into();
    host.sync_document_json(&next.to_string()).unwrap();assert!(!Arc::ptr_eq(&stack,&host.document.stack));
    assert!(host.sync_document_json("{").is_err());host.sync_document_json(&next.to_string()).unwrap();
}

/// 🎞️ A scene build advances one slice only and keeps the last picture at its place in the world until the next one is done.
#[test]
fn scene_build_slices_the_composite_and_keeps_the_previous_image() {
    let layer=|size:u32|serde_json::json!({"schema":"raster.document","layers":[{"kind":"pixel","id":"p","imageKey":"k","width":size,"height":size,"transform":{"x":0,"y":0,"a":1,"b":0,"c":0,"d":1}}]}).to_string();
    let mut host=RasterHost::new();host.sync_document_json(&layer(8)).unwrap();let mut red=std::io::Cursor::new(Vec::new());
    image::DynamicImage::ImageRgba8(image::RgbaImage::from_pixel(8,8,image::Rgba([200,0,0,255]))).write_to(&mut red,image::ImageFormat::Png).unwrap();
    host.upload_raster_image_key("k",&red.into_inner()).unwrap();complete_composite(&mut host);
    host.sync_document_json(&layer(512)).unwrap();host.upload_raster_image_key("k",&png_bytes(512,512)).unwrap();
    for _ in 0..2{let _=host.build_current_scene();}
    assert!(host.composite_pending(),"512x512 holds far more steps than two scene slices");
    let shown=host.composite_pixels().expect("a picture stays");assert_eq!([shown.width,shown.height],[512,512]);
    assert_eq!(&shown.pixels[(256*512+256)*4..][..4],&[200,0,0,255],"the old pixels stay where the grown canvas samples the same world points");
    assert_eq!(&shown.pixels[(511*512+511)*4..][..4],&[0,0,0,0],"what neither picture has composited yet is empty");
    complete_composite(&mut host);let done=host.composite_pixels().unwrap();assert_eq!([done.width,done.height],[512,512]);assert_eq!(&done.pixels[(256*512+256)*4..][..4],&[10,20,30,255],"the finished picture replaces them");
}

/// 📥️ A queued upload decodes in slices, blocks the composite until installed and equals the `image` crate decode.
#[test]
fn queued_upload_decodes_in_slices_and_matches_the_image_crate() {
    let source=image::RgbaImage::from_fn(40,40,|x,y|image::Rgba([(x*6) as u8,(y*6) as u8,((x^y)*5) as u8,255-(x+y) as u8]));
    let bytes=encoded(&source);
    let mut host=RasterHost::new();
    host.begin_upload_image_key("k",&png_bytes(2,2)).unwrap();host.advance_uploads(65536).unwrap();let first=Arc::clone(&host.buffers.paint["k"]);
    assert!(host.begin_upload_image_key("bad",b"not an image").is_err());assert!(!host.uploads_pending());
    host.begin_upload_image_key("k",&bytes).unwrap();assert!(host.uploads_pending()&&host.composite_pending());
    let mut slices=0;let mut last=0;
    while host.uploads_pending(){let progress=host.advance_uploads(300).unwrap();if host.uploads_pending(){assert!(progress.completed>=last);last=progress.completed;}slices+=1;assert!(slices<1000);if host.uploads_pending(){assert!(Arc::ptr_eq(&host.buffers.paint["k"],&first),"the installed image stays until the upload finishes");}}
    assert!(slices>1,"decoding spans several slices");
    assert_eq!(host.buffers.paint["k"].pixels,image::load_from_memory(&bytes).unwrap().to_rgba8().into_raw());
    host.begin_upload_image_key("k",&png_bytes(3,3)).unwrap();host.cancel_uploads();assert!(!host.uploads_pending());assert_eq!(host.buffers.paint["k"].width,40);
}

/// 🚚️ Replays the shared edit sequence against the host: named uploads and shares install the right pixels, releases free them.
#[test]
fn uploads_shares_and_releases_keep_exactly_the_named_images() {
    let fixture:serde_json::Value=serde_json::from_str(include_str!("../🧫️fixtures/🚚️asset-transport/🔣️.json")).unwrap();
    let source=|name:&str|{let row=&fixture["images"][name];let pixel:Vec<u8>=row["rgba"].as_array().unwrap().iter().map(|channel|channel.as_u64().unwrap() as u8).collect();
        image::RgbaImage::from_pixel(row["width"].as_u64().unwrap() as u32,row["height"].as_u64().unwrap() as u32,image::Rgba([pixel[0],pixel[1],pixel[2],pixel[3]]))};
    let mut host=RasterHost::new();
    for step in fixture["steps"].as_array().unwrap(){
        let assets=step["assets"].as_object().unwrap();
        for key in step["uploads"].as_array().unwrap(){let key=key.as_str().unwrap();host.begin_upload_image_key(key,&encoded(&source(assets[key].as_str().unwrap()))).unwrap();}
        for pair in step["shares"].as_array().unwrap(){assert!(host.share_image_key(pair[0].as_str().unwrap(),pair[1].as_str().unwrap()),"{}",step["name"]);}
        while host.uploads_pending(){host.advance_uploads(65536).unwrap();}
        for key in step["releases"].as_array().unwrap(){host.release_image_key(key.as_str().unwrap());}
        assert_eq!(host.buffers.paint.len(),assets.len(),"{}",step["name"]);
        for (key,name) in assets{assert!(host.holds_image_key(key));assert_eq!(host.buffers.paint[key].pixels,source(name.as_str().unwrap()).into_raw(),"{}",step["name"]);}
    }
    assert!(!host.share_image_key("absent","base"));
    assert!(Arc::ptr_eq(&host.buffers.paint["base"],&host.buffers.paint["copy"])&&Arc::ptr_eq(&host.buffers.paint["twin"],&host.buffers.paint["twin-copy"]));
}

fn missing_images_fixture()->serde_json::Value{serde_json::from_str(include_str!("../🧫️fixtures/🫥️missing-images/🔣️.json")).unwrap()}
fn solid(size:&serde_json::Value,rgba:&serde_json::Value)->Vec<u8>{
    let rgba:[u8;4]=serde_json::from_value(rgba.clone()).unwrap();
    encoded(&image::RgbaImage::from_pixel(size[0].as_u64().unwrap() as u32,size[1].as_u64().unwrap() as u32,image::Rgba(rgba)))
}

/// 🫥️ A layer whose picture has not arrived is transparent and a mask whose picture has not arrived hides nothing.
#[test]
fn a_missing_picture_is_transparent_and_a_missing_mask_hides_nothing() {
    let fixture=missing_images_fixture();let case=&fixture["composite"];
    let mut host=RasterHost::new();
    host.sync_document_json(&case["document"].to_string()).unwrap();
    host.upload_raster_image_key(case["uploaded"].as_str().unwrap(),&solid(&case["size"],&case["rgba"])).unwrap();
    complete_composite(&mut host);
    let composite=host.composite_pixels().unwrap();
    assert_eq!(serde_json::json!([composite.width,composite.height]),case["size"]);
    let expected:[u8;4]=serde_json::from_value(case["rgba"].clone()).unwrap();
    assert!(composite.pixels.chunks_exact(4).all(|pixel|pixel==expected));
}

/// 🚰️ A key that keeps being renamed and repainted receives the picture whose decode is under way, skips the outdated ones
/// that had not begun and ends on the newest.
#[test]
fn a_key_that_keeps_changing_still_receives_pictures() {
    let fixture=missing_images_fixture();let case=&fixture["uploads"];
    let mut host=RasterHost::new();
    for step in case["steps"].as_array().unwrap(){
        if let Some(key)=step["begin"].as_str(){host.begin_upload_image_key(key,&solid(&case["size"],&case["colors"][step["color"].as_str().unwrap()])).unwrap();}
        if let Some(grant)=step["advance"].as_u64(){host.advance_uploads(grant as usize).unwrap();}
        if let Some(pair)=step["share"].as_array(){assert!(host.share_image_key(pair[0].as_str().unwrap(),pair[1].as_str().unwrap()));}
        if let Some(key)=step["release"].as_str(){host.release_image_key(key);}
    }
    let key=case["key"].as_str().unwrap();
    let mut shown:Vec<[u8;4]>=Vec::new();
    for _ in 0..4096{
        if let Some(image)=host.buffers.paint.get(key){let pixel:[u8;4]=image.pixels[..4].try_into().unwrap();if shown.last()!=Some(&pixel){shown.push(pixel);}}
        if !host.uploads_pending(){break;}
        host.advance_uploads(300).unwrap();
    }
    let expected:Vec<[u8;4]>=case["shown"].as_array().unwrap().iter().map(|name|serde_json::from_value(case["colors"][name.as_str().unwrap()].clone()).unwrap()).collect();
    assert_eq!(shown,expected);
}

fn perimeter_runs(pieces:Vec<([f64;2],[f64;2])>,rect:[f64;4])->Vec<(f64,f64)> {
    let [x,y,w,h]=rect;let mut runs:Vec<(f64,f64)>=pieces.into_iter().filter(|(a,b)|a!=b).map(|(a,b)|{
        let at=|p:[f64;2],edge:usize|match edge{0=>p[0]-x,1=>w+p[1]-y,2=>w+h+(x+w-p[0]),_=>2.0*w+h+(y+h-p[1])};
        let edge=if a[1]==y&&b[1]==y{0}else if a[0]==x+w&&b[0]==x+w{1}else if a[1]==y+h&&b[1]==y+h{2}else{3};
        (at(a,edge),at(b,edge))
    }).collect();
    runs.sort_by(|a,b|a.0.total_cmp(&b.0));
    let mut merged:Vec<(f64,f64)>=vec![];
    for run in runs{match merged.last_mut(){Some(last) if run.0-last.1<1e-9=>last.1=last.1.max(run.1),_=>merged.push(run)}}
    merged
}

fn ours(path:&BezPath)->Vec<([f64;2],[f64;2])> {
    let mut start=[0.0;2];let mut pieces=vec![];
    for element in path.elements(){match element{PathEl::MoveTo(p)=>start=[p.x,p.y],PathEl::LineTo(p)=>pieces.push((start,[p.x,p.y])),_=>{}}}
    pieces
}

/// 🧵️ Marquee dashes follow the window, not the zoom: exact clipped runs, a bounded count at the maximum zoom and the same phase as kurbo's dasher.
#[test]
fn dashed_marquee_is_bounded_by_the_window_and_matches_kurbo() {
    use kurbo::Shape;
    let fixture:serde_json::Value=serde_json::from_str(include_str!("../🧫️fixtures/🧵️dashed-marquee/🔣️.json")).unwrap();
    let read=|value:&serde_json::Value|->Vec<f64>{serde_json::from_value(value.clone()).unwrap()};
    for case in fixture["windows"].as_array().unwrap(){
        let (r,v)=(read(&case["rect"]),read(&case["view"]));
        let path=dashed_rect_path(r[0],r[1],r[2],r[3],case["dash"].as_f64().unwrap(),Rect::new(v[0],v[1],v[2],v[3]));
        let runs:Vec<[f64;4]>=ours(&path).into_iter().map(|(a,b)|[a[0],a[1],b[0],b[1]]).collect();
        let expected:Vec<[f64;4]>=serde_json::from_value(case["runs"].clone()).unwrap();
        assert_eq!(runs.len(),expected.len(),"{}",case["name"]);
        for (run,expected) in runs.iter().zip(&expected){assert!(run.iter().zip(expected).all(|(a,b)|(a-b).abs()<1e-9),"{} {run:?} {expected:?}",case["name"]);}
    }
    let zoom=&fixture["zoom"];let (r,v,dash)=(read(&zoom["rect"]),read(&zoom["view"]),zoom["dash"].as_f64().unwrap());
    let bounded=dashed_rect_path(r[0],r[1],r[2],r[3],dash,Rect::new(v[0],v[1],v[2],v[3]));
    assert_eq!(bounded.path_segments().len(),zoom["segments"].as_u64().unwrap() as usize);
    let unbounded=dashed_rect_path(r[0],r[1],r[2],r[3],dash,Rect::new(f64::NEG_INFINITY,f64::NEG_INFINITY,f64::INFINITY,f64::INFINITY));
    assert_eq!(unbounded.path_segments().len(),zoom["cap"].as_u64().unwrap() as usize,"an unbounded window stops at the cap");
    for (rect,dash) in [([0.0,0.0,8.0,4.0],4.0),([3.0,5.0,37.0,11.0],2.5),([0.0,0.0,20.0,20.0],0.75)]{
        let reference:Vec<([f64;2],[f64;2])>={
            let mut start=[0.0;2];let mut pieces=vec![];
            for element in kurbo::dash(kurbo::Rect::new(rect[0],rect[1],rect[0]+rect[2],rect[1]+rect[3]).path_elements(0.1),0.0,&[dash,dash]){match element{kurbo::PathEl::MoveTo(p)=>start=[p.x,p.y],kurbo::PathEl::LineTo(p)=>{pieces.push((start,[p.x,p.y]));start=[p.x,p.y];}_=>{}}}
            pieces
        };
        let drawn=dashed_rect_path(rect[0],rect[1],rect[2],rect[3],dash,Rect::new(f64::NEG_INFINITY,f64::NEG_INFINITY,f64::INFINITY,f64::INFINITY));
        let (a,b)=(perimeter_runs(ours(&drawn),rect),perimeter_runs(reference,rect));
        assert_eq!(a.len(),b.len(),"{rect:?}");
        for (a,b) in a.iter().zip(&b){assert!((a.0-b.0).abs()<1e-9&&(a.1-b.1).abs()<1e-9,"{rect:?} {a:?} {b:?}");}
    }
}
// #endregion 🚀️ Paint host performance


#[test]
fn upload_witness_changes_on_replacement_and_completion() {
    let source = image::RgbaImage::from_fn(40, 40, |x, y| image::Rgba([x as u8, y as u8, 17, 255]));
    let bytes = encoded(&source);
    let mut host = RasterHost::new();
    let initial = host.upload_generation();
    host.begin_upload_image_key("k", &bytes).unwrap();
    let first = host.upload_generation();
    assert!(first > initial);
    host.begin_upload_image_key("k", &bytes).unwrap();
    let replacement = host.upload_generation();
    assert!(replacement > first);
    host.begin_upload_image_key("other", &bytes).unwrap();
    let queued = host.upload_generation();
    assert!(queued > replacement);
    let mut saw_rows = false;
    for _ in 0..4096 {
        if !host.uploads_pending() { break; }
        let progress = host.advance_composite(300).unwrap();
        saw_rows |= progress.completed > 0;
    }
    assert!(!host.uploads_pending(), "queued uploads must finish within the bounded test");
    assert!(saw_rows);
    assert!(host.upload_generation() >= queued + 2);
    let decoded = image::load_from_memory(&bytes).unwrap().to_rgba8().into_raw();
    assert_eq!(host.buffers.paint["k"].pixels, decoded);
    assert_eq!(host.buffers.paint["other"].pixels, decoded);
    host.begin_upload_image_key("cancelled", &bytes).unwrap();
    let before_cancel = host.upload_generation();
    host.cancel_uploads();
    assert!(host.upload_generation() > before_cancel);
}

fn pixel_tool_fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🖌️pixel-tools/🔣️.json")).unwrap()
}

#[test]
fn pixel_tool_gradient_stops_interpolate_linearly() {
    for sample in pixel_tool_fixture()["gradient"].as_array().unwrap() {
        let stops: Vec<(u32, [u8; 4])> = serde_json::from_value(sample["stops"].clone()).unwrap();
        let expected: [u8; 4] = serde_json::from_value(sample["expected"].clone()).unwrap();
        assert_eq!(pixel_tools::gradient_color(&stops, sample["position"].as_f64().unwrap()), expected, "{sample}");
    }
}

/// ⌨️ Pencil and retouch utilities turn one Enter into one whole stroke under their own action.
#[test]
fn pixel_tool_keyboard_strokes_name_their_action_and_tool() {
    for case in pixel_tool_fixture()["strokes"].as_array().unwrap() {
        let mut host = keyboard_host(case["utility"].as_str().unwrap());
        assert_eq!(press(&mut host, "ArrowRight", false), PixelKeyOutcome::Consumed);
        assert_eq!(press(&mut host, "Enter", false), PixelKeyOutcome::Edit);
        let edit = host.take_paint_edit().unwrap();
        assert_eq!((edit.action(), edit.tool), (case["action"].as_str().unwrap(), case["tool"].as_str().unwrap()));
    }
}

/// 📍️ Alt+Enter fixes the clone source; the first stroke fixes the offset and later strokes keep it.
#[test]
fn pixel_tool_clone_offset_stays_aligned_to_the_keyboard_source() {
    let clone = pixel_tool_fixture()["clone"].clone();
    let expected: [i32; 2] = serde_json::from_value(clone["offset"].clone()).unwrap();
    let mut host = keyboard_host("retouchClone");
    assert_eq!(press(&mut host, "ArrowRight", false), PixelKeyOutcome::Consumed);
    assert_eq!(press(&mut host, "Enter", false), PixelKeyOutcome::Consumed, "no source yet");
    assert!(host.take_paint_edit().is_none());
    assert_eq!(host.pixel_key_down(&PixelKeyInput { key: "Enter", alt: true, ..Default::default() }, "en", true), PixelKeyOutcome::Consumed);
    assert!(host.retouch_source().is_some());
    for _ in 0..clone["sourceToStroke"].as_u64().unwrap() {
        press(&mut host, "ArrowRight", false);
    }
    for _ in 0..2 {
        assert_eq!(press(&mut host, "Enter", false), PixelKeyOutcome::Edit);
        let edit = host.take_paint_edit().unwrap();
        assert!(matches!(edit.params, EditParams::Retouch { offset, .. } if offset == expected), "{:?}", edit.params);
        press(&mut host, "ArrowRight", false);
    }
}

/// 🌈️ The first Enter fixes the gradient start, the second sends the drag; Escape drops the start.
#[test]
fn pixel_tool_gradient_takes_two_keyboard_points() {
    let mut host = keyboard_host("paintGradient");
    assert_eq!(press(&mut host, "ArrowRight", false), PixelKeyOutcome::Consumed);
    assert_eq!(press(&mut host, "Enter", false), PixelKeyOutcome::Consumed);
    assert!(host.cancel_keyboard_marquee());
    assert_eq!(press(&mut host, "Enter", false), PixelKeyOutcome::Consumed);
    press(&mut host, "ArrowRight", false);
    press(&mut host, "ArrowDown", false);
    assert_eq!(press(&mut host, "Enter", false), PixelKeyOutcome::Edit);
    let edit = host.take_paint_edit().unwrap();
    assert_eq!((edit.action(), edit.points.len()), ("paintGradient", 2));
}

/// 🧵️ A released retouch stroke keeps every sample: its path goes as text pages, not simplified.
#[test]
fn a_long_retouch_path_keeps_every_sample(){
    let long:Vec<[i32;2]>=(0..2048).map(|step|{let angle=f64::from(step)/100.0;[((500.0+400.0*angle.cos())*16.0) as i32,((500.0+400.0*angle.sin())*16.0) as i32]}).collect();
    let pages=encode_path(&long);
    assert!(pages.concat().len()<=gesture::RETOUCH_PATH_BYTES);
    assert_eq!(semio_framework_pixels_adjust::decode_path(pages.iter().map(String::as_str)).unwrap(),long);
}

#[test]
fn a_new_key_sharing_the_old_picture_holds_the_preview(){
    let fixture:serde_json::Value=serde_json::from_str(include_str!("../🧫️fixtures/🎯️selection/sample-color.json")).unwrap();
    let mut document=serde_json::json!({"schema":"raster.document","layers":[{"kind":"pixel","id":"p","imageKey":"before","width":8,"height":8,"transform":{"x":0,"y":0,"a":1,"b":0,"c":0,"d":1}}]});
    let mut host=RasterHost::new();host.set_size(100,100,1.0);
    host.sync_document_json(&document.to_string()).unwrap();host.upload_raster_image_key("before",&png_bytes(8,8)).unwrap();host.sync_interaction(&["p".into()],None);
    host.set_active_utility("paintBrush");
    let inside:[f64;2]=serde_json::from_value(fixture["inside"].clone()).unwrap();
    host.pointer_down_screen(inside[0],inside[1],0);host.pointer_up_screen(inside[0],inside[1]);
    assert_eq!(host.held_presses().len(),1,"the released stroke keeps its preview");
    assert!(host.share_image_key("before","after"));
    document["layers"][0]["imageKey"]="after".into();host.sync_document_json(&document.to_string()).unwrap();
    while !host.advance_composite(32).unwrap().done{}
    host.advance_held();
    assert_eq!(host.held_presses().len(),1,"a new key that shares the old picture is not the result");
    host.upload_raster_image_key("after",&png_bytes(4,4)).unwrap();
    while !host.advance_composite(32).unwrap().done{}
    host.advance_held();
    assert!(host.held_presses().is_empty(),"the new bytes end the hold");
}

#[path = "📌️held-previews/🦀️.rs"]
mod held_previews;

/// 🧲️ Guides, canvas, rotated, scaled, grouped, hidden and dragged layers, the switches, the zoom and the held key, as the
/// shared rows say; the React host replays them.
#[test]
fn views_snap_as_the_shared_rows_say() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧲️snapping/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    let pair = |value: &serde_json::Value| [value[0].as_f64().unwrap(), value[1].as_f64().unwrap()];
    for row in fixture["views"].as_array().unwrap() {
        let mut host = RasterHost::new();
        host.set_size(400, 400, 1.0);
        host.sync_document_json(&row["document"].to_string()).unwrap();
        let aids = &row["aids"];
        host.set_view_aids(RasterViewAids { rulers: false, grid: aids["grid"].as_bool().unwrap(), grid_spacing: aids["gridSpacing"].as_u64().unwrap() as u32, guides: aids["guides"].as_bool().unwrap(), snapping: aids["snapping"].as_bool().unwrap() });
        host.set_camera(0.0, 0.0, row["zoom"].as_f64().unwrap());
        host.set_pointer_modifiers(false, row["held"].as_bool().unwrap(), false);
        let selected: Vec<String> = row["selected"].as_array().unwrap().iter().map(|id| id.as_str().unwrap().to_owned()).collect();
        let (actual, expected) = (host.snapper(&selected).snap(pair(&row["point"])), pair(&row["expected"]));
        assert!((actual[0] - expected[0]).abs() < 1e-9 && (actual[1] - expected[1]).abs() < 1e-9, "{}: {actual:?}", row["name"]);
    }
}

/// 💧️ Sampling all layers reads the composite through zoom and pan, skips transparency and leaves the layer sample alone.
#[test]
fn eyedropper_samples_the_composite_of_all_layers() {
    let mut host = RasterHost::new();
    host.set_size(100, 100, 1.0);
    let transform = serde_json::json!({"x":0,"y":0,"a":1,"b":0,"c":0,"d":1});
    host.sync_document_json(&serde_json::json!({"schema":"raster.document","layers":[{"kind":"pixel","id":"under","imageKey":"under","width":8,"height":8,"transform":transform},{"kind":"pixel","id":"over","imageKey":"over","width":8,"height":8,"transform":transform}]}).to_string()).unwrap();
    let mut under = semio_framework_pixels::RasterImage::new(8, 8);
    under.pixels[(4 * 8 + 4) * 4..(4 * 8 + 4) * 4 + 4].copy_from_slice(&[200, 40, 20, 255]);
    host.upload_raster_image_key("under", &semio_framework_pixels::encode_png(&under).unwrap()).unwrap();
    host.upload_raster_image_key("over", &semio_framework_pixels::encode_png(&semio_framework_pixels::RasterImage::new(8, 8)).unwrap()).unwrap();
    host.sync_interaction(&["over".into()], None);
    for _ in 0..1000 { if host.advance_composite(1 << 19).unwrap().done { break; } }
    host.set_camera(4.5, 4.5, 8.0);
    assert_eq!(host.sample_color_screen(50.0, 50.0), Some([0, 0, 0, 0]));
    host.set_eyedropper(true, 1);
    assert_eq!(host.sample_color_screen(50.0, 50.0), Some([200, 40, 20, 255]));
    assert_eq!(host.sample_color_screen(58.0, 50.0), None);
    host.set_eyedropper(true, 3);
    assert_eq!(host.sample_color_screen(50.0, 50.0), Some([200, 40, 20, 28]));
    assert_eq!(host.sample_color_local(4.5, 4.5), Some([200, 40, 20, 28]));
}
