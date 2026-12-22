# 🩹 First Errors of `semio-framework-capacity-sampling` (tests)

Workspace `Cargo.toml`, revision `tree-20261222T0000`, checked on g1-m11 at 2026-12-22T00:43:42Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-framework-runtime-language -p semio-framework-pack-json-source -p semio-framework-kernel-json -p semio-framework-segmented-download-contract -p semio-framework-capacity-growth-client -p semio-framework-capacity-ledger -p semio-framework-capacity-run-admission -p semio-framework-capacity-run-child -p semio-framework-capacity-decision-protocol -p semio-framework-capacity-decision -p semio-framework-capacity-run-request -p semio-framework-capacity-estimates -p semio-framework-capacity-sampling -p semio-framework-warden-pause -p semio-framework-capacity-lanes -p semio-framework-host-capacity-growth-tests -p semio-framework-host-capacity-tests -p semio-framework-capacity-schema -p semio-framework-process-machine-state -p semio-framework-process-metrics -p semio-framework-repo-run-record -p semio-framework-checkout-snapshot-lease -p semio-framework-process-js-runtime -p semio-framework-image-detach`

## Error 1 (🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📡️sampling/../🧪️tests/📡️sampling/🦀️.rs:13)

```text
error[E0308]: mismatched types
  --> 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📡️sampling/../🧪️tests/📡️sampling/🦀️.rs:13:56
   |
13 |         let sample = reduce(&policy, facts, available, &Value::Null, None, None, 1);
   |                      ------                            ^^^^^^^^^^^^ expected `SwapBaseline`, found `&Value`
   |                      |
   |                      arguments to this function are incorrect
   |
note: function defined here
  --> 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📡️sampling/🦀️.rs:82:4
   |
82 | fn reduce(policy:&Value,facts:Facts,available_bytes:u64,previous:SwapBaseline,total:Option<u64>,cores:Option<u64>,now:u64)->Value{
   |    ^^^^^^                                               ---------------------
```

## Error 2 (🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📡️sampling/../🧪️tests/📡️sampling/🦀️.rs:22)

```text
error[E0308]: mismatched types
  --> 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📡️sampling/../🧪️tests/📡️sampling/🦀️.rs:22:35
   |
22 |     let observed = sample(policy, &Value::Null, Some(512), Some(1), &|| 1000, &query, &|| false).unwrap();
   |                    ------         ^^^^^^^^^^^^ expected `SwapBaseline`, found `&Value`
   |                    |
   |                    arguments to this function are incorrect
   |
note: function defined here
  --> 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📡️sampling/🦀️.rs:72:8
   |
72 | pub fn sample(policy:&Value, previous:SwapBaseline, total:Option<u64>, cores:Option<u64>, now:&dyn Fn()->u64, query:&Probe<'_>,cance...
   |        ^^^^^^                ---------------------
```

## Error 3 (🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📡️sampling/../🧪️tests/📡️sampling/🦀️.rs:31)

```text
error[E0308]: mismatched types
  --> 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📡️sampling/../🧪️tests/📡️sampling/🦀️.rs:31:31
   |
31 |     let next = sample(policy, &record, Some(512), Some(1), &|| 2000, &query, &|| false).unwrap();
   |                ------         ^^^^^^^ expected `SwapBaseline`, found `&Value`
   |                |
   |                arguments to this function are incorrect
   |
note: function defined here
  --> 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📡️sampling/🦀️.rs:72:8
   |
72 | pub fn sample(policy:&Value, previous:SwapBaseline, total:Option<u64>, cores:Option<u64>, now:&dyn Fn()->u64, query:&Probe<'_>,cance...
   |        ^^^^^^                ---------------------
```

## Error 4 (🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📡️sampling/../🧪️tests/📡️sampling/🦀️.rs:33)

```text
error[E0308]: mismatched types
  --> 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📡️sampling/../🧪️tests/📡️sampling/🦀️.rs:33:28
   |
33 |     assert!(sample(policy, &record, None, None, &|| panic!("cancelled clock"), &query, &|| true).is_none());
   |             ------         ^^^^^^^ expected `SwapBaseline`, found `&Value`
   |             |
   |             arguments to this function are incorrect
   |
note: function defined here
  --> 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📡️sampling/🦀️.rs:72:8
   |
72 | pub fn sample(policy:&Value, previous:SwapBaseline, total:Option<u64>, cores:Option<u64>, now:&dyn Fn()->u64, query:&Probe<'_>,cance...
   |        ^^^^^^                ---------------------
```

## Error 5 (🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📡️sampling/../🧪️tests/📡️sampling/🦀️.rs:40)

```text
error[E0308]: mismatched types
  --> 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📡️sampling/../🧪️tests/📡️sampling/🦀️.rs:40:35
   |
40 |     let observed = sample(policy, &Value::Null, Some(512), Some(1), &|| 1000, &query, &|| false).unwrap();
   |                    ------         ^^^^^^^^^^^^ expected `SwapBaseline`, found `&Value`
   |                    |
   |                    arguments to this function are incorrect
   |
note: function defined here
  --> 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📡️sampling/🦀️.rs:72:8
   |
72 | pub fn sample(policy:&Value, previous:SwapBaseline, total:Option<u64>, cores:Option<u64>, now:&dyn Fn()->u64, query:&Probe<'_>,cance...
   |        ^^^^^^                ---------------------
```

## Error 6 (🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📡️sampling/../🧪️tests/📡️sampling/🦀️.rs:45)

```text
error[E0308]: mismatched types
  --> 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📡️sampling/../🧪️tests/📡️sampling/🦀️.rs:45:46
   |
45 |     let reduced = reduce(policy, facts, MIB, &Value::Null, None, None, 1);
   |                   ------                     ^^^^^^^^^^^^ expected `SwapBaseline`, found `&Value`
   |                   |
   |                   arguments to this function are incorrect
   |
note: function defined here
  --> 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📡️sampling/🦀️.rs:82:4
   |
82 | fn reduce(policy:&Value,facts:Facts,available_bytes:u64,previous:SwapBaseline,total:Option<u64>,cores:Option<u64>,now:u64)->Value{
   |    ^^^^^^                                               ---------------------
```
