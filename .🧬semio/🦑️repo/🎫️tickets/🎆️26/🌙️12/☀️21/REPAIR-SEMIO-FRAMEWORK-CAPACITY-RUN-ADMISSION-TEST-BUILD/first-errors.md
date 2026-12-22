# 🩹 First Errors of `semio-framework-capacity-run-admission` (tests)

Workspace `Cargo.toml`, revision `tree-20261221T1200`, checked on g1-m16 at 2026-12-21T13:45:33Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-framework-runtime-language -p semio-framework-pack-json-source -p semio-framework-kernel-json -p semio-framework-segmented-download-contract -p semio-framework-capacity-growth-client -p semio-framework-capacity-ledger -p semio-framework-capacity-run-admission -p semio-framework-capacity-run-child -p semio-framework-capacity-decision-protocol -p semio-framework-capacity-decision -p semio-framework-capacity-run-request -p semio-framework-capacity-estimates -p semio-framework-capacity-sampling -p semio-framework-warden-pause -p semio-framework-capacity-lanes -p semio-framework-host-capacity-growth-tests -p semio-framework-host-capacity-tests -p semio-framework-capacity-schema -p semio-framework-process-machine-state -p semio-framework-process-metrics -p semio-framework-repo-run-record -p semio-framework-checkout-snapshot-lease -p semio-framework-process-js-runtime -p semio-framework-image-detach`

## Error 1 (🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🚪️selection/🧪️tests/quoted-ask.rs:49)

```text
error: couldn't read `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🚪️selection/🧪️tests/../../../🧪️tests/🦀️cargo-grant/🧫️fixtures/fetch-selection.json`: No such file or directory (os error 2)
  --> 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🚪️selection/🧪️tests/quoted-ask.rs:49:47
   |
49 |     let fixture: Value = serde_json::from_str(include_str!("../../../🧪️tests/🦀️cargo-grant/🧫️fixtures/fetch-selection.json")).unwrap();
   |                                               ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```
