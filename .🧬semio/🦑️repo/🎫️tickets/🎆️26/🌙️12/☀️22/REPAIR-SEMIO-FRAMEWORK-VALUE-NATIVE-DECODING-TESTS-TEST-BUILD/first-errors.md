# 🩹 First Errors of `semio-framework-value-native-decoding-tests` (tests)

Workspace `🧰️framework/Cargo.toml`, revision `tree-20261222T0000`, checked on g1-m02 at 2026-12-22T06:03:10Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path 🧰️framework/Cargo.toml --jobs 4 -p semio-framework-value-paged-text -p semio-framework-value -p semio-framework-value-paged -p semio-framework-value-sort -p semio-framework-value-snapshot-read -p semio-framework-value-snapshot-read-registry -p semio-framework-value-snapshot-projection -p semio-framework-value-read -p semio-framework-value-source-hold -p semio-framework-value-native-ordered-engine -p semio-framework-value-ordered -p semio-framework-value-native-encoding -p semio-framework-value-native-encoding-action-tests -p semio-framework-value-native-encoding-tests -p semio-framework-value-native-decoding-retirement -p semio-framework-value-native-decoding-loan -p semio-framework-value-native-receiving-frame -p semio-framework-value-native-shared-slots -p semio-framework-value-native-shared-field -p semio-framework-value-native-decode-handoff -p semio-framework-value-native-decoding -p semio-framework-value-native-outcome -p semio-framework-value-native-number -p semio-framework-value-native-decoding-tests`

## Error 1 (🔨️modules/🌱️value/🛬️decode/🧪️tests/📦️packages/🦀️rust/../../../🫴️recipient/🎟️work/🧪️tests/recipient-close.rs:13)

```text
error[E0050]: method `close_step` has 2 parameters but the declaration in trait `close_step` has 3
  --> 🔨️modules/🌱️value/🛬️decode/🧪️tests/📦️packages/🦀️rust/../../../🫴️recipient/🎟️work/🧪️tests/recipient-close.rs:13:567
   |
13 | ...r.is_none()}fn close_step(&mut self,_:&mut RetainedAllocationEffect<'_>)->OriginalRetirementPoll{panic!("child close requires the...
   |                              ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ expected 3 parameters, found 2
   |
   = note: `close_step` from trait: `fn(&mut Self, usize, &mut semio_framework_value_native_decoding::RetainedAllocationEffect<'_>) -> semio_framework_value_native_decoding::RetainedWorkPoll<semio_framework_value_native_decoding::RetainedCloneStep, OriginalRetirementFailure>`
help: add the missing parameter from the trait
   |
13 | impl ErasedSnapshotRetirement for Child{fn next_copy_byte_demand(&self)->Result<usize,ValueError>{Ok(0)}fn next_capacity_byte_demand(&self,_:usize)->Result<usize,ValueError>{Ok(0)}fn next_release_byte_demand(&self)->Result<usize,ValueError>{Ok(0)}fn next_depth_demand(&self)->Result<usize,ValueError>{Ok(1)}fn next_demand(&self,_:usize)->Result<RetirementDemand,ValueError>{Ok(RetirementDemand{depth:1,..Default::default()})}fn next_computational_work(&self,_:usize)->Result<u64,ValueError>{Ok(1)}fn terminal_is_empty(&self)->bool{self.error.is_none()}fn close_step(&mut self,_:&mut RetainedAllocationEffect<'_>, _effect: &mut semio_framework_value_native_decoding::RetainedAllocationEffect<'_>)->OriginalRetirementPoll{panic!("child close requires the original borrowed reply")}fn close_into<'r>(&mut self,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,RetainedCloneStep,OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{self.calls.fetch_add(1,Ordering::SeqCst);assert!(effect.performed(1)?);reply.complete(Err(self.error.take().unwrap().into()));panic!("original child unwinds after recording its refusal")}fn recover_close_into<'r>(&mut self,_:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,RetainedCloneStep,OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{self.recoveries.fetch_add(1,Ordering::SeqCst);Ok(reply.pending())}}
   |                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                    +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
```

## Error 2 (🔨️modules/🌱️value/🛬️decode/🧪️tests/📦️packages/🦀️rust/../../../🫴️recipient/🎟️work/🧪️tests/recipient-close.rs:13)

```text
error[E0050]: method `close_into` has 3 parameters but the declaration in trait `semio_framework_value_native_decoding::ErasedSnapshotRetirement::close_into` has 4
  --> 🔨️modules/🌱️value/🛬️decode/🧪️tests/📦️packages/🦀️rust/../../../🫴️recipient/🎟️work/🧪️tests/recipient-close.rs:13:715
   |
13 | ...r>(&mut self,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,RetainedCloneStep,OriginalRetirementFailure>)->...
   |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ expected 4 parameters, found 3
   |
   = note: `close_into` from trait: `fn(&mut Self, usize, &mut semio_framework_value_native_decoding::RetainedAllocationEffect<'_>, semio_framework_value_native_decoding::OriginalEffectReply<'reply, semio_framework_value_native_decoding::RetainedCloneStep, OriginalRetirementFailure>) -> Result<semio_framework_value_native_decoding::OriginalEffectReplyComplete<'reply, semio_framework_value_native_decoding::RetainedCloneStep, OriginalRetirementFailure>, semio_framework_value_native_decoding::ValueError>`
help: add the missing parameter from the trait
   |
13 | impl ErasedSnapshotRetirement for Child{fn next_copy_byte_demand(&self)->Result<usize,ValueError>{Ok(0)}fn next_capacity_byte_demand(&self,_:usize)->Result<usize,ValueError>{Ok(0)}fn next_release_byte_demand(&self)->Result<usize,ValueError>{Ok(0)}fn next_depth_demand(&self)->Result<usize,ValueError>{Ok(1)}fn next_demand(&self,_:usize)->Result<RetirementDemand,ValueError>{Ok(RetirementDemand{depth:1,..Default::default()})}fn next_computational_work(&self,_:usize)->Result<u64,ValueError>{Ok(1)}fn terminal_is_empty(&self)->bool{self.error.is_none()}fn close_step(&mut self,_:&mut RetainedAllocationEffect<'_>)->OriginalRetirementPoll{panic!("child close requires the original borrowed reply")}fn close_into<'r>(&mut self,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,RetainedCloneStep,OriginalRetirementFailure>, _reply: semio_framework_value_native_decoding::OriginalEffectReply<'reply, semio_framework_value_native_decoding::RetainedCloneStep, OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{self.calls.fetch_add(1,Ordering::SeqCst);assert!(effect.performed(1)?);reply.complete(Err(self.error.take().unwrap().into()));panic!("original child unwinds after recording its refusal")}fn recover_close_into<'r>(&mut self,_:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,RetainedCloneStep,OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{self.recoveries.fetch_add(1,Ordering::SeqCst);Ok(reply.pending())}}
   |                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                       +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
```

## Error 3 (🔨️modules/🌱️value/🛬️decode/🧪️tests/📦️packages/🦀️rust/../../../🫴️recipient/🎟️work/🧪️tests/recipient-close.rs:13)

```text
error[E0050]: method `recover_close_into` has 3 parameters but the declaration in trait `semio_framework_value_native_decoding::ErasedSnapshotRetirement::recover_close_into` has 4
  --> 🔨️modules/🌱️value/🛬️decode/🧪️tests/📦️packages/🦀️rust/../../../🫴️recipient/🎟️work/🧪️tests/recipient-close.rs:13:1150
   |
13 | ...r>(&mut self,_:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,RetainedCloneStep,OriginalRetirementFailure>)->Resu...
   |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ expected 4 parameters, found 3
   |
   = note: `recover_close_into` from trait: `fn(&mut Self, usize, &mut semio_framework_value_native_decoding::RetainedAllocationEffect<'_>, semio_framework_value_native_decoding::OriginalEffectReply<'reply, semio_framework_value_native_decoding::RetainedCloneStep, OriginalRetirementFailure>) -> Result<semio_framework_value_native_decoding::OriginalEffectReplyComplete<'reply, semio_framework_value_native_decoding::RetainedCloneStep, OriginalRetirementFailure>, semio_framework_value_native_decoding::ValueError>`
help: add the missing parameter from the trait
   |
13 | impl ErasedSnapshotRetirement for Child{fn next_copy_byte_demand(&self)->Result<usize,ValueError>{Ok(0)}fn next_capacity_byte_demand(&self,_:usize)->Result<usize,ValueError>{Ok(0)}fn next_release_byte_demand(&self)->Result<usize,ValueError>{Ok(0)}fn next_depth_demand(&self)->Result<usize,ValueError>{Ok(1)}fn next_demand(&self,_:usize)->Result<RetirementDemand,ValueError>{Ok(RetirementDemand{depth:1,..Default::default()})}fn next_computational_work(&self,_:usize)->Result<u64,ValueError>{Ok(1)}fn terminal_is_empty(&self)->bool{self.error.is_none()}fn close_step(&mut self,_:&mut RetainedAllocationEffect<'_>)->OriginalRetirementPoll{panic!("child close requires the original borrowed reply")}fn close_into<'r>(&mut self,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,RetainedCloneStep,OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{self.calls.fetch_add(1,Ordering::SeqCst);assert!(effect.performed(1)?);reply.complete(Err(self.error.take().unwrap().into()));panic!("original child unwinds after recording its refusal")}fn recover_close_into<'r>(&mut self,_:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,RetainedCloneStep,OriginalRetirementFailure>, _reply: semio_framework_value_native_decoding::OriginalEffectReply<'reply, semio_framework_value_native_decoding::RetainedCloneStep, OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{self.recoveries.fetch_add(1,Ordering::SeqCst);Ok(reply.pending())}}
   |                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                     +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
```

## Error 4 (🔨️modules/🌱️value/🛬️decode/🧪️tests/📦️packages/🦀️rust/../../../🫴️recipient/🎟️work/🧪️tests/recipient-close.rs:7)

```text
error[E0061]: this method takes 3 arguments but 2 arguments were supplied
   --> 🔨️modules/🌱️value/🛬️decode/🧪️tests/📦️packages/🦀️rust/../../../🫴️recipient/🎟️work/🧪️tests/recipient-close.rs:7:591
    |
  7 | ...lueError>where 'b:'a{self.recipient.close_into(effect,reply)}fn recover<'r,'a,'b>(&mut self,_:&mut (),effect:&mut RetainedAlloca...
    |                                        ^^^^^^^^^^ ------ argument #1 of type `usize` is missing
    |
note: method defined here
   --> 🔨️modules/🌱️value/♻️retirement/🧬️contract/📦️packages/🦀️rust/../../🦀️.rs:131:8
    |
131 |     fn close_into<'reply>(&mut self,body:usize,_effect:&mut crate::RetainedAllocationEffect<'_>,_reply:semio_framework_value_contro...
    |        ^^^^^^^^^^
help: provide the argument
    |
  7 - impl OriginalEffectProducer for Parent{type Output=RetainedCloneStep;type Failure=OriginalRetirementFailure;type Context<'a,'b>=() where 'b:'a;fn validate_context<'a,'b>(&self,_:&())->Result<(),ValueError>where 'b:'a{Ok(())}fn source_turn<'a,'b>(&self,_:&())->Option<OriginalSourceTurnIdentity>where 'b:'a{None}fn receive<'r,'a,'b>(&mut self,_:&mut (),effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,RetainedCloneStep,OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,OriginalRetirementFailure>,ValueError>where 'b:'a{self.recipient.close_into(effect,reply)}fn recover<'r,'a,'b>(&mut self,_:&mut (),effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,RetainedCloneStep,OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,OriginalRetirementFailure>,ValueError>where 'b:'a{self.recipient.recover_close_into(effect,reply)}}
  7 + impl OriginalEffectProducer for Parent{type Output=RetainedCloneStep;type Failure=OriginalRetirementFailure;type Context<'a,'b>=() where 'b:'a;fn validate_context<'a,'b>(&self,_:&())->Result<(),ValueError>where 'b:'a{Ok(())}fn source_turn<'a,'b>(&self,_:&())->Option<OriginalSourceTurnIdentity>where 'b:'a{None}fn receive<'r,'a,'b>(&mut self,_:&mut (),effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,RetainedCloneStep,OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,OriginalRetirementFailure>,ValueError>where 'b:'a{self.recipient.close_into(/* usize */, effect, reply)}fn recover<'r,'a,'b>(&mut self,_:&mut (),effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,RetainedCloneStep,OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,OriginalRetirementFailure>,ValueError>where 'b:'a{self.recipient.recover_close_into(effect,reply)}}
    |
```

## Error 5 (🔨️modules/🌱️value/🛬️decode/🧪️tests/📦️packages/🦀️rust/../../../🫴️recipient/🎟️work/🧪️tests/recipient-close.rs:7)

```text
error[E0061]: this method takes 3 arguments but 2 arguments were supplied
   --> 🔨️modules/🌱️value/🛬️decode/🧪️tests/📦️packages/🦀️rust/../../../🫴️recipient/🎟️work/🧪️tests/recipient-close.rs:7:895
    |
  7 | ...rror>where 'b:'a{self.recipient.recover_close_into(effect,reply)}}
    |                                    ^^^^^^^^^^^^^^^^^^ ------ argument #1 of type `usize` is missing
    |
note: method defined here
   --> 🔨️modules/🌱️value/♻️retirement/🧬️contract/📦️packages/🦀️rust/../../🦀️.rs:133:8
    |
133 |     fn recover_close_into<'reply>(&mut self,body:usize,_effect:&mut crate::RetainedAllocationEffect<'_>,_reply:semio_framework_valu...
    |        ^^^^^^^^^^^^^^^^^^
help: provide the argument
    |
  7 - impl OriginalEffectProducer for Parent{type Output=RetainedCloneStep;type Failure=OriginalRetirementFailure;type Context<'a,'b>=() where 'b:'a;fn validate_context<'a,'b>(&self,_:&())->Result<(),ValueError>where 'b:'a{Ok(())}fn source_turn<'a,'b>(&self,_:&())->Option<OriginalSourceTurnIdentity>where 'b:'a{None}fn receive<'r,'a,'b>(&mut self,_:&mut (),effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,RetainedCloneStep,OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,OriginalRetirementFailure>,ValueError>where 'b:'a{self.recipient.close_into(effect,reply)}fn recover<'r,'a,'b>(&mut self,_:&mut (),effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,RetainedCloneStep,OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,OriginalRetirementFailure>,ValueError>where 'b:'a{self.recipient.recover_close_into(effect,reply)}}
  7 + impl OriginalEffectProducer for Parent{type Output=RetainedCloneStep;type Failure=OriginalRetirementFailure;type Context<'a,'b>=() where 'b:'a;fn validate_context<'a,'b>(&self,_:&())->Result<(),ValueError>where 'b:'a{Ok(())}fn source_turn<'a,'b>(&self,_:&())->Option<OriginalSourceTurnIdentity>where 'b:'a{None}fn receive<'r,'a,'b>(&mut self,_:&mut (),effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,RetainedCloneStep,OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,OriginalRetirementFailure>,ValueError>where 'b:'a{self.recipient.close_into(effect,reply)}fn recover<'r,'a,'b>(&mut self,_:&mut (),effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,RetainedCloneStep,OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,OriginalRetirementFailure>,ValueError>where 'b:'a{self.recipient.recover_close_into(/* usize */, effect, reply)}}
    |
```

## Error 6 (🔨️modules/🌱️value/🛬️decode/🧪️tests/📦️packages/🦀️rust/../../../🏭️construction/📦️effect/🧪️tests/retained-outcome.rs:88)

```text
error[E0616]: field `effect` of struct `NativeReceivingChild` is private
  --> 🔨️modules/🌱️value/🛬️decode/🧪️tests/📦️packages/🦀️rust/../../../🏭️construction/📦️effect/🧪️tests/retained-outcome.rs:88:139
   |
88 | ....receive_original_effect_retained(demand,1,&mut child.effect,&mut counter,&mut context)}).unwrap();assert!(matches!(state,NativeR...
   |                                                          ^^^^^^ private field
```

## Error 7 (🔨️modules/🌱️value/🛬️decode/🧪️tests/📦️packages/🦀️rust/../../../🏭️construction/📦️effect/🧪️tests/retained-outcome.rs:244)

```text
error[E0616]: field `effect` of struct `NativeReceivingChild` is private
   --> 🔨️modules/🌱️value/🛬️decode/🧪️tests/📦️packages/🦀️rust/../../../🏭️construction/📦️effect/🧪️tests/retained-outcome.rs:244:1991
    |
244 | ..."emptyAfterCancel"].as_bool().unwrap());assert!(child.effect.is_pristine());assert!(output.is_none());assert!(producer.into_prod...
    |                                                          ^^^^^^ private field
```

## Error 8 (🔨️modules/🌱️value/🛬️decode/🧪️tests/📦️packages/🦀️rust/../../../🏭️construction/📦️effect/🧪️tests/retained-outcome.rs:250)

```text
error[E0599]: no method named `retryable_without_semantic_custody` found for struct `NativeReceivingObservedPoll` in the current scope
   --> 🔨️modules/🌱️value/🛬️decode/🧪️tests/📦️packages/🦀️rust/../../../🏭️construction/📦️effect/🧪️tests/retained-outcome.rs:250:893
    |
250 | ...ssert_eq!(denied_poll.retryable_without_semantic_custody(),fixture["untouchedRetryable"].as_bool().unwrap());assert_eq!(counter....
    |                          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ method not found in `NativeReceivingObservedPoll`
```
