fn main(){
 let grant=semio_framework_value_retained_clone::RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:0,maximum_capacity_bytes:0,maximum_release_bytes:0,maximum_depth:2};
 let mut slot=OriginalOutcomeDescriptorSlot::empty();let original=OriginalOutcomeDescriptor::from_original(JobOutcomeKind::Progress{applied_progress:16},73u64,[None,None]);assert!(!original.is_terminal());slot.retain(original).unwrap();
 assert!(matches!(slot.original().unwrap().progress().unwrap(),OriginalOutcomeView::Progress{applied_progress:16,admission} if *admission==73));
 assert!(slot.original().unwrap().yielded().is_err());
 let denied=slot.close_step(semio_framework_value_retained_clone::RetainedCloneGrant{maximum_items:0,..grant});assert_eq!(denied.work,0);assert_eq!(denied.result.unwrap().progress(),Default::default());assert!(slot.original().unwrap().progress().is_ok());
 let first=slot.close_step(grant);assert_eq!(first.work,1);let receipt=first.result.unwrap().progress();assert_eq!((receipt.copied_items,receipt.copied_bytes),(1,0));assert!(slot.original().unwrap().progress().is_err());assert!(slot.original().unwrap().is_acknowledged());
 let last=slot.close_step(grant);assert_eq!(last.work,1);assert_eq!(last.result.unwrap().progress().copied_items,1);assert!(slot.is_empty());println!("original descriptor progress view and funded acknowledgement passed");
}
