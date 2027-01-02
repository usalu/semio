use semio_os_infinite::world::{World3dBuildContext,WorldCursorWakeAuthority};
use semio_framework_job::{StepContext,StepBudget,OperationId,Generation,CancelToken};
use semio_framework_value::RetainedCloneGrant;
use semio_framework_trace::observe_heap_allocations_on_this_thread as observed;
const NATIVE_TURN:RetainedCloneGrant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:64,maximum_capacity_bytes:1048576,maximum_release_bytes:1048576,maximum_depth:256};
fn retire_all(caller:&mut semio_framework_job::OriginalJobFixtureCaller){for turn in 0..4096{if caller.terminal_is_empty(){return}caller.retire_step(NATIVE_TURN).unwrap();assert!(turn<4095,"caller retirement never became terminal")}}
fn native_clock()->Option<u64>{Some(1000)}
fn native_paid<R>(caller:&mut semio_framework_job::OriginalJobFixtureCaller,run:impl FnOnce(RetainedCloneGrant)->(R,semio_framework_value::RetainedCloneProgress))->R{caller.turn(NATIVE_TURN,|cx|{let((value,receipt),heap)=observed(||run(cx.retained_grant()));assert_eq!((heap.requested_bytes,heap.released_bytes),(receipt.retained_capacity_bytes,receipt.released_bytes));cx.consume_retained(receipt)?;if receipt.copied_items!=0{cx.consume_fuel(1);}Ok(value)}).unwrap()}

fn native_triangle_owner(caller:&mut semio_framework_job::OriginalJobFixtureCaller,identity:ui_scene::math::Mesh3dResourceIdentity)->ui_scene::math::Mesh3dResourceOwner{
 use ui_scene::math::{Mesh3dSchema, Mesh3dField, mesh3d_begin, mesh3d_allocate_step, mesh3d_write_vec3, mesh3d_write_u32, mesh3d_seal};
 let token=native_paid(caller,|grant|mesh3d_begin(identity.generation,identity.revision,Mesh3dSchema::triangle_mesh(3,3),grant).unwrap());for turn in 0..4096{if native_paid(caller,|grant|{let step=mesh3d_allocate_step(token,grant).unwrap();(step.complete,step.progress)}){break}assert!(turn<4095,"mesh allocation never completed")}
 for position in [[0.0,0.0,0.0],[1.0,0.0,0.0],[0.0,1.0,0.0]]{native_paid(caller,|_|{mesh3d_write_vec3(token,Mesh3dField::Positions,position).unwrap();((),semio_framework_value::RetainedCloneProgress{copied_items:1,copied_bytes:12,..Default::default()})});}for _ in 0..3{native_paid(caller,|_|{mesh3d_write_vec3(token,Mesh3dField::Normals,[0.0,0.0,1.0]).unwrap();((),semio_framework_value::RetainedCloneProgress{copied_items:1,copied_bytes:12,..Default::default()})});}for index in 0..3{native_paid(caller,|_|{mesh3d_write_u32(token,Mesh3dField::Indices,index).unwrap();((),semio_framework_value::RetainedCloneProgress{copied_items:1,copied_bytes:4,..Default::default()})});}
 let mut source=Some(native_paid(caller,|_|(mesh3d_seal(token).unwrap(),semio_framework_value::RetainedCloneProgress{copied_items:1,..Default::default()})));native_paid(caller,|grant|ui_scene::math::Mesh3dResourceOwner::admit(&mut source,identity,grant).unwrap().unwrap())
}

#[test]
fn original_native_world_source_borrows_same_pages_and_requires_exact_gpu_return_before_owner_close(){
 use ui_scene::math::mesh3d_terminal_is_empty;use ui_gpu::MeshGpuTable;
 use ui_scene::math::Mesh3dResourceIdentity;
 use semio_os_infinite::world::{World3dState,world3d_admit_native_mesh_step,world3d_close_native_mesh_step};
 let law:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();let native=&law["nativeSource"];let id=&native["identity"];
 let identity=Mesh3dResourceIdentity{operation:id["operation"].as_u64().unwrap(),generation:id["generation"].as_u64().unwrap(),revision:id["revision"].as_u64().unwrap(),cache_epoch:id["cacheEpoch"].as_u64().unwrap(),source_slot:id["sourceSlot"].as_u64().unwrap()as usize};
 let stock=RetainedCloneGrant{maximum_items:65536,maximum_copy_bytes:16777216,maximum_capacity_bytes:16777216,maximum_release_bytes:16777216,maximum_depth:256};let mut caller=semio_framework_job::OriginalJobFixtureCaller::admit(OperationId(identity.operation),Generation(identity.generation),stock,native_clock,2000,65536);
 let owner=native_triangle_owner(&mut caller,identity);let lease=owner.lease().unwrap();let page=lease.with_original_page(0,|page|page.as_ptr()as usize).unwrap();
 let mut surface=semio_ui_contract::UiText::default();let mut key=semio_ui_contract::UiText::default();for(value,target)in[(native["surface"].as_str().unwrap(),&mut surface),(native["meshKey"].as_str().unwrap(),&mut key)]{for bytes in value.as_bytes().chunks(64){native_paid(&mut caller,|_|{std::fmt::Write::write_str(target,std::str::from_utf8(bytes).unwrap()).unwrap();((),semio_framework_value::RetainedCloneProgress{copied_items:1,copied_bytes:bytes.len(),..Default::default()})});}}
 let receipt=semio_framework::kernel::ActorUiPatchReceipt{lifetime:semio_framework::kernel::ActorInstanceLifetime{activation_generation:17,instance_id:3,guest_lifetime:11},patch_sequence:19};let revision=semio_ui_contract::UiRevision(29);let ordinal=2;assert_ne!(ordinal,identity.source_slot);
 let mut row=Some(semio_ui_runtime::UiNativeMeshResource{surface,mesh_key:key,owner});let mut world=World3dState::request_owned(native["surface"].as_str().unwrap().to_owned(),String::new(),1);let before=caller.cumulative_receipt();native_paid(&mut caller,|grant|{let result=world3d_admit_native_mesh_step(&mut world.session, &mut world.interaction, &mut world.scene,&mut row,receipt,revision,ordinal,RetainedCloneGrant{maximum_items:0,..grant}).unwrap();assert!(!result.0);result});assert_eq!(before,caller.cumulative_receipt());
 for turn in 0..4096{if native_paid(&mut caller,|grant|world3d_admit_native_mesh_step(&mut world.session, &mut world.interaction, &mut world.scene,&mut row,receipt,revision,ordinal,grant).unwrap()){break}assert!(turn<4095);}
 assert!(row.is_some());assert_eq!(world.mesh_lease(native["meshKey"].as_str().unwrap()),Some(lease));assert_eq!(lease.with_original_page(0,|page|page.as_ptr()as usize).unwrap(),page);
 let owner=row.as_mut().unwrap();native_paid(&mut caller,|grant|{let step=owner.owner.close_step(grant).unwrap();assert!(!step.complete);((),step.progress)});let before=caller.cumulative_receipt();native_paid(&mut caller,|grant|{let step=owner.owner.close_step(grant).unwrap();assert!(!step.complete);((),step.progress)});assert_eq!(before,caller.cumulative_receipt());
 let mut gpu=MeshGpuTable::default();for turn in 0..4096{if native_paid(&mut caller,|grant|world3d_close_native_mesh_step(&mut world.scene,native["meshKey"].as_str().unwrap(),receipt,revision,ordinal,grant,|key,loan|gpu.retire_original_source_step(key,loan)).unwrap()){break}assert!(turn<4095);}
 assert!(world.mesh_lease(native["meshKey"].as_str().unwrap()).is_none());assert_eq!(lease.with_original_page(0,|page|page.as_ptr()as usize).unwrap(),page);for turn in 0..4096{if native_paid(&mut caller,|grant|{let step=row.as_mut().unwrap().owner.close_step(grant).unwrap();(step.complete,step.progress)}){break}assert!(turn<4095);}assert!(row.as_ref().unwrap().owner.terminal_is_empty());assert!(mesh3d_terminal_is_empty(lease));assert_eq!(observed(||drop(row.take())).1.released_bytes,0);
 let spent=caller.cumulative_receipt();assert_eq!(spent.retained_capacity_bytes-caller.born_bytes(),spent.released_bytes);retire_all(&mut caller);assert_eq!(observed(||drop(caller)).1.released_bytes,0);
}
#[test]
fn original_world_partial_page_birth_and_unique_shared_authority_retire_exact_owned_backings(){
 let law:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();let grant:RetainedCloneGrant=serde_json::from_value(law["grant"].clone()).unwrap();
 for alias in law["aliases"].as_array().unwrap(){for cut in law["cuts"].as_array().unwrap(){
  let(root,root_birth)=CancelToken::admit_root(grant).result.unwrap().unwrap();let mut sequence=0;let(authority,heap)=observed(WorldCursorWakeAuthority::new);let mut born=heap.requested_bytes;let mut released=heap.released_bytes;
  let(mut first,heap)=observed(||World3dBuildContext::new(authority.clone()));assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));let mut second=Some(World3dBuildContext::new(authority));
  if alias=="unique"{let second=second.as_mut().unwrap();for _ in 0..10000{if second.terminal_is_empty(){break}let mut receipt=Default::default();let mut cx=StepContext::new(OperationId(71002),Generation(3),StepBudget::new(1,12345,grant),root.clone(),||Some(1),&mut sequence,&mut receipt);let(step,heap)=observed(||second.close_step(&mut cx).unwrap());assert_eq!((heap.requested_bytes,heap.released_bytes),(step.progress().retained_capacity_bytes,step.progress().released_bytes));born+=heap.requested_bytes;released+=heap.released_bytes;}assert!(second.terminal_is_empty());}
  for _ in 0..cut.as_u64().unwrap(){let mut receipt=Default::default();let mut denied=StepContext::new(OperationId(71002),Generation(3),StepBudget::new(0,12345,grant),root.clone(),||Some(1),&mut sequence,&mut receipt);let(_,heap)=observed(||first.prepare_step(&mut denied).unwrap());assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));drop(denied);let mut receipt=Default::default();let mut cx=StepContext::new(OperationId(71002),Generation(3),StepBudget::new(1,12345,grant),root.clone(),||Some(1),&mut sequence,&mut receipt);let(_,heap)=observed(||first.prepare_step(&mut cx).unwrap());assert_eq!((heap.requested_bytes,heap.released_bytes),(cx.retained_progress().retained_capacity_bytes,cx.retained_progress().released_bytes));born+=heap.requested_bytes;released+=heap.released_bytes;}
  if law["cancelBeforeClose"].as_bool().unwrap(){root.cancel_now();}
  for owner in [&mut first,second.as_mut().unwrap()]{for turn in 0..10000{if owner.terminal_is_empty(){break}let mut receipt=Default::default();let mut cx=StepContext::new(OperationId(71002),Generation(3),StepBudget::new(1,12345,grant),root.clone(),||Some(1),&mut sequence,&mut receipt);let(step,heap)=observed(||owner.close_step(&mut cx).unwrap());assert_eq!(step.progress(),cx.retained_progress());assert_eq!((heap.requested_bytes,heap.released_bytes),(step.progress().retained_capacity_bytes,step.progress().released_bytes));born+=heap.requested_bytes;released+=heap.released_bytes;assert!(turn<9999);}assert!(owner.terminal_is_empty());}
  let mut terrain=semio_os_infinite::world::World3dState::request_owned(String::new(),String::new(),1);let mut receipt=Default::default();let mut cx=StepContext::new(OperationId(71002),Generation(3),StepBudget::new(1,12345,grant),root.clone(),||Some(1),&mut sequence,&mut receipt);assert!(cx.is_cancelled());let(step,heap)=observed(||semio_os_infinite::world::step_world3d_terrain_retirement(&mut terrain.session, &mut terrain.terrain,grant,&mut cx));assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));assert_eq!(step.step,semio_os_infinite::world::WorldTerrainMeshPublicationStep::Idle);assert_eq!(step.ownership,Default::default());drop(cx);drop(terrain);
  assert_eq!(born,released);assert_eq!(observed(||{drop(first);drop(second)}).1.released_bytes,0);let mut root=semio_framework_async::CancelTokenRetirement::from_token(root);let mut freed=0;let stock=RetainedCloneGrant{maximum_items:65536,maximum_copy_bytes:16777216,maximum_capacity_bytes:16777216,maximum_release_bytes:16777216,maximum_depth:256};let mut caller=semio_framework_job::OriginalJobFixtureCaller::admit(OperationId(71002),Generation(3),stock,native_clock,2000,65536);while !root.terminal_is_empty(){let(step,heap)=match caller.with_effect(grant,|effect|observed(||root.close_step(effect))){Ok((step,heap))=>(step.result.unwrap(),heap),Err(_)=>panic!("original close grant is unaffordable")};assert_eq!((heap.requested_bytes,heap.released_bytes),(step.progress().retained_capacity_bytes,step.progress().released_bytes));freed+=heap.released_bytes;}assert_eq!(freed,root_birth.retained_capacity_bytes);retire_all(&mut caller);
 }}
}

fn native_context<R>(caller:&mut semio_framework_job::OriginalJobFixtureCaller,run:impl FnOnce(&mut StepContext<'_>)->Result<R,semio_framework_job::OriginalTurnFailure>)->R{caller.turn(NATIVE_TURN,|cx|{let before=cx.retained_progress();let(result,heap)=observed(||run(cx));let after=cx.retained_progress();assert_eq!((heap.requested_bytes,heap.released_bytes),(after.retained_capacity_bytes-before.retained_capacity_bytes,after.released_bytes-before.released_bytes));result}).unwrap()}
fn native_text(caller:&mut semio_framework_job::OriginalJobFixtureCaller,value:&str)->semio_ui_contract::UiText{let mut text=semio_ui_contract::UiText::default();for window in value.as_bytes().chunks(64){native_paid(caller,|_|{std::fmt::Write::write_str(&mut text,std::str::from_utf8(window).unwrap()).unwrap();((),semio_framework_value::RetainedCloneProgress{copied_items:1,copied_bytes:window.len(),..Default::default()})});}text}
#[test]
fn original_guest_mesh_source_returns_while_independent_destination_world_loan_stays_displayed(){
 use ui_scene::math::{Mesh3dResourceReceiving, Mesh3dResourceIdentity, Mesh3dSchema, mesh3d_terminal_is_empty};
 use semio_ui_runtime::{UiNativeResources,UiNativeResourceLoans,UiNativeMeshResource,UiNativeMeshChannel};
 use semio_os_infinite::world::{World3dState,world3d_admit_native_mesh_step,world3d_close_native_mesh_step};
 let law:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();let native=&law["nativeSource"];let corpus:serde_json::Value=serde_json::from_str(include_str!("../../../../../../../🔨️modules/🖱️ui/🎬️scene/📐️math/📦️resource/📥️receiving/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();let raw:Vec<u8>=corpus["geometry"].as_array().unwrap().iter().map(|byte|byte.as_u64().unwrap()as u8).collect();let identity=Mesh3dResourceIdentity{operation:941,generation:17,revision:23,cache_epoch:5,source_slot:7};let schema=Mesh3dSchema{vertices:3,indices:3,face_ids:1,vertex_ids:3,edges:1,edge_ids:1, edge_vertex_ids: 0,uvs:0,colors:0,surface_uvs:[0;4],tangents:0};
 let stock=RetainedCloneGrant{maximum_items:65536,maximum_copy_bytes:16777216,maximum_capacity_bytes:16777216,maximum_release_bytes:16777216,maximum_depth:256};let mut caller=semio_framework_job::OriginalJobFixtureCaller::admit(OperationId(941),Generation(17),stock,native_clock,2000,65536);
 let mut origin=native_paid(&mut caller,|grant|Mesh3dResourceReceiving::admit(identity,schema,[2;3],raw.len(),grant).unwrap().unwrap());for turn in 0..10000{if origin.is_ready(){break}let progress=native_paid(&mut caller,|grant|{let progress=origin.advance(grant).unwrap();(progress,progress)});if progress==Default::default(){if let Some((domain,group,offset))=origin.label_frontier(){let label=corpus["labels"][domain][group].as_str().unwrap().as_bytes();native_paid(&mut caller,|grant|{let step=origin.receive_label(domain,group,offset,label.len(),&label[offset..],grant).unwrap();((),step.progress)});}else{let offset=origin.geometry_offset();native_paid(&mut caller,|grant|{let step=origin.receive_geometry(offset,&raw[offset..],grant).unwrap();((),step.progress)});}}assert!(turn<9999)}
 let source_owner=native_paid(&mut caller,|grant|origin.take_ready(grant).unwrap());assert!(origin.terminal_is_empty());let source_lease=source_owner.lease().unwrap();let source_page=source_lease.with_original_page(0,|page|page.as_ptr()as usize).unwrap();let surface=native_text(&mut caller,native["surface"].as_str().unwrap());let mesh_key=native_text(&mut caller,native["meshKey"].as_str().unwrap());let mut row=Some(UiNativeMeshResource{surface,mesh_key,owner:source_owner});let mut resources=UiNativeResources::default();while row.is_some(){native_paid(&mut caller,|grant|{let step=resources.admit_row(&mut row,grant).unwrap();((),step.progress)});}let mut loans=UiNativeResourceLoans::default();while !loans.capture_complete(){native_context(&mut caller,|cx|{loans.capture_step_on_original(&resources,cx)?;Ok(())});}
 let descriptor=native_context(&mut caller,|cx|loans.describe_mesh_on_original(0,cx)).unwrap();assert_eq!(descriptor.identity,identity);let mut destination=native_paid(&mut caller,|grant|Mesh3dResourceReceiving::admit(descriptor.identity,descriptor.schema,descriptor.component_counts,descriptor.geometry_bytes,grant).unwrap().unwrap());let mut page=[0u8;64];let mut remaining=0;let mut used=0;let mut extent=0;let mut channel=UiNativeMeshChannel::Geometry;
 for turn in 0..10000{if destination.is_ready(){break}let progress=native_paid(&mut caller,|grant|{let progress=destination.advance(grant).unwrap();(progress,progress)});if progress!=Default::default(){continue}let next=destination.label_frontier();let wanted=next.map_or(UiNativeMeshChannel::Geometry,|(domain,group,_)|UiNativeMeshChannel::ComponentLabel{domain,group});let offset=next.map_or(destination.geometry_offset(),|(_,_,offset)|offset);if wanted!=channel{assert_eq!(used,remaining);channel=wanted;used=0;remaining=0;}if used==remaining{let chunk=native_context(&mut caller,|cx|loans.read_mesh_chunk_on_original(0,descriptor,channel,offset,&mut page,cx)).unwrap();remaining=chunk.bytes;used=0;extent=chunk.total_bytes;}let consumed=native_paid(&mut caller,|grant|{let step=if let Some((domain,group,offset))=next{destination.receive_label(domain,group,offset,extent,&page[used..remaining],grant)}else{destination.receive_geometry(offset,&page[used..remaining],grant)}.unwrap();(step.consumed_bytes,step.progress)});used+=consumed;assert!(turn<9999)}
 let owner=native_paid(&mut caller,|grant|destination.take_ready(grant).unwrap());assert!(destination.terminal_is_empty());let lease=owner.lease().unwrap();assert_ne!(lease,source_lease);let received_page=lease.with_original_page(0,|page|page.as_ptr()as usize).unwrap();assert_ne!(received_page,source_page);lease.with_original_page(0,|page|assert_eq!(page,raw)).unwrap();for domain in 0..3{for group in 0..2{lease.with_original_component_label(domain,group,|label|assert_eq!(label,corpus["labels"][domain][group].as_str().unwrap())).unwrap();}}
 let surface=native_text(&mut caller,native["surface"].as_str().unwrap());let mesh_key=native_text(&mut caller,native["meshKey"].as_str().unwrap());let mut destination_row=Some(UiNativeMeshResource{surface,mesh_key,owner});let receipt=semio_framework::kernel::ActorUiPatchReceipt{lifetime:semio_framework::kernel::ActorInstanceLifetime{activation_generation:17,instance_id:3,guest_lifetime:11},patch_sequence:19};let revision=semio_ui_contract::UiRevision(29);let ordinal=2;let mut world=World3dState::request_owned(native["surface"].as_str().unwrap().to_owned(),String::new(),1);for turn in 0..4096{if native_paid(&mut caller,|grant|world3d_admit_native_mesh_step(&mut world.session, &mut world.interaction, &mut world.scene,&mut destination_row,receipt,revision,ordinal,grant).unwrap()){break}assert!(turn<4095)}assert_eq!(world.mesh_lease(native["meshKey"].as_str().unwrap()),Some(lease));
 for turn in 0..4096{if loans.terminal_is_empty(){break}native_context(&mut caller,|cx|{loans.close_step_on_original(cx)?;Ok(())});assert!(turn<4095)}for turn in 0..4096{if resources.terminal_is_empty(){break}native_context(&mut caller,|cx|{resources.close_step_on_original(cx)?;Ok(())});assert!(turn<4095)}assert!(loans.terminal_is_empty()&&resources.terminal_is_empty());assert!(mesh3d_terminal_is_empty(source_lease));assert!(!mesh3d_terminal_is_empty(lease));assert_eq!(world.mesh_lease(native["meshKey"].as_str().unwrap()),Some(lease));lease.with_original_page(0,|page|assert_eq!(page,raw)).unwrap();lease.with_original_component_label(2,1,|label|assert_eq!(label,corpus["labels"][2][1].as_str().unwrap())).unwrap();assert!(native["destinationAliveAfterAck"].as_bool().unwrap());
 let mut gpu=ui_gpu::MeshGpuTable::default();for turn in 0..4096{if native_paid(&mut caller,|grant|world3d_close_native_mesh_step(&mut world.scene,native["meshKey"].as_str().unwrap(),receipt,revision,ordinal,grant,|key,loan|gpu.retire_original_source_step(key,loan)).unwrap()){break}assert!(turn<4095)}for turn in 0..4096{if destination_row.as_ref().unwrap().owner.terminal_is_empty(){break}native_paid(&mut caller,|grant|{let step=destination_row.as_mut().unwrap().owner.close_step(grant).unwrap();((),step.progress)});assert!(turn<4095)}assert!(mesh3d_terminal_is_empty(lease));assert_eq!(observed(||drop((origin,destination,loans,resources,destination_row.take()))).1.released_bytes,0);let spent=caller.cumulative_receipt();assert_eq!(spent.retained_capacity_bytes-caller.born_bytes(),spent.released_bytes);retire_all(&mut caller);assert_eq!(observed(||drop(caller)).1.released_bytes,0);
}

#[test]
fn native_receiving_policy_binds_actual_geometry_and_component_capacity_constants(){let law:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();assert_eq!(law["nativeSource"]["geometryByteCeiling"].as_u64().unwrap()as usize,ui_scene::math::MESH3D_OWNER_BYTE_CAPACITY);assert_eq!(law["nativeSource"]["maximumComponentsPerDomain"].as_u64().unwrap()as usize,ui_scene::math::MESH3D_RESOURCE_COMPONENT_COUNT_CAPACITY);}

#[cfg(not(target_arch="wasm32"))]
#[test]
fn actual_native_world_gpu_residency_uses_same_loan_and_exact_cache_handback(){
    native_world_gpu_handoff(false);
}

#[cfg(not(target_arch="wasm32"))]
#[test]
fn detached_native_world_retains_the_original_lease_until_the_gpu_returns_it() {
    native_world_gpu_handoff(true);
}

#[cfg(not(target_arch="wasm32"))]
fn native_world_gpu_handoff(detached: bool) {
 use semio_os_infinite::world::{World3dState,begin_world3d_dynamic_retirement,step_world3d_dynamic_retirement,world3d_admit_native_mesh_step,world3d_close_native_mesh_step,world3d_dynamic_retirement_terminal_is_empty,world3d_return_native_mesh_gpu_step};
 let mut gpu=semio_framework_async::block_on(ui_gpu::GpuContext::headless(1,1)).expect("actual Native GPU adapter/device required; unavailable is an unqualified failure");
 let law:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();let row=&law["nativeSource"];let id=&row["identity"];let identity=ui_scene::math::Mesh3dResourceIdentity{operation:id["operation"].as_u64().unwrap(),generation:id["generation"].as_u64().unwrap(),revision:id["revision"].as_u64().unwrap(),cache_epoch:id["cacheEpoch"].as_u64().unwrap(),source_slot:id["sourceSlot"].as_u64().unwrap()as usize};let stock=RetainedCloneGrant{maximum_items:65536,maximum_copy_bytes:16777216,maximum_capacity_bytes:16777216,maximum_release_bytes:16777216,maximum_depth:256};let mut caller=semio_framework_job::OriginalJobFixtureCaller::admit(OperationId(identity.operation),Generation(identity.generation),stock,native_clock,2000,65536);
 let owner=native_triangle_owner(&mut caller,identity);let lease=owner.lease().unwrap();let original_page=lease.with_original_page(0,|page|page.as_ptr()as usize).unwrap();let surface=row["surface"].as_str().unwrap();let key=row["meshKey"].as_str().unwrap();let mut donor=Some(semio_ui_runtime::UiNativeMeshResource{surface:native_text(&mut caller,surface),mesh_key:native_text(&mut caller,key),owner});let mut world=World3dState::request_owned(surface.to_owned(),String::new(),1);let receipt=semio_framework::kernel::ActorUiPatchReceipt{lifetime:semio_framework::kernel::ActorInstanceLifetime{activation_generation:17,instance_id:3,guest_lifetime:11},patch_sequence:19};let revision=semio_ui_contract::UiRevision(29);let ordinal=2;
 for step in 0..4096{if native_paid(&mut caller,|grant|world3d_admit_native_mesh_step(&mut world.session, &mut world.interaction, &mut world.scene,&mut donor,receipt,revision,ordinal,grant).unwrap()){break}assert!(step<4095)}
 let cache_version=world.mesh_lease(key).unwrap().cache_allocation_epoch();assert_eq!(cache_version,lease.cache_allocation_epoch());
 for step in 0..128{let complete=caller.turn(NATIVE_TURN,|cx|{assert!(!cx.should_yield());let done=gpu.ensure_mesh_step(key,cache_version,world.mesh_lease(key).unwrap()).unwrap();cx.consume_fuel(1);Ok(done)}).unwrap();if complete{break}assert!(step<127)}
 let resident=gpu.mesh_observation(key,cache_version).unwrap();assert_eq!(resident.source,lease);assert_eq!(resident.index_count,3);assert_eq!(resident.index_bytes,12);assert!(resident.vertex_bytes>0);assert_eq!(lease.with_original_page(0,|page|page.as_ptr()as usize).unwrap(),original_page);
 let wrong_owner=native_triangle_owner(&mut caller,identity);let mut wrong_donor=Some(semio_ui_runtime::UiNativeMeshResource{surface:native_text(&mut caller,surface),mesh_key:native_text(&mut caller,key),owner:wrong_owner});let before=caller.cumulative_receipt();native_paid(&mut caller,|grant|{assert!(world3d_admit_native_mesh_step(&mut world.session, &mut world.interaction, &mut world.scene,&mut wrong_donor,receipt,revision,ordinal,grant).is_err());((),Default::default())});assert_eq!(caller.cumulative_receipt(),before);let mut wrong=wrong_donor.take().unwrap().owner;let mut wrong_loan=native_paid(&mut caller,|grant|wrong.loan(grant).unwrap().unwrap());let wrong_witness=(0..4096).find_map(|_|gpu.retire_original_mesh_source_step(key,&wrong_loan).unwrap()).expect("absent foreign GPU lease returns only its own witness");assert!(wrong_witness.validates(key,&wrong_loan).unwrap());assert!(gpu.mesh_observation(key,cache_version).is_some());

    if detached {
        begin_world3d_dynamic_retirement(&mut world.session, &mut world.camera, &mut world.retirement, &mut world.scene, &mut world.assets);
        let mut denied = row["detachedGpuReturnHoldTurns"].as_u64().unwrap();
        let mut accepted = false;
        let mut gpu_steps = 0;
        for turn in 0..4096 {
            caller.turn(NATIVE_TURN, |cx| {
                let progress = world3d_return_native_mesh_gpu_step(&mut world.scene, cx.retained_grant(), |original, source| {
                    assert_eq!(original, key);
                    if denied != 0 {
                        assert!(gpu.mesh_observation(key, cache_version).is_some());
                        assert_eq!(lease.with_original_page(0, |page| page.as_ptr() as usize).unwrap(), original_page);
                        denied -= 1;
                        return Ok(None);
                    }
                    gpu_steps += 1;
                    let returned = gpu.retire_original_mesh_source_step(original, source)?;
                    if let Some(ref witness) = returned {
                        assert!(witness.validates(original, source)?);
                        assert!(!witness.validates(original, &wrong_loan)?);
                        accepted = true;
                    }
                    Ok(returned)
                }).unwrap();
                cx.consume_retained(progress)?;
                if progress.copied_items != 0 {
                    cx.consume_fuel(1);
                } else {
                    step_world3d_dynamic_retirement(&mut world, cx)?;
                }
                Ok(())
            }).unwrap();
            if world3d_dynamic_retirement_terminal_is_empty(&world) { break; }
            assert!(turn < 4095);
        }
        assert!(accepted && denied == 0);
        assert!(gpu_steps <= row["detachedGpuReturnMaxSteps"].as_u64().unwrap());
    } else {
 for step in 0..4096{let complete=caller.turn(NATIVE_TURN,|cx|{assert!(!cx.should_yield());let(done,progress)=world3d_close_native_mesh_step(&mut world.scene,key,receipt,revision,ordinal,cx.retained_grant(),|key,source|{let witness=gpu.retire_original_mesh_source_step(key,source)?;if let Some(witness)=witness.as_ref(){assert!(witness.validates(key,source)?);assert!(!wrong_witness.validates(key,source)?);assert_eq!(witness.validates(key,&wrong_loan)?,row["sameIdentityForeignLeaseReturnAllowed"].as_bool().unwrap());}Ok(witness)}).unwrap();cx.consume_retained(progress)?;if progress.copied_items!=0{cx.consume_fuel(progress.copied_items as u64);}Ok(done)}).unwrap();if complete{break}assert!(step<4095)}
    }
    assert!(gpu.mesh_index_count(key,cache_version).is_none());assert!(gpu.mesh_upload_terminal_is_empty());assert!(world.mesh_lease(key).is_none());assert_eq!(lease.with_original_page(0,|page|page.as_ptr()as usize).unwrap(),original_page);
 native_paid(&mut caller,|grant|{let step=wrong_loan.return_step(grant).unwrap();((),step.progress)});for step in 0..4096{if native_paid(&mut caller,|grant|{let step=wrong.close_step(grant).unwrap();(step.complete,step.progress)}){break}assert!(step<4095)}assert!(wrong.terminal_is_empty());
 for step in 0..4096{if native_paid(&mut caller,|grant|{let step=donor.as_mut().unwrap().owner.close_step(grant).unwrap();(step.complete,step.progress)}){break}assert!(step<4095)}assert!(donor.as_ref().unwrap().owner.terminal_is_empty());assert!(ui_scene::math::mesh3d_terminal_is_empty(lease));assert_eq!(observed(||drop(donor.take())).1.released_bytes,0);retire_all(&mut caller);assert_eq!(observed(||drop((wrong_loan,wrong,caller))).1.released_bytes,0);for step in 0..4096{if gpu.close_mesh_table_step(){break}assert!(step<4095)}assert!(gpu.mesh_table_terminal_is_empty());
}

#[test]
fn received_native_mesh_requires_exact_patch_receipt_and_revision(){
 use semio_framework::kernel::{ActorInstanceLifetime,ActorUiPatchReceipt};
 use semio_ui_runtime::{UiNativeMeshMessageBinding,UiNativeMeshPatchIdentity};
 use ui_scene::math::Mesh3dResourceIdentity;
 let receipt=ActorUiPatchReceipt{lifetime:ActorInstanceLifetime{activation_generation:17,instance_id:3,guest_lifetime:11},patch_sequence:19};
 let cases:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/native-binding.json")).unwrap();
 for row in cases.as_array().unwrap(){
  let value=|name:&str|row[name].as_u64().unwrap();
  let binding=UiNativeMeshMessageBinding{patch:UiNativeMeshPatchIdentity{activation_generation:value("activation"),instance_id:value("instance") as u32,guest_lifetime:value("guest"),patch_sequence:value("sequence"),revision:value("revision")},resource_ordinal:2,source:Mesh3dResourceIdentity{operation:1,generation:1,revision:1,cache_epoch:1,source_slot:0}};
  assert_eq!(semio_os_infinite::world::world3d_native_mesh_binding_matches(binding,receipt,semio_ui_contract::UiRevision(29)),row["accepted"].as_bool().unwrap());
 }
}
