use super::*;
use semio_s_artifact_stdio_psd::{PsdColorMode,PsdDocument,PsdLayer,PsdMask,PsdPlane,PsdRect};

#[test]
fn neutral_channel_bounds_refuse_incomplete_samples_before_allocation() {
 let law:serde_json::Value=serde_json::from_str(include_str!("psd-sample-bounds.json")).unwrap();
 for case in law["cases"].as_array().unwrap() {
  let rect=PsdRect{top:0,left:0,bottom:law["height"].as_i64().unwrap() as i32,right:case["width"].as_i64().unwrap_or(law["width"].as_i64().unwrap()) as i32};
  let document=PsdDocument{depth:case["depth"].as_u64().unwrap() as u16,color_mode:if case["mode"]=="gray" {PsdColorMode::Grayscale}else{PsdColorMode::Rgb},..Default::default()};
  let planes=case["planes"].as_array().unwrap().iter().map(|p|PsdPlane{id:p["id"].as_i64().unwrap() as i16,data:p["bytes"].as_array().unwrap().iter().map(|v|v.as_u64().unwrap() as u8).collect()}).collect();
  let layer=PsdLayer{rect,planes,mask:case["mask"].as_bool().unwrap_or(false).then_some(PsdMask{rect,..Default::default()}),..Default::default()};
  let result=if layer.mask.is_some(){PsdRasterSamples::masked_layer(&document,&layer)}else{PsdRasterSamples::layer(&document,&layer)};
  assert_eq!(result.is_ok(),case["accept"].as_bool().unwrap(),"{}",case["id"]);
  if let Ok(mut cursor)=result{let mut close=cursor.retire().unwrap();let mut wallet=semio_framework_value::AuthoringWallet::new(grant(),1<<20);for _ in 0..10000{if close.terminal_is_empty(){break}wallet.run_invoked(grant(),1<<16,|effect|close.step(32,effect)).unwrap().unwrap().output.result.unwrap();}assert!(close.terminal_is_empty());}
 }
}
fn grant()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:16,maximum_copy_bytes:32768,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:16}}
fn run(mut cursor:PsdRasterSamples,expected:&[u8]){let denied=RetainedCloneGrant{maximum_capacity_bytes:0,..grant()};assert_eq!(cursor.advance(denied,1).unwrap().progress(),RetainedCloneProgress::default());for _ in 0..10000{if cursor.done(){break}let step=cursor.advance(grant(),1).unwrap();assert!(step.progress().fits(grant()));}assert!(cursor.done());let bytes=cursor.take().unwrap();assert_eq!(bytes,expected);let image=image::RgbaImage::from_raw((bytes.len()/4)as u32,1,bytes).unwrap();let decoded:Vec<_>=image.pixels().flat_map(|pixel|pixel.0).collect();assert_eq!(decoded,expected);}
#[test]
fn neutral_planar_samples_match_image_library(){
 let law:serde_json::Value=serde_json::from_str(include_str!("psd-samples.json")).unwrap();let values=|id:&str|->Vec<u8>{law["cases"].as_array().unwrap().iter().find(|case|case["id"]==id).unwrap()["rgba"].as_array().unwrap().iter().map(|n|n.as_u64().unwrap()as u8).collect()};
 let rect=PsdRect{top:0,left:0,bottom:1,right:2};let mut layer=PsdLayer{rect,planes:vec![PsdPlane{id:0,data:vec![10,20]},PsdPlane{id:1,data:vec![30,40]},PsdPlane{id:2,data:vec![50,60]},PsdPlane{id:-1,data:vec![70,80]}],..Default::default()};let mut document=PsdDocument{depth:8,color_mode:PsdColorMode::Rgb,..Default::default()};run(PsdRasterSamples::layer(&document,&layer).unwrap(),&values("rgb8-layer"));
 layer.mask=Some(PsdMask{rect:PsdRect{top:0,left:1,bottom:1,right:2},default_color:255,..Default::default()});layer.planes.push(PsdPlane{id:-2,data:vec![64]});run(PsdRasterSamples::masked_layer(&document,&layer).unwrap(),&values("masked-layer"));layer.mask.as_mut().unwrap().flags=2;run(PsdRasterSamples::masked_layer(&document,&layer).unwrap(),&values("disabled-mask"));layer.mask.as_mut().unwrap().flags=0;layer.mask.as_mut().unwrap().default_color=0;run(PsdRasterSamples::masked_layer(&document,&layer).unwrap(),&values("masked-outside-zero"));layer.mask.as_mut().unwrap().flags=1;assert!(PsdRasterSamples::masked_layer(&document,&layer).is_err());layer.mask=None;
 document.depth=16;document.color_mode=PsdColorMode::Grayscale;layer.planes=vec![PsdPlane{id:0,data:vec![0,0,255,255]},PsdPlane{id:-1,data:vec![255,255,128,128]}];let cursor=PsdRasterSamples::layer(&document,&layer).unwrap();assert!(cursor.depth_reduced());run(cursor,&values("gray16-layer"));
 document.depth=8;document.color_mode=PsdColorMode::Rgb;layer.planes=vec![PsdPlane{id:0,data:vec![10]}];assert!(PsdRasterSamples::layer(&document,&layer).is_err());
 layer.mask=Some(PsdMask{rect:PsdRect{top:0,left:1,bottom:1,right:2},default_color:255,..Default::default()});layer.planes.push(PsdPlane{id:-2,data:vec![64]});run(PsdRasterSamples::mask(&document,&layer,PsdRect{top:0,left:0,bottom:1,right:3}).unwrap(),&values("mask-default-outside"));layer.mask.as_mut().unwrap().flags=1;let cursor=PsdRasterSamples::mask(&document,&layer,PsdRect{top:0,left:0,bottom:1,right:3}).unwrap();assert!(cursor.mask_refinement_unsupported());run(cursor,&values("mask-default-outside"));layer.mask.as_mut().unwrap().rect=PsdRect{top:0,left:3,bottom:1,right:2};assert!(PsdRasterSamples::mask(&document,&layer,rect).is_err());
}


#[test]
fn partial_projection_returns_its_pixels_through_controlled_retirement(){
 let document=PsdDocument{depth:8,color_mode:PsdColorMode::Rgb,..Default::default()};let layer=PsdLayer{rect:PsdRect{top:0,left:0,bottom:1,right:2},planes:vec![PsdPlane{id:0,data:vec![1,2]},PsdPlane{id:1,data:vec![3,4]},PsdPlane{id:2,data:vec![5,6]}],..Default::default()};let mut cursor=PsdRasterSamples::layer(&document,&layer).unwrap();cursor.advance(grant(),1).unwrap();cursor.advance(grant(),1).unwrap();assert_eq!(cursor.progress(),(1,2));let mut close=cursor.retire().unwrap();let mut wallet=semio_framework_value::AuthoringWallet::new(grant(),1<<20);for _ in 0..10000{if close.terminal_is_empty(){break}wallet.run_invoked(grant(),1<<16,|effect|close.step(32,effect)).unwrap().unwrap().output.result.unwrap();}assert!(close.terminal_is_empty());
}

#[test]
fn allocator_overage_is_charged_once_and_retired() {
    let law: serde_json::Value = serde_json::from_str(include_str!("psd-allocation-law.json")).unwrap();
    let capacity = law["capacity"].as_u64().unwrap() as usize;
    let steps = law["steps"].as_array().unwrap();
    let at = |step: usize, key: &str| steps[step][key].as_u64().unwrap() as usize;
    let document = PsdDocument { depth: 8, color_mode: PsdColorMode::Grayscale, ..Default::default() };
    let layer = PsdLayer {
        rect: PsdRect { top: 0, left: 0, bottom: 1, right: (capacity / 4) as i32 },
        planes: vec![PsdPlane { id: 0, data: vec![128; capacity / 4] }],
        ..Default::default()
    };
    let mut cursor = PsdRasterSamples::layer(&document, &layer).unwrap();
    let with_capacity = |step| RetainedCloneGrant { maximum_capacity_bytes: at(step, "grant"), ..grant() };
    assert_eq!(cursor.advance(with_capacity(0), 1).unwrap().progress(), RetainedCloneProgress::default());
    let bytes = Vec::with_capacity(at(1, "allocatorCapacity"));
    let actual = bytes.capacity();
    cursor.bytes = Some(bytes);
    let error = cursor.advance(with_capacity(1), 1).unwrap_err();
    assert_eq!(error.kind, ValueRefusalKind::InvariantViolated);
    assert_eq!(error.retained_progress().retained_capacity_bytes, actual);
    let retry = cursor.advance(with_capacity(2), 1).unwrap_err();
    assert_eq!(retry.kind, error.kind);
    assert_eq!(retry.retained_progress(), RetainedCloneProgress::default());
    assert!(cursor.take().is_none());
    let mut close = cursor.retire().unwrap();
    let mut wallet = semio_framework_value::AuthoringWallet::new(grant(), 1 << 20);
    for _ in 0..32 {
        if close.terminal_is_empty() { break }
        wallet.run_invoked(grant(), 1 << 16, |effect| close.step(32, effect)).unwrap().unwrap().output.result.unwrap();
    }
    assert!(close.terminal_is_empty());
    assert!(cursor.retire().is_none());
}
