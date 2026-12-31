//! 🧪️ Export retains exact pixels, bounded output and cancellation without document edits.
use crate::context;
use semio_framework_io_base64 as base64_codec;
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use std::mem::size_of;
use semio_s_artifact_raster_raster_editor::RasterPlayApp;
use semio_framework_pixels::png_encoding::PngEncodeJob;
use semio_framework_job::RetainedCloneGrant;
use semio_plugin::app::ArtifactOutputChunks;
use semio_s_artifact_raster_raster_editor::media_export::*;
use semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot;
use semio_s_artifact_raster_raster_model::create_pixel_layer;
use semio_s_artifact_raster_raster_model::io::text::snapshot::snapshot_wire_codec::empty_raster_snapshot;

fn loan()->RetainedCloneGrant{semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.maintenance}
fn close_work(work: &mut ImageExportWork, caller: &mut semio_plugin::artifact_app_laws::OriginalWorkFixture) {
    work.cancel();
    for _ in 0..100_000 {
        if work.terminal_is_empty() { return; }
        caller.turn(loan(), |cx| {
            let demand = work.close_demands(32768)?;
            semio_framework_job::close_original_effect_step(cx, demand, |effect| work.close_step(32768, effect))?;
            Ok(())
        }).unwrap();
    }
    panic!("finite export close")
}

fn probe_work(work: &mut ImageExportWork, document: &RasterSnapshot, grant: RetainedCloneGrant) -> semio_framework_value::OriginalRetirementOutcome {
    let mut turn = semio_framework_job::OriginalRetirementPump::new().turn(4096, u64::MAX, semio_framework_job::default_now_us, grant).unwrap();
    turn.with_effect(|effect| work.advance(document, effect)).unwrap().expect("funded export test").0
}

fn advance_work(work: &mut ImageExportWork, document: &RasterSnapshot, caller: &mut semio_plugin::artifact_app_laws::OriginalWorkFixture) -> Result<Option<Vec<u8>>, semio_framework_job::OriginalTurnFailure> {
    advance_work_with_fuel(work,document,caller,1<<20)
}
fn advance_work_with_fuel(work: &mut ImageExportWork, document: &RasterSnapshot, caller: &mut semio_plugin::artifact_app_laws::OriginalWorkFixture, fuel:u64) -> Result<Option<Vec<u8>>, semio_framework_job::OriginalTurnFailure> {
    advance_work_with_grant(work,document,caller,loan(),fuel)
}
fn advance_work_with_grant(work: &mut ImageExportWork, document: &RasterSnapshot, caller: &mut semio_plugin::artifact_app_laws::OriginalWorkFixture, grant:RetainedCloneGrant, fuel:u64) -> Result<Option<Vec<u8>>, semio_framework_job::OriginalTurnFailure> {
    use semio_framework_value::{RetainedCloneStep, RetainedWorkOutcome};
    let mut page = None;
    let result = caller.work_turn(grant, fuel, |cx| {
        if work.page_ready() {
            let turn = work.take_page(cx.retained_grant());
            let result = turn.result.map(|output| if let Some((bytes, progress)) = output {
                page = Some(bytes);
                RetainedCloneStep::Progress(progress)
            } else { RetainedCloneStep::Progress(Default::default()) });
            semio_framework_job::receive_original_retained_work(cx, RetainedWorkOutcome { result, work: turn.work })?;
        } else if let Some((turn, work)) = cx.with_original_effect(cx.retained_grant(), |_, effect| work.advance(document, effect))? {
            assert_eq!(turn.work, work);
            semio_framework_job::receive_original_retained_work(cx, RetainedWorkOutcome { result: turn.result, work })?;
        }
        Ok(())
    });
    if let Err(error) = result {
        if let Some(page) = page { caller.retire_owned(page, loan()); }
        Err(error)
    } else { Ok(page) }
}

fn document(width:u32,height:u32,pixels:Vec<u8>)->RasterSnapshot {
    let mut encoder=PngEncodeJob::new(semio_framework_pixels::RasterImage {width,height,pixels}).unwrap();while !encoder.advance().unwrap().done {}
    let asset=semio_s_artifact_raster_raster_model::RasterImageAsset {mime:"image/png".into(),data:encoder.into_result().unwrap().data};
    let mut document=empty_raster_snapshot();document.assets.insert("image".into(),semio_s_artifact_raster_raster_io::mint_raster_asset_child("image",&asset)).unwrap();
    let mut layer=create_pixel_layer("Export",width,height);if let semio_s_artifact_raster_raster_model::RasterLayerNode::Pixel {image_key,..}=&mut layer {*image_key=Some("image".into());}document.layers.push(layer);document.canvas=semio_s_artifact_raster_raster_model::RasterCanvas::centered(width,height);document
}

#[test]
fn export_pages_match_neutral_base64_vectors() {
    let fixture:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    assert_eq!(BASE64_INPUT_BYTES,fixture["base64InputBytesPerGrant"].as_u64().unwrap() as usize);assert_eq!(ArtifactOutputChunks::CHUNK_BYTES,fixture["outputChunkBytes"].as_u64().unwrap() as usize);
    for row in fixture["base64Cases"].as_array().unwrap() {let bytes:Vec<u8>=serde_json::from_value(row["bytes"].clone()).unwrap();assert_eq!(String::from_utf8(base64_output_page(&bytes).unwrap()).unwrap(),row["expected"].as_str().unwrap());}
    for row in fixture["boundaryLengths"].as_array().unwrap() {let bytes:Vec<u8>=(0..row.as_u64().unwrap() as usize).map(|i|i as u8).collect();let mut output=Vec::new();for part in bytes.chunks(BASE64_INPUT_BYTES){let chunk=base64_output_page(part).unwrap();assert!(chunk.len()<=ArtifactOutputChunks::CHUNK_BYTES);output.extend(chunk);}assert_eq!(String::from_utf8(output).unwrap(),base64_codec::base64_standard_encode(bytes));}
    assert!(base64_output_page(&vec![0;BASE64_INPUT_BYTES+1]).is_err());
}

#[test]
fn export_work_preserves_rgba_and_yields_each_stage() {
    let fixture:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();let image=&fixture["image"];
    let pixels:Vec<u8>=serde_json::from_value(image["pixels"].clone()).unwrap();let document=document(2,2,pixels.clone());
    let mut caller=semio_plugin::artifact_app_laws::OriginalWorkFixture::new();let mut work=ImageExportWork::default();let turn=probe_work(&mut work,&document,Default::default());assert_eq!(turn.work,0);assert_eq!(turn.result.unwrap().progress(),Default::default());assert_eq!(work.stage(),"prepare");
    let mut stages=std::collections::BTreeSet::new();let mut output=Vec::new();
    for _ in 0..1000 {stages.insert(work.stage());if let Some(chunk)=advance_work(&mut work,&document,&mut caller).unwrap(){assert!(chunk.len()<=ArtifactOutputChunks::CHUNK_BYTES);output.extend_from_slice(&chunk);caller.retire_owned(chunk,loan());}if work.done{break;}}
    assert!(work.done,"export did not complete: stage={} demand={:?} loan={:?} observed={:?} output={}",work.stage(),work.demands(),loan(),stages,output.len());for stage in fixture["stages"].as_array().unwrap(){assert!(stages.contains(stage.as_str().unwrap()));}
    let bytes=base64_codec::base64_standard_decode(std::str::from_utf8(&output).unwrap()).unwrap();let decoded=semio_framework_pixels::decode_png(&bytes).unwrap();assert_eq!((decoded.width,decoded.height),(2,2));assert_eq!(decoded.pixels,pixels);
    assert!(probe_work(&mut work,&document,loan()).result.is_err());close_work(&mut work,&mut caller);caller.retire_owned(output,loan());caller.finish();retire_raster_snapshot(document);
}

#[test]
fn export_worker_contract_funds_every_stage_and_preserves_rgba() {
    use semio_plugin::ToolJobFactory;
    let fixture:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    let budget=fixture["workerMaxWorkUnitsPerStep"].as_u64().unwrap();
    assert!(budget>=fixture["compositePreparationMaxWorkUnits"].as_u64().unwrap());
    assert!(budget>=fixture["base64InputBytesPerGrant"].as_u64().unwrap().div_ceil(3));
    assert_eq!(RasterDownloadJobFactory::new("fixture").execution_contract().max_work_units_per_step,budget);
    assert_eq!(RasterMediaExportJobFactory::new("fixture").execution_contract().max_work_units_per_step,budget);
    let pixels:Vec<u8>=serde_json::from_value(fixture["image"]["pixels"].clone()).unwrap();let document=document(2,2,pixels.clone());
    let mut caller=semio_plugin::artifact_app_laws::OriginalWorkFixture::new();let mut work=ImageExportWork::default();let mut output=Vec::new();let mut stages=std::collections::BTreeSet::new();
    for _ in 0..1000 {stages.insert(work.stage());if let Some(page)=advance_work_with_fuel(&mut work,&document,&mut caller,budget).unwrap(){output.extend_from_slice(&page);caller.retire_owned(page,loan());}if work.done{break;}}
    assert!(work.done,"budgeted export stopped at {} demand={:?}",work.stage(),work.demands());for stage in fixture["stages"].as_array().unwrap(){assert!(stages.contains(stage.as_str().unwrap()));}
    let bytes=base64_codec::base64_standard_decode(std::str::from_utf8(&output).unwrap()).unwrap();if let Some(path)=std::env::var_os("RASTER_EXPORT_ORACLE_OUTPUT"){std::fs::write(path,&bytes).unwrap();}let image=semio_framework_pixels::decode_png(&bytes).unwrap();assert_eq!((image.width,image.height),(2,2));assert_eq!(image.pixels,pixels);
    close_work(&mut work,&mut caller);caller.retire_owned(output,loan());caller.finish();retire_raster_snapshot(document);
}

#[test]
fn export_worker_contract_funds_a_full_base64_page() {
    let fixture:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();let image=&fixture["multiPageImage"];
    let width=image["width"].as_u64().unwrap() as u32;let height=image["height"].as_u64().unwrap() as u32;
    let mut state=1_u32;let pixels:Vec<u8>=(0..width as usize*height as usize*4).map(|i|if i%4==3{255}else{state^=state<<13;state^=state>>17;state^=state<<5;state as u8}).collect();let document=document(width,height,pixels.clone());
    let mut caller=semio_plugin::artifact_app_laws::OriginalWorkFixture::new();let mut work=ImageExportWork::default();let mut output=Vec::new();let mut pages=0;
    for _ in 0..1000 {if let Some(page)=advance_work_with_fuel(&mut work,&document,&mut caller,fixture["workerMaxWorkUnitsPerStep"].as_u64().unwrap()).unwrap(){pages+=1;output.extend_from_slice(&page);caller.retire_owned(page,loan());}if work.done{break;}}
    assert!(work.done,"multi-page export stopped at {} demand={:?}",work.stage(),work.demands());assert!(pages>=2);
    let bytes=base64_codec::base64_standard_decode(std::str::from_utf8(&output).unwrap()).unwrap();if let Some(path)=std::env::var_os("RASTER_EXPORT_MULTIPAGE_ORACLE_OUTPUT"){std::fs::write(path,&bytes).unwrap();}let decoded=semio_framework_pixels::decode_png(&bytes).unwrap();assert_eq!((decoded.width,decoded.height),(width,height));assert_eq!(decoded.pixels,pixels);
    close_work(&mut work,&mut caller);caller.retire_owned(output,loan());caller.finish();retire_raster_snapshot(document);
}

#[test]
fn export_preserves_alpha_on_an_odd_sized_image() {
    let fixture:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();let image=&fixture["oddImage"];
    let width=image["width"].as_u64().unwrap() as u32;let height=image["height"].as_u64().unwrap() as u32;
    let pixels:Vec<u8>=(0..width as usize*height as usize*4).map(|i|{let value=((i*37+i/5)%256) as u8;if i%4==3{value.max(1)}else{value}}).collect();let document=document(width,height,pixels.clone());
    let mut caller=semio_plugin::artifact_app_laws::OriginalWorkFixture::new();let mut work=ImageExportWork::default();let mut output=Vec::new();
    for _ in 0..1000 {if let Some(page)=advance_work(&mut work,&document,&mut caller).unwrap(){output.extend_from_slice(&page);caller.retire_owned(page,loan());}if work.done{break;}}
    assert!(work.done);
    let bytes=base64_codec::base64_standard_decode(std::str::from_utf8(&output).unwrap()).unwrap();if let Some(path)=std::env::var_os("RASTER_EXPORT_ODD_ORACLE_OUTPUT"){std::fs::write(path,&bytes).unwrap();}let decoded=semio_framework_pixels::decode_png(&bytes).unwrap();assert_eq!((decoded.width,decoded.height),(width,height));assert_eq!(decoded.pixels,pixels);
    close_work(&mut work,&mut caller);caller.retire_owned(output,loan());caller.finish();retire_raster_snapshot(document);
}

#[test]
fn export_jpeg_flattens_alpha_over_the_background_within_the_neutral_error_bound() {
    let fixture:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();let image=&fixture["jpegImage"];
    let width=image["width"].as_u64().unwrap() as u32;let height=image["height"].as_u64().unwrap() as u32;
    let background:[u8;3]=core::array::from_fn(|channel|image["backgroundRgb"][channel].as_u64().unwrap() as u8);
    let mut pixels=Vec::new();for y in 0..height{for x in 0..width{pixels.extend_from_slice(&[(x*255/(width-1)) as u8,(y*255/(height-1)) as u8,((x+y)*2) as u8,if x<width.div_ceil(3){255}else if x<2*width.div_ceil(3){128}else{1}]);}}
    let document=document(width,height,pixels.clone());
    let mut caller=semio_plugin::artifact_app_laws::OriginalWorkFixture::new();let mut work=ImageExportWork::of(ImageExportFormat::Jpeg{quality:image["quality"].as_u64().unwrap() as u8,background});let mut output=Vec::new();let mut stages=Vec::new();
    for _ in 0..1000 {if stages.last()!=Some(&work.stage()){stages.push(work.stage());}if let Some(page)=advance_work(&mut work,&document,&mut caller).unwrap(){output.extend_from_slice(&page);caller.retire_owned(page,loan());}if work.done{break;}}
    assert!(work.done);assert!(stages.contains(&"encode-jpeg"),"{stages:?}");
    let bytes=base64_codec::base64_standard_decode(std::str::from_utf8(&output).unwrap()).unwrap();if let Some(path)=std::env::var_os("RASTER_EXPORT_JPEG_ORACLE_OUTPUT"){std::fs::write(path,&bytes).unwrap();}
    let decoded=semio_framework_pixels::image_decoding::decode_encoded_blocking(bytes,semio_framework_pixels::image_decoding::EncodedDecodeLimits{max_source_bytes:1<<20,max_pixels:1<<16},&||false).unwrap().image;
    assert_eq!((decoded.width,decoded.height),(width,height));
    let total:u64=pixels.chunks_exact(4).zip(decoded.pixels.chunks_exact(4)).map(|(from,to)|(0..3).map(|channel|{let flat=(u32::from(from[channel])*u32::from(from[3])+u32::from(background[channel])*(255-u32::from(from[3]))+127)/255;u64::from(flat.abs_diff(u32::from(to[channel])))}).sum::<u64>()).sum();
    let mean=total as f64/f64::from(width*height*3);assert!(mean<=image["maximumMeanError"].as_f64().unwrap(),"mean error {mean}");
    close_work(&mut work,&mut caller);caller.retire_owned(output,loan());caller.finish();retire_raster_snapshot(document);
}

#[test]
fn export_jpeg_settings_follow_the_neutral_argument_cases() {
    use semio_s_artifact_raster_raster_editor::commands::export_jpeg::{ExportJpeg,DEFAULT_BACKGROUND,DEFAULT_QUALITY};
    let fixture:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    let command=|row:&serde_json::Value|ExportJpeg{quality:row["quality"].as_u64().map(|value|value as u32),background:row["background"].as_str().map(str::to_owned),..Default::default()};
    for row in fixture["jpegArguments"]["accepted"].as_array().unwrap(){assert!(command(row).settings().is_ok(),"{row}");}
    for row in fixture["jpegArguments"]["refused"].as_array().unwrap(){assert!(command(row).settings().is_err(),"{row}");}
    assert_eq!(command(&fixture["jpegArguments"]["accepted"][0]).settings(),Ok((DEFAULT_QUALITY,DEFAULT_BACKGROUND)));
}

/// ⏱️ Run with `--ignored --nocapture` in release; prints elapsed time, turns and PNG size of the 8000x6000 canvas.
#[test]
#[ignore="timed large export; run explicitly"]
fn export_large_canvas_of_twenty_layers_timed() {
    use semio_s_artifact_raster_raster_model::{RasterLayerNode,semio_image_from_rgba8,mint_raster_image_child};
    let fixture:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();let canvas=&fixture["largeCanvas"];
    let number=|key:&str|canvas[key].as_u64().unwrap() as u32;
    let(columns,rows,layer_width,layer_height)=(number("columns"),number("rows"),number("layerWidth"),number("layerHeight"));
    let(width,height)=(columns*layer_width,rows*layer_height);
    let mut document=empty_raster_snapshot();
    document.canvas=semio_s_artifact_raster_raster_model::RasterCanvas::centered(width,height);
    for index in 0..columns*rows {
        let alpha=if index==number("translucentLayer"){number("translucentAlpha") as u8}else{255};
        let mut pixels=Vec::with_capacity((layer_width*layer_height*4) as usize);
        for y in 0..layer_height{for x in 0..layer_width{pixels.extend_from_slice(&[x as u8,(y/8) as u8,(index*12) as u8,alpha]);}}
        let key=format!("tile-{index}");document.assets.insert(key.clone(),mint_raster_image_child(&key,&semio_image_from_rgba8(layer_width,layer_height,pixels))).unwrap();
        let mut layer=create_pixel_layer(&key,layer_width,layer_height);
        if let RasterLayerNode::Pixel {image_key,transform,..}=&mut layer {*image_key=Some(key);transform.x=f64::from((index%columns)*layer_width+layer_width/2)-f64::from(width)/2.0;transform.y=f64::from((index/columns)*layer_height+layer_height/2)-f64::from(height)/2.0;}
        document.layers.push(layer);
    }
    let grant=semio_s_artifact_raster_raster_editor::raster_mounted_owner_policy().maintenance;
    let stock=RetainedCloneGrant{maximum_items:usize::MAX/2,maximum_copy_bytes:usize::MAX/2,maximum_capacity_bytes:usize::MAX/2,maximum_release_bytes:usize::MAX/2,maximum_depth:4096};
    let mut caller=semio_plugin::artifact_app_laws::OriginalWorkFixture::with_source(semio_framework_job::OperationId(994),semio_framework_job::Generation(17),stock,||Some(1),u64::MAX,u64::MAX);
    let mut work=ImageExportWork::default();let mut output=Vec::new();let mut turns=0_u64;let started=std::time::Instant::now();
    while !work.done {if let Some(page)=advance_work_with_grant(&mut work,&document,&mut caller,grant,RASTER_EXPORT_WORK_UNITS).unwrap(){output.extend_from_slice(&page);caller.retire_owned(page,grant);}turns+=1;assert!(turns<20_000_000,"large export stalled at {} demand={:?}",work.stage(),work.demands());}
    let elapsed=started.elapsed();
    let bytes=base64_codec::base64_standard_decode(std::str::from_utf8(&output).unwrap()).unwrap();
    println!("raster large export {width}x{height} layers={} seconds={:.3} turns={turns} png_bytes={}",columns*rows,elapsed.as_secs_f64(),bytes.len());
    assert_eq!(&bytes[16..24],[width.to_be_bytes(),height.to_be_bytes()].concat().as_slice());
    if let Some(path)=std::env::var_os("RASTER_EXPORT_LARGE_ORACLE_OUTPUT"){std::fs::write(path,&bytes).unwrap();}
    work.cancel();
    while !work.terminal_is_empty() {caller.turn(grant,|cx|{let demand=work.close_demands(32768)?;semio_framework_job::close_original_effect_step(cx,demand,|effect|work.close_step(32768,effect))?;Ok(())}).unwrap();}
    caller.retire_owned(output,grant);caller.finish();retire_raster_snapshot(document);
}

#[test]
fn export_cancels_every_stage_and_refuses_an_empty_document() {
    let document=document(128,128,(0..128*128*4).map(|i|((i*73+i/31)%256) as u8).collect());
    for stage in ["prepare","composite","encode","output"] {
        let mut caller=semio_plugin::artifact_app_laws::OriginalWorkFixture::new();let mut work=ImageExportWork::default();for _ in 0..100000 {if work.stage()==stage{break;}if let Some(page)=advance_work(&mut work,&document,&mut caller).unwrap(){caller.retire_owned(page,loan());}}assert_eq!(work.stage(),stage);
        work.cancel();assert!(probe_work(&mut work,&document,loan()).result.is_err());close_work(&mut work,&mut caller);assert!(work.terminal_is_empty());caller.finish();
    }
    retire_raster_snapshot(document);
    let empty=empty_raster_snapshot();let mut caller=semio_plugin::artifact_app_laws::OriginalWorkFixture::new();let mut work=ImageExportWork::default();let mut refused=false;for _ in 0..100000 {if let Err(error)=advance_work(&mut work,&empty,&mut caller){refused=true;caller.retire_owned(error,loan());break;}}assert!(refused);close_work(&mut work,&mut caller);caller.finish();retire_raster_snapshot(empty);
}

#[semio_framework_async_macros::async_test]
async fn retained_image_export_completes_or_cancels_without_mutating_history() {
    use semio_plugin::{PluginApp,ArtifactMediaExportPoll};
    let mut app=context::app().await;
    context::dispatch(&mut app,semio_s_artifact_raster_raster_editor::RasterCommand::AddLayer(semio_s_artifact_raster_raster_editor::commands::add_layer::AddLayer {kind:"pixel".into()})).await;
    let before=app.snapshot().unwrap();
    let handle=semio_plugin::artifact_app_laws::submit_fixture_media_export(&mut app.0, "image:out", app.1.cx()).await.expect("registered retained export");let mut running=0;let mut progress=0;let mut result=None;
    for _ in 0..100000 {semio_framework_async::yield_once().await;match semio_plugin::artifact_app_laws::poll_fixture_media_export(&mut app.0, &handle, app.1.cx()).await.unwrap(){ArtifactMediaExportPoll::Running {applied_progress,..}=>{assert!(applied_progress>=progress);progress=applied_progress;running+=1;},ArtifactMediaExportPoll::Complete(media)=>{result=Some(media);break;},other=>panic!("export did not complete: {other:?}")}}
    assert!(running>1);assert!(progress>0);let media=result.expect("complete export");assert_eq!(media.schema,"2d.image");
    let status=semio_plugin::artifact_app_laws::retain_fixture_media_export_result(&mut app.0,&handle,media,app.1.cx()).await.expect("retain exact media output");let mut output=Vec::new();let mut terminal=false;
    for _ in 0..=(ArtifactOutputChunks::MAXIMUM_TOTAL_BYTES/ArtifactOutputChunks::CHUNK_BYTES){if let Some(chunk)=semio_plugin::artifact_app_laws::take_fixture_media_export_chunk(&mut app.0,&handle,&mut terminal,app.1.cx()).await.expect("take exact media output page"){assert!(!chunk.is_empty()&&chunk.len()<=ArtifactOutputChunks::CHUNK_BYTES);output.extend(chunk);}if terminal{break;}}
    assert!(terminal);assert_eq!(output.len() as u64,status.total_bytes);
    let bytes=base64_codec::base64_standard_decode(std::str::from_utf8(&output).unwrap()).unwrap();let image=semio_framework_pixels::decode_png(&bytes).unwrap();assert_eq!((image.width,image.height),(512,512));assert!(image.pixels.iter().all(|value|*value==0));
    semio_plugin::artifact_app_laws::settle_registered_typed_operation_within(&mut app.0,semio_plugin::artifact_app_laws::meta("local").instance_id,semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT,&mut semio_plugin::artifact_app_laws::fixture_identity(),app.1.cx(),100000).await.expect("completed media owner retires");
    let handle=semio_plugin::artifact_app_laws::submit_fixture_media_export(&mut app.0, "image:out", app.1.cx()).await.unwrap();app.cancel_media_export(&handle).await.unwrap();
    assert!(semio_plugin::artifact_app_laws::poll_fixture_media_export(&mut app.0, &handle, app.1.cx()).await.is_err(),"cancelled media handles transfer to the close lane immediately");
    semio_plugin::artifact_app_laws::settle_registered_typed_operation_within(&mut app.0,semio_plugin::artifact_app_laws::meta("local").instance_id,semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT,&mut semio_plugin::artifact_app_laws::fixture_identity(),app.1.cx(),100000).await.expect("cancelled media owner retires");
    let after=app.snapshot().unwrap();assert_eq!(before,after);retire_raster_snapshot(before);retire_raster_snapshot(after);
    context::history(&mut app,"undo").await;let undone=app.snapshot().unwrap();assert!(undone.layers.is_empty());retire_raster_snapshot(undone);
    for _ in 0..100000 {if app.close_terminal_is_empty(){break;}app.0.close_step(app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).unwrap();semio_framework_async::yield_once().await;}
    assert!(app.close_terminal_is_empty(),"completed and cancelled export owners must retire");
}

#[test]
fn export_progress_uses_neutral_localized_stage_labels() {
    let fixture:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    for stage in fixture["stages"].as_array().unwrap() {let bytes=progress_payload(stage.as_str().unwrap(),7);let payload:serde_json::Value=serde_json::from_slice(&bytes).unwrap();assert_eq!(payload["stage"],*stage);assert_eq!(payload["completedUnits"],7);for locale in ["en","de"]{assert_eq!(payload[locale],fixture["labels"][stage.as_str().unwrap()][locale]);}}
}

#[semio_framework_async_macros::async_test]
async fn retained_export_refuses_a_superseded_document_and_retires_its_output() {
    use semio_plugin::{PluginApp,ArtifactMediaExportPoll};
    use semio_s_artifact_raster_raster_editor::RasterCommand;
    use semio_s_artifact_raster_raster_editor::commands::{add_layer, patch_layer};
    let mut app=context::app().await;context::dispatch(&mut app,RasterCommand::AddLayer(add_layer::AddLayer {kind:"pixel".into()})).await;
    let document=app.snapshot().unwrap();let id=semio_s_artifact_raster_raster_model::layer_node_id(&document.layers[0]).to_owned();retire_raster_snapshot(document);
    let handle=semio_plugin::artifact_app_laws::submit_fixture_media_export(&mut app.0, "image:out", app.1.cx()).await.unwrap();
    let command=RasterCommand::PatchLayer(patch_layer::PatchLayer {layer_id:id,field:"name".into(),value:"Changed during export".into()});let mut meta=semio_plugin::artifact_app_laws::meta("local");meta.view_state=Some(context::raster_view_state().into());
    semio_plugin::artifact_app_laws::dispatch_original_fixture_command(&mut app.0,&command,&meta,semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT,&mut semio_plugin::artifact_app_laws::fixture_identity(),app.1.cx()).await.unwrap();
    for _ in 0..100000 {if !app.has_pending_typed_operations(){break;}let _=semio_plugin::artifact_app_laws::advance_registered_typed_operation_within(&mut app.0,meta.instance_id,semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT,&mut semio_plugin::artifact_app_laws::fixture_identity(),app.1.cx(),1).await.expect("settle edit while media remains live");}
    assert!(!app.has_pending_typed_operations(),"edit must settle while media remains live");
    let mut refused=false;for _ in 0..100000 {semio_framework_async::yield_once().await;match semio_plugin::artifact_app_laws::poll_fixture_media_export(&mut app.0, &handle, app.1.cx()).await.unwrap(){ArtifactMediaExportPoll::Running {..}=>{},ArtifactMediaExportPoll::Failed(detail)=>{assert!(detail.contains("stale revision or generation"),"{detail}");refused=true;break;},other=>panic!("superseded export escaped: {other:?}")}}
    assert!(refused);semio_plugin::artifact_app_laws::settle_registered_typed_operation_within(&mut app.0,meta.instance_id,semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT,&mut semio_plugin::artifact_app_laws::fixture_identity(),app.1.cx(),100000).await.expect("superseded media owner retires");let document=app.snapshot().unwrap();assert_eq!(semio_s_artifact_raster_raster_model::layer_name(&document.layers[0]),"Changed during export");retire_raster_snapshot(document);
}

#[semio_framework_async_macros::async_test]
async fn png_command_download_survives_operation_retirement_and_preserves_history() {
    use semio_plugin::{PluginApp,artifact_app_laws};
    use semio_s_artifact_raster_raster_editor::RasterCommand;
    use semio_s_artifact_raster_raster_editor::commands::{add_layer, export_png};
    let fixture:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();let expected=&fixture["download"];
    let command=<RasterPlayApp as semio_plugin::ArtifactEditor>::command_from_action(expected["action"].as_str().unwrap(), &mut None, &mut None).unwrap();assert!(matches!(command,RasterCommand::ExportPng(_)));
    semio_os_store_test_support::assert_op_text_binary_equivalence(&command);
    let mut app=context::app().await;context::dispatch(&mut app,RasterCommand::AddLayer(add_layer::AddLayer {kind:"pixel".into()})).await;
    let before=app.snapshot().unwrap();let mut meta=artifact_app_laws::meta("local");meta.view_state=Some(context::raster_view_state().into());let instance=meta.instance_id;
    let admission=semio_plugin::artifact_app_laws::dispatch_original_fixture_command(&mut app.0, &RasterCommand::ExportPng(export_png::ExportPng::default()), &meta, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.unwrap();assert!(admission.mutations.is_empty());
    let (receipt,_) = artifact_app_laws::settle_registered_typed_operation_within(&mut app.0, instance, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut artifact_app_laws::fixture_identity(), app.1.cx(), 100000).await.expect("PNG operation settles with original host turn and receipt authority");
    assert_eq!(receipt.downloads.len(),1,"PNG command publishes one download");
    let download=&receipt.downloads[0];assert_eq!(Some(download.filename.as_str()),expected["filename"].as_str());assert_eq!(Some(download.mime_type.as_str()),expected["mime"].as_str());assert_eq!(download.encoding.as_deref(),expected["encoding"].as_str());
    assert!(!download.data.is_empty());
    let png=base64_codec::base64_standard_decode(std::str::from_utf8(&download.data).unwrap()).unwrap();let image=semio_framework_pixels::decode_png(&png).unwrap();assert_eq!((image.width,image.height),(512,512));assert!(image.pixels.iter().all(|value|*value==0));
    let after=app.snapshot().unwrap();assert_eq!(before,after);retire_raster_snapshot(before);retire_raster_snapshot(after);
    context::history(&mut app,"undo").await;let undone=app.snapshot().unwrap();assert!(undone.layers.is_empty());retire_raster_snapshot(undone);
}

#[semio_framework_async_macros::async_test]
async fn jpeg_command_download_publishes_one_jpeg_and_preserves_the_document() {
    use semio_plugin::{PluginApp,artifact_app_laws};
    use semio_s_artifact_raster_raster_editor::RasterCommand;
    use semio_s_artifact_raster_raster_editor::commands::add_layer;
    let fixture:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();let expected=&fixture["jpegDownload"];
    let command=<RasterPlayApp as semio_plugin::ArtifactEditor>::command_from_action(expected["action"].as_str().unwrap(), &mut None, &mut None).unwrap();assert!(matches!(command,RasterCommand::ExportJpeg(_)));
    semio_os_store_test_support::assert_op_text_binary_equivalence(&command);
    let mut app=context::app().await;context::dispatch(&mut app,RasterCommand::AddLayer(add_layer::AddLayer {kind:"pixel".into()})).await;
    let before=app.snapshot().unwrap();let mut meta=artifact_app_laws::meta("local");meta.view_state=Some(context::raster_view_state().into());let instance=meta.instance_id;
    artifact_app_laws::dispatch_original_fixture_command(&mut app.0, &command, &meta, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut artifact_app_laws::fixture_identity(), app.1.cx()).await.unwrap();
    let (receipt,_) = artifact_app_laws::settle_registered_typed_operation_within(&mut app.0, instance, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut artifact_app_laws::fixture_identity(), app.1.cx(), 100000).await.expect("JPEG operation settles");
    assert_eq!(receipt.downloads.len(),1);
    let download=&receipt.downloads[0];assert_eq!(Some(download.filename.as_str()),expected["filename"].as_str());assert_eq!(Some(download.mime_type.as_str()),expected["mime"].as_str());assert_eq!(download.encoding.as_deref(),expected["encoding"].as_str());
    let bytes=base64_codec::base64_standard_decode(std::str::from_utf8(&download.data).unwrap()).unwrap();
    let image=semio_framework_pixels::image_decoding::decode_encoded_blocking(bytes,semio_framework_pixels::image_decoding::EncodedDecodeLimits{max_source_bytes:1<<22,max_pixels:1<<20},&||false).unwrap().image;
    assert_eq!((u64::from(image.width),u64::from(image.height)),(expected["width"].as_u64().unwrap(),expected["height"].as_u64().unwrap()));assert!(image.pixels.iter().all(|value|*value==255));
    let after=app.snapshot().unwrap();assert_eq!(before,after);retire_raster_snapshot(before);retire_raster_snapshot(after);
}

#[semio_framework_async_macros::async_test]
async fn cancelled_png_command_never_publishes_a_download_or_changes_history() {
    use semio_plugin::{PluginApp,artifact_app_laws,app::{TypedOperationResultLane,ArtifactDocumentAuthority}};
    use semio_s_artifact_raster_raster_editor::RasterCommand;
    use semio_s_artifact_raster_raster_editor::commands::{add_layer, export_png};
    for cancel_after in [0,8] {
        let mut app=context::app().await;context::dispatch(&mut app,RasterCommand::AddLayer(add_layer::AddLayer {kind:"pixel".into()})).await;
        let before=app.snapshot().unwrap();let mut meta=artifact_app_laws::meta("local");meta.view_state=Some(context::raster_view_state().into());
        semio_plugin::artifact_app_laws::dispatch_original_fixture_command(&mut app.0, &RasterCommand::ExportPng(export_png::ExportPng::default()), &meta, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.unwrap();
        for _ in 0..100000 {
            if app.tool_cancellation_handle().active_operation_count()>0 {break;}
            let (receipt,_,complete)=artifact_app_laws::advance_registered_typed_operation_within(&mut app.0,meta.instance_id,semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT,&mut artifact_app_laws::fixture_identity(),app.1.cx(),1).await.unwrap();
            assert!(!complete,"export completed before its cancellation lease was admitted");assert!(!receipt.lanes.contains(&TypedOperationResultLane::Download));assert!(receipt.downloads.is_empty());
        }
        assert_eq!(app.tool_cancellation_handle().active_operation_count(),1,"export cancellation lease must be admitted");
        if cancel_after>0 {let (receipt,turns,complete)=artifact_app_laws::advance_registered_typed_operation_within(&mut app.0,meta.instance_id,semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT,&mut artifact_app_laws::fixture_identity(),app.1.cx(),cancel_after).await.unwrap();assert_eq!(turns,cancel_after);assert!(!complete);assert!(!receipt.lanes.contains(&TypedOperationResultLane::Download));assert!(receipt.downloads.is_empty());}
        assert!(app.tool_cancellation_handle().cancel_document(ArtifactDocumentAuthority(meta.instance_id)).unwrap());
        let mut cancelled=false;let mut settled=false;
        for _ in 0..100000 {
            match artifact_app_laws::advance_registered_typed_operation_within(&mut app.0,meta.instance_id,semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT,&mut artifact_app_laws::fixture_identity(),app.1.cx(),1).await {
                Ok((receipt,_,complete))=>{assert!(!receipt.lanes.contains(&TypedOperationResultLane::Download));assert!(receipt.downloads.is_empty());cancelled|=receipt.lanes.contains(&TypedOperationResultLane::Terminal);if complete{settled=true;break;}},
                Err(failure)=>{assert!(!cancelled,"cancellation must publish only one terminal result");assert!(failure.receipt_refusal.is_none()&&failure.context_refusal.is_none()&&failure.work_refusal.is_none(),"cancellation carried a separate refusal: {failure:?}");match &failure.primary{semio_plugin::PluginLifecyclePrimary::Fault(fault)=>assert_eq!(fault.code.0,"interactive-job.cancelled"),_=>panic!("unexpected cancellation failure: {failure:?}")};cancelled=true;}
            }
        }
        assert!(settled,"cancelled export must retire");assert!(cancelled,"cancelled export must publish a terminal outcome");
        let after=app.snapshot().unwrap();assert_eq!(before,after);retire_raster_snapshot(before);retire_raster_snapshot(after);
        context::history(&mut app,"undo").await;let undone=app.snapshot().unwrap();assert!(undone.layers.is_empty());retire_raster_snapshot(undone);
    }
}

#[semio_framework_async_macros::async_test]
async fn png_progress_control_cancels_its_exact_visible_operation() {
    use semio_plugin::PluginApp;
    use semio_plugin::artifact_app_laws;
    use semio_plugin::app::TypedOperationResultLane;
    use semio_ui_locale::Locale;
    use semio_s_artifact_raster_raster_editor::RasterCommand;
    use semio_s_artifact_raster_raster_editor::commands::{add_layer, export_png};
    use semio_s_artifact_raster_raster_editor::panels::document::RASTER_PLAY_BODY_LAYERS;
    fn find_identity(value:&serde_json::Value)->Option<serde_json::Value> {match value{serde_json::Value::Object(map)=>{if map.get("operationId").is_some_and(serde_json::Value::is_string)&&map.get("generation").is_some_and(serde_json::Value::is_string){return Some(value.clone());}map.values().find_map(find_identity)},serde_json::Value::Array(items)=>items.iter().find_map(find_identity),_=>None}}
    let mut app=context::app().await;context::dispatch(&mut app,RasterCommand::AddLayer(add_layer::AddLayer {kind:"pixel".into()})).await;
    let mut meta=artifact_app_laws::meta("local");meta.view_state=Some(context::raster_view_state().into());semio_plugin::artifact_app_laws::dispatch_original_fixture_command(&mut app.0, &RasterCommand::ExportPng(export_png::ExportPng::default()), &meta, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.unwrap();
    let mut identity=None;
    for _ in 0..100000 {let (receipt,_,complete)=artifact_app_laws::advance_registered_typed_operation_within(&mut app.0,meta.instance_id,semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT,&mut artifact_app_laws::fixture_identity(),app.1.cx(),1).await.unwrap();if receipt.ui_scope.is_some(){let view=context::raster_view_state();let json=context::render_with_view(&mut app,RASTER_PLAY_BODY_LAYERS,&view).await;if json.contains("cancelTypedOperation"){assert!(json.contains("Cancel"));identity=find_identity(&serde_json::from_str(&json).unwrap());let mut german=view;german.locale=Locale::De;let json=context::render_with_view(&mut app,RASTER_PLAY_BODY_LAYERS,&german).await;assert!(json.contains("Abbrechen"));assert!(json.contains("Abgeschlossene Schritte"));break;}}if complete{break;}}
    let identity=identity.expect("visible progress carries exact cancellation arguments");let mut wrong=identity.clone();wrong["generation"]=serde_json::Value::String("ffffffffffffffff".into());let wrong: semio_framework_value::DslValue=semio_framework_pack_json::from_json_str(&wrong.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();assert!(semio_plugin::artifact_app_laws::dispatch_fixture_action(&mut app.0, "cancelTypedOperation", Some(wrong), &meta, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await.is_err());
    let args: semio_framework_value::DslValue=semio_framework_pack_json::from_json_str(&identity.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let mut foreign=meta.clone();foreign.actor="foreign".into();assert!(semio_plugin::artifact_app_laws::dispatch_fixture_action(&mut app.0, "cancelTypedOperation", Some(args.clone()), &foreign, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await.is_err());
    foreign=meta.clone();foreign.instance_id+=1;assert!(semio_plugin::artifact_app_laws::dispatch_fixture_action(&mut app.0, "cancelTypedOperation", Some(args.clone()), &foreign, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await.is_err());
    semio_plugin::artifact_app_laws::dispatch_fixture_action(&mut app.0, "cancelTypedOperation", Some(args.clone()), &meta, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await.unwrap();semio_plugin::artifact_app_laws::dispatch_fixture_action(&mut app.0, "cancelTypedOperation", Some(args.clone()), &meta, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await.unwrap();
    let cancelling=context::render_with_view(&mut app,RASTER_PLAY_BODY_LAYERS,&context::raster_view_state()).await;assert!(cancelling.contains("Cancelling"));
    let mut terminal=false;let mut retired_refresh=false;let mut turns=0;
    while app.has_pending_typed_operations(){
        turns+=1;assert!(turns<100000);
        let (receipt,_,_)=artifact_app_laws::advance_registered_typed_operation_within(&mut app.0,meta.instance_id,semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT,&mut artifact_app_laws::fixture_identity(),app.1.cx(),1).await.unwrap();
        assert!(!receipt.lanes.contains(&TypedOperationResultLane::Download));assert!(receipt.downloads.is_empty());
        assert!(!receipt.lanes.contains(&TypedOperationResultLane::Fault),"an explicit Cancel is a normal terminal outcome");
        terminal|=receipt.lanes.contains(&TypedOperationResultLane::Terminal);
        if receipt.ui_scope.is_some()&&app.live_typed_operation_slots()==0{retired_refresh=true;}
    }
    assert!(terminal);assert!(retired_refresh,"retiring the final operation must still publish a UI refresh");
    let json=context::render_with_view(&mut app,RASTER_PLAY_BODY_LAYERS,&context::raster_view_state()).await;assert!(!json.contains("cancelTypedOperation"));context::history(&mut app,"undo").await;let document=app.snapshot().unwrap();assert!(document.layers.is_empty());retire_raster_snapshot(document);
}
#[test]
fn export_snapshot_installed_supplier_returns_each_actual_shared_owner(){
    use semio_framework_value::{ArtifactOwnedValueRetirementFactory, ErasedSnapshotRetirement, OwnedValueRetirementFactory, close_owner, factory::ArcRootRetirement};
    use std::sync::Arc;
    let snapshot = Arc::new(semio_s_artifact_raster_raster_io::testing::raster_image_test_snapshot());
    let factory: Arc<dyn ArtifactOwnedValueRetirementFactory<RasterSnapshot>> = Arc::new(OwnedValueRetirementFactory::default());
    let mut owners = [ArcRootRetirement::new(snapshot.clone(), factory.clone()), ArcRootRetirement::new(snapshot, factory)];
    let mut caller = semio_plugin::artifact_app_laws::OriginalWorkFixture::new();
    for owner in &mut owners {
        for _ in 0..100_000 {
            if owner.terminal_is_empty() { break; }
            let demand = owner.next_demand(4096).unwrap();
            let grant = RetainedCloneGrant {
                maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes,
                maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth,
            };
            caller.turn(RetainedCloneGrant { maximum_items: 0, ..grant }, |cx| {
                let step = semio_framework_job::close_original_effect_step(cx, demand, |effect| close_owner(owner, 4096, effect))?;
                assert_eq!(step.progress(), Default::default());
                Ok(())
            }).unwrap();
            caller.turn(grant, |cx| {
                let step = semio_framework_job::close_original_effect_step(cx, demand, |effect| close_owner(owner, 4096, effect))?;
                assert!(step.progress().fits(grant));
                Ok(())
            }).unwrap();
        }
        assert!(owner.terminal_is_empty());
    }
    caller.finish();
}

#[test]
fn original_download_completion_preserves_source_until_admitted_and_keeps_it_after_receipt_refusal(){
    use semio_plugin::{ArtifactToolCompletion,EditorApp,ArtifactDownloadOutput,EphemeralEmit};
    let law:serde_json::Value=serde_json::from_str(include_str!("../🧵️work/🧪️tests/🔣️.json")).unwrap();
    let completion=ArtifactToolCompletion::<EditorApp<RasterPlayApp>>::new();
    let mut caller=semio_plugin::artifact_app_laws::OriginalWorkFixture::new();let mut chunks=None;
    caller.turn(loan(),|cx|ArtifactOutputChunks::original_birth_admit(law["outputPageBytes"].as_u64().unwrap()as usize,&mut chunks,cx)).unwrap();let chunks=chunks.unwrap();
    caller.turn(loan(),|cx|chunks.seal_original(cx)).unwrap();
    let mut source=Some(ArtifactDownloadOutput{filename:law["filename"].as_str().unwrap().into(),mime_type:law["mimeType"].as_str().unwrap().into(),encoding:Some(law["encoding"].as_str().unwrap().into()),chunks,media_export_handle:None,media_export_metadata:None,notices:Vec::new()});
    let pointer=source.as_ref().unwrap().filename.as_ptr();let identity=source.as_ref().unwrap().chunks.original_identity();let mut published=false;
    let copied=size_of::<ArtifactDownloadOutput>()+size_of::<EphemeralEmit<EditorApp<RasterPlayApp>>>()+size_of::<bool>();
    for axis in law["deniedAxes"].as_array().unwrap(){let mut grant=loan();match axis.as_str().unwrap(){"items"=>grant.maximum_items=0,"copy"=>grant.maximum_copy_bytes=copied-1,"depth"=>grant.maximum_depth=0,_=>unreachable!()}caller.turn(grant,|cx|{assert!(!completion.complete_download_original(&mut source,&mut published,cx)?);Ok(())}).unwrap();assert_eq!(source.as_ref().unwrap().filename.as_ptr(),pointer);assert!(!published);}
    let error=caller.turn(RetainedCloneGrant{maximum_copy_bytes:copied,..loan()},|cx|{assert!(completion.complete_download_original(&mut source,&mut published,cx)?);cx.consume_retained(semio_framework_value::RetainedCloneProgress{copied_items:1,copied_bytes:1,..Default::default()})?;Ok(())}).unwrap_err();assert!(source.is_none()&&published);
    let(output,ephemeral)=completion.test_take_download().unwrap().unwrap();let output=output.unwrap();assert_eq!(output.filename.as_ptr(),pointer);assert_eq!(output.chunks.original_identity(),identity);caller.retire_owned(error,loan());caller.retire_owned(ephemeral,loan());caller.retire_owned(output,loan());caller.retire_owned(completion,loan());caller.finish();
}

#[test]
fn export_formats_stream_their_container_and_cancel_while_encoding() {
    let fixture:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();let image=&fixture["oddImage"];
    let width=image["width"].as_u64().unwrap() as u32;let height=image["height"].as_u64().unwrap() as u32;
    let pixels:Vec<u8>=(0..width as usize*height as usize*4).map(|i|((i*37+i/5)%256) as u8).collect();let document=document(width,height,pixels);
    for (row,format) in fixture["formats"].as_array().unwrap().iter().zip([ImageExportFormat::Bmp,ImageExportFormat::Tiff,ImageExportFormat::Gif,ImageExportFormat::Webp]) {
        let mut caller=semio_plugin::artifact_app_laws::OriginalWorkFixture::new();let mut work=ImageExportWork::of(format);let mut output=Vec::new();let mut stages=std::collections::BTreeSet::new();
        for _ in 0..1000 {stages.insert(work.stage());if let Some(page)=advance_work(&mut work,&document,&mut caller).unwrap(){output.extend_from_slice(&page);caller.retire_owned(page,loan());}if work.done{break;}}
        assert!(work.done);let stage=row["stage"].as_str().unwrap();assert!(stages.contains(stage),"{stages:?}");
        let bytes=base64_codec::base64_standard_decode(std::str::from_utf8(&output).unwrap()).unwrap();
        assert_eq!(format.filename(),row["filename"].as_str().unwrap());assert_eq!(format.mime_type(),row["mime"].as_str().unwrap());
        assert!(bytes.starts_with(row["signature"].as_str().unwrap().as_bytes()));
        if let Some(expected)=format.file_bytes(width,height){assert_eq!(bytes.len() as u64,expected);}
        if let Some(directory)=std::env::var_os("RASTER_EXPORT_FORMATS_ORACLE_OUTPUT"){std::fs::write(std::path::Path::new(&directory).join(format.filename()),&bytes).unwrap();}
        close_work(&mut work,&mut caller);caller.retire_owned(output,loan());caller.finish();
        let mut caller=semio_plugin::artifact_app_laws::OriginalWorkFixture::new();let mut work=ImageExportWork::of(format);
        for _ in 0..100000 {if work.stage()==stage{break;}if let Some(page)=advance_work(&mut work,&document,&mut caller).unwrap(){caller.retire_owned(page,loan());}}
        assert_eq!(work.stage(),stage);work.cancel();assert!(probe_work(&mut work,&document,loan()).result.is_err());close_work(&mut work,&mut caller);caller.finish();
    }
    retire_raster_snapshot(document);
}

#[test]
fn export_refuses_a_fixed_size_format_above_the_download_before_encoding() {
    let fixture:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();let canvas=&fixture["oversizeCanvas"];
    let reach=|key:&str|canvas[key].as_f64().unwrap()/2.0;
    let mut document=document(4,4,vec![255;64]);
    let mut second=document.layers[0].clone();
    if let semio_s_artifact_raster_raster_model::RasterLayerNode::Pixel {id,transform,..}=&mut second {*id="far".into();transform.x=reach("width");transform.y=reach("height");}
    if let semio_s_artifact_raster_raster_model::RasterLayerNode::Pixel {transform,..}=&mut document.layers[0] {transform.x=-reach("width");transform.y=-reach("height");}
    document.layers.push(second);
    document.canvas=semio_s_artifact_raster_raster_model::RasterCanvas::centered(canvas["width"].as_u64().unwrap() as u32+4,canvas["height"].as_u64().unwrap() as u32+4);
    let grant=semio_s_artifact_raster_raster_editor::raster_mounted_owner_policy().maintenance;
    let stock=RetainedCloneGrant{maximum_items:usize::MAX/2,maximum_copy_bytes:usize::MAX/2,maximum_capacity_bytes:usize::MAX/2,maximum_release_bytes:usize::MAX/2,maximum_depth:4096};
    for format in [ImageExportFormat::Bmp,ImageExportFormat::Tiff,ImageExportFormat::Webp] {
        let mut caller=semio_plugin::artifact_app_laws::OriginalWorkFixture::with_source(semio_framework_job::OperationId(995),semio_framework_job::Generation(17),stock,||Some(1),u64::MAX,u64::MAX);let mut work=ImageExportWork::of(format);let mut refusal=None;
        for _ in 0..100000 {match advance_work_with_grant(&mut work,&document,&mut caller,grant,RASTER_EXPORT_WORK_UNITS){Ok(Some(_))=>panic!("an oversize export published a page"),Ok(None)=>{},Err(error)=>{refusal=Some(format!("{error:?}"));caller.retire_owned(error,grant);break;}}}
        assert!(refusal.as_deref().is_some_and(|text|text.contains("raster.export.too-large")),"{refusal:?}");
        work.cancel();
        while !work.terminal_is_empty() {caller.turn(grant,|cx|{let demand=work.close_demands(32768)?;semio_framework_job::close_original_effect_step(cx,demand,|effect|work.close_step(32768,effect))?;Ok(())}).unwrap();}
        caller.finish();
    }
    retire_raster_snapshot(document);
}

#[semio_framework_async_macros::async_test]
async fn format_commands_download_one_file_each_and_preserve_the_document() {
    use semio_plugin::{PluginApp,artifact_app_laws};
    use semio_s_artifact_raster_raster_editor::commands::add_layer;
    let fixture:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    for expected in fixture["formats"].as_array().unwrap() {
        let command=<RasterPlayApp as semio_plugin::ArtifactEditor>::command_from_action(expected["action"].as_str().unwrap(), &mut None, &mut None).unwrap();
        semio_os_store_test_support::assert_op_text_binary_equivalence(&command);
        let mut app=context::app().await;context::dispatch(&mut app,semio_s_artifact_raster_raster_editor::RasterCommand::AddLayer(add_layer::AddLayer {kind:"pixel".into()})).await;
        let before=app.snapshot().unwrap();let mut meta=artifact_app_laws::meta("local");meta.view_state=Some(context::raster_view_state().into());let instance=meta.instance_id;
        artifact_app_laws::dispatch_original_fixture_command(&mut app.0, &command, &meta, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut artifact_app_laws::fixture_identity(), app.1.cx()).await.unwrap();
        let (receipt,_) = artifact_app_laws::settle_registered_typed_operation_within(&mut app.0, instance, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut artifact_app_laws::fixture_identity(), app.1.cx(), 100000).await.expect("format export settles");
        assert_eq!(receipt.downloads.len(),1);
        let download=&receipt.downloads[0];assert_eq!(Some(download.filename.as_str()),expected["filename"].as_str());assert_eq!(Some(download.mime_type.as_str()),expected["mime"].as_str());assert_eq!(download.encoding.as_deref(),Some("base64"));
        let bytes=base64_codec::base64_standard_decode(std::str::from_utf8(&download.data).unwrap()).unwrap();assert!(bytes.starts_with(expected["signature"].as_str().unwrap().as_bytes()));
        let after=app.snapshot().unwrap();assert_eq!(before,after);retire_raster_snapshot(before);retire_raster_snapshot(after);
    }
}

#[test]
fn document_exports_stream_the_stdio_leaf_bytes() {
    let fixture:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    let pixels:Vec<u8>=serde_json::from_value(fixture["image"]["pixels"].clone()).unwrap();
    for (row,kind) in fixture["documentFormats"].as_array().unwrap().iter().zip([DocumentExport::Svg,DocumentExport::Pdf,DocumentExport::Json]) {
        let document=document(2,2,pixels.clone());
        let mut caller=semio_plugin::artifact_app_laws::OriginalWorkFixture::new();let mut work=ImageExportWork::document(kind);let mut output=Vec::new();
        assert_eq!((work.filename(),work.mime_type()),(row["filename"].as_str().unwrap(),row["mime"].as_str().unwrap()));
        for _ in 0..1000 {if let Some(page)=advance_work(&mut work,&document,&mut caller).unwrap(){output.extend_from_slice(&page);caller.retire_owned(page,loan());}if work.done{break;}}
        assert!(work.done,"{row} stopped at {}",work.stage());
        let bytes=base64_codec::base64_standard_decode(std::str::from_utf8(&output).unwrap()).unwrap();
        assert!(bytes.starts_with(row["prefix"].as_str().unwrap().as_bytes()),"{row}");
        close_work(&mut work,&mut caller);caller.retire_owned(output,loan());caller.finish();retire_raster_snapshot(document);
    }
}

#[test]
fn natural_psd_save_composites_a_blank_canvas() {
    let mut document = empty_raster_snapshot();
    document.canvas = semio_s_artifact_raster_raster_model::RasterCanvas::centered(2, 1);
    let mut caller = semio_plugin::artifact_app_laws::OriginalWorkFixture::new();
    let mut work = ImageExportWork::natural_photoshop();
    let mut bytes = Vec::new();
    for _ in 0..100_000 {
        if let Some(page) = advance_work(&mut work, &document, &mut caller).unwrap() {
            bytes.extend_from_slice(&page);
            caller.retire_owned(page, loan());
        }
        if work.done { break; }
    }
    assert!(work.done, "blank natural PSD Save must complete");
    assert_eq!(&bytes[..4], b"8BPS");
    assert_eq!(u16::from_be_bytes(bytes[12..14].try_into().unwrap()), 4);
    assert_eq!(u32::from_be_bytes(bytes[14..18].try_into().unwrap()), 1);
    assert_eq!(u32::from_be_bytes(bytes[18..22].try_into().unwrap()), 2);
    let layer_bytes = u32::from_be_bytes(bytes[34..38].try_into().unwrap()) as usize;
    assert_eq!(u32::from_be_bytes(bytes[38..42].try_into().unwrap()), 0);
    assert_eq!(&bytes[38 + layer_bytes..], &[0; 10]);
    close_work(&mut work, &mut caller);
    caller.retire_owned(bytes, loan());
    caller.finish();
    retire_raster_snapshot(document);
}
