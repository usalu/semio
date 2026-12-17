use super::*;
#[derive(Debug, PartialEq)] struct Value { source: &'static str, state: u32 }
#[test] fn replacement_and_panic_invalidate_only_the_borrowed_slot() {
 let mut arena = Arena::new(); let a=arena.insert(Value{source:"old",state:0}); let b=arena.insert(Value{source:"sib",state:0}); let before=arena.mutation_stamp(a).unwrap(); let sibling=arena.mutation_stamp(b).unwrap();
 arena.get_mut(a).unwrap().source="new"; assert_ne!(before,arena.mutation_stamp(a).unwrap()); assert_eq!(sibling,arena.mutation_stamp(b).unwrap());
 let before=arena.mutation_stamp(a).unwrap(); let _=std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| { let _loan=arena.get_mut(a).unwrap(); panic!("after loan"); })); assert_ne!(before,arena.mutation_stamp(a).unwrap());
 let before=arena.mutation_stamp(a).unwrap(); *arena.get_mut(a).unwrap()=Value{source:"alt",state:0}; assert_ne!(before,arena.mutation_stamp(a).unwrap());
}
#[test] fn remove_reuse_and_exhaustion_refuse_before_mutation() {
 let mut arena=Arena::new(); let a=arena.insert(Value{source:"old",state:0}); let old=arena.mutation_stamp(a).unwrap(); assert_eq!(arena.remove(a).unwrap().source,"old"); assert_eq!(arena.mutation_stamp(a),None); let b=arena.insert(Value{source:"new",state:0}); assert_ne!(old,arena.mutation_stamp(b).unwrap());
 arena.serial=u64::MAX; let stamp=arena.mutation_stamp(b).unwrap(); assert!(arena.get_mut(b).is_none()); assert_eq!(arena.mutation_stamp(b),Some(stamp)); assert_eq!(arena.get(b).unwrap().source,"new"); assert!(arena.try_insert(Value{source:"bad",state:0}).is_err()); assert_eq!(arena.mutation_stamp(b),Some(stamp));
}
#[test] fn stale_id_does_not_consume_serial() { let mut arena=Arena::new(); let a=arena.insert(Value{source:"old",state:0}); arena.remove(a); let b=arena.insert(Value{source:"new",state:0}); let serial=arena.serial; assert!(arena.get_mut(a).is_none()); assert_eq!(arena.serial,serial); assert!(arena.get(b).is_some()); }

#[test] fn tail_retirement_reused_id_has_a_fresh_stamp() {
 let mut arena=Arena::new(); let a=arena.insert(Value{source:"old",state:0}); let prior=arena.mutation_stamp(a).unwrap(); arena.remove(a); assert!(!arena.close_vacant_step()); let b=arena.insert(Value{source:"new",state:0}); assert_eq!(a,b); assert_ne!(prior,arena.mutation_stamp(b).unwrap());
}

impl ArenaStateProjection for Value { type State = u32; type Flags = u32; fn state_mut(&mut self) -> &mut u32 { &mut self.state } fn flags_mut(&mut self) -> &mut u32 { &mut self.state } }
#[test] fn field_only_loan_keeps_source_stamp_and_cannot_replace_the_value() {
 let mut arena=Arena::new(); let a=arena.insert(Value{source:"old",state:0}); let before=arena.mutation_stamp(a).unwrap(); *arena.state_mut(a).unwrap()=42; assert_eq!(arena.mutation_stamp(a),Some(before)); assert_eq!(arena.get(a).unwrap(),&Value{source:"old",state:42});
 let before=arena.mutation_stamp(a).unwrap(); arena.get_mut(a).unwrap().source="new"; assert_ne!(arena.mutation_stamp(a),Some(before));
}

#[test] fn separate_arenas_can_repeat_the_same_stamp_and_id() { let mut a=Arena::new();let mut b=Arena::new();let x=a.insert(Value{source:"old",state:0});let y=b.insert(Value{source:"new",state:0});assert_eq!(x,y);assert_eq!(a.mutation_stamp(x),b.mutation_stamp(y));assert_ne!(a.get(x).unwrap().source,b.get(y).unwrap().source); }
