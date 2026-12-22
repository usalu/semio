# 🩹 First Errors of `semio-framework-capacity-sampling` (tests)

Workspace `Cargo.toml`, revision `tree-20261222T1200`, checked on g1-m20 at 2026-12-22T12:31:17Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-framework-runtime-language -p semio-framework-pack-json-source -p semio-framework-kernel-json -p semio-framework-segmented-download-contract -p semio-framework-capacity-growth-client -p semio-framework-capacity-ledger -p semio-framework-capacity-run-admission -p semio-framework-capacity-run-child -p semio-framework-capacity-decision-protocol -p semio-framework-capacity-decision -p semio-framework-capacity-run-request -p semio-framework-capacity-estimates -p semio-framework-capacity-sampling -p semio-framework-warden-pause -p semio-framework-capacity-lanes -p semio-framework-host-capacity-growth-tests -p semio-framework-host-capacity-tests -p semio-framework-capacity-schema -p semio-framework-process-machine-state -p semio-framework-process-metrics -p semio-framework-repo-run-record -p semio-framework-checkout-snapshot-lease -p semio-framework-process-js-runtime -p semio-framework-image-detach`

## Error 1 (🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📡️sampling/../🧪️tests/📡️sampling/🦀️.rs:1)

```text
error[E0432]: unresolved import `super::paged_swap_bytes`
 --> 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📡️sampling/../🧪️tests/📡️sampling/🦀️.rs:1:80
  |
1 | use super::{sample, reduce, Counters, Facts, SwapBaseline, Value, MIB, SCHEMA, paged_swap_bytes};
  |                                                                                ^^^^^^^^^^^^^^^^ no `paged_swap_bytes` in the root
```

## Error 2 (🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📡️sampling/../🧪️tests/📡️sampling/🦀️.rs:29)

```text
error[E0599]: no method named `swap_baseline` found for struct `Sample` in the current scope
  --> 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📡️sampling/../🧪️tests/📡️sampling/🦀️.rs:29:29
   |
29 |     let previous = observed.swap_baseline();
   |                             ^^^^^^^^^^^^^ method not found in `Sample`
   |
  ::: 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📡️sampling/🦀️.rs:13:1
   |
13 | pub struct Sample {
   | ----------------- method `swap_baseline` not found for this struct
```

## Error 3 (🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📡️sampling/../🧪️tests/📡️sampling/🦀️.rs:61)

```text
error[E0599]: no method named `rate` found for struct `SwapBaseline` in the current scope
  --> 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📡️sampling/../🧪️tests/📡️sampling/🦀️.rs:61:68
   |
61 |             .and_then(|count| SwapBaseline::from_record(&previous).rate(row["at"].as_u64().unwrap(), count));
   |                                                                    ^^^^ method not found in `SwapBaseline`
   |
  ::: 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📡️sampling/🦀️.rs:62:1
   |
62 | pub struct SwapBaseline { pub at_ms:Option<u64>, pub swapped_out_megabytes:Option<u64> }
   | ----------------------- method `rate` not found for this struct
```
