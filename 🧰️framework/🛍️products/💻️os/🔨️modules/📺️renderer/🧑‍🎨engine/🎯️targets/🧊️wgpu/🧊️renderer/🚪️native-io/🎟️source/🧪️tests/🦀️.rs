//! 🧪️ Actual global native I/O uses the installed original launch owner, fixed slots and the real process worker pool.
use super::*;
use semio_os_infinite_world_scene::WorldAssetIoAuthority;
use semio_os_infinite_world_scene::WorldAssetRequestKind;
use semio_os_infinite_world_scene::WorldAssetResponsePage;

static SOURCE_LAWS:Mutex<()>=Mutex::new(());
pub(super) fn fixture_guard()->std::sync::MutexGuard<'static,()>{let guard=SOURCE_LAWS.lock().unwrap_or_else(std::sync::PoisonError::into_inner);install_launch();guard}

#[test]
fn a_contended_renderer_io_poll_wakes_itself_until_the_exact_session_can_register(){
 let _serial=SOURCE_LAWS.lock().unwrap_or_else(std::sync::PoisonError::into_inner);install_launch();let law:serde_json::Value=serde_json::from_str(include_str!("../../../../../../🧪️tests/🧫️fixtures/📄️native-asset-response/🔣️.json")).unwrap();let law=&law["rendererIoContention"];assert_eq!(law["registrationState"],"checkedOut");assert_eq!(law["exactGenerationLive"],true);assert_eq!(law["poll"],"pending");
 struct CountWake(std::sync::atomic::AtomicUsize);impl std::task::Wake for CountWake{fn wake(self:std::sync::Arc<Self>){self.0.fetch_add(1,Ordering::AcqRel);}fn wake_by_ref(self:&std::sync::Arc<Self>){self.0.fetch_add(1,Ordering::AcqRel);}}
 let wake=std::sync::Arc::new(CountWake(AtomicUsize::new(0)));let waker=Waker::from(wake.clone());let mut context=Context::from_waker(&waker);let mut open=RendererSourceIoOpen{path:RendererIoPath::new(["","",""]),handle:None,mode:RendererSourceIoMode::Resident,startup:true,completed:false};assert!(Pin::new(&mut open).poll(&mut context).is_pending());let handle=open.handle.as_ref().unwrap();let(slot,generation)=(handle.slot,handle.generation);
 wait_until(||!WORKER_SCHEDULED.load(Ordering::Acquire)&&with_node(slot,generation,|_|{wake.0.store(0,Ordering::Release);assert!(Pin::new(&mut open).poll(&mut context).is_pending());assert_eq!(wake.0.load(Ordering::Acquire),law["wakeCount"].as_u64().unwrap()as usize);true}).unwrap_or(false));drop(open);wait_until(||generation_closed(slot,generation));assert_eq!(usize::from(generation_live(slot,generation)),law["terminalOwners"].as_u64().unwrap()as usize);
}

#[test]
fn mounted_registry_max_plus_one_zero_pump_drop_and_generation_are_exact(){
 let _serial=SOURCE_LAWS.lock().unwrap_or_else(std::sync::PoisonError::into_inner);install_launch();let mut handles=Vec::with_capacity(INVOCATIONS);for _ in 0..INVOCATIONS{handles.push(claim_renderer_source(RendererSourceIoMode::World,true).unwrap());}let refusal=match claim_renderer_source(RendererSourceIoMode::Resident,true){Ok(_)=>panic!("one beyond the actual fixed source maximum must be refused"),Err(error)=>error};assert_eq!(refusal.kind,RendererSourceIoFailureKind::RegistryFull);drop(refusal);let last=handles.last().unwrap();let(last_slot,last_generation)=(last.slot,last.generation);
 let pointer=with_node(last_slot,last_generation,|node|{for _ in 0..64{if node.caller.ready(){break}node.pump();}assert!(node.caller.ready());for _ in 0..64{if node.request_committed{break}node.prepare(RendererIoPath::new(["original-last-source-path","",""]));}let Some(NativeIoRequest::ReadBytes(path))=node.request.as_ref()else{panic!("last actual source retains its original received request")};path.as_os_str().as_encoded_bytes().as_ptr()as usize}).unwrap();assert_eq!(pump_renderer_source_io_sessions(0),0);assert_eq!(with_node(last_slot,last_generation,|node|node.request.as_ref().and_then(|request|match request{NativeIoRequest::ReadBytes(path)=>Some(path.as_os_str().as_encoded_bytes().as_ptr()as usize),_=>None}).or_else(||node.invocation.request_backing_identity().map(|pointer|pointer as usize))).flatten(),Some(pointer));
 let keys:Vec<_>=handles.iter().map(|handle|(handle.slot,handle.generation)).collect();drop(handles);wait_until(||keys.iter().all(|&(slot,generation)|generation_closed(slot,generation)));let replacement=claim_renderer_source(RendererSourceIoMode::Resident,true).unwrap();let prior=keys.iter().find(|&&(slot,_)|slot==replacement.slot).unwrap().1;assert!(replacement.generation>prior);let key=(replacement.slot,replacement.generation);drop(replacement);wait_until(||generation_closed(key.0,key.1));
}

#[test]
fn renderer_source_io_contiguous_keeps_one_original_startup_through_all_pages_and_compiler_borrow(){
 let _serial=SOURCE_LAWS.lock().unwrap_or_else(std::sync::PoisonError::into_inner);install_launch();let path=std::env::temp_dir().join(format!("semio-source-contiguous-{}",std::process::id()));
 for length in[0usize,16385,semio_framework_job_payload::JOB_PAYLOAD_OPERATION_BYTES+1,4194304]{
  let data:Vec<u8>=(0..length).map(|index|(index%251)as u8).collect();std::fs::write(&path,&data).unwrap();let mut read=read_renderer_source_bytes(&path,268435456);let supplied=drive(&mut read).unwrap();assert_eq!(supplied.bytes(),data.as_slice());if length==0{let(_,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||drop(supplied));assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));wait_until(||!renderer_source_io_pending());continue}let source=supplied.source_identity();let handle=read.open.handle.as_ref().or(read.handle.as_ref());assert!(handle.is_none());let slot=SLOTS.iter().position(|slot|slot.node.lock().unwrap().as_ref().is_some_and(|node|node.bytes_identity==Some(source))).unwrap();let generation=SLOTS[slot].generation.load(Ordering::Acquire);
  wait_until(||with_node(slot,generation,|node|node.invocation.terminal_is_empty()).unwrap_or(false));assert!(with_node(slot,generation,|node|!node.caller.original_loans_are_returned()&&node.contiguous_extent==Some(length as u64)).unwrap());assert!(!generation_closed(slot,generation));
  assert!(supplied.bytes()==data.as_slice(),"contiguous bytes changed after terminal handoff");
  let(_,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||drop(supplied));assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));wait_until(||generation_closed(slot,generation));
 }
 std::fs::File::create(&path).unwrap().set_len(268435457).unwrap();let mut read=read_renderer_source_bytes(&path,268435456);let error=match drive(&mut read){Ok(_)=>panic!("maximum-plus-one file must refuse before contiguous/page birth"),Err(error)=>error};assert_eq!(error.kind,RendererSourceIoFailureKind::Extent(NativeIoStreamRefusal{length:268435457,maximum_bytes:268435456}));let handle=error.handle.as_ref().unwrap();let(slot,generation)=(handle.slot,handle.generation);assert!(with_node(slot,generation,|node|node.contiguous.is_none()&&node.invocation.result_page(0).is_none()).unwrap());drop(error);wait_until(||generation_closed(slot,generation));std::fs::remove_file(path).unwrap();
}
struct LawWake;
impl std::task::Wake for LawWake{fn wake(self:std::sync::Arc<Self>){}}

#[test]
fn renderer_source_io_directory_keeps_selected_original_path_through_component_read_and_late_return(){
 let _serial=SOURCE_LAWS.lock().unwrap_or_else(std::sync::PoisonError::into_inner);install_launch();let root=std::env::temp_dir().join(format!("semio-source-directory-{}",std::process::id()));std::fs::create_dir_all(&root).unwrap();let path=root.join("selected.wasm");let data=b"original component input";std::fs::write(&path,data).unwrap();std::fs::write(root.join("ignored.json"),b"{}").unwrap();let mut find=Box::pin(find_renderer_wasm_path(&root));let selected=drive(&mut find).unwrap().unwrap();assert_eq!(selected.path(),path);let identity=selected.source_identity();let slot=SLOTS.iter().position(|slot|slot.node.lock().unwrap().as_ref().is_some_and(|node|node.path_identity==Some(identity))).unwrap();let generation=SLOTS[slot].generation.load(Ordering::Acquire);
 wait_until(||with_node(slot,generation,|node|node.invocation.terminal_is_empty()).unwrap_or(false));assert!(PATH_RETURNS.retains_source(identity));assert!(with_node(slot,generation,|node|!node.caller.original_loans_are_returned()).unwrap());let clock=with_node(slot,generation,|node|node.caller.original_clock_binding()).unwrap();let mut read=read_renderer_source_bytes(selected.path(),268435456);let bytes=drive(&mut read).unwrap();assert_eq!(bytes.bytes(),data);assert!(with_node(slot,generation,|node|node.caller.original_clock_binding()==clock).unwrap());drop(bytes);drop(read);
 let(_,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||drop(selected));assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));wait_until(||generation_closed(slot,generation));std::fs::remove_file(&path).unwrap();let mut empty=Box::pin(find_renderer_wasm_path(&root));assert!(drive(&mut empty).unwrap().is_none());wait_until(||!renderer_source_io_pending());
 drop(empty);
 drop(find);
 std::fs::remove_file(root.join("ignored.json")).unwrap();std::fs::remove_dir(root).unwrap();
}

#[test]
fn renderer_source_io_resident_and_modification_observe_only_scalars_and_borrowed_original_paths(){
 let _serial=SOURCE_LAWS.lock().unwrap_or_else(std::sync::PoisonError::into_inner);install_launch();let mut resident=Box::pin(read_renderer_resident_bytes());let bytes=drive(&mut resident).unwrap();assert!(bytes.is_none_or(|bytes|bytes>0));wait_until(||!renderer_source_io_pending());let path=std::env::temp_dir().join(format!("semio-source-modified-{}",std::process::id()));std::fs::write(&path,b"original metadata").unwrap();let expected=std::fs::metadata(&path).unwrap().modified().unwrap();let mut handle=start_renderer_modified().unwrap();let(slot,generation)=(handle.slot,handle.generation);wait_until(||handle.prepare_modified(&path).unwrap());let clock=with_node(slot,generation,|node|node.caller.original_clock_binding()).unwrap();let mut observed=None;
 wait_until(||{let(answer,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||handle.try_modified(|value|{let(actual,time)=value.expect("one actual input has one borrowed result");assert_eq!(actual,path);assert_eq!(time,expected);true}));assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));if let Some(answer)=answer{observed=Some(answer.unwrap());true}else{false}});assert_eq!(observed,Some(true));assert_eq!(handle.try_modified(|_|panic!("same observation cannot be replayed")),Some(Err(RendererSourceIoFailureKind::Stale)));assert!(with_node(slot,generation,|node|node.caller.original_clock_binding()==clock&&node.invocation.result_modified(0).unwrap().0==path).unwrap());drop(handle);wait_until(||generation_closed(slot,generation));std::fs::remove_file(&path).unwrap();
 let mut missing=start_renderer_modified().unwrap();let(slot,generation)=(missing.slot,missing.generation);wait_until(||missing.prepare_modified(&path).unwrap());let mut failure=None;wait_until(||if let Some(answer)=missing.try_modified(|_|panic!("failed metadata cannot become an absent successful result")){failure=Some(answer.unwrap_err());true}else{false});let error=missing.failure(failure.unwrap());assert_eq!(error.kind,RendererSourceIoFailureKind::NativeFault);assert!(error.to_string().contains(path.file_name().unwrap().to_str().unwrap()));assert!(with_node(slot,generation,|node|!node.invocation.terminal_is_empty()).unwrap());drop(error);wait_until(||generation_closed(slot,generation));
}

#[test]
fn renderer_source_io_contiguous_extent_change_keeps_partial_original_backing_until_cleanup(){
 let _serial=SOURCE_LAWS.lock().unwrap_or_else(std::sync::PoisonError::into_inner);install_launch();let path=std::env::temp_dir().join(format!("semio-source-contiguous-changed-{}",std::process::id()));std::fs::write(&path,vec![7u8;32769]).unwrap();let mut read=read_renderer_source_bytes(&path,268435456);let waker=std::task::Waker::from(std::sync::Arc::new(LawWake));let mut context=Context::from_waker(&waker);assert!(Pin::new(&mut read).poll(&mut context).is_pending());let handle=read.open.handle.as_ref().unwrap();let(slot,generation)=(handle.slot,handle.generation);wait_until(||with_node(slot,generation,|node|node.caller.ready()).unwrap_or(false));
 with_node(slot,generation,|node|{while !node.request_committed&&node.failure.is_none(){node.prepare(RendererIoPath::from_path(&path));}for _ in 0..128{if node.contiguous.as_ref().is_some_and(|bytes|bytes.retained_length()==16384){break}node.pump();}assert_eq!(node.contiguous.as_ref().unwrap().retained_length(),16384);std::fs::OpenOptions::new().write(true).open(&path).unwrap().set_len(16384).unwrap();}).unwrap();let error=match drive(&mut read){Ok(_)=>panic!("changed input extent cannot publish incomplete compiler bytes"),Err(error)=>error};assert_eq!(error.kind,RendererSourceIoFailureKind::ChangedExtent{expected:32769,actual:16384});assert!(with_node(slot,generation,|node|node.contiguous.as_ref().unwrap().retained_length()==16384&&node.published_bytes.is_none()&&!node.caller.original_loans_are_returned()).unwrap());drop(error);wait_until(||generation_closed(slot,generation));std::fs::remove_file(path).unwrap();
}

#[test]
fn renderer_source_io_contiguous_cancelled_birth_keeps_unfilled_backing_and_both_original_owners(){
 let _serial=SOURCE_LAWS.lock().unwrap_or_else(std::sync::PoisonError::into_inner);install_launch();let path=std::env::temp_dir().join(format!("semio-source-contiguous-cancel-{}",std::process::id()));std::fs::write(&path,vec![7u8;16385]).unwrap();let mut read=Some(read_renderer_source_bytes(&path,268435456));let waker=std::task::Waker::from(std::sync::Arc::new(LawWake));let mut context=Context::from_waker(&waker);assert!(Pin::new(read.as_mut().unwrap()).poll(&mut context).is_pending());let handle=read.as_ref().unwrap().open.handle.as_ref().unwrap();let(slot,generation)=(handle.slot,handle.generation);wait_until(||with_node(slot,generation,|node|node.caller.ready()).unwrap_or(false));
 with_node(slot,generation,|node|{while !node.request_committed&&node.failure.is_none(){node.prepare(RendererIoPath::from_path(&path));}for _ in 0..64{if node.contiguous.as_ref().is_some_and(OriginalContiguousJobBytes::ready){break}node.pump();}let backing=node.contiguous.as_ref().expect("original loan/backing candidate");assert!(backing.ready());assert!(backing.borrowed_bytes().unwrap().is_empty());assert!(!node.caller.original_loans_are_returned());let(_,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||drop(read.take()));assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));assert!(SLOTS[slot].detached.load(Ordering::Acquire));}).unwrap();wait_until(||generation_closed(slot,generation));std::fs::remove_file(path).unwrap();
}

fn install_launch(){let admission=format!("{{\"version\":1,\"declaration\":{},\"scriptOwner\":\"fixture:renderer-original-io\",\"scriptDeadlineEpochMilliseconds\":null}}",include_str!("../../../../⌨️native-entrypoint/🎟️launch/🔣️.json"));crate::native_launch::install_native_launch_fixture(&admission).unwrap();let _=renderer_worker_pool();}
fn wait_until(mut ready:impl FnMut()->bool){renderer_source_io_return_wake();let deadline=std::time::Instant::now()+std::time::Duration::from_secs(120);while !ready(){assert!(std::time::Instant::now()<deadline,"actual original source/worker cleanup did not reach its expected frontier");pump_renderer_source_io_sessions(1);std::thread::yield_now();}}
fn drive<F:Future+Unpin>(future:&mut F)->F::Output{let waker=std::task::Waker::from(std::sync::Arc::new(LawWake));let mut context=Context::from_waker(&waker);let mut answer=None;wait_until(||match Pin::new(&mut *future).poll(&mut context){Poll::Ready(value)=>{answer=Some(value);true},Poll::Pending=>false});answer.unwrap()}
fn generation_closed(slot:usize,generation:u64)->bool{SLOTS[slot].generation.load(Ordering::Acquire)==generation&&matches!(SLOTS[slot].state.load(Ordering::Acquire),VACANT|EXHAUSTED)}

#[test]
fn renderer_source_io_global_world_keeps_original_source_until_late_return(){
 let _serial=SOURCE_LAWS.lock().unwrap_or_else(std::sync::PoisonError::into_inner);install_launch();let law:serde_json::Value=serde_json::from_str(include_str!("../🔣️.json")).unwrap();
 let path=std::env::temp_dir().join(format!("semio-source-world-{}",std::process::id()));let count=2*semio_framework_job_payload::JOB_PAYLOAD_PAGE_BYTES+7;let contents:Vec<u8>=(0..count).map(|index|(index%251)as u8).collect();std::fs::write(&path,&contents).unwrap();
 let text=path.to_str().unwrap();let mut open=open_renderer_source_io(RendererIoPath::new([text,"",""]));let mut handle=drive(&mut open).unwrap();let index=handle.slot;let generation=handle.generation;
 let clock=with_node(index,generation,|node|node.caller.original_clock_binding()).unwrap();
 let mut authority=WorldAssetIoAuthority::default();authority.reserve(1,1,WorldAssetRequestKind::Glb,"original-global.glb",count).unwrap();let mut world=authority.take_next().unwrap();let mut source=None;
 for ordinal in [2usize,1,0]{let page={let mut next=handle.next_page();drive(&mut next).unwrap().unwrap()};assert_eq!(page.original_page_index(),ordinal);assert_eq!(*source.get_or_insert(page.source_identity()),page.source_identity());let pointer=page.bytes().as_ptr();let page=WorldAssetResponsePage::try_from_original(page).unwrap();assert_eq!(page.bytes().as_ptr(),pointer);assert_eq!(page.bytes(),&contents[ordinal*semio_framework_job_payload::JOB_PAYLOAD_PAGE_BYTES..((ordinal+1)*semio_framework_job_payload::JOB_PAYLOAD_PAGE_BYTES).min(count)]);world.push_page_at(ordinal as u16,page).unwrap();}
 assert!({let mut next=handle.next_page();drive(&mut next).unwrap().is_none()});world.seal().unwrap();drop(handle);
 wait_until(||with_node(index,generation,|node|node.invocation.producer_is_empty()).unwrap_or(false));
 assert!(with_node(index,generation,|node|node.caller.original_clock_binding()==clock&&!node.caller.original_loans_are_returned()).unwrap());assert!(!generation_closed(index,generation));
 for _ in 0..3{let page=world.take_decode_page().unwrap().unwrap();let(_,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||drop(page));assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));}
 wait_until(||generation_closed(index,generation));world.begin_close();while !world.close_step(){}authority.return_owner(world).unwrap();authority.begin_close();while !authority.close_step(){}assert!(authority.terminal_is_empty());assert_eq!(law["sourceBirths"],1);assert_eq!(law["pathBirths"],1);std::fs::remove_file(path).unwrap();
}

#[test]
fn renderer_source_io_cancelled_path_birth_keeps_exact_original_candidate_and_cleans_it(){
 let _serial=SOURCE_LAWS.lock().unwrap_or_else(std::sync::PoisonError::into_inner);install_launch();let text="original-cancelled-received-path";let path=RendererIoPath::new([text,"",""]);let mut open=Some(open_renderer_source_io(path));let waker=std::task::Waker::from(std::sync::Arc::new(LawWake));let mut context=Context::from_waker(&waker);assert!(Pin::new(open.as_mut().unwrap()).poll(&mut context).is_pending());
 let handle=open.as_ref().unwrap().handle.as_ref().unwrap();let index=handle.slot;let generation=handle.generation;wait_until(||with_node(index,generation,|node|node.caller.ready()).unwrap_or(false));
 let(_,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||{let callback:Box<dyn FnOnce()+Send+'static>=Box::new(renderer_source_io_worker);drop(callback)});assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));
 with_node(index,generation,|node|{let before=node.caller.retained_spent();let(mut requested,mut released)=(0,0);while !node.request_committed&&node.failure.is_none(){let(_,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||node.prepare(path));requested+=heap.requested_bytes;released+=heap.released_bytes;}let after=node.caller.retained_spent();assert!(requested>=text.len());assert_eq!((requested,released),(after.retained_capacity_bytes-before.retained_capacity_bytes,0));assert!(after.retained_capacity_bytes-before.retained_capacity_bytes>=text.len());assert!(after.copied_bytes-before.copied_bytes>=text.len());assert!(node.request_committed);let NativeIoRequest::ReadBytes(request)=node.request.as_ref().unwrap()else{panic!("original received path")};assert_eq!(request.as_os_str().as_encoded_bytes(),text.as_bytes());drop(open.take());assert!(SLOTS[index].detached.load(Ordering::Acquire));}).unwrap();
 wait_until(||generation_closed(index,generation));
}

#[test]
fn renderer_source_io_native_fault_keeps_full_cause_until_source_cleanup(){
 let _serial=SOURCE_LAWS.lock().unwrap_or_else(std::sync::PoisonError::into_inner);install_launch();let path=std::env::temp_dir().join(format!("semio-source-missing-{}/absent.glb",std::process::id()));let mut open=open_renderer_source_io(RendererIoPath::new([path.to_str().unwrap(),"",""]));let failure=match drive(&mut open){Ok(_)=>panic!("missing fixture must retain native fault"),Err(failure)=>failure};assert_eq!(failure.kind,RendererSourceIoFailureKind::NativeFault);assert!(failure.to_string().contains("absent.glb"));let handle=failure.handle.as_ref().unwrap();let index=handle.slot;let generation=handle.generation;assert!(with_node(index,generation,|node|matches!(node.invocation.borrow_outcome().unwrap(),Some(JobOutcomeView::Fault{..}))).unwrap());drop(failure);wait_until(||generation_closed(index,generation));
}


#[test]
fn renderer_contiguous_publication_keeps_paid_header_until_next_turn(){
 let _serial=SOURCE_LAWS.lock().unwrap_or_else(std::sync::PoisonError::into_inner);install_launch();let law:serde_json::Value=serde_json::from_str(include_str!("../🔣️.json")).unwrap();let law=&law["contiguousPublication"];
 let path=std::env::temp_dir().join(format!("semio-source-publish-{}",std::process::id()));let expected=b"published original bytes";std::fs::write(&path,expected).unwrap();
 let handle=claim_renderer_source(RendererSourceIoMode::Contiguous{maximum:268435456},true).unwrap();let(slot,generation)=(handle.slot,handle.generation);
 wait_until(||with_node(slot,generation,|node|{
  let deadline=std::time::Instant::now()+std::time::Duration::from_secs(120);
  while node.published_bytes.is_none(){assert!(std::time::Instant::now()<deadline);if node.caller.ready()&&!node.request_committed{node.prepare(RendererIoPath::from_path(&path));}node.pump();assert!(node.failure.is_none());std::thread::yield_now();}
  assert_eq!(node.published_bytes.as_ref().unwrap().bytes(),expected);let pointer=node.published_bytes.as_ref().unwrap().bytes().as_ptr();assert_eq!(node.ready,law["readyBeforeHeaderClear"].as_bool().unwrap());assert!(node.contiguous.is_none());assert!(node.bytes_reservation.is_some());
  let before=node.caller.retained_spent();let fuel=node.caller.fuel_remaining();node.pump();let after=node.caller.retained_spent();
  assert!(node.ready);assert!(node.bytes_reservation.is_none());assert!(node.contiguous.is_none());assert_eq!(node.published_bytes.as_ref().unwrap().bytes().as_ptr(),pointer);
  assert_eq!(after.copied_items-before.copied_items,law["headerClearItems"].as_u64().unwrap()as usize);assert_eq!(after.copied_bytes-before.copied_bytes,0);assert_eq!(after.retained_capacity_bytes-before.retained_capacity_bytes,0);assert_eq!(after.released_bytes-before.released_bytes,0);assert_eq!(fuel-node.caller.fuel_remaining(),law["headerClearWork"].as_u64().unwrap());true
 }).unwrap_or(false));
 let supplied=with_node(slot,generation,|node|node.published_bytes.take()).flatten().unwrap();
 assert!(supplied.bytes()==expected,"published bytes changed during the paid-header transition");
 drop(handle);drop(supplied);wait_until(||generation_closed(slot,generation));std::fs::remove_file(path).unwrap();
}

#[test]
fn renderer_directory_publication_keeps_paid_header_until_next_turn(){
 let _serial=SOURCE_LAWS.lock().unwrap_or_else(std::sync::PoisonError::into_inner);install_launch();let law:serde_json::Value=serde_json::from_str(include_str!("../🔣️.json")).unwrap();let law=&law["directoryPublication"];
 let root=std::env::temp_dir().join(format!("semio-source-path-publish-{}",std::process::id()));std::fs::create_dir_all(&root).unwrap();let expected=root.join("selected.wasm");std::fs::write(&expected,b"original component bytes").unwrap();
 let handle=claim_renderer_source(RendererSourceIoMode::Directory,true).unwrap();let(slot,generation)=(handle.slot,handle.generation);
 wait_until(||with_node(slot,generation,|node|{
  let deadline=std::time::Instant::now()+std::time::Duration::from_secs(120);
  while node.published_path.is_none(){assert!(std::time::Instant::now()<deadline);if node.caller.ready()&&!node.request_committed{node.prepare(RendererIoPath::from_path(&root));}node.pump();assert!(node.failure.is_none());std::thread::yield_now();}
  let path=node.published_path.as_ref().unwrap();assert_eq!(path.path(),expected);let pointer=path.path().as_os_str().as_encoded_bytes().as_ptr();assert_eq!(node.ready,law["readyBeforeHeaderClear"].as_bool().unwrap());assert!(node.path_reservation.is_some());
  let before=node.caller.retained_spent();let fuel=node.caller.fuel_remaining();node.pump();let after=node.caller.retained_spent();
  assert!(node.ready);assert!(node.path_reservation.is_none());assert_eq!(node.published_path.as_ref().unwrap().path().as_os_str().as_encoded_bytes().as_ptr(),pointer);
  assert_eq!(after.copied_items-before.copied_items,law["headerClearItems"].as_u64().unwrap()as usize);assert_eq!((after.copied_bytes-before.copied_bytes,after.retained_capacity_bytes-before.retained_capacity_bytes,after.released_bytes-before.released_bytes),(0,0,0));assert_eq!(fuel-node.caller.fuel_remaining(),law["headerClearWork"].as_u64().unwrap());true
 }).unwrap_or(false));
 let path=with_node(slot,generation,|node|node.published_path.take()).flatten().unwrap();assert_eq!(path.path(),expected);drop(handle);drop(path);wait_until(||generation_closed(slot,generation));std::fs::remove_file(expected).unwrap();std::fs::remove_dir(root).unwrap();
}

#[test]
fn renderer_path_admission_survives_a_paid_pending_turn_and_closes(){
 let _serial=SOURCE_LAWS.lock().unwrap_or_else(std::sync::PoisonError::into_inner);install_launch();let law:serde_json::Value=serde_json::from_str(include_str!("../🔣️.json")).unwrap();let law=&law["pathAdmissionResume"];let text=law["path"].as_str().unwrap();let path=RendererIoPath::new([text,"",""]);let handle=claim_renderer_source(RendererSourceIoMode::World,true).unwrap();let(slot,generation)=(handle.slot,handle.generation);
 wait_until(||with_node(slot,generation,|node|node.caller.ready()).unwrap_or(false));
 with_node(slot,generation,|node|{let request=&mut node.request;let admission=&mut node.request_admission;let call=node.caller.dispatch_step(|cx|{let before=cx.retained_progress();let fuel=cx.fuel_remaining();let status=semio_framework_job::admit_original_construction_resumable_step(cx,request,admission,OriginalConstructionDemand{items:1,copy_bytes:text.len(),capacity_bytes:text.len(),release_bytes:0,depth:1},1,|_,_|panic!("binding turn cannot construct"))?;assert!(matches!(status,semio_framework_job::OriginalConstructionStatus::Pending));Ok((false,cx.retained_progress()!=before||cx.fuel_remaining()!=fuel))});node.finish_prepare(call);assert!(node.prepare_wake);assert!(!node.request_admission.terminal_is_empty());assert!(node.request.is_none());assert!(node.pump());assert!(!node.prepare_wake);}).unwrap();
 wait_until(||with_node(slot,generation,|node|{node.prepare(path);assert!(node.failure.is_none());node.request_committed}).unwrap_or(false));
 assert!(with_node(slot,generation,|node|!node.request_admission.settling()&&!node.request_admission.is_failed()&&matches!(node.request.as_ref(),Some(NativeIoRequest::ReadBytes(value)) if value.as_os_str().as_encoded_bytes()==text.as_bytes())).unwrap());drop(handle);wait_until(||generation_closed(slot,generation));assert_eq!(law["closed"],true);
}

#[test]
fn renderer_path_admission_without_business_progress_refuses_without_waking(){
 let _serial=SOURCE_LAWS.lock().unwrap_or_else(std::sync::PoisonError::into_inner);install_launch();let handle=claim_renderer_source(RendererSourceIoMode::World,true).unwrap();let(slot,generation)=(handle.slot,handle.generation);wait_until(||with_node(slot,generation,|node|node.caller.ready()).unwrap_or(false));
 with_node(slot,generation,|node|{let call=node.caller.dispatch_step(|_|Ok((false,false)));node.finish_prepare(call);assert!(!node.prepare_wake);assert_eq!(node.failure,Some(RendererSourceIoFailureKind::Source));assert_eq!(node.refusals.iter().flatten().next().unwrap().kind,ValueRefusalKind::WorkLimit);}).unwrap();drop(handle);wait_until(||generation_closed(slot,generation));
}

#[test]
fn renderer_contiguous_restarts_after_the_old_page_result_is_retired(){
 let _serial=SOURCE_LAWS.lock().unwrap_or_else(std::sync::PoisonError::into_inner);install_launch();let fixture:serde_json::Value=serde_json::from_str(include_str!("../🔣️.json")).unwrap();let law=&fixture["contiguousRestart"];let length=law["length"].as_u64().unwrap()as usize;let data:Vec<u8>=(0..length).map(|index|(index%251)as u8).collect();let path=std::env::temp_dir().join(format!("semio-restart-page-{}",std::process::id()));std::fs::write(&path,&data).unwrap();
 let handle=claim_renderer_source(RendererSourceIoMode::Contiguous{maximum:length as u64},true).unwrap();let(slot,generation)=(handle.slot,handle.generation);wait_until(||with_node(slot,generation,|node|node.caller.ready()).unwrap_or(false));
 with_node(slot,generation,|node|{let deadline=std::time::Instant::now()+std::time::Duration::from_secs(120);let mut crossed=false;while !node.ready{assert!(std::time::Instant::now()<deadline);if !node.request_committed{node.prepare(RendererIoPath::from_path(&path));}let restart=node.contiguous_stage==ContiguousStage::Restarting&&node.invocation.outcome_is_acknowledged()&&node.invocation.result_status().is_none();node.pump();if restart{crossed=true;assert_eq!(law["missingOldResult"],"resumeRestart");assert_ne!(node.failure,Some(RendererSourceIoFailureKind::WrongResult));}assert!(node.failure.is_none(),"contiguous restart refused: {:?}",node.failure);std::thread::yield_now();}assert!(crossed,"must cross the paid result-retirement frontier");assert_eq!(node.published_bytes.as_ref().unwrap().bytes(),data);}).unwrap();
 let bytes=with_node(slot,generation,|node|node.published_bytes.take()).flatten().unwrap();drop(handle);drop(bytes);wait_until(||generation_closed(slot,generation));std::fs::remove_file(path).unwrap();
}

#[test]
fn contiguous_restart_requires_its_explicit_resident_stage(){
 let fixture:serde_json::Value=serde_json::from_str(include_str!("../🔣️.json")).unwrap();let law=&fixture["contiguousRestart"];
 for row in law["missingStatus"].as_array().unwrap(){let stage=match row["stage"].as_str().unwrap(){"awaitingPage"=>ContiguousStage::AwaitingPage,"consumed"=>ContiguousStage::Consumed,"restarting"=>ContiguousStage::Restarting,_=>panic!("unknown stage")};assert_eq!(stage.restarting(),row["restart"].as_bool().unwrap());}
}

#[test]
fn wrong_result_retains_the_typed_contiguous_frontier_without_payload(){
 let _serial=SOURCE_LAWS.lock().unwrap_or_else(std::sync::PoisonError::into_inner);install_launch();let fixture:serde_json::Value=serde_json::from_str(include_str!("../🔣️.json")).unwrap();let handle=claim_renderer_source(RendererSourceIoMode::Contiguous{maximum:16385},true).unwrap();let(slot,generation)=(handle.slot,handle.generation);let error=handle.failure(RendererSourceIoFailureKind::WrongResult);let message=error.to_string();for part in fixture["wrongResultDiagnostics"].as_array().unwrap(){assert!(message.contains(part.as_str().unwrap()),"missing {part}: {message}");}drop(error);wait_until(||generation_closed(slot,generation));
}

