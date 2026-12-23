//! 🧪️ Saved configuration restores packed coverage through the genuine original Pack receiver.
use super::*;
use crate::{config::{RasterConfig,SetPixelSelectionEdit},selection::{RasterPixelSelection,RasterSelectionSpans}};
use semio_s_artifact_raster_raster_mutations_pixels::paint_stroke::RasterSelectionSpan;
use semio_plugin::artifact_app_laws::OriginalWorkFixture;
use semio_framework_job::{OperationId,Generation,OriginalTurnFailure,StepContext};
use semio_framework_value_native_owned::native_decoding::NativeDecodeControl;
use store::{OriginalArtifactPackReceiving,OriginalSnapshotRecordReceiving};
use store::snapshot_clone_preparation::config_apply::ConfigApplyMutation;

fn stock()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1<<22,maximum_copy_bytes:1<<30,maximum_capacity_bytes:1<<30,maximum_release_bytes:1<<30,maximum_depth:4096}}
fn loan()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:32768,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:128}}
fn fixture()->serde_json::Value{serde_json::from_str(include_str!("../fixture.json")).unwrap()}
fn received<R>(cx:&mut StepContext<'_>,run:impl FnOnce(&mut NativeDecodeControl<'_>,RetainedCloneGrant)->Result<R,ValueError>)->Result<Option<R>,OriginalTurnFailure>{
    if cx.should_yield(){return Ok(None)}
    let(mut scope,mut stepped,mut committed)=(None,None,0u128);
    if !cx.with_native_receiving(&mut scope,|native,grant|{let before=native.actual_work();stepped=Some(run(native,grant));committed=native.actual_work().saturating_sub(before);Ok(())})?{return Ok(None)}
    cx.consume_fuel(u64::try_from(committed).unwrap_or(u64::MAX));
    let refused=||ValueError::literal(ValueRefusalKind::InvalidValue,"Raster config Pack receiving scope failed");
    let scope=scope.ok_or_else(refused)?;cx.settle_receiving_scope()?;
    if scope.source_refusal.is_some()||scope.call.is_err(){return Err(refused().with_retained_progress(scope.retained_progress()).into())}
    Ok(Some(stepped.ok_or_else(refused)??))
}

#[test]
fn original_config_pack_restores_flat_coverage_and_retires_cancelled_prefixes(){
    let row=fixture();let mut fixture=OriginalWorkFixture::with_source(OperationId(3697),Generation(17),stock(),||Some(1),u64::MAX,1<<26);
    let rows=(0..row["spans"].as_u64().unwrap()).map(|index|RasterSelectionSpan{start:index as u32,length:1,coverage:128}).collect::<Vec<_>>();let spans=fixture.receive_native::<_,RasterSelectionSpans>(semio_framework_value::ToValue::to_value(&rows),loan());fixture.finish();
    let state=RasterConfig{pixel_selection:Some(RasterPixelSelection{layer_id:"pixels".into(),target:"pixels".into(),width:32,height:32,spans}),..Default::default()};
    let source=<RasterConfig as pack::snapshot::ArtifactPack>::encode_pack_with(&state,&Default::default()).unwrap();
    let pointer=source.as_ptr();
    for cut in std::iter::once(None).chain(row["cancelAfterTurns"].as_array().unwrap().iter().map(|value|Some(value.as_u64().unwrap() as usize))){
        let mut caller=OriginalWorkFixture::with_source(OperationId(2697),Generation(17),stock(),||Some(1),u64::MAX,1<<26);let mut owner:Option<OriginalSnapshotRecordReceiving<RasterConfig>>=None;
        caller.turn(loan(),|cx|{owner=received(cx,|native,grant|<RasterConfig as OriginalArtifactPackReceiving>::admit_original_pack(source.as_slice(),protocol::PackLimits::default(),native,grant))?.flatten().map(|(receiver,_)|receiver);Ok(())}).unwrap();
        let mut owner=owner.expect("original Raster config Pack receiver is admitted");let mut turns=0;
        while !owner.is_ready()&&cut.is_none_or(|cut|turns<cut){caller.turn(loan(),|cx|{let maximum=cx.fuel_remaining();received(cx,|native,grant|{let mut demand=owner.demands(source.as_slice(),32768)?;demand.copy_bytes=demand.copy_bytes.max(32768);if demand.capacity_bytes>grant.maximum_capacity_bytes||demand.release_bytes>grant.maximum_release_bytes{return Ok(())}native.with_allocated_effect(demand,maximum,|native,effect|{owner.step(source.as_slice(),native,32768,effect).result.expect("funded Raster config Pack receiving");})?;Ok(())})?;Ok(())}).unwrap();turns+=1;assert_eq!(source.as_ptr(),pointer);assert!(turns<500_000);}
        if cut.is_none(){
            let mut output=None;caller.turn(loan(),|cx|{received(cx,|_,grant|owner.take_into(&mut output,grant))?;Ok(())}).unwrap();
            let output=output.unwrap();assert_eq!(output,state);let mutation=Mutation::SetPixelSelection(SetPixelSelectionEdit{selection:output.pixel_selection.clone()});assert!(mutation.payload_bytes()>0);caller.retire_owned(mutation,loan());caller.retire_owned(output,loan());
        }else{caller.cancel().cancel_now();}
        caller.retire_owned(owner,loan());caller.finish();
    }
    let mut fixture=OriginalWorkFixture::new();fixture.retire_owned(state,loan());fixture.finish();
}
