# 🩹 First Errors of `semio-framework-capacity-decision-charge` (tests)

Workspace `Cargo.toml`, revision `tree-20261215T1200`, checked on g1-server at 2026-12-15T20:20:36Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-framework-runtime-language -p semio-framework-pack-json-source -p semio-framework-kernel-json -p semio-framework-segmented-download-contract -p semio-framework-capacity-growth-client -p semio-framework-capacity-ledger -p semio-framework-capacity-run-admission -p semio-framework-capacity-run-child -p semio-framework-capacity-decision-queue -p semio-framework-capacity-decision-charge -p semio-framework-capacity-decision-protocol -p semio-framework-capacity-decision -p semio-framework-capacity-run-request -p semio-framework-capacity-estimates -p semio-framework-capacity-sampling -p semio-framework-warden-pause -p semio-framework-capacity-lanes -p semio-framework-host-capacity-growth-tests -p semio-framework-host-capacity-tests -p semio-framework-capacity-schema -p semio-framework-process-machine-state -p semio-framework-process-metrics -p semio-framework-repo-run-record -p semio-framework-process-js-runtime`

## Error 1 (🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/💳️charge/🦀️.rs:2)

```text
error[E0433]: too many leading `super` keywords within `crate`
 --> 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/💳️charge/🦀️.rs:2:5
  |
2 | use super::{age, fraction, observed, protocol, reserved, Field, Number};
  |     ^^^^^ this `super` would go above the crate root
```

## Error 2 (🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/💳️charge/🦀️.rs:141)

```text
error[E0433]: too many leading `super` keywords within `crate`
   --> 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/💳️charge/🦀️.rs:141:14
    |
141 |         .min(super::ladder::serving_in(memory,grant,now).unwrap_or_else(||reserved(grant)))
    |              ^^^^^ this `super` would go above the crate root
```

## Error 3 (🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/💳️charge/🦀️.rs:7)

```text
error[E0433]: too many leading `super` keywords within `crate`
 --> 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/💳️charge/🦀️.rs:7:5
  |
7 | pub(super) fn retains(grant:&Value)->bool{
  |     ^^^^^ this `super` would go above the crate root
```

## Error 4 (🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/💳️charge/🦀️.rs:11)

```text
error[E0433]: too many leading `super` keywords within `crate`
  --> 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/💳️charge/🦀️.rs:11:5
   |
11 | pub(super) fn ramping(memory:&Value,grant:&Value,now:Number)->bool{
   |     ^^^^^ this `super` would go above the crate root
```

## Error 5 (🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/💳️charge/🦀️.rs:15)

```text
error[E0433]: too many leading `super` keywords within `crate`
  --> 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/💳️charge/🦀️.rs:15:5
   |
15 | pub(super) fn idle_at_gate(memory:&Value,grant:&Value,now:Number)->bool {
   |     ^^^^^ this `super` would go above the crate root
```

## Error 6 (🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/💳️charge/🦀️.rs:50)

```text
error[E0433]: too many leading `super` keywords within `crate`
  --> 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/💳️charge/🦀️.rs:50:5
   |
50 | pub(super) fn unit_peak(memory:&Value,grant:&Value)->Number{
   |     ^^^^^ this `super` would go above the crate root
```

## Error 7 (🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/💳️charge/🦀️.rs:58)

```text
error[E0433]: too many leading `super` keywords within `crate`
  --> 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/💳️charge/🦀️.rs:58:5
   |
58 | pub(super) fn shed_unit_peaks(policy:&Value,ledger:Vec<Value>,waiters:&[Value],now:Number)->Vec<Value>{
   |     ^^^^^ this `super` would go above the crate root
```

## Error 8 (🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/💳️charge/🦀️.rs:92)

```text
error[E0433]: too many leading `super` keywords within `crate`
  --> 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/💳️charge/🦀️.rs:92:5
   |
92 | pub(super) fn kept(memory:&Value,grant:&Value,now:Number)->Number{
   |     ^^^^^ this `super` would go above the crate root
```
