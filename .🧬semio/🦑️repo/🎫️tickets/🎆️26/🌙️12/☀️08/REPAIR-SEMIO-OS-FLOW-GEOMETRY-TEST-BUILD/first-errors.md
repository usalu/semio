# 🩹 First Errors of `semio-os-flow-geometry` (tests)

Workspace `Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m01 at 2026-12-08T09:00:35Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-os-mcp-capabilities -p semio-os-mcp-foundation -p semio-os-mcp-routing -p semio-os-mcp-tools-gateway -p semio-os-mcp-bridge-codec -p semio-os-mcp-dispatch -p semio-os-mcp-workspace -p semio-os-mcp-bridge -p semio-os-flow-geometry -p semio-os-flow-vcs-laws -p semio-os-flow-vcs -p semio-os-flow-mesh -p semio-os-flow-contract -p semio-os-flow -p semio-os-flow-wasm-actions-b -p semio-os-flow-wasm-actions-a -p semio-os-flow-wasm -p semio-os-flow-wasm-domain -p semio-os-flow-drawing -p semio-os-flow-host-laws -p semio-os-flow-host-session -p semio-os-flow-host-source -p semio-os-flow-host-read-authoring -p semio-os-flow-host-read`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🌐️geometry/📦️packages/🦀️rust/../../🧪️tests/♻️ownership/🦀️.rs:17)

```text
error[E0053]: method `retain_step` has an incompatible type for trait
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🌐️geometry/📦️packages/🦀️rust/../../🧪️tests/♻️ownership/🦀️.rs:17:36
   |
17 |     fn retain_step(&mut self,grant:RetainedCloneGrant)->Result<RetainedCloneStep,ValueError>{self.receipt=Default::default();let Som...
   |                                    ^^^^^^^^^^^^^^^^^^ expected `&mut RetainedAllocationEffect<'_>`, found `RetainedCloneGrant`
   |
note: type in trait
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🌐️geometry/📦️packages/🦀️rust/../../🦀️.rs:63:39
   |
63 |     fn retain_step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError>;
   |                                       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   = note: expected signature `fn(&mut OriginalPort, &mut RetainedAllocationEffect<'_>) -> Result<_, _>`
              found signature `fn(&mut OriginalPort, semio_framework_value::RetainedCloneGrant) -> Result<_, _>`
help: change the parameter type to match the trait
   |
17 -     fn retain_step(&mut self,grant:RetainedCloneGrant)->Result<RetainedCloneStep,ValueError>{self.receipt=Default::default();let Some(owner)=&mut self.retaining else{return Ok(RetainedCloneStep::Complete(Default::default()));};let result=owner.step(grant);self.receipt=owner.step_progress();let step=result?;if owner.terminal_is_empty(){self.retaining=None;}Ok(step)}
17 +     fn retain_step(&mut self,grant:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>{self.receipt=Default::default();let Some(owner)=&mut self.retaining else{return Ok(RetainedCloneStep::Complete(Default::default()));};let result=owner.step(grant);self.receipt=owner.step_progress();let step=result?;if owner.terminal_is_empty(){self.retaining=None;}Ok(step)}
   |
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🌐️geometry/📦️packages/🦀️rust/../../🧪️tests/♻️ownership/🦀️.rs:30)

```text
error[E0053]: method `cancel_step` has an incompatible type for trait
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🌐️geometry/📦️packages/🦀️rust/../../🧪️tests/♻️ownership/🦀️.rs:30:36
   |
30 |     fn cancel_step(&mut self,grant:RetainedCloneGrant)->Result<RetainedCloneStep,ValueError>{self.receipt=Default::default();if !sel...
   |                                    ^^^^^^^^^^^^^^^^^^ expected `&mut RetainedAllocationEffect<'_>`, found `RetainedCloneGrant`
   |
note: type in trait
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🌐️geometry/📦️packages/🦀️rust/../../🦀️.rs:76:39
   |
76 |     fn cancel_step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError>;
   |                                       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   = note: expected signature `fn(&mut OriginalPort, &mut RetainedAllocationEffect<'_>) -> Result<_, _>`
              found signature `fn(&mut OriginalPort, semio_framework_value::RetainedCloneGrant) -> Result<_, _>`
help: change the parameter type to match the trait
   |
30 -     fn cancel_step(&mut self,grant:RetainedCloneGrant)->Result<RetainedCloneStep,ValueError>{self.receipt=Default::default();if !self.cancelling{return Ok(RetainedCloneStep::Complete(Default::default()));}let owner=self.owner.get_mut();let result=owner.step(grant);self.receipt=owner.step_progress();let step=result?;if owner.terminal_is_empty(){self.cancelling=false;}Ok(step)}
30 +     fn cancel_step(&mut self,grant:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>{self.receipt=Default::default();if !self.cancelling{return Ok(RetainedCloneStep::Complete(Default::default()));}let owner=self.owner.get_mut();let result=owner.step(grant);self.receipt=owner.step_progress();let step=result?;if owner.terminal_is_empty(){self.cancelling=false;}Ok(step)}
   |
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🌐️geometry/📦️packages/🦀️rust/../../🧪️tests/♻️ownership/🦀️.rs:33)

```text
error[E0053]: method `close_step` has an incompatible type for trait
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🌐️geometry/📦️packages/🦀️rust/../../🧪️tests/♻️ownership/🦀️.rs:33:35
   |
33 |     fn close_step(&mut self,grant:RetainedCloneGrant)->Result<RetainedCloneStep,ValueError>{if !self.retain_terminal_is_empty(){retu...
   |                                   ^^^^^^^^^^^^^^^^^^ expected `&mut RetainedAllocationEffect<'_>`, found `RetainedCloneGrant`
   |
note: type in trait
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🌐️geometry/📦️packages/🦀️rust/../../🦀️.rs:79:36
   |
79 |     fn close_step(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>;
   |                                    ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   = note: expected signature `fn(&mut OriginalPort, &mut RetainedAllocationEffect<'_>) -> Result<_, _>`
              found signature `fn(&mut OriginalPort, semio_framework_value::RetainedCloneGrant) -> Result<_, _>`
help: change the parameter type to match the trait
   |
33 -     fn close_step(&mut self,grant:RetainedCloneGrant)->Result<RetainedCloneStep,ValueError>{if !self.retain_terminal_is_empty(){return self.retain_step(grant).map(|step|RetainedCloneStep::Progress(step.progress()));}if self.cancelling{return self.cancel_step(grant);}self.owner.get_mut().step(grant)}
33 +     fn close_step(&mut self,grant:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,ValueError>{if !self.retain_terminal_is_empty(){return self.retain_step(grant).map(|step|RetainedCloneStep::Progress(step.progress()));}if self.cancelling{return self.cancel_step(grant);}self.owner.get_mut().step(grant)}
   |
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🌐️geometry/📦️packages/🦀️rust/../../🧪️tests/♻️ownership/🦀️.rs:17)

```text
error[E0061]: this method takes 2 arguments but 1 argument was supplied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🌐️geometry/📦️packages/🦀️rust/../../🧪️tests/♻️ownership/🦀️.rs:17:245
    |
 17 | ...t()));};let result=owner.step(grant);self.receipt=owner.step_progress();let step=result?;if owner.terminal_is_empty(){self.retai...
    |                             ^^^^-------
    |                                 ||
    |                                 |expected `usize`, found `RetainedCloneGrant`
    |                                 argument #2 of type `&mut RetainedAllocationEffect<'_>` is missing
    |
note: method defined here
   --> 🧰️framework/🔨️modules/🌱️value/♻️retirement/📦️packages/🦀️rust/../../🎮️controlled/🦀️.rs:370:12
    |
370 |     pub fn step(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>)->crate::OriginalRetirementPoll{self.core.step...
    |            ^^^^
help: provide the argument
    |
 17 -     fn retain_step(&mut self,grant:RetainedCloneGrant)->Result<RetainedCloneStep,ValueError>{self.receipt=Default::default();let Some(owner)=&mut self.retaining else{return Ok(RetainedCloneStep::Complete(Default::default()));};let result=owner.step(grant);self.receipt=owner.step_progress();let step=result?;if owner.terminal_is_empty(){self.retaining=None;}Ok(step)}
 17 +     fn retain_step(&mut self,grant:RetainedCloneGrant)->Result<RetainedCloneStep,ValueError>{self.receipt=Default::default();let Some(owner)=&mut self.retaining else{return Ok(RetainedCloneStep::Complete(Default::default()));};let result=owner.step(/* usize */, /* &mut RetainedAllocationEffect<'_> */);self.receipt=owner.step_progress();let step=result?;if owner.terminal_is_empty(){self.retaining=None;}Ok(step)}
    |
```

## Error 5 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🌐️geometry/📦️packages/🦀️rust/../../🧪️tests/♻️ownership/🦀️.rs:17)

```text
error[E0277]: the `?` operator can only be applied to values that implement `Try`
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🌐️geometry/📦️packages/🦀️rust/../../🧪️tests/♻️ownership/🦀️.rs:17:301
   |
17 | ...ant);self.receipt=owner.step_progress();let step=result?;if owner.terminal_is_empty(){self.retaining=None;}Ok(step)}
   |                                                     ^^^^^^^ the `?` operator cannot be applied to type `RetainedWorkPoll<semio_framework_value::RetainedCloneStep, OriginalRetirementFailure>`
   |
   = help: the nightly-only, unstable trait `Try` is not implemented for `RetainedWorkPoll<semio_framework_value::RetainedCloneStep, OriginalRetirementFailure>`
```

## Error 6 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🌐️geometry/📦️packages/🦀️rust/../../🧪️tests/♻️ownership/🦀️.rs:30)

```text
error[E0061]: this method takes 2 arguments but 1 argument was supplied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🌐️geometry/📦️packages/🦀️rust/../../🧪️tests/♻️ownership/🦀️.rs:30:254
    |
 30 | ...t_mut();let result=owner.step(grant);self.receipt=owner.step_progress();let step=result?;if owner.terminal_is_empty(){self.cance...
    |                             ^^^^-------
    |                                 ||
    |                                 |expected `usize`, found `RetainedCloneGrant`
    |                                 argument #2 of type `&mut RetainedAllocationEffect<'_>` is missing
    |
note: method defined here
   --> 🧰️framework/🔨️modules/🌱️value/♻️retirement/📦️packages/🦀️rust/../../🎮️controlled/🦀️.rs:370:12
    |
370 |     pub fn step(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>)->crate::OriginalRetirementPoll{self.core.step...
    |            ^^^^
help: provide the argument
    |
 30 -     fn cancel_step(&mut self,grant:RetainedCloneGrant)->Result<RetainedCloneStep,ValueError>{self.receipt=Default::default();if !self.cancelling{return Ok(RetainedCloneStep::Complete(Default::default()));}let owner=self.owner.get_mut();let result=owner.step(grant);self.receipt=owner.step_progress();let step=result?;if owner.terminal_is_empty(){self.cancelling=false;}Ok(step)}
 30 +     fn cancel_step(&mut self,grant:RetainedCloneGrant)->Result<RetainedCloneStep,ValueError>{self.receipt=Default::default();if !self.cancelling{return Ok(RetainedCloneStep::Complete(Default::default()));}let owner=self.owner.get_mut();let result=owner.step(/* usize */, /* &mut RetainedAllocationEffect<'_> */);self.receipt=owner.step_progress();let step=result?;if owner.terminal_is_empty(){self.cancelling=false;}Ok(step)}
    |
```

## Error 7 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🌐️geometry/📦️packages/🦀️rust/../../🧪️tests/♻️ownership/🦀️.rs:30)

```text
error[E0277]: the `?` operator can only be applied to values that implement `Try`
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🌐️geometry/📦️packages/🦀️rust/../../🧪️tests/♻️ownership/🦀️.rs:30:310
   |
30 | ...ant);self.receipt=owner.step_progress();let step=result?;if owner.terminal_is_empty(){self.cancelling=false;}Ok(step)}
   |                                                     ^^^^^^^ the `?` operator cannot be applied to type `RetainedWorkPoll<semio_framework_value::RetainedCloneStep, OriginalRetirementFailure>`
   |
   = help: the nightly-only, unstable trait `Try` is not implemented for `RetainedWorkPoll<semio_framework_value::RetainedCloneStep, OriginalRetirementFailure>`
```

## Error 8 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🌐️geometry/📦️packages/🦀️rust/../../🧪️tests/♻️ownership/🦀️.rs:33)

```text
error[E0308]: mismatched types
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🌐️geometry/📦️packages/🦀️rust/../../🧪️tests/♻️ownership/🦀️.rs:33:153
   |
33 | ...mpty(){return self.retain_step(grant).map(|step|RetainedCloneStep::Progress(step.progress()));}if self.cancelling{return self.can...
   |                       ----------- ^^^^^ expected `&mut RetainedAllocationEffect<'_>`, found `RetainedCloneGrant`
   |                       |
   |                       arguments to this method are incorrect
   |
note: method defined here
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🌐️geometry/📦️packages/🦀️rust/../../🦀️.rs:63:8
   |
63 |     fn retain_step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError>;
   |        ^^^^^^^^^^^            ------
```
