# 🩹 First Errors of `semio-plugin-host-wake-driver` (tests)

Workspace `Cargo.toml`, revision `stage-agent-mesh-20261224T044746-973aaa`, checked on g1-server at 2026-12-24T10:26:09Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-plugin-host-source-json -p semio-plugin-host-codec -p semio-plugin-host-poll-session -p semio-plugin-host-poll-events -p semio-plugin-host-poll -p semio-plugin-host-wake-root -p semio-plugin-host-wake-driver -p semio-plugin-host-wake -p semio-plugin-host-wit -p semio-plugin-host-engine -p semio-plugin-host-operation -p semio-plugin-host-test-component -p semio-plugin-host-test-component-refusal -p semio-plugin-host-guest-laws -p semio-plugin-host-component-codec -p semio-plugin-host-routers -p semio-plugin-job-ledger -p semio-plugin-host-shard -p semio-plugin-host-process-transport -p semio-plugin-host-shard-laws -p semio-plugin-host-shard-executor -p semio-plugin-component-receipt -p semio-plugin-describe -p semio-plugin-describe-emitter`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🔔️wake/📃️policy/📥️operation/🪙️guest/🧪️tests/issued-origin.rs:117)

```text
error[E0433]: cannot find type `GuestLedger` in this scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🔔️wake/📃️policy/📥️operation/🪙️guest/🧪️tests/issued-origin.rs:117:17
    |
117 |  let mut ledger=GuestLedger::default();
    |                 ^^^^^^^^^^^ use of undeclared type `GuestLedger`
    |
help: consider importing this struct through its public re-export
    |
  1 + use crate::operation::GuestLedger;
    |
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🔔️wake/📃️policy/📥️operation/🪙️guest/🧪️tests/issued-origin.rs:120)

```text
error[E0422]: cannot find struct, variant or union type `GuestUsage` in this scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🔔️wake/📃️policy/📥️operation/🪙️guest/🧪️tests/issued-origin.rs:120:33
    |
120 |  ledger.accounts[1].escrow_held=GuestUsage{release:1000,..Default::default()};
    |                                 ^^^^^^^^^^ not found in this scope
    |
help: consider importing this struct
    |
  1 + use crate::operation::guest::GuestUsage;
    |
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🔔️wake/📃️policy/📥️operation/🪙️guest/🧪️tests/issued-origin.rs:121)

```text
error[E0422]: cannot find struct, variant or union type `GuestUsage` in this scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🔔️wake/📃️policy/📥️operation/🪙️guest/🧪️tests/issued-origin.rs:121:30
    |
121 |  ledger.accounts[1].observed=GuestUsage{release:3000,..Default::default()};
    |                              ^^^^^^^^^^ not found in this scope
    |
help: consider importing this struct
    |
  1 + use crate::operation::guest::GuestUsage;
    |
```
