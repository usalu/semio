#[test]
fn clipboard_source_witness_tracks_the_real_original_context_and_actor() {
    use semio_plugin_actor_host::{Host,requests::RequestRegistry};
    let host=Host::new(RequestRegistry::new().for_instance(7));
    let other_host=Host::new(RequestRegistry::new().for_instance(8));
    let reused_instance=Host::new(RequestRegistry::new().for_instance(7));
    let mut first=fixture::OriginalFixtureCaller::admit().unwrap();
    let mut second=fixture::OriginalFixtureCaller::admit().unwrap();
    assert!(std::mem::size_of::<clipboard_native_source::ClipboardSourceWitness<'_>>()<=std::mem::size_of::<semio_framework_job::OriginalSourceBinding>()+2*std::mem::size_of::<usize>());
    assert!(std::mem::size_of::<clipboard_native_source::ClipboardSourceIdentity>()<=3*std::mem::size_of::<u64>());
    let witness=first.host_turn(|cx|{
        let (result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||clipboard_native_source::ClipboardSourceWitness::capture(&host,cx));
        assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));Ok(result?)
    }).unwrap();
    first.host_turn(|cx|{
        let (result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||witness.identity(&host,cx));
        assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));let identity=result?;
        assert_eq!(identity.instance(),7);
        assert_eq!(identity.operation(),cx.operation());
        assert_eq!(identity.generation(),cx.generation());
        assert!(witness.identity(&other_host,cx).is_err());
        assert!(witness.identity(&reused_instance,cx).is_err());
        Ok(())
    }).unwrap();
    second.host_turn(|cx|{assert!(witness.identity(&host,cx).is_err());Ok(())}).unwrap();
    first.host_turn(|cx|{cx.original_cancel_token().cancel_now();assert!(witness.identity(&host,cx).is_err());assert!(clipboard_native_source::ClipboardSourceWitness::capture(&host,cx).is_err());Ok(())}).unwrap();
    drop(witness);
    first.retire_host().unwrap();second.retire_host().unwrap();
}

#[test]
fn clipboard_raw_guard_refuses_reserved_and_attributed_effects_without_mutation(){
    use semio_framework::kernel::{Effect,HostEffectOrigin,RequestId};
    use semio_plugin_actor_host::requests::RequestRegistry;
    let source=Effect::LoadOperationDocument{pack:vec![1],spr:vec![2],origin:HostEffectOrigin{receiver:7,operation:"42".into(),generation:"3".into(),sequence:0,attempt:1}};
    let before=source.clone();assert!(!clipboard_raw_guard::accepts_raw(&source));assert_eq!(source,before);
    let reserved=Effect::invoke_extension(RequestId(1),"semio.framework".into(),"clipboard-raster.grant".into(),"{}".into());
    assert!(!clipboard_raw_guard::accepts_raw(&reserved));
    let ordinary=Effect::invoke_extension(RequestId(1),"semio.framework".into(),"another.capability".into(),"{}".into());
    assert!(clipboard_raw_guard::accepts_raw(&ordinary));
    let registry=RequestRegistry::new().for_instance(7);
    let pending=registry.request(|req|Effect::invoke_extension(req,"semio.framework".into(),"clipboard-raster.grant".into(),"{}".into()));
    let effects=registry.drain();assert_eq!(effects.len(),1);assert!(!clipboard_raw_guard::accepts_raw(&effects[0]));
    drop(pending);
    let forged=registry.request(|_|source.clone());
    let out=registry.drain();assert_eq!(out.len(),1);assert_eq!(out[0],source);assert!(!clipboard_raw_guard::accepts_raw(&out[0]));
    drop(forged);
}

#[test]
fn clipboard_reserved_declared_extension_never_enters_registry(){
    use semio_plugin_decl_emission::ExtensionInvocation;
    let reserved=ExtensionInvocation::new("semio.framework","clipboard-raster.grant","{}","resume");
    assert!(issuer::queue_extension_invocation(7,&reserved).is_err());
    assert_eq!((&reserved.extension_id,&reserved.capability,&reserved.request_json,&reserved.response_action),(&"semio.framework".to_string(),&"clipboard-raster.grant".to_string(),&"{}".to_string(),&"resume".to_string()));
    assert!(issuer::queue_extension_invocation(7,&reserved).is_err());
    assert!(issuer::drain(7).is_empty());
    let ordinary=ExtensionInvocation::new("semio.framework","another.capability","{}","resume");
    let req=issuer::queue_extension_invocation(7,&ordinary).unwrap();assert_eq!(req.0,1);
    assert_eq!(issuer::drain(7).len(),1);
    let foreign=ExtensionInvocation::new("another.extension","clipboard-raster.grant","{}","resume");
    assert_eq!(issuer::queue_extension_invocation(7,&foreign).unwrap().0,2);
    assert_eq!(issuer::drain(7).len(),1);
}

#[test]
fn clipboard_registry_builder_can_spoof_another_live_request_id(){
    use semio_framework::kernel::{Effect,RequestId};
    use semio_plugin_actor_host::requests::RequestRegistry;
    let registry=RequestRegistry::new().for_instance(7);
    let original=registry.request(|req|Effect::invoke_extension(req,"other".into(),"normal".into(),"{}".into()));
    let first=registry.drain();
    let Effect::InvokeExtension{req,..}=&first[0] else {panic!("expected extension")};assert_eq!(req.0,1);
    let forged=registry.request(|_|Effect::invoke_extension(RequestId(1),"semio.framework".into(),"clipboard-raster.grant".into(),"{}".into()));
    let out=registry.drain();
    let Effect::InvokeExtension{req,capability,..}=&out[0] else {panic!("expected extension")};
    assert_eq!(req.0,1);assert_eq!(capability,"clipboard-raster.grant");
    drop(forged);drop(original);
}

#[test]
fn clipboard_private_lane_keeps_sealed_packet_and_source_bound_receiver(){
    use semio_framework::kernel::{Effect,RequestId};
    use semio_plugin_actor_host::{Host,requests::RequestRegistry};
    let host=Host::new(RequestRegistry::new().for_instance(7));let other_host=Host::new(RequestRegistry::new().for_instance(7));
    let mut caller=fixture::OriginalFixtureCaller::admit().unwrap();let mut foreign=fixture::OriginalFixtureCaller::admit().unwrap();
    let mut lane=caller.host_turn(|cx|Ok(clipboard_private_lane::PrivateOutbox::capture(&host,cx)?.unwrap())).unwrap();
    let mut other=caller.host_turn(|cx|Ok(clipboard_private_lane::PrivateOutbox::capture(&host,cx)?.unwrap())).unwrap();
    caller.host_turn(|cx|{
        let grant=semio_framework_job::RetainedCloneGrant{maximum_items:0,..cx.retained_grant()};
        let (result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||cx.with_retained_loan(grant,|cx|lane.admit(&host,cx)));
        assert!(result?.is_none());assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));Ok(())
    }).unwrap();
    let receiver=caller.host_turn(|cx|Ok(lane.admit(&host,cx)?.unwrap())).unwrap();
    let other_receiver=caller.host_turn(|cx|Ok(other.admit(&host,cx)?.unwrap())).unwrap();
    caller.host_turn(|cx|{assert!(lane.admit(&host,cx)?.is_none());assert!(!lane.complete(&host,cx,&receiver,1)?);Ok(())}).unwrap();
    foreign.host_turn(|cx|{assert!(lane.issue(&host,cx).is_err());Ok(())}).unwrap();
    caller.host_turn(|cx|{assert!(lane.issue(&other_host,cx).is_err());Ok(())}).unwrap();
    let packet=caller.host_turn(|cx|Ok(lane.issue(&host,cx)?.unwrap())).unwrap();
    assert_eq!((packet.instance(),packet.request()),(7,1));
    caller.host_turn(|cx|{assert!(lane.issue(&host,cx)?.is_none());assert!(!lane.complete(&host,cx,&receiver,2)?);assert!(!lane.complete(&host,cx,&other_receiver,1)?);Ok(())}).unwrap();
    let raw=RequestRegistry::new().for_instance(7);
    let forged=raw.request(|_|Effect::invoke_extension(RequestId(1),"semio.framework".into(),"clipboard-raster.grant".into(),"{}".into()));
    assert_eq!(raw.drain().len(),1);drop(forged);
    caller.host_turn(|cx|{assert!(lane.complete(&host,cx,&receiver,1)?);assert!(!lane.complete(&host,cx,&receiver,1)?);assert!(other.cancel(&host,cx)?);Ok(())}).unwrap();
    let pending=caller.host_turn(|cx|Ok(lane.admit(&host,cx)?.unwrap())).unwrap();
    let next=caller.host_turn(|cx|Ok(lane.issue(&host,cx)?.unwrap())).unwrap();assert_eq!(next.request(),2);
    caller.host_turn(|cx|{assert!(lane.cancel(&host,cx)?);assert!(!lane.complete(&host,cx,&pending,2)?);Ok(())}).unwrap();
    let _cancelled=caller.host_turn(|cx|Ok(lane.admit(&host,cx)?.unwrap())).unwrap();
    caller.host_turn(|cx|{cx.original_cancel_token().cancel_now();assert!(lane.issue(&host,cx).is_err());cx.with_original_retirement(|cx|{assert!(lane.cancel(&host,cx)?);Ok(())})}).unwrap();
    drop(lane);drop(other);caller.retire_host().unwrap();foreign.retire_host().unwrap();
}
