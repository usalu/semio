# 🩹 First Errors of `semio-s-plugin-energy-engine-model` (tests)

Workspace `✏️s/🔌️plugins/🔋️energy/Cargo.toml`, revision `tree-20261221T0000`, checked on g1-m02 at 2026-12-21T04:05:22Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path ✏️s/🔌️plugins/🔋️energy/Cargo.toml --jobs 4 -p semio-s-plugin-energy-engine-curves -p semio-s-plugin-energy-engine-metrics -p semio-s-plugin-energy-engine-site -p semio-s-plugin-energy-engine-sizing -p semio-s-plugin-energy-engine-geometry -p semio-s-plugin-energy-engine-output -p semio-s-plugin-energy-engine-air-exchange -p semio-s-plugin-energy-engine-model -p semio-s-plugin-energy-engine-terminal -p semio-s-plugin-energy-engine-num -p semio-s-plugin-energy-engine-solar-thermal -p semio-s-plugin-energy-engine-hvac-topo -p semio-s-plugin-energy-engine-schedule -p semio-s-plugin-energy-engine-dispatch -p semio-s-plugin-energy-engine-error -p semio-s-plugin-energy-engine-shw -p semio-s-plugin-energy-engine-comfort -p semio-s-plugin-energy-engine-room-air -p semio-s-plugin-energy-engine-precompute -p semio-s-plugin-energy-engine-sim-restore -p semio-s-plugin-energy-engine-sim-wire -p semio-s-plugin-energy-engine-sim -p semio-s-plugin-energy-engine-sim-unit-tests -p semio-s-plugin-energy-engine-sim-retirement`

## Error 1 (🔨️modules/⚡️simulation/⚙️engine/🔋️model/🏷️ids-and-fixed-table/🧪️tests/🦀️.rs:9)

```text
error[E0576]: cannot find method or associated constant `read_work_demand` in trait `NativeScalarValue`
 --> 🔨️modules/⚡️simulation/⚙️engine/🔋️model/🏷️ids-and-fixed-table/🧪️tests/🦀️.rs:9:272
  |
9 | ...iveScalarValue<dyn NativeValueSource>>::read_work_demand(source).unwrap();assert_eq!(<EntityId as NativeScalarValue<dyn NativeValu...
  |                                            ^^^^^^^^^^^^^^^^ not found in `NativeScalarValue`
```

## Error 2 (🔨️modules/⚡️simulation/⚙️engine/🔋️model/🏷️ids-and-fixed-table/🧪️tests/🦀️.rs:9)

```text
error[E0576]: cannot find method or associated constant `read_work_demand` in trait `NativeScalarValue`
 --> 🔨️modules/⚡️simulation/⚙️engine/🔋️model/🏷️ids-and-fixed-table/🧪️tests/🦀️.rs:9:373
  |
9 | ...iveScalarValue<dyn NativeValueSource>>::read_work_demand(source).unwrap(),child+law["wrapperWork"].as_u64().unwrap());let actual=<...
  |                                            ^^^^^^^^^^^^^^^^ not found in `NativeScalarValue`
```
