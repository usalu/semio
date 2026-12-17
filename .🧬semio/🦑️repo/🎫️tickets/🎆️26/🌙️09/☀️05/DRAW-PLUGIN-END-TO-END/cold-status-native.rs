mod cold_status_test {
 #[derive(Clone,Copy,PartialEq,Eq)] enum ActiveDocumentArchiveLoadState{Pending,Running,Ready,Cancelled,Fault}
 mod protocol {
  #[derive(PartialEq,Eq,Debug)] pub enum DocumentArchiveLoadState{Pending,Running,Ready,Cancelled,Fault}
  pub struct DocumentArchiveLoadStatus{pub operation:u64,pub state:DocumentArchiveLoadState,pub completed:u64,pub total:u64,pub ahead:u64,pub fault:Vec<u8>}
 }
 fn document_archive_load_completed(a:u64,b:u64,c:u64,d:u64,e:u64)->u64{a+b+c+d+e}
 REPLACE_REPORTED
 struct Active{ready:bool,empty:bool,operation:u64,state:ActiveDocumentArchiveLoadState,replacement_decoded:u64,completed:u64,fold:(u64,u64),stage:u64,members_done:u64,total:u64,ahead:u64,fault:Vec<u8>}
 impl Active { fn terminal(&self)->bool{self.ready} fn inputs_are_empty(&self)->bool{self.empty} REPLACE_EMPTY REPLACE_METHOD }
 #[test] fn cold_fault_status_borrows_without_clone() {
  let original=vec![0,255,42,128,0,9];let a=Active{ready:true,empty:true,operation:71,state:ActiveDocumentArchiveLoadState::Fault,replacement_decoded:2,completed:3,fold:(4,5),stage:6,members_done:7,total:8,ahead:9,fault:original};
  let(status,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||a.status_with_decoded_scoped(10,false));
  assert_eq!(heap.requested_bytes,0);assert!(status.fault.is_empty());assert_eq!(a.fault,[0,255,42,128,0,9]);
  assert_eq!(status.operation,71);assert_eq!(status.state,protocol::DocumentArchiveLoadState::Fault);assert_eq!((status.completed,status.total,status.ahead),(30,23,9));
  let status=a.status_with_decoded_scoped(10,true);assert_eq!(status.fault,[0,255,42,128,0,9]);
 }
 #[test] fn cold_unbound_empty_checks_allocation_not_length() {
  let mut a=Active{ready:true,empty:true,operation:71,state:ActiveDocumentArchiveLoadState::Cancelled,replacement_decoded:0,completed:0,fold:(0,0),stage:0,members_done:0,total:0,ahead:0,fault:Vec::new()};assert!(a.cold_unbound_terminal_empty());a.fault.reserve(1);assert!(!a.cold_unbound_terminal_empty());a.fault=Vec::new();a.empty=false;assert!(!a.cold_unbound_terminal_empty());a.empty=true;a.ready=false;assert!(!a.cold_unbound_terminal_empty());
 }

}
