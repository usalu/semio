//! 🧪️ One schema-issued caller proves original native pages survive paid aliases and terminal closure.

use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller, RetainedCloneGrant, RetainedCloneProgress};
use semio_ui_runtime::{UiNativeMeshResource, UiNativeResourceLoans, UiNativeResources};
use ui_scene::math::*;

struct Heap { requested_bytes: usize, released_bytes: usize }

fn observe_heap_allocations_on_this_thread<T>(operation: impl FnOnce() -> T) -> (T, Heap) {
    let (result, (requested_bytes, released_bytes)) = semio_framework_value_testing_allocator::observe_retirement_allocations(operation);
    (result, Heap { requested_bytes, released_bytes })
}

const TURN: RetainedCloneGrant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 4096, maximum_capacity_bytes: 1_048_576, maximum_release_bytes: 1_048_576, maximum_depth: 256 };

static MESH_AUTHORITY_SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn serial() -> std::sync::MutexGuard<'static, ()> { MESH_AUTHORITY_SERIAL.lock().unwrap_or_else(std::sync::PoisonError::into_inner) }

fn clock() -> Option<u64> { Some(1000) }

fn grant(value: &serde_json::Value) -> RetainedCloneGrant {
    RetainedCloneGrant { maximum_items: value["maximumItems"].as_u64().unwrap() as usize, maximum_copy_bytes: value["maximumCopyBytes"].as_u64().unwrap() as usize, maximum_capacity_bytes: value["maximumCapacityBytes"].as_u64().unwrap() as usize, maximum_release_bytes: value["maximumReleaseBytes"].as_u64().unwrap() as usize, maximum_depth: value["maximumDepth"].as_u64().unwrap() as usize }
}

fn paid<R>(caller: &mut OriginalJobFixtureCaller, run: impl FnOnce(RetainedCloneGrant) -> (R, RetainedCloneProgress)) -> R {
    caller.turn(TURN, |cx| {
        assert_eq!(cx.operation(), OperationId(941));
        assert_eq!(cx.generation(), Generation(17));
        assert!(!cx.should_yield());
        let ((result, receipt), heap) = observe_heap_allocations_on_this_thread(|| run(cx.retained_grant()));
        assert_eq!((receipt.retained_capacity_bytes, receipt.released_bytes), (heap.requested_bytes, heap.released_bytes));
        cx.consume_retained(receipt)?;
        if receipt != RetainedCloneProgress::default() { cx.consume_fuel(1); }
        Ok(result)
    }).unwrap()
}

fn paid_context<R>(caller: &mut OriginalJobFixtureCaller, run: impl FnOnce(&mut semio_framework_job::StepContext<'_>) -> Result<R, semio_framework_job::OriginalTurnFailure>) -> R {
    caller.turn(TURN, |cx| {
        let before = cx.retained_progress();
        let (result, heap) = observe_heap_allocations_on_this_thread(|| run(cx));
        let after = cx.retained_progress();
        assert_eq!((after.retained_capacity_bytes - before.retained_capacity_bytes, after.released_bytes - before.released_bytes), (heap.requested_bytes, heap.released_bytes));
        result
    }).unwrap()
}

#[test]
fn native_resource_owner_and_loan_bundle_preserve_original_pages_and_full_close() {
    let _serial = serial();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../🎬️scene/📐️math/📦️resource/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    let policy = &fixture["caller"];
    assert_eq!(TURN, grant(&policy["turn"]));
    assert_eq!(clock(), policy["clock"].as_u64());
    let stock = grant(&policy["stock"]);
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(policy["operation"].as_u64().unwrap()), Generation(policy["generation"].as_u64().unwrap()), stock, clock, policy["deadline"].as_u64().unwrap(), policy["fuel"].as_u64().unwrap());
    let token = paid(&mut caller, |grant| mesh3d_begin(17, 23, Mesh3dSchema::triangle_mesh(3, 3), grant).unwrap());
    loop { if paid(&mut caller, |grant| { let step = mesh3d_allocate_step(token, grant).unwrap(); (step.complete, step.progress) }) { break; } }
    let positions = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
    for position in positions { paid(&mut caller, |grant| { assert!(grant.maximum_copy_bytes >= 12); mesh3d_write_vec3(token, Mesh3dField::Positions, position).unwrap(); ((), RetainedCloneProgress { copied_items: 1, copied_bytes: 12, ..Default::default() }) }); }
    for _ in 0..3 { paid(&mut caller, |grant| { assert!(grant.maximum_copy_bytes >= 12); mesh3d_write_vec3(token, Mesh3dField::Normals, [0.0, 0.0, 1.0]).unwrap(); ((), RetainedCloneProgress { copied_items: 1, copied_bytes: 12, ..Default::default() }) }); }
    for index in 0..3 { paid(&mut caller, |grant| { assert!(grant.maximum_copy_bytes >= 4); mesh3d_write_u32(token, Mesh3dField::Indices, index).unwrap(); ((), RetainedCloneProgress { copied_items: 1, copied_bytes: 4, ..Default::default() }) }); }
    let lease = paid(&mut caller, |_| (mesh3d_seal(token).unwrap(), RetainedCloneProgress { copied_items: 1, ..Default::default() }));
    let original_page = lease.with_original_page(0, |page| page.as_ptr() as usize).unwrap();
    assert_eq!(lease.original_page_count().unwrap(), 1);
    let identity = Mesh3dResourceIdentity { operation: 941, generation: 17, revision: 23, cache_epoch: 1, source_slot: 0 };
    let mut source = Some(lease);
    let owner = paid(&mut caller, |grant| { let (owner, receipt) = Mesh3dResourceOwner::admit(&mut source, identity, grant).unwrap().unwrap(); (owner, receipt) });
    assert!(source.is_none());
    assert_eq!(mesh3d_begin_close(lease), Err(Mesh3dFault::Order));
    let mut surface = ui_contract::UiText::default();
    let mut mesh_key = ui_contract::UiText::default();
    for (text, target) in [("original-preview", &mut surface), ("original-native-source-with-an-incremental-key-longer-than-sixty-four-original-bytes", &mut mesh_key)] {
        for chunk in text.as_bytes().chunks(TURN.maximum_copy_bytes) {
            let text = std::str::from_utf8(chunk).unwrap();
            paid(&mut caller, |grant| { assert!(grant.maximum_copy_bytes >= text.len()); std::fmt::Write::write_str(target, text).unwrap(); ((), RetainedCloneProgress { copied_items: 1, copied_bytes: text.len(), ..Default::default() }) });
        }
    }
    let mut row = Some(paid(&mut caller, |_| (UiNativeMeshResource { surface, mesh_key, owner }, RetainedCloneProgress { copied_items: 1, ..Default::default() })));
    let mut resources = UiNativeResources::default();
    while resources.admission_demands().unwrap().capacity_bytes != 0 { paid(&mut caller, |grant| { let step = resources.admit_row(&mut row, grant).unwrap(); (step.complete, step.progress) }); }
    let demand=resources.admission_demands().unwrap();assert!(demand.copy_bytes>0);
    paid(&mut caller, |grant| { let denied=RetainedCloneGrant{maximum_copy_bytes:demand.copy_bytes-1,..grant};let step=resources.admit_row(&mut row,denied).unwrap();assert!(!step.complete);assert_eq!(step.progress,RetainedCloneProgress::default());((),step.progress) });assert!(row.is_some()&&resources.len()==0);
    while row.is_some() { paid(&mut caller, |grant| { let step = resources.admit_row(&mut row, grant).unwrap(); if step.complete{assert_eq!(step.progress.copied_bytes,demand.copy_bytes)} (step.complete, step.progress) }); }
    let mut first = UiNativeResourceLoans::default();
    while !first.capture_complete() {
        caller.turn(RetainedCloneGrant { maximum_copy_bytes: 0, ..TURN }, |cx| {
            let before = cx.retained_progress();
            let (step, heap) = observe_heap_allocations_on_this_thread(|| first.capture_step_on_original(&resources, cx));
            assert_eq!((heap.requested_bytes, heap.released_bytes), (0, 0));
            assert_eq!(cx.retained_progress(), before);
            assert!(!step?.unwrap_or(false));
            Ok(())
        }).unwrap();
        caller.turn(RetainedCloneGrant { maximum_capacity_bytes: 0, ..TURN }, |cx| {
            let before = cx.retained_progress();
            let (step, heap) = observe_heap_allocations_on_this_thread(|| first.capture_step_on_original(&resources, cx));
            assert_eq!(heap.requested_bytes, 0);
            assert_eq!(cx.retained_progress().retained_capacity_bytes - before.retained_capacity_bytes, 0);
            step?;
            Ok(())
        }).unwrap();
        if !first.capture_complete() { paid_context(&mut caller, |cx| { first.capture_step_on_original(&resources, cx)?; Ok(()) }); }
    }
    let mut prepared = UiNativeResourceLoans::default();
    while !prepared.capture_complete() { paid_context(&mut caller, |cx| { prepared.capture_step_on_original(&first, cx)?; Ok(()) }); }
    let descriptor = paid_context(&mut caller, |cx| first.describe_mesh_on_original(0, cx)).unwrap();
    assert_eq!(descriptor.geometry_bytes, 84);
    assert_eq!(descriptor.component_counts, [0; 3]);
    let transport: serde_json::Value = serde_json::from_str(include_str!("../📤️transport/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    let expected: Vec<u8> = transport["geometry"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u8).collect();
    let mut geometry = [0u8; 84];
    let mut offset = 0usize;
    while offset < geometry.len() {
        let chunk = paid_context(&mut caller, |cx| first.read_mesh_chunk_on_original(0, descriptor, semio_ui_runtime::UiNativeMeshChannel::Geometry, offset, &mut geometry[offset..], cx)).unwrap();
        assert!(chunk.bytes > 0 && chunk.bytes <= 64);
        offset += chunk.bytes;
    }
    assert_eq!(geometry.as_slice(), expected.as_slice());
    let original_geometry = geometry;
    paid_context(&mut caller, |cx| cx.with_original_work_loan(0, 1500, |same| {
        assert!(first.read_mesh_chunk_on_original(0, descriptor, semio_ui_runtime::UiNativeMeshChannel::Geometry, 0, &mut geometry, same)?.is_none());
        Ok(())
    }));
    assert_eq!(geometry, original_geometry);
    assert_eq!(first.row(0).unwrap().mesh_key.as_str(), resources.row(0).unwrap().mesh_key.as_str());
    assert_eq!(prepared.row(0).unwrap().loan.lease(), Some(lease));
    assert_eq!(prepared.row(0).unwrap().loan.lease().unwrap().with_original_page(0, |page| page.as_ptr() as usize).unwrap(), original_page);
    let before = caller.cumulative_receipt();
    caller.turn(TURN, |cx| cx.with_original_work_loan(0, 1500, |same| { let (step, heap) = observe_heap_allocations_on_this_thread(|| resources.close_step_on_original(same)); assert_eq!(heap.requested_bytes, 0); assert_eq!(heap.released_bytes, 0); assert_eq!(step.unwrap(), None); Ok(()) })).unwrap();
    assert_eq!(caller.cumulative_receipt(), before);
    paid_context(&mut caller, |cx| { assert_eq!(resources.close_step_on_original(cx)?, Some(false)); Ok(()) });
    let before = caller.cumulative_receipt();
    caller.turn(TURN, |cx| { let (step, heap) = observe_heap_allocations_on_this_thread(|| resources.close_step_on_original(cx)); assert_eq!(heap.requested_bytes, 0); assert_eq!(heap.released_bytes, 0); assert_eq!(step.unwrap(), Some(false)); Ok(()) }).unwrap();
    assert_eq!(caller.cumulative_receipt(), before);
    assert_eq!(prepared.row(0).unwrap().loan.loan(TURN).unwrap_err(), Mesh3dFault::Closing);
    caller.cancel().cancel();
    for _ in 0..4096 {
        if first.terminal_is_empty() { break; }
        caller.turn(RetainedCloneGrant { maximum_release_bytes: 0, ..TURN }, |cx| {
            let before = cx.retained_progress();
            let (step, heap) = observe_heap_allocations_on_this_thread(|| first.close_step_on_original(cx));
            assert_eq!(heap.released_bytes, 0);
            assert_eq!(cx.retained_progress().released_bytes - before.released_bytes, 0);
            step?;
            Ok(())
        }).unwrap();
        if !first.terminal_is_empty() { paid_context(&mut caller, |cx| { first.close_step_on_original(cx)?; Ok(()) }); }
    }
    assert!(first.terminal_is_empty());
    assert_eq!(lease.with_original_page(0, |page| page.as_ptr() as usize).unwrap(), original_page);
    for _ in 0..4096 { if prepared.terminal_is_empty() { break; } paid_context(&mut caller, |cx| { prepared.close_step_on_original(cx)?; Ok(()) }); }
    assert!(prepared.terminal_is_empty());
    for _ in 0..4096 { if resources.row(0).is_some_and(|row| row.owner.terminal_is_empty()) { break; } paid_context(&mut caller, |cx| { resources.close_step_on_original(cx)?; Ok(()) }); }
    assert!(resources.row(0).is_some_and(|row| row.owner.terminal_is_empty()));let demand=resources.close_demands(TURN.maximum_copy_bytes).unwrap();assert!(demand.copy_bytes>0);
    paid(&mut caller,|grant|{let denied=RetainedCloneGrant{maximum_copy_bytes:demand.copy_bytes-1,..grant};let step=resources.close_step(denied).unwrap();assert!(!step.complete);assert_eq!(step.progress,RetainedCloneProgress::default());((),step.progress)});assert_eq!(resources.len(),1);
    for _ in 0..4096 { if resources.terminal_is_empty() { break; } paid_context(&mut caller, |cx| { resources.close_step_on_original(cx)?; Ok(()) }); }
    assert!(resources.terminal_is_empty());
    assert!(mesh3d_terminal_is_empty(lease));
    let spent = caller.cumulative_receipt();
    let roots = caller.born_bytes();
    assert_eq!(spent.retained_capacity_bytes - roots, spent.released_bytes);
    let (_, heap) = observe_heap_allocations_on_this_thread(|| drop((first, prepared, resources, row, source)));
    assert_eq!((heap.requested_bytes, heap.released_bytes), (0, 0));
    caller.retire(TURN);
}

#[test]
fn native_mesh_receiver_same_canonical_pages_all_labels_and_paid_destination_close(){
    let _serial = serial();
 let fixture:serde_json::Value=serde_json::from_str(include_str!("../../../../🎬️scene/📐️math/📦️resource/📥️receiving/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();let root:serde_json::Value=serde_json::from_str(include_str!("../../../../🎬️scene/📐️math/📦️resource/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();let policy=&root["caller"];let mut caller=OriginalJobFixtureCaller::admit(OperationId(941),Generation(17),grant(&policy["stock"]),clock,policy["deadline"].as_u64().unwrap(),policy["fuel"].as_u64().unwrap());let raw:Vec<u8>=fixture["geometry"].as_array().unwrap().iter().map(|byte|byte.as_u64().unwrap()as u8).collect();let pointer=raw.as_ptr();let identity=Mesh3dResourceIdentity{operation:941,generation:17,revision:23,cache_epoch:2,source_slot:1};let schema=Mesh3dSchema{vertices:3,indices:3,face_ids:1,vertex_ids:3,edges:1,edge_ids:1, edge_vertex_ids: 0,uvs:0,colors:0,surface_uvs:[0;4],tangents:0};
 let(zero,heap)=observe_heap_allocations_on_this_thread(||Mesh3dResourceReceiving::admit(identity,schema,[2;3],raw.len(),RetainedCloneGrant{maximum_items:0,..TURN}));assert!(zero.unwrap().is_none());assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));let mut receiver=paid(&mut caller,|grant|Mesh3dResourceReceiving::admit(identity,schema,[2;3],raw.len(),grant).unwrap().unwrap());
 for turn in 0..10000{if receiver.is_ready(){break}let progress=paid(&mut caller,|grant|{let progress=receiver.advance(grant).unwrap();(progress,progress)});if progress==RetainedCloneProgress::default(){if let Some((domain,group,offset))=receiver.label_frontier(){let label=fixture["labels"][domain][group].as_str().unwrap().as_bytes();paid(&mut caller,|grant|{let step=receiver.receive_label(domain,group,offset,label.len(),&label[offset..],grant).unwrap();((),step.progress)});}else{let offset=receiver.geometry_offset();paid(&mut caller,|grant|{let step=receiver.receive_geometry(offset,&raw[offset..],grant).unwrap();((),step.progress)});}}assert_eq!(raw.as_ptr(),pointer);assert!(turn+1<10000)}assert!(receiver.is_ready());let mut owner=paid(&mut caller,|grant|receiver.take_ready(grant).unwrap());assert!(receiver.terminal_is_empty());let(_,heap)=observe_heap_allocations_on_this_thread(||drop(receiver));assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));let lease=owner.lease().unwrap();let received=lease.with_original_page(0,|page|page.to_vec()).unwrap();assert_eq!(received,raw);assert_eq!(lease.original_component_counts().unwrap(),[2;3]);for domain in 0..3{for group in 0..2{lease.with_original_component_label(domain,group,|label|assert_eq!(label,fixture["labels"][domain][group].as_str().unwrap())).unwrap()}}assert_eq!(lease.component_label(Mesh3dField::FaceIds,0).unwrap(),Some(9001));assert_eq!(lease.component_label(Mesh3dField::EdgeIds,0).unwrap(),Some(8001));assert_eq!(lease.component_label(Mesh3dField::VertexIds,0).unwrap(),Some(7001));for turn in 0..10000{if owner.terminal_is_empty(){break}paid(&mut caller,|grant|{let step=owner.close_step(grant).unwrap();((),step.progress)});assert!(turn+1<10000)}assert!(owner.terminal_is_empty());let(_,heap)=observe_heap_allocations_on_this_thread(||drop(owner));assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));caller.retire(TURN);
}

#[test]
fn native_mesh_receiver_cancelled_ready_destination_cannot_escape_its_paid_close(){
    let _serial = serial();
 let law:serde_json::Value=serde_json::from_str(include_str!("../../../../🎬️scene/📐️math/📦️resource/📥️receiving/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();let root:serde_json::Value=serde_json::from_str(include_str!("../../../../🎬️scene/📐️math/📦️resource/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();let policy=&root["caller"];let mut caller=OriginalJobFixtureCaller::admit(OperationId(941),Generation(17),grant(&policy["stock"]),clock,policy["deadline"].as_u64().unwrap(),policy["fuel"].as_u64().unwrap());let raw:Vec<u8>=law["geometry"].as_array().unwrap()[..84].iter().map(|byte|byte.as_u64().unwrap()as u8).collect();let identity=Mesh3dResourceIdentity{operation:941,generation:17,revision:24,cache_epoch:3,source_slot:2};let mut receiver=paid(&mut caller,|grant|Mesh3dResourceReceiving::admit(identity,Mesh3dSchema::triangle_mesh(3,3),[0;3],raw.len(),grant).unwrap().unwrap());for turn in 0..10000{if receiver.is_ready(){break}let progress=paid(&mut caller,|grant|{let progress=receiver.advance(grant).unwrap();(progress,progress)});if progress==RetainedCloneProgress::default(){let offset=receiver.geometry_offset();paid(&mut caller,|grant|{let step=receiver.receive_geometry(offset,&raw[offset..],grant).unwrap();((),step.progress)});}assert!(turn+1<10000)}assert!(receiver.is_ready());let(zero,heap)=observe_heap_allocations_on_this_thread(||receiver.close_step(RetainedCloneGrant{maximum_items:0,..TURN}));assert_eq!(zero.unwrap().progress,RetainedCloneProgress::default());assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));assert!(receiver.is_ready());paid(&mut caller,|grant|{let step=receiver.close_step(grant).unwrap();((),step.progress)});assert!(!receiver.is_ready());assert!(receiver.take_ready(TURN).is_none());for turn in 0..10000{if receiver.terminal_is_empty(){break}paid(&mut caller,|grant|{let step=receiver.close_step(grant).unwrap();((),step.progress)});assert!(turn+1<10000)}assert!(receiver.terminal_is_empty());let(_,heap)=observe_heap_allocations_on_this_thread(||drop(receiver));assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));caller.retire(TURN);
}

#[test]
fn native_mesh_message_fixed_windows_bind_patch_resource_and_original_donor_before_lifting(){
    let _serial = serial();
 use semio_ui_runtime_presentation::{UiNativeMeshPatchIdentity,UiNativeMeshMessageBinding,UiNativeMeshMessage,UiNativeMeshMessageContent,UiNativeMeshDescriptor,UiNativeMeshMessageWriting,UiNativeMeshMessageReceiving,UI_NATIVE_MESH_MESSAGE_BYTES};
 let corpus:serde_json::Value=serde_json::from_str(include_str!("../📤️transport/📨️message/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();let root:serde_json::Value=serde_json::from_str(include_str!("../../../../🎬️scene/📐️math/📦️resource/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();let policy=&root["caller"];let binding=&corpus["binding"];let field=|index:usize|binding[index].as_u64().unwrap();let id=Mesh3dResourceIdentity{operation:field(6),generation:field(7),revision:field(8),cache_epoch:field(9),source_slot:field(10)as usize};let data=&corpus["descriptor"];let count=|index:usize|data[index].as_u64().unwrap()as u32;let descriptor=UiNativeMeshDescriptor{identity:id,geometry_bytes:count(0)as usize,component_counts:[count(1)as usize,count(2)as usize,count(3)as usize],schema:Mesh3dSchema{vertices:count(4),indices:count(5),face_ids:count(6),vertex_ids:count(7),edges:count(8),edge_ids:count(9), edge_vertex_ids: 0,uvs:count(10),colors:count(11),surface_uvs:[count(12),count(13),count(14),count(15)],tangents:count(16)}};let source=UiNativeMeshMessage{binding:UiNativeMeshMessageBinding{patch:UiNativeMeshPatchIdentity{activation_generation:field(0),instance_id:field(1)as u32,guest_lifetime:field(2),patch_sequence:field(3),revision:field(4)},resource_ordinal:field(5)as usize,source:id},sequence:field(11),content:UiNativeMeshMessageContent::Descriptor{descriptor,surface_bytes:count(17)as usize,mesh_key_bytes:count(18)as usize}};
 let mut caller=OriginalJobFixtureCaller::admit(OperationId(941),Generation(17),grant(&policy["stock"]),clock,policy["deadline"].as_u64().unwrap(),policy["fuel"].as_u64().unwrap());let mut writing=paid(&mut caller,|grant|UiNativeMeshMessageWriting::admit(source,grant).unwrap().unwrap());let mut wire=[0u8;UI_NATIVE_MESH_MESSAGE_BYTES];let pointer=wire.as_ptr();let mut page=[0u8;64];for cut in 0..6{let offset=writing.offset();let before=caller.cumulative_receipt();paid(&mut caller,|grant|{let result=writing.copy_window_step(&mut page,RetainedCloneGrant{maximum_items:0,..grant});assert_eq!(result.0,0);assert_eq!(writing.offset(),offset);((),result.1)});assert_eq!(caller.cumulative_receipt(),before);let length=paid(&mut caller,|grant|writing.copy_window_step(&mut page,grant));wire[offset..offset+length].copy_from_slice(&page[..length]);assert_eq!(length,if cut==5{48}else{64});}assert!(writing.complete());assert!(UiNativeMeshMessage::is_mesh_message(&wire));let mut receiving=UiNativeMeshMessageReceiving::default();let before=caller.cumulative_receipt();paid(&mut caller,|grant|{let result=receiving.receive_step(&wire,RetainedCloneGrant{maximum_copy_bytes:63,..grant}).unwrap();assert!(result.0.is_none());((),result.1)});assert_eq!(caller.cumulative_receipt(),before);assert_eq!(receiving.offset(),0);let received=loop{if let Some(message)=paid(&mut caller,|grant|receiving.receive_step(&wire,grant).unwrap()){break message}assert_eq!(wire.as_ptr(),pointer)};assert_eq!(received,source);assert_ne!(received.binding.resource_ordinal,received.binding.source.source_slot);let mut malformed=source.canonical_words().unwrap();malformed[14]=1;assert_eq!(UiNativeMeshMessage::from_canonical_words(malformed),Err(Mesh3dFault::Schema));assert_eq!(observe_heap_allocations_on_this_thread(||drop((writing,receiving))).1.released_bytes,0);caller.retire(TURN);
}

#[test]
fn native_mesh_message_receiver_preserves_whole_donor_and_returns_source_with_live_destination(){
    let _serial = serial();
 use semio_ui_runtime_presentation::{UiNativeMeshPatchIdentity,UiNativeMeshMessageBinding,UiNativeMeshMessage,UiNativeMeshMessageContent,UiNativeMeshDescriptor,UiNativeMeshChannel,UiNativeMeshReceiving};
 let law:serde_json::Value=serde_json::from_str(include_str!("../../../../🎬️scene/📐️math/📦️resource/📥️receiving/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();let root:serde_json::Value=serde_json::from_str(include_str!("../../../../🎬️scene/📐️math/📦️resource/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();let policy=&root["caller"];let mut caller=OriginalJobFixtureCaller::admit(OperationId(941),Generation(17),grant(&policy["stock"]),clock,policy["deadline"].as_u64().unwrap(),policy["fuel"].as_u64().unwrap());let raw:Vec<u8>=law["geometry"].as_array().unwrap().iter().map(|byte|byte.as_u64().unwrap()as u8).collect();let identity=Mesh3dResourceIdentity{operation:941,generation:17,revision:23,cache_epoch:8,source_slot:7};let schema=Mesh3dSchema{vertices:3,indices:3,face_ids:1,vertex_ids:3,edges:1,edge_ids:1, edge_vertex_ids: 0,uvs:0,colors:0,surface_uvs:[0;4],tangents:0};let binding=UiNativeMeshMessageBinding{patch:UiNativeMeshPatchIdentity{activation_generation:17,instance_id:3,guest_lifetime:11,patch_sequence:19,revision:29},resource_ordinal:2,source:identity};let surface="native:surface";let key="solid:α";let descriptor=UiNativeMeshDescriptor{identity,schema,geometry_bytes:raw.len(),component_counts:[2;3]};let first=UiNativeMeshMessage{binding,sequence:1,content:UiNativeMeshMessageContent::Descriptor{descriptor,surface_bytes:surface.len(),mesh_key_bytes:key.len()}};let mut receiving=None;paid_context(&mut caller,|cx|{receiving=UiNativeMeshReceiving::admit(first,cx)?;Ok(())});let mut receiving=receiving.unwrap();let mut sequence=1u64;
 let mut feed=|content:UiNativeMeshMessageContent,receiving:&mut UiNativeMeshReceiving,caller:&mut OriginalJobFixtureCaller|{let original=UiNativeMeshMessage{binding,sequence,content};let mut donor=Some(original);let before=caller.cumulative_receipt();caller.turn(TURN,|cx|cx.with_retained_loan(RetainedCloneGrant{maximum_items:0,..TURN},|same|{assert!(!receiving.receive_step(&mut donor,same)?);Ok(())})).unwrap();assert_eq!(caller.cumulative_receipt(),before);assert_eq!(donor,Some(original));for turn in 0..10000{if donor.is_none(){break}paid_context(caller,|cx|{receiving.receive_step(&mut donor,cx)?;Ok(())});assert!(donor.is_none()||donor==Some(original));assert!(turn+1<10000)}assert!(donor.is_none());sequence+=1;};
 feed(first.content,&mut receiving,&mut caller);for(channel,text)in[(UiNativeMeshChannel::Surface,surface.as_bytes()),(UiNativeMeshChannel::MeshKey,key.as_bytes()),(UiNativeMeshChannel::Geometry,raw.as_slice())]{for(offset,window)in text.chunks(64).enumerate(){let mut bytes=[0;64];bytes[..window.len()].copy_from_slice(window);feed(UiNativeMeshMessageContent::Window{channel,offset:offset*64,total_bytes:text.len(),bytes,length:window.len()},&mut receiving,&mut caller)}}for domain in 0..3{for group in 0..2{let text=law["labels"][domain][group].as_str().unwrap().as_bytes();for(offset,window)in text.chunks(64).enumerate(){let mut bytes=[0;64];bytes[..window.len()].copy_from_slice(window);feed(UiNativeMeshMessageContent::Window{channel:UiNativeMeshChannel::ComponentLabel{domain,group},offset:offset*64,total_bytes:text.len(),bytes,length:window.len()},&mut receiving,&mut caller)}}}feed(UiNativeMeshMessageContent::ResourceComplete,&mut receiving,&mut caller);assert!(receiving.is_complete());assert_eq!(receiving.destination().unwrap().surface.as_str(),surface);assert_eq!(receiving.destination().unwrap().mesh_key.as_str(),key);let mut displayed=paid(&mut caller,|grant|receiving.destination().unwrap().owner.loan(grant).unwrap().unwrap());let lease=displayed.lease().unwrap();assert_eq!(lease.with_original_page(0,|page|page.to_vec()).unwrap(),raw);for domain in 0..3{for group in 0..2{lease.with_original_component_label(domain,group,|text|assert_eq!(text,law["labels"][domain][group].as_str().unwrap())).unwrap()}}for _ in 0..16{if receiving.source_is_returned(){break}paid_context(&mut caller,|cx|{receiving.return_source_step(cx)?;Ok(())});}assert!(receiving.source_is_returned());assert!(receiving.destination().is_some());assert_eq!(displayed.lease().unwrap(),lease);assert_eq!(lease.with_original_page(0,|page|page.len()).unwrap(),raw.len());paid(&mut caller,|grant|{let step=displayed.return_step(grant).unwrap();((),step.progress)});assert!(displayed.terminal_is_empty());for turn in 0..10000{if receiving.terminal_is_empty(){break}paid_context(&mut caller,|cx|{receiving.close_step(cx)?;Ok(())});assert!(turn+1<10000)}assert!(receiving.terminal_is_empty());let(_,heap)=observe_heap_allocations_on_this_thread(||drop((displayed,receiving)));assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));caller.retire(TURN);
}

#[test]
fn native_resource_backing_funded_reservation_and_original_return(){
 let _serial=serial();let fixture:serde_json::Value=serde_json::from_str(include_str!("../../../../🎬️scene/📐️math/📦️resource/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();let policy=&fixture["caller"];let stock=grant(&policy["stock"]);let mut caller=OriginalJobFixtureCaller::admit(OperationId(policy["operation"].as_u64().unwrap()),Generation(policy["generation"].as_u64().unwrap()),stock,clock,policy["deadline"].as_u64().unwrap(),policy["fuel"].as_u64().unwrap());caller.retain_dispatch().unwrap();
 let mut rows=ui_contract::UiFixedList::<UiNativeMeshResource,{ui_scene::math::MESH3D_AUTHORITY_CAPACITY}>::default();let original=caller.turn(TURN,|cx|Ok(cx.original_source_turn_identity())).unwrap();assert!(original.is_some());let denied=RetainedCloneGrant{maximum_capacity_bytes:0,..TURN};
 caller.turn(denied,|cx|{let (result,heap)=observe_heap_allocations_on_this_thread(||cx.with_original_source_effect(cx.retained_grant(),|_,effect|rows.try_reserve_one_funded(effect)));assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));if let Some((turn,_))=result?{assert!(matches!(turn.result,Ok(ui_contract::PagedListReservationOutcome::Denied)));assert_eq!(turn.work,0)}Ok(())}).unwrap();assert_eq!(rows.allocated_bytes(),0);
 for _ in 0..4096{if rows.has_reserved_slot(){break}paid_context(&mut caller,|cx|{assert_eq!(cx.original_source_turn_identity(),original);let Some((turn,_))=cx.with_original_source_effect(cx.retained_grant(),|_,effect|rows.try_reserve_one_funded(effect))? else{return Ok(())};let progress=match turn.result.expect("funded page admission"){ui_contract::PagedListReservationOutcome::Denied=>RetainedCloneProgress::default(),ui_contract::PagedListReservationOutcome::Ready(progress)=>progress};semio_framework_job::receive_original_retained_work(cx,semio_framework_value::RetainedWorkOutcome{result:Ok::<_,semio_framework_value::ValueError>(semio_framework_value::RetainedCloneStep::Progress(progress)),work:turn.work})?;Ok(())});}assert!(rows.has_reserved_slot());assert!(rows.allocated_bytes()>0);caller.cancel().cancel();
 for _ in 0..4096{if rows.terminal_is_empty(){break}paid_context(&mut caller,|cx|cx.with_original_retirement(|cx|{assert_eq!(cx.original_source_turn_identity(),original);let Some((turn,_))=cx.with_original_source_effect(cx.retained_grant(),|_,effect|rows.release_empty_page(effect))? else{return Ok(())};let progress=match turn.result.expect("funded page return"){ui_contract::PagedListReleaseOutcome::Denied=>RetainedCloneProgress::default(),ui_contract::PagedListReleaseOutcome::Ready(progress)=>RetainedCloneProgress{copied_items:usize::from(progress.progressed),copied_bytes:progress.placed_bytes,released_bytes:progress.released_allocation_bytes,..Default::default()}};semio_framework_job::receive_original_retained_work(cx,semio_framework_value::RetainedWorkOutcome{result:Ok::<_,semio_framework_value::ValueError>(semio_framework_value::RetainedCloneStep::Progress(progress)),work:turn.work})?;Ok(())}));}assert!(rows.terminal_is_empty());caller.retire(stock);
}

#[test]
fn native_resource_source_lease_owns_real_row_until_original_return(){
 let _serial=serial();let fixture:serde_json::Value=serde_json::from_str(include_str!("../../../../🎬️scene/📐️math/📦️resource/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();let policy=&fixture["caller"];let stock=grant(&policy["stock"]);let mut caller=OriginalJobFixtureCaller::admit(OperationId(941),Generation(17),stock,clock,policy["deadline"].as_u64().unwrap(),policy["fuel"].as_u64().unwrap());caller.retain_dispatch().unwrap();
 let token=paid(&mut caller,|grant|mesh3d_begin(17,23,Mesh3dSchema::triangle_mesh(3,3),grant).unwrap());for _ in 0..4096{if paid(&mut caller,|grant|{let step=mesh3d_allocate_step(token,grant).unwrap();(step.complete,step.progress)}){break}}
 for position in [[0.,0.,0.],[1.,0.,0.],[0.,1.,0.]]{paid(&mut caller,|_|{mesh3d_write_vec3(token,Mesh3dField::Positions,position).unwrap();((),RetainedCloneProgress{copied_items:1,copied_bytes:12,..Default::default()})})}for _ in 0..3{paid(&mut caller,|_|{mesh3d_write_vec3(token,Mesh3dField::Normals,[0.,0.,1.]).unwrap();((),RetainedCloneProgress{copied_items:1,copied_bytes:12,..Default::default()})})}for index in 0..3{paid(&mut caller,|_|{mesh3d_write_u32(token,Mesh3dField::Indices,index).unwrap();((),RetainedCloneProgress{copied_items:1,copied_bytes:4,..Default::default()})})}
 let lease=paid(&mut caller,|_|(mesh3d_seal(token).unwrap(),RetainedCloneProgress{copied_items:1,..Default::default()}));let expected=Mesh3dResourceIdentity{operation:941,generation:17,revision:23,cache_epoch:1,source_slot:0};let mut donor=Some(lease);let owner=paid(&mut caller,|grant|{let (owner,progress)=Mesh3dResourceOwner::admit(&mut donor,expected,grant).unwrap().unwrap();(owner,progress)});let mut row=Some(UiNativeMeshResource{surface:ui_contract::UiText::try_from_str("actual-window").unwrap(),mesh_key:ui_contract::UiText::try_from_str("ifc-5-2").unwrap(),owner});
 let mut custody=None;let denied=RetainedCloneGrant{maximum_items:0,..TURN};caller.turn(denied,|cx|{assert!(!semio_ui_runtime::OriginalUiNativeResourcesLease::begin(&mut custody,cx)?);Ok(())}).unwrap();assert!(custody.is_none());paid_context(&mut caller,|cx|{assert!(semio_ui_runtime::OriginalUiNativeResourcesLease::begin(&mut custody,cx)?);Ok(())});let mut custody=custody.unwrap();
 for _ in 0..4096{if paid_context(&mut caller,|cx|custody.admit_source(cx)){break}}assert!(paid_context(&mut caller,|cx|Ok(custody.resources(cx)?.is_some())));
 let mut foreign=OriginalJobFixtureCaller::admit(OperationId(941),Generation(17),stock,clock,policy["deadline"].as_u64().unwrap(),policy["fuel"].as_u64().unwrap());foreign.retain_dispatch().unwrap();assert!(foreign.turn(TURN,|cx|custody.reserve(cx)).is_err());let mut denied_loans=UiNativeResourceLoans::default();assert!(foreign.turn(TURN,|cx|custody.capture_loans_step(&mut denied_loans,cx)).is_err());assert!(denied_loans.terminal_is_empty());foreign.retire(stock);
 let no_capacity=RetainedCloneGrant{maximum_capacity_bytes:0,..TURN};caller.turn(no_capacity,|cx|{assert!(!custody.reserve(cx)?);Ok(())}).unwrap();assert!(row.is_some());paid_context(&mut caller,|cx|cx.with_original_work_loan(0,1500,|same|{assert!(!custody.reserve(same)?);Ok(())}));for _ in 0..4096{if paid_context(&mut caller,|cx|custody.reserve(cx)){break}}
 let mut wrong=expected;wrong.revision^=1;assert!(caller.turn(TURN,|cx|custody.admit_row(&mut row,wrong,cx)).is_err());assert!(row.is_some());let no_copy=RetainedCloneGrant{maximum_copy_bytes:0,..TURN};caller.turn(no_copy,|cx|{assert!(!custody.admit_row(&mut row,expected,cx)?);Ok(())}).unwrap();assert!(row.is_some());for _ in 0..4096{if paid_context(&mut caller,|cx|custody.admit_row(&mut row,expected,cx)){break}}assert!(row.is_none());assert_eq!(custody.identity(),Some(expected));paid_context(&mut caller,|cx|{assert_eq!(custody.resources(cx)?.unwrap().len(),1);Ok(())});
 let mut source=Some(custody);let mut target=None;caller.turn(denied,|cx|{assert!(!semio_ui_runtime::OriginalUiNativeResourcesLease::transfer(&mut source,&mut target,cx)?);Ok(())}).unwrap();assert!(source.is_some()&&target.is_none());paid_context(&mut caller,|cx|{assert!(semio_ui_runtime::OriginalUiNativeResourcesLease::transfer(&mut source,&mut target,cx)?);Ok(())});assert!(source.is_none());let mut custody=target.unwrap();
 let mut loans=UiNativeResourceLoans::default();caller.turn(no_copy,|cx|{assert!(custody.capture_loans_step(&mut loans,cx)?.is_none());Ok(())}).unwrap();assert!(loans.terminal_is_empty());for _ in 0..4096{if loans.capture_complete(){break}paid_context(&mut caller,|cx|{custody.capture_loans_step(&mut loans,cx)?;Ok(())});}assert!(loans.capture_complete());assert_eq!(loans.row(0).unwrap().loan.identity(),expected);assert!(caller.turn(TURN,|cx|custody.reserve(cx)).is_err());assert!(caller.turn(TURN,|cx|custody.capture_loans_step(&mut loans,cx)).is_err());
 caller.cancel().cancel();for _ in 0..8{paid_context(&mut caller,|cx|custody.close(cx));}assert!(!custody.terminal_is_empty());assert!(!mesh3d_terminal_is_empty(lease));for _ in 0..4096{if loans.terminal_is_empty(){break}paid_context(&mut caller,|cx|{loans.close_step_on_original(cx)?;Ok(())});}assert!(loans.terminal_is_empty());for _ in 0..4096{if custody.terminal_is_empty(){break}paid_context(&mut caller,|cx|custody.close(cx));}assert!(custody.terminal_is_empty());assert!(mesh3d_terminal_is_empty(lease));drop((custody,loans));caller.retire(stock);
}
