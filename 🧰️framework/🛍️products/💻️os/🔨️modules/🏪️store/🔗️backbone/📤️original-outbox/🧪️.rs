//! 🧪️ Original queued byte owners retain FIFO identity through retries, denial and cancellation.
use super::*;
fn fund(d:RetirementDemand)->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth.max(1)}}
fn observed<T>(run:impl FnOnce()->(T,RetainedCloneProgress))->T{let((result,p),h)=semio_framework_trace::observe_heap_allocations_on_this_thread(run);assert_eq!((h.requested_bytes,h.released_bytes),(p.retained_capacity_bytes,p.released_bytes));result}
#[test]
fn original_outbox_retains_same_bytes_across_failed_attempts_and_recycles_paid_pages(){
 let f:serde_json::Value=serde_json::from_str(include_str!("🔣️.json")).unwrap();
 for cut in std::iter::once(None).chain(f["cancelAt"].as_array().unwrap().iter().map(|v|Some(v.as_u64().unwrap()as usize))){let mut owner=OriginalBackboneOutbox::default();
  for _ in 0..f["cycles"].as_u64().unwrap(){let mut pointers=Vec::new();for row in f["messages"].as_array().unwrap(){let mut bytes=Some(OriginalBackboneMessageBytes::try_from_slice(row.as_str().unwrap().as_bytes()).unwrap());pointers.push(bytes.as_ref().unwrap().retained_bytes().backing_ptr(0).unwrap());loop{let d=owner.append_demands().unwrap();if owner.can_append(fund(d)).unwrap(){break}crate::test_effect::funded(fund(d),|e|observed(||((),owner.reserve_step(e).unwrap())));}let d=owner.append_demands().unwrap();for axis in 0..5{let mut g=fund(d);let limit=match axis{0=>&mut g.maximum_items,1=>&mut g.maximum_copy_bytes,2=>&mut g.maximum_capacity_bytes,3=>&mut g.maximum_release_bytes,_=>&mut g.maximum_depth};if *limit==0{continue}*limit-=1;let len=owner.len();let(result,h)=semio_framework_trace::observe_heap_allocations_on_this_thread(||owner.append_reserved_unscoped(&mut bytes,g).unwrap());assert!(result.is_none());assert_eq!((h.requested_bytes,h.released_bytes),(0,0));assert_eq!(owner.len(),len);assert!(bytes.is_some());}observed(||((),owner.append_reserved_unscoped(&mut bytes,fund(d)).unwrap().unwrap()));assert!(bytes.is_none());}
   for (index,row)in f["messages"].as_array().unwrap().iter().enumerate(){if cut.is_some_and(|cut|index>=cut){break}for _ in 0..3{let front=owner.front().unwrap();assert_eq!(front.retained_bytes().backing_ptr(0).unwrap(),pointers[index]);assert_eq!(front.iter().collect::<Vec<_>>(),row.as_str().unwrap().as_bytes());}let d=owner.acknowledgement_demands().unwrap();observed(||((),owner.acknowledge_delivered(fund(d)).unwrap().unwrap()));while owner.has_delivered_retirement(){let d=owner.delivered_demands(4096).unwrap();crate::test_effect::funded(fund(d),|e|observed(||{let step=owner.close_delivered_step(e).ok().unwrap();((),step.progress())}));}}
   if cut.is_some(){break}assert_eq!(owner.len(),0);for turn in 0..10000{if owner.terminal_is_empty(){break}let d=owner.recycle_demands(4096).unwrap();crate::test_effect::funded(fund(d),|e|observed(||{let step=owner.recycle_step(e).ok().unwrap();((),step.progress())}));assert!(turn<9999);}
  }
  owner.begin_close();for turn in 0..10000{if owner.terminal_is_empty(){break}let d=owner.close_demands(4096).unwrap();crate::test_effect::funded(fund(d),|e|observed(||{let step=owner.close_step(e).ok().unwrap();((),step.progress())}));assert!(turn<9999);}
 }
}
/// 🔁️ A prior delivery can recycle an append slot between replay preparation and visibility.
#[test]
fn a_prepared_replay_reacquires_its_slot_after_prior_delivery_recycles_the_outbox() {
    let law: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let messages = law["messages"].as_array().unwrap();
    let mut checkpoint = Some(OriginalBackboneMessageBytes::try_from_slice(messages[0].as_str().unwrap().as_bytes()).unwrap());
    let mut replay = Some(OriginalBackboneMessageBytes::try_from_slice(messages[1].as_str().unwrap().as_bytes()).unwrap());
    let pointer = replay.as_ref().unwrap().retained_bytes().backing_ptr(0).unwrap();
    let mut outbox = OriginalBackboneOutbox::default();
    let reserve = |outbox: &mut OriginalBackboneOutbox| {
        for _ in 0..64 {
            let grant = fund(outbox.append_demands().unwrap());
            if outbox.can_append(grant).unwrap() { return grant; }
            crate::test_effect::funded(grant, |effect| observed(|| ((), outbox.reserve_step(effect).unwrap())));
        }
        panic!("the original outbox did not reserve its append slot")
    };
    let recycle = |outbox: &mut OriginalBackboneOutbox| {
        for _ in 0..64 {
            if outbox.terminal_is_empty() { return; }
            let grant = fund(outbox.recycle_demands(4096).unwrap());
            crate::test_effect::funded(grant, |effect| observed(|| ((), outbox.recycle_step(effect).ok().unwrap().progress())));
        }
        panic!("the delivered outbox did not recycle its backing")
    };
    let grant = reserve(&mut outbox);
    outbox.append_reserved_unscoped(&mut checkpoint, grant).unwrap().unwrap();
    let prepared = reserve(&mut outbox);
    outbox.acknowledge_delivered(fund(outbox.acknowledgement_demands().unwrap())).unwrap().unwrap();
    recycle(&mut outbox);
    assert!(!outbox.can_append(prepared).unwrap());
    assert!(outbox.append_reserved_unscoped(&mut replay, prepared).unwrap().is_none());
    let grant = reserve(&mut outbox);
    outbox.append_reserved_unscoped(&mut replay, grant).unwrap().unwrap();
    assert_eq!(outbox.len(), 1);
    assert_eq!(outbox.front().unwrap().retained_bytes().backing_ptr(0).unwrap(), pointer);
    assert_eq!(outbox.front().unwrap().to_vec_owner(), messages[1].as_str().unwrap().as_bytes());
    outbox.acknowledge_delivered(fund(outbox.acknowledgement_demands().unwrap())).unwrap().unwrap();
    recycle(&mut outbox);
}

#[test]
fn installed_backbone_disposer_keeps_original_outbox_until_complete_native_admission(){
 let mut source=OriginalBackboneOutbox::default();let mut payload=Some(OriginalBackboneMessageBytes::try_from_slice("energy λ".as_bytes()).unwrap());let pointer=payload.as_ref().unwrap().retained_bytes().backing_ptr(0).unwrap();loop{let d=source.append_demands().unwrap();if source.can_append(fund(d)).unwrap(){break}crate::test_effect::funded(fund(d),|e|observed(||((),source.reserve_step(e).unwrap())));}let d=source.append_demands().unwrap();observed(||((),source.append_reserved_unscoped(&mut payload,fund(d)).unwrap().unwrap()));
 let d=crate::backbone_retirement::ArtifactStoreBackboneRetirement::original_outbox_birth_demands();for axis in 0..5{let mut g=fund(d);let limit=match axis{0=>&mut g.maximum_items,1=>&mut g.maximum_copy_bytes,2=>&mut g.maximum_capacity_bytes,3=>&mut g.maximum_release_bytes,_=>&mut g.maximum_depth};if *limit==0{continue}*limit-=1;let(result,h)=semio_framework_trace::observe_heap_allocations_on_this_thread(||crate::backbone_retirement::ArtifactStoreBackboneRetirement::admit_original_outbox(&mut source,g).unwrap());assert!(result.0.is_none());assert_eq!(result.1,Default::default());assert_eq!((h.requested_bytes,h.released_bytes),(0,0));assert_eq!(source.front().unwrap().retained_bytes().backing_ptr(0).unwrap(),pointer);}
 let mut owner=observed(||crate::backbone_retirement::ArtifactStoreBackboneRetirement::admit_original_outbox(&mut source,fund(d)).unwrap());assert!(source.terminal_is_empty());for turn in 0..10000{if owner.is_none(){break}let d=semio_framework_value::factory_ticket_demands(owner.as_ref().unwrap(),4096).unwrap();crate::test_effect::funded(fund(d),|e|observed(||{let step=crate::test_effect::step(semio_framework_value::close_factory_ticket(&mut owner,4096,e));((),step.progress())}));assert!(turn<9999);}
}

#[test]
fn original_transport_moves_original_pages_once_and_retains_both_cancel_frontiers(){
 let law:serde_json::Value=serde_json::from_str(include_str!("transfer.json")).unwrap();let pattern=law["pattern"].as_array().unwrap();let bytes:Vec<_>=(0..law["bytes"].as_u64().unwrap()as usize).map(|i|pattern[i%pattern.len()].as_u64().unwrap()as u8).collect();
 for transfer in [false,true]{let mut source=OriginalBackboneOutbox::default();let mut recipient=OriginalBackboneOutbox::default();let mut payload=Some(OriginalBackboneMessageBytes::try_from_slice(&bytes).unwrap());let pointer=payload.as_ref().unwrap().retained_bytes().backing_ptr(0).unwrap();
  loop{let d=source.append_demands().unwrap();if source.can_append(fund(d)).unwrap(){break}crate::test_effect::funded(fund(d),|e|observed(||((),source.reserve_step(e).unwrap())));}let d=source.append_demands().unwrap();observed(||((),source.append_reserved_unscoped(&mut payload,fund(d)).unwrap().unwrap()));
  if transfer{for turn in 0..10000{let d=source.transfer_demands(&recipient).unwrap();assert!(d.copy_bytes<=4096&&d.capacity_bytes<=4096);for axis in 0..5{let mut g=fund(d);let limit=match axis{0=>&mut g.maximum_items,1=>&mut g.maximum_copy_bytes,2=>&mut g.maximum_capacity_bytes,3=>&mut g.maximum_release_bytes,_=>&mut g.maximum_depth};if *limit==0{continue}*limit-=1;let(result,h)=crate::test_effect::funded(g,|e|semio_framework_trace::observe_heap_allocations_on_this_thread(||source.transfer_step(&mut recipient,e).ok().unwrap()));assert!(result.is_none());assert_eq!((h.requested_bytes,h.released_bytes),(0,0));assert_eq!(source.front().unwrap().retained_bytes().backing_ptr(0).unwrap(),pointer);assert_eq!(recipient.len(),0);}let moved=crate::test_effect::funded(fund(d),|e|observed(||{let(moved,p)=source.transfer_step(&mut recipient,e).ok().unwrap().unwrap();(moved,p)}));if moved{break}assert!(turn<9999);}assert_eq!(source.len(),law["expected"]["source"].as_u64().unwrap()as usize);assert_eq!(recipient.len(),law["expected"]["recipient"].as_u64().unwrap()as usize);assert_eq!(recipient.front().unwrap().retained_bytes().backing_ptr(0).unwrap(),pointer);assert_eq!(recipient.front().unwrap().to_vec_owner(),bytes);}else{assert_eq!(source.front().unwrap().retained_bytes().backing_ptr(0).unwrap(),pointer);assert_eq!(recipient.len(),0);}
  for owner in [&mut source,&mut recipient]{owner.begin_close();for turn in 0..10000{if owner.terminal_is_empty(){break}let d=owner.close_demands(4096).unwrap();assert!(d.copy_bytes<=4096&&d.capacity_bytes<=4096);crate::test_effect::funded(fund(d),|e|observed(||{let step=owner.close_step(e).ok().unwrap();((),step.progress())}));assert!(turn<9999);}}
 }
}

#[test]
fn canonical_backbone_message_owns_original_paged_causal_bytes_and_closes_them(){
 let law:serde_json::Value=serde_json::from_str(include_str!("transfer.json")).unwrap();let pattern=law["pattern"].as_array().unwrap();let bytes:Vec<_>=(0..law["bytes"].as_u64().unwrap()as usize).map(|i|pattern[i%pattern.len()].as_u64().unwrap()as u8).collect();let payload=OriginalBackboneMessageBytes::try_from_slice(&bytes).unwrap();let pointer=payload.retained_bytes().backing_ptr(0).unwrap();let message=crate::BackboneMessage::Mutations{envelopes:payload};let crate::BackboneMessage::Mutations{envelopes}= &message else{unreachable!()};assert_eq!(envelopes.retained_bytes().backing_ptr(0).unwrap(),pointer);
 let encoded=semio_os_spr::OpBinary::encode_op(&message).unwrap();assert_eq!(crate::decode_backbone_message_exact(&encoded).unwrap(),message);
 let mut queue=std::collections::VecDeque::new();queue.push_back(message);let mut owner=crate::backbone_retirement::ArtifactStoreBackboneRetirement::from_queue(queue);for turn in 0..10000{if semio_framework_value::ErasedSnapshotRetirement::terminal_is_empty(&owner){break}let d=owner.demands().unwrap();crate::test_effect::funded(fund(d),|e|observed(||{let step=crate::test_effect::step(semio_framework_value::ErasedSnapshotRetirement::close_step(&mut owner,e.grant().maximum_copy_bytes,e));((),step.progress())}));assert!(turn<9999);}
}

#[test]
fn original_local_queue_donation_preserves_pages_and_all_denied_axes() {
    use crate::{BackboneMessage, Backbones, ChannelBackbone, MemoryBackbone};
    use std::collections::VecDeque;
    use std::sync::{Arc, Mutex, OnceLock, atomic::{AtomicUsize, Ordering}};

    let law: serde_json::Value = serde_json::from_str(include_str!("transfer.json")).unwrap();
    let pattern = law["pattern"].as_array().unwrap();
    let bytes: Vec<_> = (0..law["bytes"].as_u64().unwrap() as usize)
        .map(|i| pattern[i % pattern.len()].as_u64().unwrap() as u8).collect();
    for (memory, prefix, member) in [true, false].into_iter()
        .flat_map(|memory| [0, 2].into_iter().flat_map(move |prefix| [false, true].into_iter().map(move |member| (memory, prefix, member)))) {
        let expected = &law["memberLane"];
        let mut lane = member.then(|| OriginalBackboneMemberLane {
            owner: expected["owner"].as_str().unwrap().into(),
            slot: expected["slot"].as_str().unwrap().into(),
            child_id: expected["childId"].as_str().unwrap().into(),
        });
        let lane_pointer = lane.as_ref().map(|lane| lane.owner.as_ptr());
        let mut source = OriginalBackboneOutbox::default();
        let queue = Arc::new(Mutex::new(VecDeque::new()));
        let wakes = Arc::new(AtomicUsize::new(0));
        let endpoint = if memory {
            Backbones::Memory(MemoryBackbone { uri: String::new(), inbox: None, outbox: Some(queue.clone()) })
        } else {
            let calls = wakes.clone();
            let wake: Arc<dyn Fn() + Send + Sync> = Arc::new(move || { calls.fetch_add(1, Ordering::Relaxed); });
            Backbones::Channel(ChannelBackbone {
                uri: String::new(), inbound: None, outbound: Some(queue.clone()), outbound_wake: Arc::new(OnceLock::from(wake)),
            })
        };
        {
            let mut queue = queue.lock().unwrap();
            queue.try_reserve_exact(prefix).unwrap();
            for _ in 0..prefix { queue.push_back(BackboneMessage::Ack { op_ids: Vec::new() }); }
        }
        let mut payload = Some(OriginalBackboneMessageBytes::try_from_slice(&bytes).unwrap());
        let pointer = payload.as_ref().unwrap().retained_bytes().backing_ptr(0).unwrap();
        loop {
            let d = source.append_demands().unwrap();
            if source.can_append(fund(d)).unwrap() { break; }
            crate::test_effect::funded(fund(d), |e| observed(|| ((), source.reserve_step(e).unwrap())));
        }
        let d = source.append_demands().unwrap();
        observed(|| ((), source.append_reserved_unscoped(&mut payload, fund(d)).unwrap().unwrap()));
        loop {
            let d = {
                let queue = queue.lock().unwrap();
                if member { source.member_channel_demands(&queue) } else { source.channel_demands(&queue) }.unwrap().unwrap()
            };
            for axis in 0..5 {
                let mut grant = fund(d);
                let limit = match axis {
                    0 => &mut grant.maximum_items, 1 => &mut grant.maximum_copy_bytes,
                    2 => &mut grant.maximum_capacity_bytes, 3 => &mut grant.maximum_release_bytes, _ => &mut grant.maximum_depth,
                };
                if *limit == 0 { continue; }
                *limit -= 1;
                crate::test_effect::funded(grant, |e| observed(|| {
                    let result = if member { endpoint.send_original_member(&mut source, &mut lane, e) }
                        else { endpoint.send_original(&mut source, e) };
                    assert!(result.unwrap().is_none());
                    assert_eq!(e.performed_work(), 0);
                    ((), Default::default())
                }));
                assert_eq!(source.front().unwrap().retained_bytes().backing_ptr(0).unwrap(), pointer);
                assert_eq!(queue.lock().unwrap().len(), prefix);
                assert_eq!(lane.as_ref().map(|lane| lane.owner.as_ptr()), lane_pointer);
            }
            let moved = crate::test_effect::funded(fund(d), |e| observed(|| {
                let result = if member { endpoint.send_original_member(&mut source, &mut lane, e) }
                    else { endpoint.send_original(&mut source, e) }.unwrap().unwrap();
                assert_eq!(e.performed_work(), 1);
                result
            }));
            if moved { break; }
        }
        assert_eq!(wakes.load(Ordering::Relaxed), usize::from(!memory));
        assert_eq!(source.len(), 0);
        let mut queue = queue.lock().unwrap();
        assert_eq!(queue.len(), prefix + 1);
        assert!(lane.is_none());
        let envelopes = match (member, queue.back()) {
            (false, Some(BackboneMessage::Mutations { envelopes })) => envelopes,
            (true, Some(BackboneMessage::Member { owner, slot, child_id, envelopes })) => {
                assert_eq!(owner, expected["owner"].as_str().unwrap());
                assert_eq!(slot, expected["slot"].as_str().unwrap());
                assert_eq!(child_id, expected["childId"].as_str().unwrap());
                assert_eq!(Some(owner.as_ptr()), lane_pointer);
                envelopes
            }
            _ => panic!("queue owns its mutation message in the exact lane"),
        };
        assert_eq!(envelopes.retained_bytes().backing_ptr(0).unwrap(), pointer);
        assert_eq!(envelopes.to_vec_owner(), bytes);
        let mut owner = crate::backbone_retirement::ArtifactStoreBackboneRetirement::from_queue(std::mem::take(&mut *queue));
        drop(queue);
        while !semio_framework_value::ErasedSnapshotRetirement::terminal_is_empty(&owner) {
            let d = owner.demands().unwrap();
            crate::test_effect::funded(fund(d), |e| observed(|| {
                let step = crate::test_effect::step(semio_framework_value::ErasedSnapshotRetirement::close_step(&mut owner, e.grant().maximum_copy_bytes, e));
                ((), step.progress())
            }));
        }
        source.begin_close();
        while !source.terminal_is_empty() {
            let d = source.close_demands(4096).unwrap();
            crate::test_effect::funded(fund(d), |e| observed(|| ((), source.close_step(e).ok().unwrap().progress())));
        }
    }
}

#[test]
fn paid_member_front_retirement_preserves_later_arrivals_and_denied_front(){
 let law:serde_json::Value=serde_json::from_str(include_str!("transfer.json")).unwrap();let pattern=law["pattern"].as_array().unwrap();let bytes:Vec<_>=(0..law["bytes"].as_u64().unwrap() as usize).map(|i|pattern[i%pattern.len()].as_u64().unwrap() as u8).collect();
 let member=|child:&str|crate::BackboneMessage::Member{owner:law["memberLane"]["owner"].as_str().unwrap().into(),slot:law["memberLane"]["slot"].as_str().unwrap().into(),child_id:child.into(),envelopes:OriginalBackboneMessageBytes::try_from_slice(&bytes).unwrap()};
 let mut queue=std::collections::VecDeque::new();queue.push_back(member("first"));queue.push_back(member("second"));
 let second=match &queue[1]{crate::BackboneMessage::Member{envelopes,..}=>envelopes.retained_bytes().backing_ptr(0).unwrap(),_=>unreachable!()};
 let demand=crate::backbone_retirement::ArtifactStoreBackboneRetirement::member_front_birth_demands();
 let expected=crate::backbone_retirement::MemberFrontIdentity::bind(queue.front().unwrap()).unwrap();let foreign=crate::backbone_retirement::MemberFrontIdentity::bind(&queue[1]).unwrap();
 assert!(crate::backbone_retirement::ArtifactStoreBackboneRetirement::admit_member_front(&mut queue,fund(demand),foreign).is_err());
 for axis in 0..4{let mut grant=fund(demand);match axis{0=>grant.maximum_items=0,1=>grant.maximum_copy_bytes-=1,2=>grant.maximum_capacity_bytes-=1,_=>grant.maximum_depth=0};let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||crate::backbone_retirement::ArtifactStoreBackboneRetirement::admit_member_front(&mut queue,grant,expected).unwrap());assert!(result.0.is_none());assert_eq!(result.1,Default::default());assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));assert_eq!(queue.len(),2);assert_eq!(crate::backbone_retirement::MemberFrontIdentity::bind(queue.front().unwrap()),Some(expected));}
 queue.push_back(member("third"));let mut close=observed(||crate::backbone_retirement::ArtifactStoreBackboneRetirement::admit_member_front(&mut queue,fund(demand),expected).unwrap());assert_eq!(queue.len(),2);match queue.front().unwrap(){crate::BackboneMessage::Member{child_id,envelopes,..}=>{assert_eq!(child_id,"second");assert_eq!(envelopes.retained_bytes().backing_ptr(0),Some(second));},_=>panic!("member front changed")}
 for turn in 0..10000{if close.is_none(){break}let d=semio_framework_value::factory_ticket_demands(close.as_ref().unwrap(),4096).unwrap();crate::test_effect::funded(fund(d),|e|observed(||{let step=crate::test_effect::step(semio_framework_value::close_factory_ticket(&mut close,4096,e));((),step.progress())}));assert!(turn<9999);}
 let mut close=crate::backbone_retirement::ArtifactStoreBackboneRetirement::from_queue(queue);for turn in 0..10000{if semio_framework_value::ErasedSnapshotRetirement::terminal_is_empty(&close){break}let d=close.demands().unwrap();crate::test_effect::funded(fund(d),|e|observed(||{let step=crate::test_effect::step(semio_framework_value::ErasedSnapshotRetirement::close_step(&mut close,4096,e));((),step.progress())}));assert!(turn<9999);}
}

#[test]
fn active_member_and_queue_close_together_after_denied_grants(){
 let law:serde_json::Value=serde_json::from_str(include_str!("transfer.json")).unwrap();let hex=include_str!("../../../../../../🔨️modules/📡️replication/🚪️io/💾️binary/🔗️causal/🛫️native/📬️.hex").trim();let bytes:Vec<_>=(0..hex.len()).step_by(2).map(|i|u8::from_str_radix(&hex[i..i+2],16).unwrap()).collect();
 let member=|child:&str|crate::BackboneMessage::Member{owner:law["memberLane"]["owner"].as_str().unwrap().into(),slot:law["memberLane"]["slot"].as_str().unwrap().into(),child_id:child.into(),envelopes:OriginalBackboneMessageBytes::try_from_slice(&bytes).unwrap()};
 assert_eq!(std::mem::size_of::<Option<Box<crate::member_inbound::RetainedMemberInbound>>>(),std::mem::size_of::<usize>());assert!(std::mem::size_of::<crate::member_inbound::RetainedMemberInbound>()>std::mem::size_of::<usize>());
 let mut queue=std::collections::VecDeque::new();queue.push_back(member("first"));let birth=crate::member_inbound::RetainedMemberInbound::birth_demands();
 for axis in 0..4{let mut grant=fund(birth);match axis{0=>grant.maximum_items=0,1=>grant.maximum_copy_bytes-=1,2=>grant.maximum_capacity_bytes-=1,_=>grant.maximum_depth=0};let(result,heap)=crate::test_effect::funded(grant,|e|semio_framework_trace::observe_heap_allocations_on_this_thread(||crate::member_inbound::RetainedMemberInbound::admit(queue.front().unwrap(),e).unwrap()));assert!(result.is_none());assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));}
 let mut active=Some(crate::test_effect::funded(fund(birth),|e|observed(||crate::member_inbound::RetainedMemberInbound::admit(queue.front().unwrap(),e).unwrap().unwrap())));let identity=active.as_ref().unwrap().identity;
 let step_grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:128};if let crate::BackboneMessage::Member{envelopes,..}=queue.front().unwrap(){let owner=active.as_mut().unwrap();for _ in 0..10000{if owner.receiver.row_ready(){break}owner.receiver.step(envelopes,step_grant,2).unwrap();}assert!(owner.receiver.row_ready());owner.receiver.take_row(envelopes,&mut owner.row,step_grant,2).unwrap();assert!(owner.row.is_some());}
 queue.push_back(member("second"));assert_eq!(crate::backbone_retirement::MemberFrontIdentity::bind(queue.front().unwrap()),Some(identity));let demand=crate::backbone_retirement::ArtifactStoreBackboneRetirement::member_active_birth_demands();
 for axis in 0..4{let mut grant=fund(demand);match axis{0=>grant.maximum_items=0,1=>grant.maximum_copy_bytes-=1,2=>grant.maximum_capacity_bytes-=1,_=>grant.maximum_depth=0};let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||crate::backbone_retirement::ArtifactStoreBackboneRetirement::admit_member_active(&mut active,&mut queue,grant).unwrap());assert!(result.0.is_none());assert_eq!(result.1,Default::default());assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));assert_eq!(queue.len(),2);assert_eq!(crate::backbone_retirement::MemberFrontIdentity::bind(queue.front().unwrap()),Some(identity));assert!(active.is_some());}
 let mut close=observed(||crate::backbone_retirement::ArtifactStoreBackboneRetirement::admit_member_active(&mut active,&mut queue,fund(demand)).unwrap());assert!(active.is_none());assert_eq!(queue.capacity(),0);
 for turn in 0..10000{if close.is_none(){break}let d=semio_framework_value::factory_ticket_demands(close.as_ref().unwrap(),4096).unwrap();crate::test_effect::funded(fund(d),|e|observed(||{let step=crate::test_effect::step(semio_framework_value::close_factory_ticket(&mut close,4096,e));((),step.progress())}));assert!(turn<9999);}
}

#[test]
fn member_step_keeps_one_row_through_denial_arrival_and_cancellation(){
 use crate::member_inbound::{MemberInboundStep,RetainedMemberInbound};
 let hex=include_str!("../../../../../../🔨️modules/📡️replication/🚪️io/💾️binary/🔗️causal/🛫️native/📬️.hex").trim();let bytes:Vec<_>=(0..hex.len()).step_by(2).map(|i|u8::from_str_radix(&hex[i..i+2],16).unwrap()).collect();
 let member=|child:&str|crate::BackboneMessage::Member{owner:"".into(),slot:"model".into(),child_id:child.into(),envelopes:OriginalBackboneMessageBytes::try_from_slice(&bytes).unwrap()};let mut queue=std::collections::VecDeque::new();queue.push_back(member("first"));queue.push_back(member("second"));
 let birth=RetainedMemberInbound::birth_demands();let mut active=Some(crate::test_effect::funded(fund(birth),|e|observed(||RetainedMemberInbound::admit(queue.front().unwrap(),e).unwrap().unwrap())));
 let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:4096,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:128};
 let(result,work)=crate::test_effect::funded(grant,|e|{let result=active.as_mut().unwrap().advance(&queue[1],e);(result,e.performed_work())});assert!(result.is_err());assert_eq!(work,0);
 let(result,work)=crate::test_effect::funded(grant,|e|{let mut denied=e.reborrow(grant,0).unwrap();let result=active.as_mut().unwrap().advance(&queue[0],&mut denied).unwrap();(result,denied.performed_work())});assert_eq!(result,(MemberInboundStep::Runnable,Default::default()));assert_eq!(work,0);
 let mut short=grant;short.maximum_copy_bytes=1;let(result,work)=crate::test_effect::funded(short,|e|{let result=active.as_mut().unwrap().advance(&queue[0],e).unwrap();(result,e.performed_work())});assert_eq!(result,(MemberInboundStep::Runnable,Default::default()));assert_eq!(work,0);
 let mut denied=grant;denied.maximum_items=0;let(result,work)=crate::test_effect::funded(denied,|e|{let result=active.as_mut().unwrap().advance(&queue[0],e).unwrap();(result,e.performed_work())});assert_eq!(result,(MemberInboundStep::Runnable,Default::default()));assert_eq!(work,0);
 queue.push_back(member("third"));for turn in 0..10000{let((state,receipt),work)=crate::test_effect::funded(grant,|e|{let result=active.as_mut().unwrap().advance(&queue[0],e).unwrap();(result,e.performed_work())});assert!(receipt.fits(grant));assert!(work<=2);if state==MemberInboundStep::Ready{break}assert_eq!(state,MemberInboundStep::Runnable);assert!(turn<9999);}
 let pointer=active.as_ref().unwrap().ready(&queue[0]).unwrap().unwrap() as *const _;for _ in 0..3{let(state,receipt)=crate::test_effect::funded(grant,|e|active.as_mut().unwrap().advance(&queue[0],e).unwrap());assert_eq!(state,MemberInboundStep::Ready);assert_eq!(receipt,Default::default());assert_eq!(active.as_ref().unwrap().ready(&queue[0]).unwrap().unwrap() as *const _,pointer);}
 assert!(crate::test_effect::funded(denied,|e|active.as_mut().unwrap().cancel(&queue[0],e).unwrap()).is_none());assert!(crate::test_effect::funded(grant,|e|active.as_mut().unwrap().cancel(&queue[0],e).unwrap()).is_some());assert_eq!(active.as_ref().unwrap().ready(&queue[0]).unwrap().unwrap() as *const _,pointer);assert_eq!(crate::test_effect::funded(grant,|e|active.as_mut().unwrap().advance(&queue[0],e).unwrap()).0,MemberInboundStep::Cancelled);
 assert_eq!(queue.len(),3);let demand=crate::backbone_retirement::ArtifactStoreBackboneRetirement::member_active_birth_demands();let mut close=observed(||crate::backbone_retirement::ArtifactStoreBackboneRetirement::admit_member_active(&mut active,&mut queue,fund(demand)).unwrap());for turn in 0..10000{if close.is_none(){break}let d=semio_framework_value::factory_ticket_demands(close.as_ref().unwrap(),4096).unwrap();crate::test_effect::funded(fund(d),|e|observed(||{let step=crate::test_effect::step(semio_framework_value::close_factory_ticket(&mut close,4096,e));((),step.progress())}));assert!(turn<9999);}
}

#[test]
fn exact_origin_travels_with_the_original_outbox_record() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️origin.json")).unwrap();
    let mut source = OriginalBackboneOutbox::default();
    let mut recipient = OriginalBackboneOutbox::default();
    for row in fixture["rows"].as_array().unwrap() {
        let origin = match row["origin"].as_str().unwrap() {
            "unscoped" => OriginalBackboneOrigin::Unscoped,
            "operation" => OriginalBackboneOrigin::Operation { operation: row["operation"].as_u64().unwrap(), admission_generation: row["admissionGeneration"].as_u64().unwrap(), binding: None },
            _ => panic!("unknown origin"),
        };
        let mut bytes = Some(OriginalBackboneMessageBytes::try_from_slice(row["text"].as_str().unwrap().as_bytes()).unwrap());
        loop {
            let demand = source.append_demands().unwrap();
            if source.can_append(fund(demand)).unwrap() { break; }
            crate::test_effect::funded(fund(demand), |effect| { source.reserve_step(effect).unwrap(); });
        }
        let demand = source.append_demands().unwrap();
        let mut denied = fund(demand);
        denied.maximum_items = 0;
        assert!(source.append_reserved(&mut bytes, origin, denied).unwrap().is_none());
        assert!(bytes.is_some());
        source.append_reserved(&mut bytes, origin, fund(demand)).unwrap().unwrap();
    }
    for row in fixture["rows"].as_array().unwrap() {
        let expected = match row["origin"].as_str().unwrap() {
            "unscoped" => OriginalBackboneOrigin::Unscoped,
            _ => OriginalBackboneOrigin::Operation { operation: row["operation"].as_u64().unwrap(), admission_generation: row["admissionGeneration"].as_u64().unwrap(), binding: None },
        };
        let original = source.front_record().unwrap();
        let pointer = original.bytes().retained_bytes().backing_ptr(0).unwrap();
        assert_eq!(original.origin(), expected);
        loop {
            let grant = fund(source.transfer_demands(&recipient).unwrap());
            let moved = crate::test_effect::funded(grant, |effect| source.transfer_step(&mut recipient, effect).unwrap().unwrap().0);
            if moved { break; }
        }
        let captured = recipient.front_record().unwrap();
        assert_eq!(captured.origin(), expected);
        assert_eq!(captured.bytes().retained_bytes().backing_ptr(0).unwrap(), pointer);
        assert_eq!(captured.bytes().to_vec_owner(), row["text"].as_str().unwrap().as_bytes());
        recipient.acknowledge_delivered(fund(recipient.acknowledgement_demands().unwrap())).unwrap().unwrap();
        while recipient.has_delivered_retirement() {
            let grant = fund(recipient.delivered_demands(4096).unwrap());
            crate::test_effect::funded(grant, |effect| { recipient.close_delivered_step(effect).ok().unwrap(); });
        }
    }
    for outbox in [&mut source, &mut recipient] {
        outbox.begin_close();
        while !outbox.terminal_is_empty() {
            let grant = fund(outbox.close_demands(4096).unwrap());
            crate::test_effect::funded(grant, |effect| { outbox.close_step(effect).ok().unwrap(); });
        }
    }
}
