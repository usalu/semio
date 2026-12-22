# 🩹 First Errors of `semio-s-plugin-energy-engine-sim-unit-tests` (tests)

Workspace `✏️s/🔌️plugins/🔋️energy/Cargo.toml`, revision `tree-20261221T0000`, checked on g1-m02 at 2026-12-21T04:05:23Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path ✏️s/🔌️plugins/🔋️energy/Cargo.toml --jobs 4 -p semio-s-plugin-energy-engine-curves -p semio-s-plugin-energy-engine-metrics -p semio-s-plugin-energy-engine-site -p semio-s-plugin-energy-engine-sizing -p semio-s-plugin-energy-engine-geometry -p semio-s-plugin-energy-engine-output -p semio-s-plugin-energy-engine-air-exchange -p semio-s-plugin-energy-engine-model -p semio-s-plugin-energy-engine-terminal -p semio-s-plugin-energy-engine-num -p semio-s-plugin-energy-engine-solar-thermal -p semio-s-plugin-energy-engine-hvac-topo -p semio-s-plugin-energy-engine-schedule -p semio-s-plugin-energy-engine-dispatch -p semio-s-plugin-energy-engine-error -p semio-s-plugin-energy-engine-shw -p semio-s-plugin-energy-engine-comfort -p semio-s-plugin-energy-engine-room-air -p semio-s-plugin-energy-engine-precompute -p semio-s-plugin-energy-engine-sim-restore -p semio-s-plugin-energy-engine-sim-wire -p semio-s-plugin-energy-engine-sim -p semio-s-plugin-energy-engine-sim-unit-tests -p semio-s-plugin-energy-engine-sim-retirement`

## Error 1 (🔨️modules/⚡️simulation/⚙️engine/🧪️sim/🧪️tests/🔬️unit/🦀️.rs:49)

```text
error[E0061]: this function takes 3 arguments but 2 arguments were supplied
  --> 🔨️modules/⚡️simulation/⚙️engine/🧪️sim/🧪️tests/🔬️unit/🦀️.rs:49:14
   |
49 |     Ok(match InteractiveJob::step(job, context)? {
   |              ^^^^^^^^^^^^^^^^^^^^-------------- argument #3 of type `&mut OriginalJobReturnClaim<'_>` is missing
   |
note: method defined here
  --> 🧰️framework/🔨️modules/🧵️job/📬️outcome/⏸️continuation/📤️owner/../../../🚦️clock-stride-and-job-protocol/🦀️.rs:35:7
help: provide the argument
   |
49 |     Ok(match InteractiveJob::step(job, context, /* &mut OriginalJobReturnClaim<'_> */)? {
   |                                               +++++++++++++++++++++++++++++++++++++++
```

## Error 2 (🔨️modules/⚡️simulation/⚙️engine/🧪️sim/🧪️tests/🔬️unit/🦀️.rs:49)

```text
error[E0277]: the `?` operator can only be applied to values that implement `Try`
  --> 🔨️modules/⚡️simulation/⚙️engine/🧪️sim/🧪️tests/🔬️unit/🦀️.rs:49:14
   |
49 |     Ok(match InteractiveJob::step(job, context)? {
   |              ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ the `?` operator cannot be applied to type `InteractiveJobStep<'_>`
   |
   = help: the nightly-only, unstable trait `Try` is not implemented for `InteractiveJobStep<'_>`
```
