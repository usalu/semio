
struct ReadyRecoveryPreparation { closing: bool, recovered: bool, closed: bool, taken: bool }
impl ArtifactReplayPreparation<u64,u64> for ReadyRecoveryPreparation {
 fn advance_demands(&self,_:usize,_:u64)->Result<RetirementDemand,ValueError>{Ok(RetirementDemand{depth:1,..Default::default()})}
 fn last_turn_work(&self)->u64{0}
 fn advance(&mut self,_:usize,_:ArtifactStoreOneItemGrant,_:&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>)->Result<ArtifactReplayPreparationStep,semio_framework_value::OriginalRetirementFailure>{Ok(ArtifactReplayPreparationStep::Prepared(Default::default()))}
 fn pending_receiving_recovery(&self)->bool{self.closing&&!self.recovered}
 fn pending_receiving_demand(&self)->Option<RetirementDemand>{self.pending_receiving_recovery().then_some(RetirementDemand{copy_bytes:size_of::<bool>(),depth:1,..Default::default()})}
 fn recover_receiving(&mut self,_:usize,_:&mut semio_framework_value_native_decoding_loan::NativeRetirementDecodeControl<'_,'_>)->semio_framework_value::RetainedWorkOutcome<RetainedCloneProgress,semio_framework_value::OriginalRetirementFailure>{self.recovered=true;semio_framework_value::RetainedWorkOutcome{result:Ok(RetainedCloneProgress{copied_items:1,copied_bytes:size_of::<bool>(),..Default::default()}),work:1}}
 fn take_prepared(&mut self)->Option<ArtifactReplayPrepared<u64,u64>>{if self.taken{return None}self.taken=true;Some(ArtifactReplayPrepared{next:None,inverse:Ok(Default::default()),messages:Vec::new(),apply_refusal:None,input_refusal:None,foreign_steps:false})}
 fn cancel(&mut self){self.closing=true}
 fn begin_close(&mut self){self.closing=true}
 fn close_demands(&self,_:usize)->Result<RetirementDemand,ValueError>{Ok(RetirementDemand{depth:1,..Default::default()})}
 fn close_work_demand(&self,_:usize)->Result<u64,ValueError>{Ok(1)}
 fn next_close_copy_byte_demand(&self)->Result<usize,ValueError>{Ok(0)}
 fn next_close_capacity_byte_demand(&self,_:usize)->Result<usize,ValueError>{Ok(0)}
 fn next_close_release_byte_demand(&self)->Result<usize,ValueError>{Ok(0)}
 fn next_close_depth_demand(&self)->Result<usize,ValueError>{Ok(1)}
 fn close_step(&mut self,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>,_:&mut dyn semio_framework_value::OriginalRetirementControl)->semio_framework_value::OriginalRetirementPoll{let result=(||->Result<RetainedCloneStep,Exit>{if !self.recovered{return Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner,"fixture recovery was skipped").into())}if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}self.closed=true;Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,..Default::default()}))})();Exit::settle(effect,result)}
 fn terminal_is_empty(&self)->bool{self.closed}
}

#[test]
fn prepared_derived_operation_recovers_its_original_retiring_task_before_erased_close(){
 let fixture:serde_json::Value=serde_json::from_str(include_str!("replay-recovery-route-dec29.json")).unwrap();let law=&fixture["cases"][1];assert_eq!((law["closing"].as_bool(),law["taskClose"].as_bool(),law["pending"].as_bool(),law["recover"].as_bool()),(Some(false),Some(true),Some(true),Some(true)));
 let mut bank=bank();let mut callback=|_:semio_framework_value_native_owned::native_decoding::NativeDecodeProgress|true;let mut recipient=semio_framework_value_native_owned::native_decoding::NativeDecodeRetirementRecipient::new();let mut receiving=semio_framework_value_native_owned::native_decoding::NativeDecodeControl::new(1<<20,&mut callback);receiving.install_retirement_recipient(&mut recipient).unwrap();
 with_work(1024,&mut receiving,|receiving|{let context=ArtifactReplayPreparationContext{mode:ArtifactReplayPreparationMode::Prefix,operation_index:0,generation:7,base_revision:[9;32]};let cursor=ReadyRecoveryPreparation{closing:false,recovered:false,closed:false,taken:false};
 let mut owner=ArtifactDerivedOperation::<u64,u64>{base:ManuallyDrop::new(None),producer:ManuallyDrop::new(None),registry:None,context,failed_read:ManuallyDrop::new(None),failed_input:ManuallyDrop::new(None),registry_close:ManuallyDrop::new(None),mode:ArtifactDerivedOperationMode::Provisional,policy:protocol::MergePolicy::default(),task:ManuallyDrop::new(Some(ArtifactReplayPreparationTask::new(context,Box::new(cursor)))),task_close:ManuallyDrop::new(None),prepared:ManuallyDrop::new(None),mutation:ManuallyDrop::new(None),retirement:ManuallyDrop::new(None),snapshots:ManuallyDrop::new(None),mutations:ManuallyDrop::new(None),factory_pending:std::array::from_fn(|_|None),factory_close:None,message:0,accepted:true,ready:false,finished:false,closing:false,last_work:0,progress:Default::default()};
 let g=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:1<<16,maximum_capacity_bytes:1<<16,maximum_release_bytes:1<<16,maximum_depth:64};
 owner.step(7,[9;32],4096,g,receiving,&mut||false).unwrap();assert!(owner.ready);owner.step(7,[9;32],4096,g,receiving,&mut||false).unwrap();assert!(!owner.closing&&owner.task_close.is_some()&&owner.pending_receiving_recovery());assert_eq!(owner.demands(7,[9;32],4096,1024).unwrap().copy_bytes,size_of::<bool>());
 let denied=RetainedCloneGrant{maximum_items:fixture["deniedItems"].as_u64().unwrap() as usize,..g};assert_eq!(owner.step(7,[9;32],4096,denied,receiving,&mut||false).unwrap().progress(),Default::default());assert!(owner.pending_receiving_recovery());
 let mut other_callback=|_:semio_framework_value_native_owned::native_decoding::NativeDecodeProgress|true;let mut other_recipient=semio_framework_value_native_owned::native_decoding::NativeDecodeRetirementRecipient::new();let mut other=semio_framework_value_native_owned::native_decoding::NativeDecodeControl::new(1<<20,&mut other_callback);other.install_retirement_recipient(&mut other_recipient).unwrap();
 let foreign=with_work(1024,&mut other,|other|owner.step(7,[9;32],4096,g,other,&mut||false)).unwrap_err();assert_eq!(foreign.primary().unwrap().kind,ValueRefusalKind::OwnershipLimit);assert!(owner.pending_receiving_recovery());
 owner.step(7,[9;32],4096,g,receiving,&mut||false).unwrap();assert!(!owner.pending_receiving_recovery());
 for _ in 0..1024{if owner.is_finished(){break}owner.step(7,[9;32],4096,g,receiving,&mut||false).unwrap();}assert!(owner.is_finished());owner.cancel();for _ in 0..1024{if owner.terminal_is_empty(){break}owner.step(7,[9;32],4096,g,receiving,&mut||false).unwrap();}assert!(owner.terminal_is_empty());for _ in 0..16{if !receiving.has_retirement_failure_storage(){break}let(step,heap)=drive_observed(&mut bank,g,|effect|receiving.close_retirement_recipient(g.maximum_copy_bytes,effect));assert_eq!(step.unwrap().progress().released_bytes,heap.released_bytes);}assert!(!receiving.has_retirement_failure_storage());Ok::<_,ValueError>(())}).unwrap();finish(bank);
}
