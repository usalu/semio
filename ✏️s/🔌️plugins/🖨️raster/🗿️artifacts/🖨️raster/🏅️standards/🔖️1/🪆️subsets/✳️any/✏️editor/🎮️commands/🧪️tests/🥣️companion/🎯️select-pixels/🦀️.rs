use super::*;
use semio_framework_value::RetainedCloneGrant;
use semio_s_artifact_raster_raster_model::{RasterLayerNode,RasterTransform,RasterOwnedMap};
use semio_plugin::artifact_app_laws::OriginalWorkFixture;

fn spans(rows:Vec<RasterSelectionSpan>)->crate::selection::RasterSelectionSpans{let mut caller=OriginalWorkFixture::with_source(semio_framework_job::OperationId(991),semio_framework_job::Generation(17),OriginalWorkFixture::stock(),||Some(1),u64::MAX,1<<24);let grant=RetainedCloneGrant{maximum_items:64,maximum_copy_bytes:1<<17,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:4096};let result=caller.receive_native(semio_framework_value::ToValue::to_value(&rows),grant);caller.finish();result}
fn retire<T:semio_framework_value::retirement::RetireOwned>(value:T){let mut fixture=OriginalWorkFixture::new();fixture.retire_owned(value,OriginalWorkFixture::stock());fixture.finish();}

fn wallet()->RetainedCloneGrant{RetainedCloneGrant {maximum_items:1,maximum_copy_bytes:32768,maximum_capacity_bytes:128*1024*1024,maximum_release_bytes:128*1024*1024,maximum_depth:128}}
fn document(width:u32,height:u32)->RasterSnapshot{RasterSnapshot {schema:"raster.document".into(),id:"selection".into(),title:None,canvas:Default::default(),guides:Vec::new(),layers:vec![RasterLayerNode::Pixel {id:"p".into(),name:"Pixels".into(),visible:true,locked:false,clipping:false,alpha_locked: false,  alpha_locked: false,opacity:1.0,blend_mode:Default::default(),transform:RasterTransform::default(),mask:None,width:Some(width),height:Some(height),image_key:None, content: None, style: None}],assets:RasterOwnedMap::new()}}
fn config(width:u32,height:u32)->RasterConfig{RasterConfig {pixel_selection:Some(RasterPixelSelection {layer_id:"p".into(),target:"pixels".into(),width,height,spans:spans(vec![RasterSelectionSpan {start:0,length:width*height,coverage:128}])}),..Default::default()}}
fn request(method:&str,mode:&str,path:&str,width:u32,height:u32)->SelectPixels{SelectPixels {layer_id:"p".into(),target:"pixels".into(),expected_image_key:None,width,height,method:method.into(),mode:mode.into(),path:path.into()}}
fn advance(caller:&mut OriginalWorkFixture,work:&mut SelectPixelsWork,base:&RasterSnapshot,config:&RasterConfig)->Result<bool,OriginalTurnFailure>{
    if work.stage==13{return caller.work_turn(wallet(),1024,|cx|work.advance_composite(base,config,cx)).map(|()|false);}
    if work.stage==9{return caller.work_turn(wallet(),1024,|cx|work.advance_flood_source(base,config,cx)).map(|()|false);}
    if work.stage==7{return caller.work_turn(wallet(),1024,|cx|work.advance_spans(base,config,cx));}
    work.advance_controlled(base,config,wallet(),1024,&mut||true).map(|(done,_)|done)
}
fn close(work:&mut SelectPixelsWork){
    let mut caller=OriginalWorkFixture::new();work.begin_closing();
    for _ in 0..262144{
        if work.empty(){caller.finish();return;}
        let quote=work.close_demands(32768).unwrap();
        assert!(quote.copy_bytes<=wallet().maximum_copy_bytes);
        caller.turn(wallet(),|cx|{let step=semio_framework_job::close_original_effect_step(cx,quote,|effect|work.close_one(32768,effect))?;assert!(step.progress().fits(wallet()));Ok(())}).unwrap();
    }
    panic!("selection owner did not close");
}
fn coverage(selection:&RasterPixelSelection)->Vec<u8>{let mut pixels=vec![0;selection.width as usize*selection.height as usize];for span in selection.spans.iter(){pixels[span.start as usize..(span.start+span.length) as usize].fill(span.coverage as u8);}pixels}

#[test]
fn every_selection_method_matches_neutral_vectors_and_image_library_outputs(){
    let mut caller=OriginalWorkFixture::new();
    let fixture:serde_json::Value=serde_json::from_str(include_str!("../../../🎯️select-pixels/🧪️tests/fixture.json")).unwrap();let width=fixture["width"].as_u64().unwrap() as u32;let height=fixture["height"].as_u64().unwrap() as u32;
    let base=document(width,height);let config=config(width,height);
    for case in fixture["cases"].as_array().unwrap(){
        let method=case["method"].as_str().unwrap();let mut work=SelectPixelsWork {request:Some(request(method,case["mode"].as_str().unwrap(),&case["path"].to_string(),width,height)),..Default::default()};
        assert!(work.take_result().is_err());let mut done=false;for _ in 0..1000{if advance(&mut caller,&mut work,&base,&config).unwrap(){done=true;break;}assert!(work.take_result().is_err());}assert!(done,"{method}");
        let result=work.take_result().unwrap();if case["spans"].is_null(){assert!(result.is_none());}else{
            let result=result.unwrap();let expected:Vec<[u32;3]>=serde_json::from_value(case["spans"].clone()).unwrap();assert_eq!(result.spans.iter().map(|span|[span.start,span.length,span.coverage]).collect::<Vec<_>>(),expected,"{case}");
            let actual=coverage(&result);
            if method=="rectangle"&&case["mode"]=="replace"{let mut oracle=image::GrayImage::from_pixel(width,height,image::Luma([0]));image::imageops::overlay(&mut oracle,&image::GrayImage::from_pixel(4,4,image::Luma([255])),0,0);assert_eq!(actual,oracle.into_raw());}
            if matches!(method,"all"|"wand"){assert_eq!(actual,image::GrayImage::from_pixel(width,height,image::Luma([255])).into_raw());}
            if method=="invert"{let mut oracle=image::GrayImage::from_pixel(width,height,image::Luma([128]));image::imageops::invert(&mut oracle);assert_eq!(actual,oracle.into_raw());}
            retire(result);
        }assert!(work.take_result().is_err());close(&mut work);
    }
    retire(config);semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(base);
    caller.finish();
}

#[test]
fn cancellation_during_shape_wand_and_combination_keeps_prior_coverage(){
    let mut caller=OriginalWorkFixture::new();
    let base=document(256,256);let config=config(256,256);let before=config.clone();
    for (method,phase,path) in [("rectangle",3,"[[0,0],[256,256]]"),("wand",3,"[[0,0]]"),("rectangle",5,"[[0,0],[256,256]]")]{
        let mut work=SelectPixelsWork {request:Some(request(method,"intersect",path,256,256)),..Default::default()};
        for _ in 0..2048{advance(&mut caller,&mut work,&base,&config).unwrap();if work.stage==phase{break;}}
        assert_eq!(work.stage,phase);advance(&mut caller,&mut work,&base,&config).unwrap();assert!(work.take_result().is_err());close(&mut work);assert_eq!(config,before);assert!(work.take_result().is_err());
    }retire(before);retire(config);semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(base);
    caller.finish();
}

#[test]
fn selection_refuses_changed_input_roots_invalid_paths_and_stale_image_keys(){
    let mut caller=OriginalWorkFixture::new();
    let base=document(8,8);let other=document(8,8);let config=config(8,8);let other_config=config.clone();
    for change_config in [false,true]{let mut work=SelectPixelsWork {request:Some(request("rectangle","replace","[[0,0],[4,4]]",8,8)),..Default::default()};advance(&mut caller,&mut work,&base,&config).unwrap();assert!(if change_config{advance(&mut caller,&mut work,&base,&other_config)}else{advance(&mut caller,&mut work,&other,&config)}.is_err());close(&mut work);}
    for path in ["[[0,0],]","[[0,0],,[4,4]]","[[0,0] [4,4]]","[[0,0],[1e999,4]]"]{let mut work=SelectPixelsWork {request:Some(request("rectangle","replace",path,8,8)),..Default::default()};for _ in 0..100{advance(&mut caller,&mut work,&base,&config).unwrap();if work.stage==1{break;}}assert_eq!(work.stage,1);assert!(advance(&mut caller,&mut work,&base,&config).is_err());close(&mut work);}
    let mut payload=request("wand","replace","[[0,0]]",8,8);payload.expected_image_key=Some("stale".into());let mut work=SelectPixelsWork {request:Some(payload),..Default::default()};let mut refused=false;for _ in 0..100{if advance(&mut caller,&mut work,&base,&config).is_err(){refused=true;break;}}assert!(refused);close(&mut work);
    retire(config);retire(other_config);semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(base);semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(other);
    caller.finish();
}

#[test]
fn long_lasso_keeps_32768_points_and_rejects_a_32769th(){
    let mut caller=OriginalWorkFixture::new();
    let base=document(8,8);let config=config(8,8);
    for count in [32768,32769]{let path=serde_json::to_string(&(0..count).map(|index|[f64::from(index%8),f64::from((index/8)%8)]).collect::<Vec<_>>()).unwrap();let mut work=SelectPixelsWork {request:Some(request("lasso","replace",&path,8,8)),..Default::default()};advance(&mut caller,&mut work,&base,&config).unwrap();let mut result=Ok(false);for _ in 0..300{result=work.path_step(1024,&mut||true);assert!(work.cpu_units<=1024);if !matches!(result,Ok(false)){break;}}assert_eq!(result.is_ok(),count==32768);if count==32768{assert_eq!(work.points.len(),32768);}close(&mut work);}
    retire(config);semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(base);
    caller.finish();
}

#[test]
fn whitespace_in_large_paths_yields_between_bounded_original_byte_pages(){
    let path=format!("{}[{}[0,0],{}[4,4]{}]{}"," ".repeat(131072)," ".repeat(65536)," ".repeat(65536)," ".repeat(65536)," ".repeat(65536));
    let mut work=SelectPixelsWork{request:Some(request("rectangle","replace",&path,8,8)),..Default::default()};
    let mut done=false;for _ in 0..1024{let before=work.cursor;done=work.path_step(1024,&mut||true).unwrap();assert!(work.cursor-before<=1024+128);assert!(work.cpu_units<=1024);if done{break;}}
    assert!(done);assert_eq!(work.points,[[0.0,0.0],[4.0,4.0]]);close(&mut work);
}

#[test]
fn escaped_original_path_and_metadata_fit_the_declared_raw_wire_budget(){
    let policy:serde_json::Value=serde_json::from_str(include_str!("../../../🎯️select-pixels/🧪️tests/execution.json")).unwrap();
    for whitespace in ['\n','\t']{
        let tail="[[0,0],[4,4]]";let path=whitespace.to_string().repeat(policy["maximumPathBytes"].as_u64().unwrap()as usize-tail.len())+tail;
        let value=serde_json::json!({"layerId":"\u{1}".repeat(256),"target":"pixels","expectedImageKey":"\u{1}".repeat(256),"width":8,"height":8,"method":"rectangle","mode":"replace","path":path,"windowId":"\u{1}".repeat(policy["maximumOwnedFieldBytes"].as_u64().unwrap()as usize)});
        let wire=serde_json::to_vec(&value).unwrap();assert!(wire.len()<=policy["maximumRawBytes"].as_u64().unwrap()as usize);assert_eq!(serde_json::from_slice::<serde_json::Value>(&wire).unwrap(),value);
        assert_eq!(serde_json::from_str::<Vec<[f64;2]>>(value["path"].as_str().unwrap()).unwrap(),[[0.0,0.0],[4.0,4.0]]);
    }
    for whitespace in ['\u{b}','\u{c}']{
        let path=format!("{whitespace}[[0,0],[4,4]]");let mut work=SelectPixelsWork{request:Some(request("rectangle","replace",&path,8,8)),..Default::default()};assert!(work.path_step(1024,&mut||true).is_err());close(&mut work);
    }
}

#[test]
fn original_selection_arguments_move_the_path_backing_and_refuse_extra_fields(){
    use semio_framework_value::{DslValue,FromValue,ToValue};
    let mut input=request("rectangle","replace","[[0,0],[4,4]]",8,8).to_value();
    let DslValue::Object(fields)=&mut input else{panic!("selection record")};let path=fields.iter_mut().find(|(key,_)|key=="path").unwrap();let mut text=" ".repeat(1_048_576-13);text.push_str("[[0,0],[4,4]]");path.1=DslValue::String(text);let pointer=path.1.as_str().unwrap().as_ptr();
    let decoded=SelectPixels::from_value(input).unwrap();assert_eq!(decoded.path.as_ptr(),pointer);assert_eq!(decoded.path.len(),1_048_576);
    let mut invalid=request("rectangle","replace","[]",8,8).to_value();let DslValue::Object(fields)=&mut invalid else{panic!("selection record")};fields.push(("spans".into(),DslValue::Array(Vec::new())));assert!(SelectPixels::validate_original_value(&invalid).is_err());
    let mut duplicate=request("rectangle","replace","[]",8,8).to_value();let DslValue::Object(fields)=&mut duplicate else{panic!("selection record")};fields.retain(|(key,_)|key!="expectedImageKey");fields.push(("path".into(),DslValue::String("[]".into())));assert!(SelectPixels::validate_original_value(&duplicate).is_err());
    let mut scoped=request("rectangle","replace","[[0,0],[4,4]]",8,8).to_value();let DslValue::Object(fields)=&mut scoped else{panic!("selection record")};fields.push(("windowId".into(),DslValue::String("composite-split-2".into())));let pointer=fields.iter().find(|(key,_)|key=="path").unwrap().1.as_str().unwrap().as_ptr();assert!(SelectPixels::validate_original_value(&scoped).is_err());
    let mut original=Some(scoped);let received=SelectPixels::from_original_action_value(&mut original).unwrap();assert_eq!(received.path.as_ptr(),pointer);let DslValue::Object(fields)=original.as_ref().unwrap()else{panic!("original owner")};assert!(fields.iter().filter(|(key,_)|key!="windowId").all(|(_,value)|matches!(value,DslValue::Null)));assert_eq!(fields.iter().find(|(key,_)|key=="windowId").unwrap().1.as_str(),Some("composite-split-2"));
}

#[test]
fn scoped_selection_preserves_surface_and_window_envelope_ownership() {
    use semio_framework_value::{DslValue,ToValue};
    let mut scoped=request("wand","replace","[[1,1]]",8,8).to_value();
    let DslValue::Object(fields)=&mut scoped else{panic!("selection record")};
    let fixture:serde_json::Value=serde_json::from_str(include_str!("../../../🎯️select-pixels/🧪️tests/fixture.json")).unwrap();
    for key in ["surfaceId","windowId"] {fields.push((key.into(),DslValue::String(fixture["scopedMetadata"][key].as_str().unwrap().into())));}
    assert!(SelectPixels::validate_original_value(&scoped).is_err());
    for (key, value) in [
        ("surfaceId", DslValue::Null),
        ("surfaceId", DslValue::String(String::new())),
        ("surfaceId", DslValue::String("x".repeat(4097))),
        ("windowId", DslValue::Null),
    ] {
        let mut bad = scoped.clone();
        let DslValue::Object(fields) = &mut bad else { unreachable!() };
        fields.iter_mut().find(|(name, _)| name == key).unwrap().1 = value;
        let mut original = Some(bad.clone());
        assert!(SelectPixels::from_original_action_value(&mut original).is_err());
        assert_eq!(original, Some(bad));
    }
    for key in ["surfaceId", "windowId"] {
        let mut duplicate = scoped.clone();
        let DslValue::Object(fields) = &mut duplicate else { unreachable!() };
        fields.retain(|(name, _)| name != "expectedImageKey");
        fields.push((key.into(), DslValue::String("other".into())));
        let mut original = Some(duplicate.clone());
        assert!(SelectPixels::from_original_action_value(&mut original).is_err());
        assert_eq!(original, Some(duplicate));
    }
    let mut original = Some(scoped);
    let command = SelectPixels::from_original_action_value(&mut original).unwrap();
    assert_eq!(command.method, "wand");
    let Some(DslValue::Object(fields)) = original else { panic!("original owner") };
    for key in ["surfaceId", "windowId"] {
        let value = &fields.iter().find(|(name, _)| name == key).unwrap().1;
        assert_eq!(value.as_str(), fixture["scopedMetadata"][key].as_str());
    }
}

#[test]
fn image_flood_admission_preserves_original_pixels_and_cancellation_custody() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🎯️select-pixels/🧪️tests/fixture.json")).unwrap();
    let source = &fixture["floodSource"];
    let width = source["width"].as_u64().unwrap() as u32;
    let height = source["height"].as_u64().unwrap() as u32;
    let pixels = semio_framework_value::bytes::decode_base64(source["rgba8"].as_str().unwrap()).unwrap();
    let expected: Vec<u8> = serde_json::from_value(source["coverage"].clone()).unwrap();
    let pointer = pixels.as_ptr();
    let document = document(width, height);
    let config = RasterConfig { fill_tolerance: 0, ..Default::default() };
    let mut work = SelectPixelsWork {
        stage: 9,
        points: vec![[0.0, 0.0]],
        request: Some(request("wand", "replace", "[[0,0]]", width, height)),
        pending_flood_image: ManuallyDrop::new(Some(RasterImage { width, height, pixels })),
        ..Default::default()
    };
    let mut caller = OriginalWorkFixture::new();
    let grant = OriginalWorkFixture::stock();
    let demand = work.flood_source_demand().unwrap();
    for denied in [
        RetainedCloneGrant { maximum_copy_bytes: demand.copy_bytes - 1, ..grant },
        RetainedCloneGrant { maximum_capacity_bytes: demand.capacity_bytes - 1, ..grant },
    ] {
        caller.turn(denied, |cx| work.advance_flood_source(&document, &config, cx)).unwrap();
        assert_eq!(work.pending_flood_image.as_ref().unwrap().pixels.as_ptr(), pointer);
        assert!(work.pending_flood_source.is_none());
    }
    caller.work_turn(grant, shared_allocation_work_demand() - 1, |cx| work.advance_flood_source(&document, &config, cx)).unwrap();
    assert_eq!(work.pending_flood_image.as_ref().unwrap().pixels.as_ptr(), pointer);
    caller.turn(grant, |cx| work.advance_flood_source(&document, &config, cx)).unwrap();
    assert!(work.pending_flood_image.is_none());
    assert_eq!(work.pending_flood_source.as_ref().unwrap().get().unwrap().pixels.as_ptr(), pointer);
    caller.turn(grant, |cx| work.advance_flood_source(&document, &config, cx)).unwrap();
    let flood = work.flood.as_mut().unwrap();
    while !flood.advance(2).unwrap().done {}
    assert_eq!(flood.result().unwrap(), expected);
    work.begin_closing();
    let lease = work.garbage.as_ref().unwrap().source.as_ref().unwrap();
    assert_eq!(lease.get().unwrap().pixels.as_ptr(), pointer);
    close(&mut work);
    caller.finish();
}

#[test]
fn semantic_selection_request_derives_geometry() {
    use semio_framework_value::{DslValue, FromValue};
    let value = semio_framework_pack_json::from_json_str::<DslValue>(r#"{"layerId":"p","target":"pixels","method":"all"}"#, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let request = SelectPixels::from_value(value).unwrap();
    assert_eq!((request.width, request.height), (0, 0));
    assert_eq!((request.mode.as_str(), request.path.as_str()), ("replace", "[]"));
    let mut caller = OriginalWorkFixture::new();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🎯️select-pixels/🧪️tests/fixture.json")).unwrap();
    let case = &fixture["semanticAll"];
    let width = case["width"].as_u64().unwrap() as u32;
    let height = case["height"].as_u64().unwrap() as u32;
    let base = document(width, height);
    let config = config(width, height);
    let mut work = SelectPixelsWork { request: Some(request), ..Default::default() };
    let mut done = false;
    for _ in 0..case["maximumTurns"].as_u64().unwrap() {
        if advance(&mut caller, &mut work, &base, &config).unwrap() { done = true; break; }
    }
    assert!(done);
    assert_eq!(work.coverage.capacity(), 0);
    let result = work.take_result().unwrap().unwrap();
    assert_eq!((result.width, result.height), (width, height));
    let expected_span: [u32; 3] = serde_json::from_value(case["span"].clone()).unwrap();
    assert_eq!(result.spans.iter().map(|span| [span.start, span.length, span.coverage]).collect::<Vec<_>>(), [expected_span]);
    assert_eq!(coverage(&result), image::GrayImage::from_pixel(width, height, image::Luma([255])).into_raw());
    retire(result); close(&mut work); retire(config);
    semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(base);
    caller.finish();
}


#[test]
fn action_selection_extents_accept_integral_ui_numbers_and_reject_invalid_values() {
    use semio_framework_value::{DslValue, ToValue};
    let input = |width: DslValue, height: DslValue| {
        let mut value = request("rectangle", "replace", "[[0,0],[4,4]]", 512, 512).to_value();
        let DslValue::Object(fields) = &mut value else { panic!("selection record") };
        fields.iter_mut().find(|(key,_)| key == "width").unwrap().1 = width;
        fields.iter_mut().find(|(key,_)| key == "height").unwrap().1 = height;
        fields.push(("windowId".into(), DslValue::String("raster-composite".into())));
        Some(value)
    };
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🎯️select-pixels/🧪️tests/extents.json")).unwrap();
    for row in fixture["accepted"].as_array().unwrap() {
        let expected = row.as_u64().unwrap() as u32;
        let mut valid = input(DslValue::float(expected as f64), DslValue::float(512.0));
        let received = SelectPixels::from_original_action_value(&mut valid).unwrap();
        assert_eq!((received.width, received.height), (expected, 512));
        retire(received); retire(valid);
    }
    let invalids = fixture["rejected"].as_array().unwrap().iter().map(|value| match value.as_f64() { Some(value) => DslValue::float(value), None => DslValue::String(value.as_str().unwrap().into()) }).chain([DslValue::float(f64::NAN), DslValue::float(f64::INFINITY)]);
    for value in invalids {
        let mut invalid = input(value, DslValue::float(512.0));
        assert!(SelectPixels::from_original_action_value(&mut invalid).is_err());
        retire(invalid);
    }
}

fn finish(work:&mut SelectPixelsWork,base:&RasterSnapshot,config:&RasterConfig)->RasterPixelSelection{
    let mut caller=OriginalWorkFixture::new();let mut done=false;for _ in 0..4096{if advance(&mut caller,work,base,config).unwrap(){done=true;break;}}
    assert!(done);let result=work.take_result().unwrap().unwrap();close(work);caller.finish();result
}

#[test]
fn refinement_commands_match_neutral_vectors_and_undo_restores_the_prior_selection(){
    use protocol::ColdMutation;
    let fixture:serde_json::Value=serde_json::from_str(include_str!("../../../../../🧬️schema/🎯️selection/🪄️refinement/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    let width=fixture["width"].as_u64().unwrap() as u32;let height=fixture["height"].as_u64().unwrap() as u32;
    let rows=|value:&serde_json::Value|serde_json::from_value::<Vec<[u32;3]>>(value.clone()).unwrap();
    let base=document(width,height);
    for case in fixture["cases"].as_array().unwrap(){
        let selection=RasterPixelSelection{layer_id:"p".into(),target:"pixels".into(),width,height,spans:spans(rows(&fixture["selection"]).into_iter().map(|[start,length,coverage]|RasterSelectionSpan{start,length,coverage}).collect())};
        let config=RasterConfig{selection_radius:case["radius"].as_u64().unwrap() as u32,pixel_selection:Some(selection),..Default::default()};
        let method=case["method"].as_str().unwrap();
        let mut work=SelectPixelsWork{request:Some(request(method,"replace","[]",width,height)),..Default::default()};
        let result=finish(&mut work,&base,&config);
        assert_eq!(result.spans.iter().map(|span|[span.start,span.length,span.coverage]).collect::<Vec<_>>(),rows(&case["spans"]),"{case}");
        let operation=RasterConfigMutation::SetPixelSelection(crate::config::SetPixelSelectionEdit{selection:Some(result)});
        let next=protocol::apply_diff_cold(operation.diff(&config).diff(),&config).unwrap();
        let inverse=operation.inverse(&config).unwrap();
        assert_eq!(protocol::apply_diff_cold(inverse[0].diff(&next).diff(),&next).unwrap(),config);
        retire((operation,inverse,next,config));
    }
    semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(base);
}

#[test]
fn colour_range_reads_the_foreground_or_sample_and_refinement_needs_a_selection(){
    let base=document(8,8);
    let config=RasterConfig{brush_color:"#000000".into(),fill_tolerance:0,..Default::default()};
    for(path,expected)in[("[]",0),("[[3,3]]",64)]{
        let mut work=SelectPixelsWork{request:Some(request("colorRange","replace",path,8,8)),..Default::default()};
        let result=finish(&mut work,&base,&config);assert_eq!(coverage(&result).iter().filter(|value|**value==255).count(),expected,"{path}");retire(result);
    }
    let mut work=SelectPixelsWork{request:Some(request("grow","replace","[]",8,8)),..Default::default()};
    let mut caller=OriginalWorkFixture::new();let mut refused=false;for _ in 0..100{if advance(&mut caller,&mut work,&base,&config).is_err(){refused=true;break;}}
    assert!(refused);close(&mut work);caller.finish();
    retire(config);semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(base);
}

#[test]
fn selecting_on_a_hidden_layer_says_the_layer_is_hidden(){
    let fixture:serde_json::Value=serde_json::from_str(include_str!("../../../🎯️select-pixels/🧪️tests/hidden-layer.json")).unwrap();
    let mut base=document(8,8);
    if let RasterLayerNode::Pixel{visible,..}=&mut base.layers[0]{*visible=false;}
    let config=RasterConfig::default();
    for case in fixture["cases"].as_array().unwrap(){
        let side=|key:&str|case[key].as_u64().unwrap() as u32;
        let mut work=SelectPixelsWork{request:Some(request(case["method"].as_str().unwrap(),"replace",case["path"].as_str().unwrap(),side("width"),side("height"))),..Default::default()};
        let mut caller=OriginalWorkFixture::new();
        let failure=(0..4096).find_map(|_|advance(&mut caller,&mut work,&base,&config).err()).expect("the selection is refused");
        let semio_framework_job::OriginalTurnPrimary::Fault(fault)=&failure.primary else{panic!("{case}: not a plain fault")};
        assert_eq!(fault.message.to_string(),fixture["code"].as_str().unwrap(),"{case}");
        close(&mut work);caller.finish();
    }
    retire(config);semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(base);
}

#[test]
fn opaque_pixels_and_both_wand_reaches_select_the_listed_coverage(){
    let fixture:serde_json::Value=serde_json::from_str(include_str!("../../../🎯️select-pixels/🧪️tests/wand-and-opaque.json")).unwrap();
    let width=fixture["width"].as_u64().unwrap() as u32;let height=fixture["height"].as_u64().unwrap() as u32;
    let pixels:Vec<u8>=serde_json::from_value(fixture["pixels"].clone()).unwrap();
    let mut base=document(width,height);
    let art=semio_s_artifact_raster_raster_model::semio_image_from_rgba8(width,height,pixels.clone());
    assert!(base.assets.insert("art".into(),semio_s_artifact_raster_raster_model::mint_raster_image_child("art",&art)).is_ok());
    if let RasterLayerNode::Pixel{image_key,..}=&mut base.layers[0]{*image_key=Some("art".into());}
    let oracle=image::RgbaImage::from_raw(width,height,pixels).unwrap();
    for case in fixture["cases"].as_array().unwrap(){
        let mut config=RasterConfig{fill_tolerance:0,..Default::default()};config.paint_tools.magic_contiguous=case["contiguous"].as_bool().unwrap();
        let mut payload=request(case["method"].as_str().unwrap(),"replace",case["path"].as_str().unwrap(),width,height);payload.expected_image_key=Some("art".into());
        let mut work=SelectPixelsWork{request:Some(payload),..Default::default()};
        let result=finish(&mut work,&base,&config);
        let expected:Vec<u8>=serde_json::from_value(case["coverage"].clone()).unwrap();
        assert_eq!(coverage(&result),expected,"{case}");
        if case["method"]=="opaque"{assert_eq!(expected,oracle.pixels().map(|pixel|pixel[3]).collect::<Vec<_>>());}
        if case["name"]=="global wand"{assert_eq!(expected,oracle.pixels().map(|pixel|if pixel==oracle.get_pixel(0,0){255}else{0}).collect::<Vec<_>>());}
        retire(result);retire(config);
    }
    semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(base);
}

#[test]
fn the_wand_samples_the_composited_layers_and_closes_after_a_cancel_at_every_stage(){
    let fixture:serde_json::Value=serde_json::from_str(include_str!("../../../🎯️select-pixels/🧪️tests/sample-all-layers.json")).unwrap();
    let width=fixture["width"].as_u64().unwrap() as u32;let height=fixture["height"].as_u64().unwrap() as u32;
    let under:Vec<u8>=serde_json::from_value(fixture["under"].clone()).unwrap();
    let mut base=document(width,height);
    base.canvas=semio_s_artifact_raster_raster_model::RasterCanvas{x:-f64::from(width)/2.0,y:-f64::from(height)/2.0,width,height};
    let art=semio_s_artifact_raster_raster_model::semio_image_from_rgba8(width,height,under);
    assert!(base.assets.insert("art".into(),semio_s_artifact_raster_raster_model::mint_raster_image_child("art",&art)).is_ok());
    let mut below=semio_s_artifact_raster_raster_model::create_pixel_layer("Under",width,height);
    if let RasterLayerNode::Pixel{image_key,..}=&mut below{*image_key=Some("art".into());}
    base.layers.insert(0,below);
    for case in fixture["cases"].as_array().unwrap(){
        let mut config=RasterConfig{fill_tolerance:0,..Default::default()};
        config.paint_tools.sample_all_layers=case["sampleAll"].as_bool().unwrap();config.paint_tools.magic_contiguous=case["contiguous"].as_bool().unwrap();
        let mut work=SelectPixelsWork{request:Some(request("wand","replace","[[0,0]]",width,height)),..Default::default()};
        let result=finish(&mut work,&base,&config);
        assert_eq!(coverage(&result),serde_json::from_value::<Vec<u8>>(case["coverage"].clone()).unwrap(),"{case}");
        retire(result);
        for turns in 0..4096{
            let mut work=SelectPixelsWork{request:Some(request("wand","replace","[[0,0]]",width,height)),..Default::default()};
            let mut caller=OriginalWorkFixture::new();
            let done=(0..turns).any(|_|advance(&mut caller,&mut work,&base,&config).unwrap());
            close(&mut work);caller.finish();
            if done{break;}
        }
        retire(config);
    }
    semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(base);
}
