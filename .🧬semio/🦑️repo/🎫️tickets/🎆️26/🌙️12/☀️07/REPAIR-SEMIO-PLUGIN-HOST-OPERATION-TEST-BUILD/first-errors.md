# 🩹 First Errors of `semio-plugin-host-operation` (tests)

Workspace `Cargo.toml`, revision `rollback-CM4b-20261206T173852-1a1b8a-20261206T173852-d0c66e`, checked on g1-m06 at 2026-12-07T18:41:35Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-plugin-host -p semio-plugin-host-post-turn-relay -p semio-plugin-host-source-json -p semio-plugin-host-codec -p semio-plugin-host-poll-session -p semio-plugin-host-poll-events -p semio-plugin-host-poll -p semio-plugin-host-wake-root -p semio-plugin-host-wake-driver -p semio-plugin-host-wake -p semio-plugin-host-wit -p semio-plugin-host-engine -p semio-plugin-host-operation -p semio-plugin-host-test-component -p semio-plugin-host-test-component-refusal -p semio-plugin-host-guest-laws -p semio-plugin-host-routers -p semio-plugin-host-shard -p semio-plugin-host-process-transport -p semio-plugin-host-shard-laws -p semio-plugin-host-shard-executor -p semio-plugin-component-receipt -p semio-plugin-describe -p semio-plugin-document-media`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🚪️io/🎛️operation/🧪️tests/🐎️wasmtime/🦀️.rs:15)

```text
error[E0277]: the trait bound `{closure@🦀️.rs:15:175}: NativeSendAllocationLoan` is not satisfied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🚪️io/🎛️operation/🧪️tests/🐎️wasmtime/🦀️.rs:15:449
    |
 15 | ...observe,&mut original_port).unwrap();if !refused{identity.encode::<_,ValueError>(|control|control.charge(prior)).unwrap();}
    |            ^^^^^^^^^^^^^^^^^^ the trait `NativeSendAllocationLoan` is not implemented for closure `{closure@🦀️.rs:15:175}`
    |
help: the trait `NativeSendAllocationLoan` is implemented for `NativeAllocationAuthorityLoan<'_, F>`
   --> 🧰️framework/🔨️modules/🌱️value/🎟️control/🧬️contract/📏️physical/../🛂️allocation/🦀️.rs:118:1
    |
118 | impl<F:for<'entry> FnMut(NativeAllocationInvocation<'entry>)->NativeAllocationInvocationResult+Send+?Sized> NativeSendAllocationLoan for NativeAllocationAuthorityLoan<'_,F>{}
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    = note: required for the cast from `&mut {closure@🦀️.rs:15:175}` to `&mut dyn NativeSendAllocationLoan`
    = note: the full name for the type has been written to '.cache/b/r/m/u/l/p7d7e47/z/semio_plugin_host_operation-5e3cdefca51f13cd.long-type-8625318674589942521.txt'
    = note: consider using `--verbose` to print the full type name to the console
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🚪️io/🎛️operation/🧪️tests/🐎️wasmtime/🦀️.rs:32)

```text
error[E0063]: missing fields `natural_source_ack` and `original_media_ack` in initializer of `CommandIngressStatus`
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🚪️io/🎛️operation/🧪️tests/🐎️wasmtime/🦀️.rs:32:286
   |
32 | ...used:0,command_ingress:reactor::CommandIngressStatus{kind:0,cursor:reactor::CommandPageCursor{owner:0,generation:0,command_index:...
   |                           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ missing `natural_source_ack` and `original_media_ack`
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🚪️io/🎛️operation/🧪️tests/🐎️wasmtime/🦀️.rs:48)

```text
error[E0277]: the trait bound `{closure@🦀️.rs:48:596}: NativeSendAllocationLoan` is not satisfied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🚪️io/🎛️operation/🧪️tests/🐎️wasmtime/🦀️.rs:48:907
    |
 48 | ...&mut observe,&mut port).unwrap();identity.encode::<_,ValueError>(|control|control.charge(prior)).unwrap();let mut receiver=Origi...
    |                 ^^^^^^^^^ the trait `NativeSendAllocationLoan` is not implemented for closure `{closure@🦀️.rs:48:596}`
    |
help: the trait `NativeSendAllocationLoan` is implemented for `NativeAllocationAuthorityLoan<'_, F>`
   --> 🧰️framework/🔨️modules/🌱️value/🎟️control/🧬️contract/📏️physical/../🛂️allocation/🦀️.rs:118:1
    |
118 | impl<F:for<'entry> FnMut(NativeAllocationInvocation<'entry>)->NativeAllocationInvocationResult+Send+?Sized> NativeSendAllocationLoan for NativeAllocationAuthorityLoan<'_,F>{}
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    = note: required for the cast from `&mut {closure@🦀️.rs:48:596}` to `&mut dyn NativeSendAllocationLoan`
    = note: the full name for the type has been written to '.cache/b/r/m/u/l/p7d7e47/z/semio_plugin_host_operation-5e3cdefca51f13cd.long-type-2887334835620280708.txt'
    = note: consider using `--verbose` to print the full type name to the console
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🚪️io/🎛️operation/🧪️tests/🐎️wasmtime/🦀️.rs:60)

```text
error[E0277]: the trait bound `{closure@🦀️.rs:60:41}: NativeSendAllocationLoan` is not satisfied
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🚪️io/🎛️operation/🧪️tests/🐎️wasmtime/🦀️.rs:60:244
    |
 60 | ...&mut observe,&mut port).unwrap();let mut receiver=OriginalOperationReceiver::new(&mut identity);
    |                 ^^^^^^^^^ the trait `NativeSendAllocationLoan` is not implemented for closure `{closure@🦀️.rs:60:41}`
    |
help: the trait `NativeSendAllocationLoan` is implemented for `NativeAllocationAuthorityLoan<'_, F>`
   --> 🧰️framework/🔨️modules/🌱️value/🎟️control/🧬️contract/📏️physical/../🛂️allocation/🦀️.rs:118:1
    |
118 | impl<F:for<'entry> FnMut(NativeAllocationInvocation<'entry>)->NativeAllocationInvocationResult+Send+?Sized> NativeSendAllocationLoan for NativeAllocationAuthorityLoan<'_,F>{}
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    = note: required for the cast from `&mut {closure@🦀️.rs:60:41}` to `&mut dyn NativeSendAllocationLoan`
    = note: the full name for the type has been written to '.cache/b/r/m/u/l/p7d7e47/z/semio_plugin_host_operation-5e3cdefca51f13cd.long-type-7421641841755810465.txt'
    = note: consider using `--verbose` to print the full type name to the console
```
