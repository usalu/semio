# 🩹 First Errors of `semio-framework-replication-retained-field-prep` (tests)

Workspace `🧰️framework/Cargo.toml`, revision `tree-20261222T0000`, checked on g1-m02 at 2026-12-22T06:04:50Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path 🧰️framework/Cargo.toml --jobs 4 -p semio-framework-replication-retained -p semio-framework-replication-retained-key -p semio-framework-replication-retained-selection-index -p semio-framework-replication-retained-diff -p semio-framework-replication-retained-field -p semio-framework-replication-retained-field-prep -p semio-framework-replication-format -p semio-framework-replication-command-ingress -p semio-framework-replication-local-interaction -p semio-framework-replication-presence -p semio-framework-replication-frames -p semio-framework-replication-interaction -p semio-framework-replication -p semio-framework-replication-crypto -p semio-framework-replication-causal -p semio-framework-replication-history -p semio-framework-replication-history-index -p semio-framework-replication-history-tests -p semio-framework-replication-wire-core -p semio-framework-dispatch-macros -p semio-framework-machine-derive -p semio-framework-machine -p semio-framework-hash -p semio-framework-number`

## Error 1 (🔨️modules/📡️replication/🎮️mutation/🧳️retained/🪡️field/🧳️preparation/📦️packages/🦀️rust/tests/producer.rs:37)

```text
error[E0050]: method `close_into` has 3 parameters but the declaration in trait `semio_framework_value_retained_clone::RetainedCloneCursor::close_into` has 4
  --> 🔨️modules/📡️replication/🎮️mutation/🧳️retained/🪡️field/🧳️preparation/📦️packages/🦀️rust/tests/producer.rs:37:20
   |
37 | ...r>(&mut self,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,RetainedCloneStep,OriginalRetirementFailure>)->...
   |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ expected 4 parameters, found 3
   |
   = note: `close_into` from trait: `fn(&mut Self, usize, &mut semio_framework_value_retained_clone::RetainedAllocationEffect<'_>, semio_framework_value_retained_clone::OriginalEffectReply<'reply, semio_framework_value_retained_clone::RetainedCloneStep, semio_framework_value_retained_clone::OriginalRetirementFailure>) -> Result<semio_framework_value_retained_clone::OriginalEffectReplyComplete<'reply, semio_framework_value_retained_clone::RetainedCloneStep, semio_framework_value_retained_clone::OriginalRetirementFailure>, semio_framework_value_retained_clone::ValueError>`
help: add the missing parameter from the trait
   |
37 |  fn close_into<'r>(&mut self,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,RetainedCloneStep,OriginalRetirementFailure>, _reply: semio_framework_value_retained_clone::OriginalEffectReply<'reply, semio_framework_value_retained_clone::RetainedCloneStep, semio_framework_value_retained_clone::OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{if self.value.is_none(){return Ok(reply.complete(Ok(RetainedCloneStep::Complete(Default::default()))))}let demand=self.close_demands(0)?;if effect.remaining_work_units()?<1||!retained_clone_grant_admits(effect.grant(),demand){return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default()))))}assert!(effect.performed(1)?);self.value=None;Ok(reply.complete(Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))))}
   |                                                                                                                                                +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
```

## Error 2 (🔨️modules/📡️replication/🎮️mutation/🧳️retained/🪡️field/🧳️preparation/📦️packages/🦀️rust/tests/producer.rs:62)

```text
error[E0050]: method `close_into` has 3 parameters but the declaration in trait `semio_framework_value_retained_clone::RetainedCloneCursor::close_into` has 4
  --> 🔨️modules/📡️replication/🎮️mutation/🧳️retained/🪡️field/🧳️preparation/📦️packages/🦀️rust/tests/producer.rs:62:20
   |
62 | ...r>(&mut self,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,RetainedCloneStep,OriginalRetirementFailure>)->...
   |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ expected 4 parameters, found 3
   |
   = note: `close_into` from trait: `fn(&mut Self, usize, &mut semio_framework_value_retained_clone::RetainedAllocationEffect<'_>, semio_framework_value_retained_clone::OriginalEffectReply<'reply, semio_framework_value_retained_clone::RetainedCloneStep, semio_framework_value_retained_clone::OriginalRetirementFailure>) -> Result<semio_framework_value_retained_clone::OriginalEffectReplyComplete<'reply, semio_framework_value_retained_clone::RetainedCloneStep, semio_framework_value_retained_clone::OriginalRetirementFailure>, semio_framework_value_retained_clone::ValueError>`
help: add the missing parameter from the trait
   |
62 |  fn close_into<'r>(&mut self,effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,RetainedCloneStep,OriginalRetirementFailure>, _reply: semio_framework_value_retained_clone::OriginalEffectReply<'reply, semio_framework_value_retained_clone::RetainedCloneStep, semio_framework_value_retained_clone::OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{if self.stage==0{return Ok(reply.complete(Ok(RetainedCloneStep::Complete(Default::default()))))}let d=self.close_demands(0)?;if effect.remaining_work_units()?<1||!retained_clone_grant_admits(effect.grant(),d){return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default()))))}assert!(effect.performed(1)?);self.stage=0;Ok(reply.complete(Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}))))}
   |                                                                                                                                                +++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++
```

## Error 3 (🔨️modules/📡️replication/🎮️mutation/🧳️retained/🪡️field/🧳️preparation/📦️packages/🦀️rust/tests/producer.rs:13)

```text
error[E0061]: this method takes 3 arguments but 2 arguments were supplied
  --> 🔨️modules/📡️replication/🎮️mutation/🧳️retained/🪡️field/🧳️preparation/📦️packages/🦀️rust/tests/producer.rs:13:663
   |
13 | ...elf::Failure>,ValueError>where 'b:'a{c.close_into(e,r)}fn recover<'r,'a,'b>(&mut self,c:&mut Self::Context<'a,'b>,e:&mut Retained...
   |                                           ^^^^^^^^^^ - argument #1 of type `usize` is missing
   |
note: method defined here
  --> 🔨️modules/🌱️value/🧬️retained-clone/🔗️source/📦️packages/🦀️rust/../../../🔗️projection/🦀️.rs:45:12
   |
45 |     pub fn close_into<'r>(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,reply:crate::retained_clone::Original...
   |            ^^^^^^^^^^
help: provide the argument
   |
13 - impl<T:RetainedClone> OriginalEffectProducer for CloseProjection<T>{type Output=RetainedCloneStep;type Failure=OriginalRetirementFailure;type Context<'a,'b>=&'a mut RetainedOwnedProjection<T> where 'b:'a;fn validate_context<'a,'b>(&self,_:&Self::Context<'a,'b>)->Result<(),ValueError>where 'b:'a{Ok(())}fn source_turn<'a,'b>(&self,_:&Self::Context<'a,'b>)->Option<OriginalSourceTurnIdentity>where 'b:'a{Some(self.source)}fn receive<'r,'a,'b>(&mut self,c:&mut Self::Context<'a,'b>,e:&mut RetainedAllocationEffect<'_>,r:OriginalEffectReply<'r,Self::Output,Self::Failure>)->Result<OriginalEffectReplyComplete<'r,Self::Output,Self::Failure>,ValueError>where 'b:'a{c.close_into(e,r)}fn recover<'r,'a,'b>(&mut self,c:&mut Self::Context<'a,'b>,e:&mut RetainedAllocationEffect<'_>,r:OriginalEffectReply<'r,Self::Output,Self::Failure>)->Result<OriginalEffectReplyComplete<'r,Self::Output,Self::Failure>,ValueError>where 'b:'a{c.recover_close_into(e,r)}}
13 + impl<T:RetainedClone> OriginalEffectProducer for CloseProjection<T>{type Output=RetainedCloneStep;type Failure=OriginalRetirementFailure;type Context<'a,'b>=&'a mut RetainedOwnedProjection<T> where 'b:'a;fn validate_context<'a,'b>(&self,_:&Self::Context<'a,'b>)->Result<(),ValueError>where 'b:'a{Ok(())}fn source_turn<'a,'b>(&self,_:&Self::Context<'a,'b>)->Option<OriginalSourceTurnIdentity>where 'b:'a{Some(self.source)}fn receive<'r,'a,'b>(&mut self,c:&mut Self::Context<'a,'b>,e:&mut RetainedAllocationEffect<'_>,r:OriginalEffectReply<'r,Self::Output,Self::Failure>)->Result<OriginalEffectReplyComplete<'r,Self::Output,Self::Failure>,ValueError>where 'b:'a{c.close_into(/* usize */, e, r)}fn recover<'r,'a,'b>(&mut self,c:&mut Self::Context<'a,'b>,e:&mut RetainedAllocationEffect<'_>,r:OriginalEffectReply<'r,Self::Output,Self::Failure>)->Result<OriginalEffectReplyComplete<'r,Self::Output,Self::Failure>,ValueError>where 'b:'a{c.recover_close_into(e,r)}}
   |
```

## Error 4 (🔨️modules/📡️replication/🎮️mutation/🧳️retained/🪡️field/🧳️preparation/📦️packages/🦀️rust/tests/producer.rs:13)

```text
error[E0061]: this method takes 3 arguments but 2 arguments were supplied
  --> 🔨️modules/📡️replication/🎮️mutation/🧳️retained/🪡️field/🧳️preparation/📦️packages/🦀️rust/tests/producer.rs:13:920
   |
13 | ...:Failure>,ValueError>where 'b:'a{c.recover_close_into(e,r)}}
   |                                       ^^^^^^^^^^^^^^^^^^ - argument #1 of type `usize` is missing
   |
note: method defined here
  --> 🔨️modules/🌱️value/🧬️retained-clone/🔗️source/📦️packages/🦀️rust/../../../🔗️projection/🦀️.rs:47:12
   |
47 |     pub fn recover_close_into<'r>(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>,reply:crate::retained_clone::...
   |            ^^^^^^^^^^^^^^^^^^
help: provide the argument
   |
13 - impl<T:RetainedClone> OriginalEffectProducer for CloseProjection<T>{type Output=RetainedCloneStep;type Failure=OriginalRetirementFailure;type Context<'a,'b>=&'a mut RetainedOwnedProjection<T> where 'b:'a;fn validate_context<'a,'b>(&self,_:&Self::Context<'a,'b>)->Result<(),ValueError>where 'b:'a{Ok(())}fn source_turn<'a,'b>(&self,_:&Self::Context<'a,'b>)->Option<OriginalSourceTurnIdentity>where 'b:'a{Some(self.source)}fn receive<'r,'a,'b>(&mut self,c:&mut Self::Context<'a,'b>,e:&mut RetainedAllocationEffect<'_>,r:OriginalEffectReply<'r,Self::Output,Self::Failure>)->Result<OriginalEffectReplyComplete<'r,Self::Output,Self::Failure>,ValueError>where 'b:'a{c.close_into(e,r)}fn recover<'r,'a,'b>(&mut self,c:&mut Self::Context<'a,'b>,e:&mut RetainedAllocationEffect<'_>,r:OriginalEffectReply<'r,Self::Output,Self::Failure>)->Result<OriginalEffectReplyComplete<'r,Self::Output,Self::Failure>,ValueError>where 'b:'a{c.recover_close_into(e,r)}}
13 + impl<T:RetainedClone> OriginalEffectProducer for CloseProjection<T>{type Output=RetainedCloneStep;type Failure=OriginalRetirementFailure;type Context<'a,'b>=&'a mut RetainedOwnedProjection<T> where 'b:'a;fn validate_context<'a,'b>(&self,_:&Self::Context<'a,'b>)->Result<(),ValueError>where 'b:'a{Ok(())}fn source_turn<'a,'b>(&self,_:&Self::Context<'a,'b>)->Option<OriginalSourceTurnIdentity>where 'b:'a{Some(self.source)}fn receive<'r,'a,'b>(&mut self,c:&mut Self::Context<'a,'b>,e:&mut RetainedAllocationEffect<'_>,r:OriginalEffectReply<'r,Self::Output,Self::Failure>)->Result<OriginalEffectReplyComplete<'r,Self::Output,Self::Failure>,ValueError>where 'b:'a{c.close_into(e,r)}fn recover<'r,'a,'b>(&mut self,c:&mut Self::Context<'a,'b>,e:&mut RetainedAllocationEffect<'_>,r:OriginalEffectReply<'r,Self::Output,Self::Failure>)->Result<OriginalEffectReplyComplete<'r,Self::Output,Self::Failure>,ValueError>where 'b:'a{c.recover_close_into(/* usize */, e, r)}}
   |
```
