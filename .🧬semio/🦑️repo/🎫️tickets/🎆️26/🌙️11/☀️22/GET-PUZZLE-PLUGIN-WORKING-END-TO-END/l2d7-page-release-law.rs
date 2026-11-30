/// ✂️ LAW: a full 4096-byte page retires in two steps, its header detach and then its release, so no quote of the ladder exceeds one page-sized turn and every step stays within its quote.
#[test]
fn original_controlled_full_page_release_is_two_steps_within_one_page_turn(){
 let ceiling=semio_framework_value_retirement::retirement::COLD_RELEASE_CEILING_BYTES;
 let mut list=PagedList::<u8,{usize::MAX}>::default();
 for index in 0..8u8{list.try_push(index).unwrap();}
 let mut owner=ControlledRetirement::new(Ladder(list)).map_err(|(error,_)|error).unwrap();
 let(mut largest,mut turns,mut released)=(0usize,0usize,0usize);
 while !owner.terminal_is_empty(){
  turns+=1;assert!(turns<64,"eight octets, one page: one item per turn, a header detach and a release");
  let demand=owner.next_demand(4096).unwrap();
  assert!(demand.copy_bytes+demand.capacity_bytes+demand.release_bytes<=ceiling,"quote {demand:?} exceeds one page-sized turn");
  largest=largest.max(demand.release_bytes);
  let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:demand.copy_bytes,maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth};
  let(outcome,heap)=drove(grant,|effect|owner.step(4096,effect));
  let step=outcome.result.unwrap();
  assert!(step.progress().fits(grant));assert_eq!((step.progress().retained_capacity_bytes,step.progress().released_bytes),heap);
  released+=step.progress().released_bytes;
 }
 assert_eq!(largest,4096,"the full page is quoted and released as one backing");
 assert!(released>=4096);
}
