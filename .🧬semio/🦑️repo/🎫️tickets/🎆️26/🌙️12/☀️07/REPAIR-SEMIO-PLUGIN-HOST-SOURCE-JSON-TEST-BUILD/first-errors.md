# 🩹 First Errors of `semio-plugin-host-source-json` (tests)

Workspace `Cargo.toml`, revision `rollback-CM4b-20261206T173852-1a1b8a-20261206T173852-d0c66e`, checked on g1-m06 at 2026-12-07T18:41:32Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-plugin-host -p semio-plugin-host-post-turn-relay -p semio-plugin-host-source-json -p semio-plugin-host-codec -p semio-plugin-host-poll-session -p semio-plugin-host-poll-events -p semio-plugin-host-poll -p semio-plugin-host-wake-root -p semio-plugin-host-wake-driver -p semio-plugin-host-wake -p semio-plugin-host-wit -p semio-plugin-host-engine -p semio-plugin-host-operation -p semio-plugin-host-test-component -p semio-plugin-host-test-component-refusal -p semio-plugin-host-guest-laws -p semio-plugin-host-routers -p semio-plugin-host-shard -p semio-plugin-host-process-transport -p semio-plugin-host-shard-laws -p semio-plugin-host-shard-executor -p semio-plugin-component-receipt -p semio-plugin-describe -p semio-plugin-document-media`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🔀️post-turn-relay/🔤️encoding/🦀️.rs:25)

```text
error[E0061]: this method takes 2 arguments but 1 argument was supplied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🔀️post-turn-relay/🔤️encoding/🦀️.rs:25:210
    |
 25 | ...original_effect(grant,|_,effect|output.step(effect))? else{return Ok(false)};let turn=semio_framework_value::RetirementPollExit:...
    |                                           ^^^^ ------ argument #1 of type `usize` is missing
    |
note: method defined here
   --> 🧰️framework/🔨️modules/🌱️value/♻️retirement/📦️packages/🦀️rust/../../🎮️controlled/🦀️.rs:370:12
    |
370 |     pub fn step(&mut self,body:usize,effect:&mut crate::RetainedAllocationEffect<'_>)->crate::OriginalRetirementPoll{self.core.step...
    |            ^^^^
help: provide the argument
    |
 25 |   let mut output=ControlledRetirement::retain(output.take().unwrap());for _ in 0..4096{if caller.turn(grant,|cx|{let grant=cx.retained_grant();let Some((poll,_))=cx.with_original_effect(grant,|_,effect|output.step(/* usize */, effect))? else{return Ok(false)};let turn=semio_framework_value::RetirementPollExit::settled(poll).ok().unwrap();semio_framework_job::receive_original_retained_work(cx,turn).map(|step|matches!(step,semio_framework_value::RetainedCloneStep::Complete(_)))}).unwrap(){break}}assert!(output.terminal_is_empty());for _ in 0..4096{if caller.turn(grant,|cx|encoder.close_step(cx)).unwrap(){break}}assert!(encoder.terminal_is_empty());caller.retire(grant);
    |                                                                                                                                                                                                                       ++++++++++++
```
