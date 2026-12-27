//! 🧪️ Retained image decoding defers publication and closes every child at its real grant.
use semio_framework_test_fixtures::fixture_text;
use semio_framework_job::{Generation, InteractiveJobCloseStep, OperationId, OriginalJobFixtureCaller};
use semio_plugin::NoConfig;

#[allow(unused_imports)] use semio_s_artifact_draw_drawing_editor::{DRAWING_BOUNDED_PAYLOAD_SCHEMA, DRAWING_IMAGE_PUBLICATION_CONTRACTS, DRAWING_IMAGE_RAW_BYTES, DRAWING_IMAGE_TOOL_IDS, DrawingCommand, DrawingPlayApp};
#[allow(unused_imports)] use semio_s_artifact_draw_drawing_editor_commands::import_image;
#[allow(unused_imports)] use semio_plugin::retained_command::{ArtifactCommandWork,ArtifactCommandInputs,ArtifactCommandWorkStep};
#[allow(unused_imports)] use semio_framework_value::{retirement::controlled::ControlledRetirement,retained_clone::{RetainedCloneGrant,RetainedCloneStep},ValueError};
#[allow(unused_imports)] use semio_s_artifact_draw_drawing_editor::image_job::*;
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
const TURN: RetainedCloneGrant = RetainedCloneGrant {
    maximum_items: 1, maximum_copy_bytes: 1 << 18, maximum_capacity_bytes: 1 << 29,
    maximum_release_bytes: 1 << 29, maximum_depth: 128,
};

fn job_caller(operation: &semio_plugin::AppOperationContext) -> OriginalJobFixtureCaller {
    let stock = RetainedCloneGrant { maximum_items: 1 << 20, maximum_copy_bytes: 1 << 29, ..TURN };
    OriginalJobFixtureCaller::admit(
        OperationId(operation.operation_id), Generation(operation.generation),
        stock, || Some(0), u64::MAX, 1 << 24,
    )
}

fn close(work: &mut Work, mut caller: OriginalJobFixtureCaller) {
    work.begin_close();
    let zero=caller.turn(RetainedCloneGrant::default(), |cx| cx.with_original_retirement(|cx| work.close_step(cx))).expect("original fixture close turn");
    assert!(matches!(zero,InteractiveJobCloseStep::Pending {progress}|InteractiveJobCloseStep::Complete {progress} if progress==Default::default()));
    for _ in 0..20000 {
        let copy=work.next_close_copy_byte_demand().unwrap();
        let grant=RetainedCloneGrant {maximum_items:1,maximum_copy_bytes:copy,maximum_capacity_bytes:work.next_close_capacity_byte_demand(if copy>0{copy}else{work.next_close_release_byte_demand().unwrap()}).unwrap(),maximum_release_bytes:work.next_close_release_byte_demand().unwrap(),maximum_depth:work.next_close_depth_demand().unwrap()};
        match caller.turn(grant, |cx| cx.with_original_retirement(|cx| work.close_step(cx))).expect("original fixture close turn") {InteractiveJobCloseStep::Pending {progress}=>assert!(progress.fits(grant)),InteractiveJobCloseStep::Complete {progress}=>{assert!(progress.fits(grant));assert!(work.terminal_is_empty());caller.retire_exact();return;},other=>panic!("Unexpected image close: {other:?}")}
    }
    panic!("Image close did not finish");
}
/// 🏃️ Drives one import on turns as the mounted worker lends them, with the registered work quantum as the only fuel; answers the stored asset and the turns it took.
fn admitted(payload: String) -> (semio_s_artifact_draw_drawing_model::DrawingImageAsset, usize) {
 use semio_framework::ToolJobFactory as _;
 let snapshot=DrawingSnapshot::default();let command=DrawingCommand::ImportImage(import_image::ImportImage {payload,name:Some("Artwork.png".into()),parent_id:None,insert_index:None,x:None,y:None,replace_id:None});
 let config=NoConfig {};let history=semio_plugin::HistoryView::empty();let interaction=protocol::InteractionState::default();let hover=semio_plugin::app::InteractionHoverState::new();
 let operation=semio_plugin::AppOperationContext {app_instance_id:1,parent_document_id:"images".into(),operation_id:1,generation:1,canonical_base_revision:[0;32],retained:semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.preparation,authoring_seed:"images".into()};
 let input=ArtifactCommandInputs::<App> {command:&command,snapshot:&snapshot,snapshot_owner:None,snapshot_read:semio_plugin::retained_command::ArtifactCommandSnapshotRead::unavailable(&operation),config:&config,history:&history,interaction:&interaction,hover:&hover,context:None,operation:&operation};
 let quantum=DrawingImageCommandJobFactory::new("s.draw.drawing@1/*#editor").execution_contract().max_work_units_per_step;
 let ample=RetainedCloneGrant {maximum_items:1<<24,maximum_copy_bytes:1<<29,..TURN};
 let mut caller=OriginalJobFixtureCaller::admit(OperationId(operation.operation_id),Generation(operation.generation),RetainedCloneGrant {maximum_copy_bytes:1<<31,..ample},||Some(0),u64::MAX,1<<30);
 let mut work=Work::new();let mut asset=None;let mut turns=0;
 while asset.is_none()&&turns<64 {
  turns+=1;
  caller.turn(ample,|cx|cx.with_original_work_loan(quantum,u64::MAX,|cx|{if let ArtifactCommandWorkStep::Complete(emit)=work.step(&input,cx)?{let mut after=snapshot.clone();for mutation in emit.artifact_mutations {semio_s_artifact_draw_drawing_mutations::text::apply_drawing_mutation(&mut after,&mutation).unwrap();}asset=after.assets.values().next().cloned();}Ok(())})).unwrap();
 }
 close(&mut work,caller);
 (asset.expect("the picture is admitted"),turns)
}

#[test]
fn retained_image_import_shared_cases() {
 let fixture:serde_json::Value=serde_json::from_str(fixture_text!("../../../../🎮️commands/📥️import-image/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
 for row in fixture["cases"].as_array().unwrap() {
  let payload=row["input"]["payload"].as_str().unwrap();
  let file=base64_codec::base64_standard_decode(payload.split_once(',').unwrap().1.as_bytes()).unwrap();
  let (asset,_)=admitted(payload.into());
  assert_eq!((u64::from(asset.width),u64::from(asset.height)),(row["expected"]["width"].as_u64().unwrap(),row["expected"]["height"].as_u64().unwrap()),"{}",row["name"]);
  assert_eq!(asset.bytes(),semio_framework_pixels::remove_image_metadata(&file),"{}",row["name"]);
 }
}

/// ⏱️ A photograph is admitted without being decoded: a few quanta whatever its pixel count.
#[test]
fn a_large_picture_imports_within_few_registered_work_quanta() {
 let (width, height) = (2048_u32, 1536_u32);
 let mut encoded = Vec::new();
 let mut encoder = png::Encoder::new(&mut encoded, width, height);
 encoder.set_color(png::ColorType::Rgba);
 encoder.set_depth(png::BitDepth::Eight);
 encoder.write_header().unwrap().write_image_data(&vec![127; (width * height * 4) as usize]).unwrap();
 let (asset,turns)=admitted(format!("data:image/png;base64,{}",base64_codec::base64_standard_encode(&encoded)));
 assert_eq!((asset.width,asset.height),(width,height));
 assert!(turns<=8,"{turns} work quanta");
}
