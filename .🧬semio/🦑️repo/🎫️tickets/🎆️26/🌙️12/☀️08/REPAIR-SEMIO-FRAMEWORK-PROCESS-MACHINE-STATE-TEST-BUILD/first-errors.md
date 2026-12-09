# 🩹 First Errors of `semio-framework-process-machine-state` (tests)

Workspace `Cargo.toml`, revision `FS1b-20261208T045100-bbe733`, checked on g1-m01 at 2026-12-08T05:46:05Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-framework-runtime-language -p semio-framework-pack-json-source -p semio-framework-kernel-json -p semio-framework-capacity-growth-client -p semio-framework-capacity-ledger -p semio-framework-capacity-run-admission -p semio-framework-capacity-run-child -p semio-framework-capacity-decision -p semio-framework-capacity-run-request -p semio-framework-capacity-estimates -p semio-framework-capacity-sampling -p semio-framework-warden-pause -p semio-framework-capacity-lanes -p semio-framework-host-capacity-growth-tests -p semio-framework-host-capacity-tests -p semio-framework-capacity-schema -p semio-framework-process-machine-state -p semio-framework-process-metrics -p semio-framework-native-image-grow -p semio-framework-native-image-shard-growth -p semio-framework-native-directory-grow -p semio-framework-native-storage-contract -p semio-framework-process-stdio -p semio-framework-physical-lock`

## Error 1 (🧰️framework/🔨️modules/🏃️process/🏗️build/🏠️machine-state/📦️packages/🦀️rust/../../🦀️.rs:135)

```text
error[E0597]: `fixture` does not live long enough
   --> 🧰️framework/🔨️modules/🏃️process/🏗️build/🏠️machine-state/📦️packages/🦀️rust/../../🦀️.rs:135:20
    |
134 |         let fixture: Value = serde_json::from_str(include_str!("🧪️tests/🧫️fixtures/decision.json")).unwrap();
    |             ------- binding `fixture` declared here
135 |         for row in fixture["cases"].as_array().unwrap() {
    |                    ^^^^^^^ borrowed value does not live long enough
...
139 |             let wanted = Choice { directory: expected["directory"].as_str().unwrap(), probe: expected["probe"].as_bool().unwrap(), ...
    |                                              --------------------------------------- this usage requires that `fixture` is borrowed for `'static`
...
142 |     }
    |     - `fixture` dropped here while still borrowed
```
