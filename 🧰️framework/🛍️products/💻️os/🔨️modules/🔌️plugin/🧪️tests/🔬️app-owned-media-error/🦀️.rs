use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller, OriginalRetirementPump};
use semio_framework_trace::{observe_heap_allocations_on_this_thread, HeapAllocationObservation};
use semio_framework_value::{native_decoding::OriginalEffectReply, OriginalRetirementFailure, RetainedAllocationEffect, RetainedCloneStep, RetainedWorkPoll};
use semio_os_kernel::io::control::{native_snapshot_turn, NativeSnapshotEncodeOwner, NativeSnapshotFailure};

const CLOSE_STOCK: RetainedCloneGrant = RetainedCloneGrant {
    maximum_items: 65536,
    maximum_copy_bytes: 1 << 24,
    maximum_capacity_bytes: 1 << 24,
    maximum_release_bytes: 1 << 24,
    maximum_depth: 4096,
};

type CloseResult = Result<RetainedCloneStep, OriginalRetirementFailure>;

fn media_fixture_caller() -> OriginalJobFixtureCaller {
    OriginalJobFixtureCaller::admit(OperationId(45), Generation(1), CLOSE_STOCK, || Some(1), 1_000_000, 1_000_000_000)
}

fn with_paid_media_encoding<R>(
    native: &mut semio_framework_value::NativeEncodeControl<'_>,
    grant: RetainedCloneGrant,
    run: impl FnOnce(&mut semio_framework_value::NativeEncodeControl<'_>) -> R,
) -> R {
    OriginalRetirementPump::new().turn(1_000_000, 1_000_000, || Some(1), grant)
        .expect("the encoder receives its funded turn")
        .with_native_encoder_work(native, |native| Ok::<_, ValueError>(run(native)))
        .expect("the media encoder runs with its original authorities")
}

fn observe_paid_close(
    owner: &mut NativeSnapshotEncodeOwner<'_, '_>,
    close: impl FnOnce(&mut NativeSnapshotEncodeOwner<'_, '_>, &mut RetainedAllocationEffect<'_>) -> CloseResult,
) -> (CloseResult, HeapAllocationObservation) {
    let grant = owner.remaining_grant();
    let mut caller = media_fixture_caller();
    let observed = caller.turn(grant, |context| {
        let (observed, work) = context.with_original_effect(grant, |_, effect| {
            observe_heap_allocations_on_this_thread(|| close(owner, effect))
        })?.expect("fixture close receives original work");
        context.consume_work(work);
        if let Ok(step) = &observed.0 { context.consume_retained(step.progress())?; }
        Ok(observed)
    }).expect("fixture close turn settles");
    caller.retire(CLOSE_STOCK);
    observed
}

fn observe_projection_close(
    owner: &mut NativeSnapshotEncodeOwner<'_, '_>,
    close: impl FnOnce(&mut RetainedAllocationEffect<'_>) -> semio_framework_value::OriginalRetirementPoll,
) -> (RetainedCloneStep, HeapAllocationObservation) {
    let (result, heap) = observe_paid_close(owner, |_, effect| match close(effect) {
        RetainedWorkPoll::Complete(turn) => turn.result,
        RetainedWorkPoll::Pending { .. } => Ok(RetainedCloneStep::Progress(Default::default())),
    });
    let step = result.expect("projection close succeeds");
    owner.record_progress(step.progress()).unwrap();
    (step, heap)
}

fn observe_recipient_close(owner: &mut NativeSnapshotEncodeOwner<'_, '_>) -> (CloseResult, HeapAllocationObservation) {
    observe_paid_close(owner, |owner, effect| {
        let mut result = None;
        let body = effect.grant().maximum_copy_bytes;
        owner.native().close_retirement_recipient_into(body, effect, OriginalEffectReply::borrow(&mut result)?)?;
        result.expect("retirement recipient completes its reply")
    })
}

fn drain_paid_recipient(owner: &mut NativeSnapshotEncodeOwner<'_, '_>, maximum_turns: u64) {
    for _ in 0..maximum_turns {
        if !owner.native().has_retirement_owner() { break; }
        let (step, heap) = observe_recipient_close(owner);
        let progress = step.expect("paid recipient close").progress();
        assert_eq!((heap.requested_bytes, heap.released_bytes), (progress.retained_capacity_bytes, progress.released_bytes));
        owner.record_progress(progress).unwrap();
    }
    assert!(!owner.native().has_retirement_owner());
}

mod owned_media_error_tests {
    use super::*;

    /// 📦️ One original successful media artifact survives whole receiving and paid physical close.
    #[test]
    fn original_media_whole_receiving_preserves_successful_artifact_and_paid_close(){
        use semio_framework_value::{NativeEncodeControl,RetainedCloneGrant,native_encoding::NativeEncodeRetirementRecipient};
        let fixture:serde_json::Value=serde_json::from_str(include_str!("../../🎞️media/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
        let law:serde_json::Value=serde_json::from_str(include_str!("../../🎞️media/🧪️tests/🎟️receiving/🧫️fixtures/🔣️.json")).unwrap();
        let port=law["port"].as_str().unwrap().to_owned();let kind=law["kind"].as_str().unwrap().to_owned();let data:Vec<u8>=serde_json::from_value(law["data"].clone()).unwrap();let capacity=port.capacity()+kind.capacity()+data.capacity();let pointers=(port.as_ptr(),kind.as_ptr(),data.as_ptr());
        let mut source=Some(MediaArtifact{descriptor:MediaArtifactDescriptor{edge_id:None,port_id:Some(port),kind_id:None,media_type:None,wire:MediaWireFormat::Binary{format_kind:kind},blob_hash:None},data});
        let grant:RetainedCloneGrant=serde_json::from_value(fixture["grant"].clone()).unwrap();let mut observer=|_|true;let mut recipient=NativeEncodeRetirementRecipient::new();let mut native=NativeEncodeControl::new(fixture["originalNativeMaximumBytes"].as_u64().unwrap()as usize,&mut observer);native.install_retirement_recipient(&mut recipient).unwrap();
        with_paid_media_encoding(&mut native,grant,|native|{let mut owner=semio_os_kernel::io::control::NativeSnapshotEncodeOwner::new(native,grant);let mut calls=0;
        let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||receive_media_output(&mut owner,|_|{calls+=1;Ok(source.take().unwrap())}));let mut output=result.unwrap();assert_eq!((heap.requested_bytes,heap.released_bytes),(owner.progress().retained_capacity_bytes,owner.progress().released_bytes));assert_eq!(serde_json::to_value(calls).unwrap(),law["exporterCalls"]);assert!(source.is_none()&&output.fault().is_none());let artifact=output.artifact().unwrap();let MediaWireFormat::Binary{format_kind:kind}=&artifact.descriptor.wire else{panic!("exact original successful wire")};assert_eq!(serde_json::to_value((artifact.descriptor.port_id.as_ref().unwrap().as_ptr(),kind.as_ptr(),artifact.data.as_ptr())==pointers).unwrap(),law["sourcePointersPreserved"]);assert_eq!(serde_json::to_value(&artifact.data).unwrap(),law["data"]);assert_eq!(artifact.descriptor.port_id.as_deref(),law["port"].as_str());assert_eq!(kind,law["kind"].as_str().unwrap());
        for _ in 0..fixture["maximumTurns"].as_u64().unwrap(){if output.terminal_is_empty(){break}let before=owner.progress();let(step,heap)=observe_projection_close(&mut owner, |effect|output.close_step(effect));let progress=step.progress();assert_eq!((heap.requested_bytes,heap.released_bytes),(progress.retained_capacity_bytes,progress.released_bytes));assert_eq!(owner.progress(),before.checked_add(progress).unwrap());}
        drain_paid_recipient(&mut owner,fixture["maximumTurns"].as_u64().unwrap());assert!(output.terminal_is_empty()&&!owner.native().has_retirement_owner());assert_eq!(owner.progress().retained_capacity_bytes+capacity,owner.progress().released_bytes);assert!(owner.progress().fits(grant));let(_,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||drop(output));assert_eq!(serde_json::json!([heap.requested_bytes,heap.released_bytes]),law["terminalDropHeap"]);
        });
    }

    #[test]
    fn original_media_exporter_fault_keeps_typed_owner_and_backings_without_heap() {
        let fixture:serde_json::Value=serde_json::from_str(include_str!("../../🎞️media/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();let law=&fixture["exporterFault"];
        let port=law["port"].as_str().unwrap().to_owned();let message=law["message"].as_str().unwrap().to_owned();let pointers=(port.as_ptr(),message.as_ptr());let original=MediaError::Payload(port,message);
        let(error,physical)=semio_framework_trace::observe_heap_allocations_on_this_thread(||MediaArtifactError::Export(original));assert_eq!(serde_json::to_value([physical.requested_bytes,physical.released_bytes]).unwrap(),law["moveHeap"]);
        let MediaArtifactError::Export(MediaError::Payload(port,message))=&error else{panic!("original exporter fault custody")};assert_eq!(serde_json::to_value((port.as_ptr(),message.as_ptr())==pointers).unwrap(),law["sourcePointersPreserved"]);assert_eq!(error.to_string(),law["display"].as_str().unwrap());assert!(std::error::Error::source(&error).unwrap().downcast_ref::<MediaError>().is_some());
    }

    #[test]
    fn original_media_exporter_fault_receiving_cancellation_keeps_backings_until_funded_close(){
        use semio_framework_value::{NativeEncodeControl,RetainedCloneGrant,ValueRefusalKind,native_encoding::NativeEncodeRetirementRecipient};use std::cell::Cell;
        let fixture:serde_json::Value=serde_json::from_str(include_str!("../../🎞️media/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();let law=&fixture["exporterFault"];let grant:RetainedCloneGrant=serde_json::from_value(fixture["grant"].clone()).unwrap();
        let port=law["port"].as_str().unwrap().to_owned();let message=law["message"].as_str().unwrap().to_owned();let original_capacity=port.capacity()+message.capacity();let original=MediaError::Payload(port,message);
        let enabled=Cell::new(true);let mut callback=|_|enabled.get();let mut recipient=NativeEncodeRetirementRecipient::new();let mut native=NativeEncodeControl::new(fixture["originalNativeMaximumBytes"].as_u64().unwrap()as usize,&mut callback);native.install_retirement_recipient(&mut recipient).unwrap();
        with_paid_media_encoding(&mut native,grant,|native|{let mut owner=semio_os_kernel::io::control::NativeSnapshotEncodeOwner::new(native,grant);
        let mut original=Some(original);
        let mut output=None;
        let (turn,physical)=observe_heap_allocations_on_this_thread(||owner.receive_nested::<Media,Result<Option<MediaArtifact>,MediaError>,NativeSnapshotFailure>(&mut output,&mut |_,result,_,_,_|{
            native_snapshot_turn(|work|{
                work.performed();
                *result=Some(Err(original.take().expect("original exporter fault")));
                enabled.set(false);
                Ok(())
            })
        }));
        assert!(matches!(turn.result,Err(error)if error.kind()==ValueRefusalKind::Canceled));
        assert!(output.is_none());assert_eq!(serde_json::to_value(physical.released_bytes).unwrap(),law["receivingCancellation"]["releasedBeforeClose"]);assert_eq!(physical.requested_bytes,owner.progress().retained_capacity_bytes);assert!(owner.native().has_retirement_owner());
        let(result,physical)=observe_recipient_close(&mut owner);assert!(result.is_err());assert_eq!(serde_json::to_value([physical.requested_bytes,physical.released_bytes]).unwrap(),law["receivingCancellation"]["deniedCloseHeap"]);enabled.set(true);
        for _ in 0..fixture["maximumTurns"].as_u64().unwrap(){if !owner.native().has_retirement_owner(){break}let(step,physical)=observe_recipient_close(&mut owner);let step=step.expect("paid recipient close");let progress=step.progress();assert_eq!((physical.requested_bytes,physical.released_bytes),(progress.retained_capacity_bytes,progress.released_bytes));owner.record_progress(progress).unwrap();}
        assert_eq!(serde_json::to_value(!owner.native().has_retirement_owner()).unwrap(),law["receivingCancellation"]["terminalEmpty"]);assert_eq!(serde_json::to_value(owner.progress().retained_capacity_bytes+original_capacity==owner.progress().released_bytes).unwrap(),law["receivingCancellation"]["originalBackingsConserved"]);assert!(owner.progress().fits(grant));
        });
    }

    #[test]
    fn original_media_fault_projection_refuses_before_birth_then_funds_exact_source_and_fault_close(){
        use semio_framework_value::{NativeEncodeControl,RetainedCloneGrant,native_encoding::NativeEncodeRetirementRecipient};
        let fixture:serde_json::Value=serde_json::from_str(include_str!("../../🎞️media/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();let fault=&fixture["exporterFault"];let law=&fault["projection"];let grant:RetainedCloneGrant=serde_json::from_value(fixture["grant"].clone()).unwrap();
        for axis in fixture["denials"].as_array().unwrap(){
            let port=fault["port"].as_str().unwrap().to_owned();let message=fault["message"].as_str().unwrap().to_owned();let pointers=(port.as_ptr(),message.as_ptr());let capacity=port.capacity()+message.capacity();let mut source=Some(MediaArtifactError::Export(MediaError::Payload(port,message)));let mut denied=grant;
            match axis.as_str().unwrap(){"maximumItems"=>denied.maximum_items=0,"maximumCopyBytes"=>denied.maximum_copy_bytes=0,"maximumCapacityBytes"=>denied.maximum_capacity_bytes=0,"maximumReleaseBytes"=>denied.maximum_release_bytes=0,"maximumDepth"=>denied.maximum_depth=0,_=>unreachable!()};
            let mut observer=|_|true;let mut recipient=NativeEncodeRetirementRecipient::new();let mut native=NativeEncodeControl::new(fixture["originalNativeMaximumBytes"].as_u64().unwrap()as usize,&mut observer);native.install_retirement_recipient(&mut recipient).unwrap();
        with_paid_media_encoding(&mut native,grant,|native|{let mut owner=semio_os_kernel::io::control::NativeSnapshotEncodeOwner::new(native,denied);
            let(result,physical)=semio_framework_trace::observe_heap_allocations_on_this_thread(||receive_media_artifact_fault(&mut source,&mut owner));assert!(result.is_err());assert_eq!(serde_json::to_value([physical.requested_bytes,physical.released_bytes]).unwrap(),law["deniedHeap"]);assert_eq!(serde_json::to_value(owner.progress()).unwrap(),law["deniedProgress"]);let Some(MediaArtifactError::Export(MediaError::Payload(port,message)))=&source else{panic!("same original refused media fault")};assert_eq!(serde_json::to_value((port.as_ptr(),message.as_ptr())==pointers).unwrap(),law["sourcePointersPreserved"]);drop(owner);
            let mut owner=semio_os_kernel::io::control::NativeSnapshotEncodeOwner::new(native,grant);let before=owner.progress();let(result,physical)=semio_framework_trace::observe_heap_allocations_on_this_thread(||receive_media_artifact_fault(&mut source,&mut owner));let mut projection=result.unwrap();let progress=owner.progress();assert_eq!((physical.requested_bytes,physical.released_bytes),(progress.retained_capacity_bytes-before.retained_capacity_bytes,progress.released_bytes-before.released_bytes));assert_eq!(serde_json::to_value(source.is_none()).unwrap(),law["sourceConsumedOnSuccess"]);let projected=projection.fault().unwrap();assert_eq!(projected.code.0,law["code"].as_str().unwrap());assert_eq!(projected.message,fault["display"].as_str().unwrap());
            for _ in 0..fixture["maximumTurns"].as_u64().unwrap(){if projection.terminal_is_empty(){break}let before=owner.progress();let(step,physical)=observe_projection_close(&mut owner, |effect|projection.close_step(effect));let progress=step.progress();assert_eq!((physical.requested_bytes,physical.released_bytes),(progress.retained_capacity_bytes,progress.released_bytes));assert_eq!(owner.progress(),before.checked_add(progress).unwrap());}
            drain_paid_recipient(&mut owner,fixture["maximumTurns"].as_u64().unwrap());assert!(projection.terminal_is_empty());assert_eq!(serde_json::to_value(owner.progress().retained_capacity_bytes+capacity==owner.progress().released_bytes).unwrap(),law["backingConserved"]);assert!(owner.progress().fits(grant));let(_,physical)=semio_framework_trace::observe_heap_allocations_on_this_thread(||drop(projection));assert_eq!(serde_json::to_value([physical.requested_bytes,physical.released_bytes]).unwrap(),law["terminalDropHeap"]);
            });
        }
    }

    #[test]
    fn original_media_fault_projection_callback_cancellation_retains_exact_source_until_paid_close(){
        use semio_framework_value::{NativeEncodeControl,RetainedCloneGrant,ValueRefusalKind,native_encoding::NativeEncodeRetirementRecipient};use std::cell::Cell;
        let fixture:serde_json::Value=serde_json::from_str(include_str!("../../🎞️media/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();let fault=&fixture["exporterFault"];let law=&fault["projection"];let grant:RetainedCloneGrant=serde_json::from_value(fixture["grant"].clone()).unwrap();
        for cut in law["cancellation"]["callbackCuts"].as_array().unwrap(){
            let port=fault["port"].as_str().unwrap().to_owned();let message=fault["message"].as_str().unwrap().to_owned();let capacity=port.capacity()+message.capacity();let mut source=Some(MediaArtifactError::Export(MediaError::Payload(port,message)));let calls=Cell::new(0u64);let enabled=Cell::new(true);let funded=Cell::new(false);let mut observer=|_|{calls.set(calls.get()+1);enabled.get()&&(funded.get()||calls.get()<cut.as_u64().unwrap())};let mut recipient=NativeEncodeRetirementRecipient::new();let mut native=NativeEncodeControl::new(fixture["originalNativeMaximumBytes"].as_u64().unwrap()as usize,&mut observer);native.install_retirement_recipient(&mut recipient).unwrap();
        with_paid_media_encoding(&mut native,grant,|native|{let mut owner=semio_os_kernel::io::control::NativeSnapshotEncodeOwner::new(native,grant);
            let(result,physical)=semio_framework_trace::observe_heap_allocations_on_this_thread(||receive_media_artifact_fault(&mut source,&mut owner));assert!(matches!(result,Err(error)if error.kind==ValueRefusalKind::Canceled));assert_eq!(serde_json::to_value(physical.released_bytes).unwrap(),law["cancellation"]["releasedBeforeClose"]);assert_eq!(physical.requested_bytes,owner.progress().retained_capacity_bytes);assert_eq!(serde_json::to_value(source.is_some()||owner.native().has_retirement_owner()).unwrap(),law["cancellation"]["originalSourceHeld"]);
            enabled.set(false);let(_,physical)=observe_recipient_close(&mut owner);assert_eq!(serde_json::to_value([physical.requested_bytes,physical.released_bytes]).unwrap(),law["cancellation"]["deniedCloseHeap"]);enabled.set(true);funded.set(true);
            for _ in 0..fixture["maximumTurns"].as_u64().unwrap(){if !owner.native().has_retirement_owner(){break}let(step,physical)=observe_recipient_close(&mut owner);let step=step.expect("paid recipient close");let progress=step.progress();assert_eq!((physical.requested_bytes,physical.released_bytes),(progress.retained_capacity_bytes,progress.released_bytes));owner.record_progress(progress).unwrap();}
            if source.is_some(){let before=owner.progress();let(result,physical)=semio_framework_trace::observe_heap_allocations_on_this_thread(||receive_media_artifact_fault(&mut source,&mut owner));let mut projection=result.unwrap();let after=owner.progress();assert_eq!((physical.requested_bytes,physical.released_bytes),(after.retained_capacity_bytes-before.retained_capacity_bytes,after.released_bytes-before.released_bytes));for _ in 0..fixture["maximumTurns"].as_u64().unwrap(){if projection.terminal_is_empty(){break}let before=owner.progress();let(step,physical)=observe_projection_close(&mut owner, |effect|projection.close_step(effect));let progress=step.progress();assert_eq!((physical.requested_bytes,physical.released_bytes),(progress.retained_capacity_bytes,progress.released_bytes));assert_eq!(owner.progress(),before.checked_add(progress).unwrap())}assert!(projection.terminal_is_empty());assert_eq!(semio_framework_trace::observe_heap_allocations_on_this_thread(||drop(projection)).1.released_bytes,0);}
            for _ in 0..fixture["maximumTurns"].as_u64().unwrap(){if !owner.native().has_retirement_owner(){break}let(step,physical)=observe_recipient_close(&mut owner);let step=step.expect("paid recipient close");let progress=step.progress();assert_eq!((physical.requested_bytes,physical.released_bytes),(progress.retained_capacity_bytes,progress.released_bytes));owner.record_progress(progress).unwrap();}
            assert_eq!(serde_json::to_value(source.is_none()&&!owner.native().has_retirement_owner()).unwrap(),law["cancellation"]["terminalEmpty"]);assert_eq!(serde_json::to_value(owner.progress().retained_capacity_bytes+capacity==owner.progress().released_bytes).unwrap(),law["backingConserved"]);assert!(owner.progress().fits(grant));
            });
        }
    }

    #[test]
    fn original_media_whole_operation_admits_before_export_and_retains_typed_refusal(){
        use semio_framework_value::{NativeEncodeControl,RetainedCloneGrant,native_encoding::NativeEncodeRetirementRecipient};
        let fixture:serde_json::Value=serde_json::from_str(include_str!("../../🎞️media/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();let fault=&fixture["exporterFault"];let law=&fault["wholeOperation"];let grant:RetainedCloneGrant=serde_json::from_value(fixture["grant"].clone()).unwrap();
        for axis in fixture["denials"].as_array().unwrap(){
            let port=fault["port"].as_str().unwrap().to_owned();let message=fault["message"].as_str().unwrap().to_owned();let pointers=(port.as_ptr(),message.as_ptr());let capacity=port.capacity()+message.capacity();let mut source=Some(MediaArtifactError::Export(MediaError::Payload(port,message)));let mut calls=0;let mut denied=grant;
            match axis.as_str().unwrap(){"maximumItems"=>denied.maximum_items=0,"maximumCopyBytes"=>denied.maximum_copy_bytes=0,"maximumCapacityBytes"=>denied.maximum_capacity_bytes=0,"maximumReleaseBytes"=>denied.maximum_release_bytes=0,"maximumDepth"=>denied.maximum_depth=0,_=>unreachable!()};
            let mut observer=|_|true;let mut recipient=NativeEncodeRetirementRecipient::new();let mut native=NativeEncodeControl::new(fixture["originalNativeMaximumBytes"].as_u64().unwrap()as usize,&mut observer);native.install_retirement_recipient(&mut recipient).unwrap();
        with_paid_media_encoding(&mut native,grant,|native|{let mut owner=semio_os_kernel::io::control::NativeSnapshotEncodeOwner::new(native,denied);
            let(result,physical)=semio_framework_trace::observe_heap_allocations_on_this_thread(||receive_media_output(&mut owner,|_|{calls+=1;Err(source.take().unwrap())}));assert!(result.is_err());assert_eq!(serde_json::to_value([physical.requested_bytes,physical.released_bytes]).unwrap(),law["deniedHeap"]);assert_eq!(serde_json::to_value(calls).unwrap(),law["deniedExporterCalls"]);assert_eq!(owner.progress(),Default::default());let Some(MediaArtifactError::Export(MediaError::Payload(port,message)))=&source else{panic!("whole original exporter request remains held")};assert_eq!(serde_json::to_value((port.as_ptr(),message.as_ptr())==pointers).unwrap(),law["sameSourcePointers"]);drop(owner);
            let mut owner=semio_os_kernel::io::control::NativeSnapshotEncodeOwner::new(native,grant);let before=owner.progress();let(result,physical)=semio_framework_trace::observe_heap_allocations_on_this_thread(||receive_media_output(&mut owner,|_|{calls+=1;Err(source.take().unwrap())}));let mut projection=result.unwrap();let after=owner.progress();assert_eq!((physical.requested_bytes,physical.released_bytes),(after.retained_capacity_bytes-before.retained_capacity_bytes,after.released_bytes-before.released_bytes));assert_eq!(calls,1);assert!(source.is_none());assert_eq!(projection.fault().unwrap().message,fault["display"].as_str().unwrap());
            for _ in 0..fixture["maximumTurns"].as_u64().unwrap(){if projection.terminal_is_empty(){break}let before=owner.progress();let(step,physical)=observe_projection_close(&mut owner, |effect|projection.close_step(effect));let progress=step.progress();assert_eq!((physical.requested_bytes,physical.released_bytes),(progress.retained_capacity_bytes,progress.released_bytes));assert_eq!(owner.progress(),before.checked_add(progress).unwrap());}
            drain_paid_recipient(&mut owner,fixture["maximumTurns"].as_u64().unwrap());assert!(projection.terminal_is_empty());assert_eq!(owner.progress().retained_capacity_bytes+capacity,owner.progress().released_bytes);assert!(owner.progress().fits(grant));assert_eq!(serde_json::to_value(semio_framework_trace::observe_heap_allocations_on_this_thread(||drop(projection)).1.released_bytes).unwrap(),law["terminalDropHeap"][1]);
            });
        }
    }

    #[test]
    fn original_intrinsic_media_owner_refuses_each_axis_before_heap_and_retains_cancellation(){
        use semio_framework_value::{NativeEncodeControl,RetainedCloneGrant,ValueRefusalKind,native_encoding::NativeEncodeRetirementRecipient};
        use std::cell::Cell;
        let fixture:serde_json::Value=serde_json::from_str(include_str!("../../🎞️media/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();let grant:RetainedCloneGrant=serde_json::from_value(fixture["grant"].clone()).unwrap();let maximum=fixture["originalNativeMaximumBytes"].as_u64().unwrap()as usize;let payload=fixture["payload"].as_str().unwrap();assert_eq!(serde_json::to_value(payload).unwrap(),fixture["payload"]);let schema=fixture["schema"].as_str().unwrap();let value=DslValue::String(payload.to_owned());let pointer=match &value{DslValue::String(text)=>text.as_ptr(),_=>unreachable!()};let media_type=MediaType{class:MediaClass::Data,form:MediaForm::Value};
        for axis in fixture["denials"].as_array().unwrap(){
            let mut denied=grant;match axis.as_str().unwrap(){"maximumItems"=>denied.maximum_items=0,"maximumCopyBytes"=>denied.maximum_copy_bytes=0,"maximumCapacityBytes"=>denied.maximum_capacity_bytes=0,"maximumReleaseBytes"=>denied.maximum_release_bytes=0,"maximumDepth"=>denied.maximum_depth=0,_=>unreachable!()};let calls=Cell::new(0);let mut callback=|_|{calls.set(calls.get()+1);true};let mut recipient=NativeEncodeRetirementRecipient::new();let mut native=NativeEncodeControl::new(maximum,&mut callback);native.install_retirement_recipient(&mut recipient).unwrap();
            with_paid_media_encoding(&mut native,grant,|native|{let before=native.owned_bytes();let mut owner=semio_os_kernel::io::control::NativeSnapshotEncodeOwner::new(native,denied);
            let(result,physical)=semio_framework_trace::observe_heap_allocations_on_this_thread(||MediaArtifact::encode_intrinsic(payload,media_type,schema,&value,&mut owner));assert!(matches!(result,Err(MediaArtifactError::Value(_))));assert_eq!(serde_json::json!({"allocatedBytes":physical.requested_bytes,"releasedBytes":physical.released_bytes,"copiedItems":owner.progress().copied_items,"copiedBytes":owner.progress().copied_bytes}),fixture["deniedPhysicalEffect"]);assert_eq!(owner.progress(),Default::default());assert_eq!(owner.native().owned_bytes(),before);assert_eq!(serde_json::to_value(match &value{DslValue::String(text)=>text.as_ptr()==pointer,_=>unreachable!()}).unwrap(),fixture["sourcePointerPreserved"]);drop(owner);assert!(!native.has_retirement_owner());
            });
        }
        let enabled=Cell::new(true);let cancel_after=fixture["cancelAfterBytes"].as_u64().unwrap()as usize;let mut callback=|event:semio_framework_value::native_encoding::NativeEncodeProgress|enabled.get()&&!(event.total==payload.len()&&event.completed>=cancel_after);let mut recipient=NativeEncodeRetirementRecipient::new();let mut native=NativeEncodeControl::new(maximum,&mut callback);native.install_retirement_recipient(&mut recipient).unwrap();
        with_paid_media_encoding(&mut native,grant,|native|{let mut owner=semio_os_kernel::io::control::NativeSnapshotEncodeOwner::new(native,grant);
        let(result,physical)=semio_framework_trace::observe_heap_allocations_on_this_thread(||MediaArtifact::encode_intrinsic(payload,media_type,schema,&value,&mut owner));assert!(matches!(result,Err(MediaArtifactError::Value(error)) if error.kind==ValueRefusalKind::Canceled));assert_eq!(serde_json::to_value(physical.released_bytes).unwrap(),fixture["cancelledPhysicalReleaseBytes"]);assert_eq!(physical.requested_bytes,owner.progress().retained_capacity_bytes);assert!(owner.native().has_retirement_owner());enabled.set(false);let(result,physical)=observe_recipient_close(&mut owner);assert!(result.is_err());assert_eq!((physical.requested_bytes,physical.released_bytes),(0,0));enabled.set(true);let mut released=0;
        for _ in 0..fixture["maximumTurns"].as_u64().unwrap(){if !owner.native().has_retirement_owner(){break}let(step,physical)=observe_recipient_close(&mut owner);let step=step.expect("paid recipient close");assert_eq!((physical.requested_bytes,physical.released_bytes),(step.progress().retained_capacity_bytes,step.progress().released_bytes));owner.record_progress(step.progress()).unwrap();released+=physical.released_bytes;}
        assert_eq!(serde_json::to_value(!owner.native().has_retirement_owner()).unwrap(),fixture["recipientDrained"]);assert!(released>0);assert_eq!(owner.progress().released_bytes,released);assert_eq!(owner.progress().retained_capacity_bytes,released);assert!(owner.progress().fits(grant));assert_eq!(serde_json::to_value(match &value{DslValue::String(text)=>text.as_ptr()==pointer,_=>unreachable!()}).unwrap(),fixture["sourcePointerPreserved"]);
        });
    }

    #[test]
    fn intrinsic_media_wire_artifact_helpers_preserve_descriptor_full_value_and_refusals(){
        use semio_framework_value::{NativeEncodeControl, Number, ValueRefusalKind};
        use semio_framework_value_native_owned::native_decoding::NativeDecodeControl;
        let fixture:serde_json::Value=serde_json::from_str(include_str!("../../../../../../🔨️modules/🎒️pack/🌱️value/🧪️tests/🧫️fixtures/🎞️intrinsic-media/🔣️.json")).unwrap();
        let mut values=vec![DslValue::Null,DslValue::Bool(true),DslValue::uint(u64::MAX),DslValue::int(i64::MIN)];
        values.extend(fixture["binary64Words"].as_array().unwrap().iter().map(|word|DslValue::float(f64::from_bits(u64::from_str_radix(word.as_str().unwrap(),16).unwrap()))));
        values.extend([DslValue::String("\0literal ä é 🗺️".into()),DslValue::Bytes(vec![0,255,128,127,10,0]),DslValue::Array(vec![]),DslValue::Object(vec![])]);
        let value=DslValue::Object(vec![("z".into(),DslValue::Array(values)),("a".into(),DslValue::String("first".into())),("z".into(),DslValue::String("duplicate".into())),("\0ä".into(),DslValue::Object(vec![("second".into(),DslValue::Bool(false)),("first".into(),DslValue::uint(0))]))]);
        let media_type=MediaType{class:MediaClass::Data,form:MediaForm::Value};let schema="schema\0ä";let port="port\0🗺️";
        let media=Media{media_type,payload:MediaPayload::Intrinsic{schema:schema.into(),value}};let expected=MediaFingerprint::of(&media);
        let MediaPayload::Intrinsic{value,..}=&media.payload else{panic!("intrinsic fixture")};let mut accept=|_|true;let mut output_recipient=semio_framework_value::native_encoding::NativeEncodeRetirementRecipient::new();let mut output=NativeEncodeControl::new(usize::MAX,&mut accept);output.install_retirement_recipient(&mut output_recipient).unwrap();let owner_fixture:serde_json::Value=serde_json::from_str(include_str!("../../🎞️media/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
        let mut owner_grant:RetainedCloneGrant=serde_json::from_value(owner_fixture["grant"].clone()).unwrap();
        owner_grant.maximum_copy_bytes=serde_json::from_value(owner_fixture["fullWireMaximumCopyBytes"].clone()).unwrap();
        let maximum_turns=owner_fixture["maximumTurns"].as_u64().unwrap();
        let mut artifact=with_paid_media_encoding(&mut output,owner_grant,|native|{
            let mut owner=NativeSnapshotEncodeOwner::new(native,owner_grant);
            let artifact=MediaArtifact::encode_intrinsic(port,media_type,schema,value,&mut owner).unwrap();
            drain_paid_recipient(&mut owner,maximum_turns);
            artifact
        });assert_eq!(artifact.descriptor.port_id.as_deref(),Some(port));assert!(matches!(&artifact.descriptor.wire,MediaWireFormat::Intrinsic{schema:actual} if actual==schema));
        let wire=semio_framework_value::ToValue::to_value(&artifact.descriptor);let descriptor=<MediaArtifactDescriptor as semio_framework_value::FromValue>::from_value(wire).unwrap();assert_eq!(descriptor.wire,artifact.descriptor.wire);assert_eq!(descriptor.media_type,Some(media_type));assert_eq!(descriptor.port_id.as_deref(),Some(port));
        let decode=|artifact:&MediaArtifact|{
            let mut accept=|_|true;
            let mut input=NativeDecodeControl::new(usize::MAX,&mut accept);
            OriginalRetirementPump::new().turn(1_000_000, 1_000_000, || Some(1), owner_grant)
                .expect("the decoder receives its funded turn")
                .with_native_decoder_work(&mut input, |input| artifact.decode_intrinsic(input))
        };
        let decoded=decode(&artifact).unwrap();assert_eq!(MediaFingerprint::of(&decoded),expected);
        let MediaPayload::Intrinsic{value:DslValue::Object(members),..}=decoded.payload else{panic!("full intrinsic owner")};assert_eq!(members.iter().map(|member|member.0.as_str()).collect::<Vec<_>>(),vec!["z","a","z","\0ä"]);let DslValue::Array(items)=&members[0].1 else{panic!("full intrinsic variants")};assert!(matches!(items[2],DslValue::Number(Number::UInt(u64::MAX))));assert!(matches!(items[3],DslValue::Number(Number::Int(i64::MIN))));
        for(actual,word)in items[4..13].iter().zip(fixture["binary64Words"].as_array().unwrap()){let DslValue::Number(Number::Float(number))=actual else{panic!("raw float")};assert_eq!(format!("{:016x}",number.to_bits()),word.as_str().unwrap());}
        let mut deny=|_|false;let mut denied_recipient=semio_framework_value::native_encoding::NativeEncodeRetirementRecipient::new();let mut output=NativeEncodeControl::new(usize::MAX,&mut deny);output.install_retirement_recipient(&mut denied_recipient).unwrap();let error=with_paid_media_encoding(&mut output,owner_grant,|native|{
            let mut owner=NativeSnapshotEncodeOwner::new(native,owner_grant);
            MediaArtifact::encode_intrinsic(port,media_type,schema,value,&mut owner).unwrap_err()
        });assert!(matches!(&error,MediaArtifactError::Value(error) if error.kind==ValueRefusalKind::Canceled));assert!(std::error::Error::source(&error).unwrap().downcast_ref::<semio_framework_value::ValueError>().is_some());
        artifact.descriptor.media_type=None;assert!(matches!(decode(&artifact),Err(MediaArtifactError::Value(error)) if error.kind==ValueRefusalKind::InvalidValue));
        artifact.descriptor.media_type=Some(media_type);artifact.descriptor.blob_hash=Some("blob".into());assert!(matches!(decode(&artifact),Err(MediaArtifactError::Value(error)) if error.kind==ValueRefusalKind::InvalidValue));
        artifact.descriptor.blob_hash=None;artifact.data.push(0);assert!(matches!(decode(&artifact),Err(MediaArtifactError::Value(error)) if error.kind==ValueRefusalKind::InvalidValue));
    }

    #[doc(hidden)]
#[semio_framework_async_macros::async_test]
    pub async fn owned_errors_preserve_their_messages() {
        assert_eq!(MediaArtifactError::Payload("payload".into()).to_string(), "payload");
        assert_eq!(MediaArtifactError::SchemaMismatch { expected: "a".into(), found: "b".into() }.to_string(), "document schema mismatch: expected a, found b");
        assert_eq!(MediaArtifactError::NoImporter("raw".into()).to_string(), "no binary importer registered for format \"raw\"");
    }
}

#[test]
fn original_whole_media_exporter_cancellation_keeps_parent_output_until_original_funded_close(){
 use semio_framework_value::{NativeEncodeControl,RetainedCloneGrant,ValueRefusalKind,native_encoding::NativeEncodeRetirementRecipient};use std::cell::Cell;
 let fixture:serde_json::Value=serde_json::from_str(include_str!("../../🎞️media/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();let grant:RetainedCloneGrant=serde_json::from_value(fixture["grant"].clone()).unwrap();let law=&fixture["exporterFault"];let expected=&law["projection"]["cancellation"];
 for cut in expected["callbackCuts"].as_array().unwrap(){
  let port=law["port"].as_str().unwrap().to_owned();let message=law["message"].as_str().unwrap().to_owned();let capacity=port.capacity()+message.capacity();let pointers=(port.as_ptr(),message.as_ptr());let mut source=Some(MediaArtifactError::Export(MediaError::Payload(port,message)));let calls=Cell::new(0);let enabled=Cell::new(true);let draining=Cell::new(false);let mut observer=|_|{let next=calls.get()+1;calls.set(next);enabled.get()&&(draining.get()||next<cut.as_u64().unwrap()as usize)};let mut recipient=NativeEncodeRetirementRecipient::new();let mut native=NativeEncodeControl::new(fixture["originalNativeMaximumBytes"].as_u64().unwrap()as usize,&mut observer);native.install_retirement_recipient(&mut recipient).unwrap();
  with_paid_media_encoding(&mut native,grant,|native|{let mut owner=semio_os_kernel::io::control::NativeSnapshotEncodeOwner::new(native,grant);
  let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||receive_media_output(&mut owner,|_|Err(source.take().unwrap())));assert!(matches!(result,Err(error)if error.kind==ValueRefusalKind::Canceled));assert_eq!(serde_json::to_value(heap.released_bytes).unwrap(),expected["releasedBeforeClose"]);assert_eq!(heap.requested_bytes,owner.progress().retained_capacity_bytes);assert_eq!(serde_json::to_value(source.is_some()||owner.native().has_retirement_owner()).unwrap(),expected["originalSourceHeld"]);if let Some(MediaArtifactError::Export(MediaError::Payload(port,message)))=&source{assert_eq!((port.as_ptr(),message.as_ptr()),pointers)}
  enabled.set(false);let(refused,heap)=observe_recipient_close(&mut owner);if owner.native().has_retirement_owner(){assert!(refused.is_err())}assert_eq!(serde_json::to_value([heap.requested_bytes,heap.released_bytes]).unwrap(),expected["deniedCloseHeap"]);enabled.set(true);draining.set(true);
  for _ in 0..fixture["maximumTurns"].as_u64().unwrap(){if !owner.native().has_retirement_owner(){break}let(step,heap)=observe_recipient_close(&mut owner);let step=step.expect("paid recipient close");let progress=step.progress();assert_eq!((heap.requested_bytes,heap.released_bytes),(progress.retained_capacity_bytes,progress.released_bytes));owner.record_progress(progress).unwrap();}
  assert!(!owner.native().has_retirement_owner());if source.is_some(){let before=owner.progress();let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||receive_media_output(&mut owner,|_|Err(source.take().unwrap())));let mut output=result.unwrap();let after=owner.progress();assert_eq!((heap.requested_bytes,heap.released_bytes),(after.retained_capacity_bytes-before.retained_capacity_bytes,after.released_bytes-before.released_bytes));assert_eq!(output.fault().unwrap().message,law["display"].as_str().unwrap());for _ in 0..fixture["maximumTurns"].as_u64().unwrap(){if output.terminal_is_empty(){break}let(step,heap)=observe_projection_close(&mut owner, |effect|output.close_step(effect));let progress=step.progress();assert_eq!((heap.requested_bytes,heap.released_bytes),(progress.retained_capacity_bytes,progress.released_bytes))}assert!(output.terminal_is_empty());assert_eq!(semio_framework_trace::observe_heap_allocations_on_this_thread(||drop(output)).1.released_bytes,0)}
  drain_paid_recipient(&mut owner,fixture["maximumTurns"].as_u64().unwrap());assert!(source.is_none());assert_eq!(owner.progress().released_bytes,owner.progress().retained_capacity_bytes+capacity);assert!(owner.progress().fits(grant));assert_eq!(serde_json::to_value(!owner.native().has_retirement_owner()).unwrap(),expected["terminalEmpty"]);
  });
 }
}
