# 🩹 First Errors of `semio-s-plugin-energy-engine-sim-restore` (tests)

Workspace `✏️s/🔌️plugins/🔋️energy/Cargo.toml`, revision `tree-20261221T0000`, checked on g1-m02 at 2026-12-21T04:05:22Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path ✏️s/🔌️plugins/🔋️energy/Cargo.toml --jobs 4 -p semio-s-plugin-energy-engine-curves -p semio-s-plugin-energy-engine-metrics -p semio-s-plugin-energy-engine-site -p semio-s-plugin-energy-engine-sizing -p semio-s-plugin-energy-engine-geometry -p semio-s-plugin-energy-engine-output -p semio-s-plugin-energy-engine-air-exchange -p semio-s-plugin-energy-engine-model -p semio-s-plugin-energy-engine-terminal -p semio-s-plugin-energy-engine-num -p semio-s-plugin-energy-engine-solar-thermal -p semio-s-plugin-energy-engine-hvac-topo -p semio-s-plugin-energy-engine-schedule -p semio-s-plugin-energy-engine-dispatch -p semio-s-plugin-energy-engine-error -p semio-s-plugin-energy-engine-shw -p semio-s-plugin-energy-engine-comfort -p semio-s-plugin-energy-engine-room-air -p semio-s-plugin-energy-engine-precompute -p semio-s-plugin-energy-engine-sim-restore -p semio-s-plugin-energy-engine-sim-wire -p semio-s-plugin-energy-engine-sim -p semio-s-plugin-energy-engine-sim-unit-tests -p semio-s-plugin-energy-engine-sim-retirement`

## Error 1 (🔨️modules/⚡️simulation/⚙️engine/🧪️sim/♻️restore/🧪️tests/🔬️unit/🦀️.rs:24)

```text
error[E0061]: this function takes 3 arguments but 2 arguments were supplied
  --> 🔨️modules/⚡️simulation/⚙️engine/🧪️sim/♻️restore/🧪️tests/🔬️unit/🦀️.rs:24:14
   |
24 |     Ok(match InteractiveJob::step(job, context)? {
   |              ^^^^^^^^^^^^^^^^^^^^-------------- argument #3 of type `&mut OriginalJobReturnClaim<'_>` is missing
   |
note: method defined here
  --> 🧰️framework/🔨️modules/🧵️job/📬️outcome/⏸️continuation/📤️owner/../../../🚦️clock-stride-and-job-protocol/🦀️.rs:35:7
help: provide the argument
   |
24 |     Ok(match InteractiveJob::step(job, context, /* &mut OriginalJobReturnClaim<'_> */)? {
   |                                               +++++++++++++++++++++++++++++++++++++++
```

## Error 2 (🔨️modules/⚡️simulation/⚙️engine/🧪️sim/♻️restore/🧪️tests/🔬️unit/🦀️.rs:24)

```text
error[E0277]: the `?` operator can only be applied to values that implement `Try`
  --> 🔨️modules/⚡️simulation/⚙️engine/🧪️sim/♻️restore/🧪️tests/🔬️unit/🦀️.rs:24:14
   |
24 |     Ok(match InteractiveJob::step(job, context)? {
   |              ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ the `?` operator cannot be applied to type `InteractiveJobStep<'_>`
   |
   = help: the nightly-only, unstable trait `Try` is not implemented for `InteractiveJobStep<'_>`
```

## Error 3 (🔨️modules/⚡️simulation/⚙️engine/🧪️sim/♻️restore/🧪️tests/🔬️unit/🦀️.rs:39)

```text
error[E0599]: no associated function or constant named `new` found for struct `JobPayloadPageSource` in the current scope
  --> 🔨️modules/⚡️simulation/⚙️engine/🧪️sim/♻️restore/🧪️tests/🔬️unit/🦀️.rs:39:102
   |
39 | ...n=Some(JobPayloadPageSource::new());let mut payload=None;let mut written=false;
   |                                 ^^^ associated function or constant not found in `JobPayloadPageSource`
```

## Error 4 (🔨️modules/⚡️simulation/⚙️engine/🧪️sim/♻️restore/🧪️tests/🔬️unit/🦀️.rs:63)

```text
error[E0308]: mismatched types
  --> 🔨️modules/⚡️simulation/⚙️engine/🧪️sim/♻️restore/🧪️tests/🔬️unit/🦀️.rs:63:302
   |
63 | ...cx,demand,|loan|job.close_step(loan).map(|step|RetainedCloneStep::Progress(step.progress())))?;Ok(())}).expect("same original rej...
   |                        ---------- ^^^^ expected `&mut RetainedAllocationEffect<'_>`, found `RetainedCloneGrant`
   |                        |
   |                        arguments to this method are incorrect
   |
note: method defined here
  --> 🔨️modules/⚡️simulation/⚙️engine/🧪️sim/♻️restore/🦀️.rs:54:12
   |
54 |     pub fn close_step(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<InteractiveJobCloseStep...
   |            ^^^^^^^^^^            ----------------------------------------------------------------
```

## Error 5 (🔨️modules/⚡️simulation/⚙️engine/🧪️sim/♻️restore/🧪️tests/🔬️unit/🦀️.rs:65)

```text
error[E0308]: mismatched types
  --> 🔨️modules/⚡️simulation/⚙️engine/🧪️sim/♻️restore/🧪️tests/🔬️unit/🦀️.rs:65:399
   |
65 | ...emand,|loan|payload.close_step(loan))?;Ok(())}).unwrap();}bytes}
   |                        ---------- ^^^^ expected `&mut RetainedAllocationEffect<'_>`, found `RetainedCloneGrant`
   |                        |
   |                        arguments to this method are incorrect
   |
note: method defined here
  --> 🧰️framework/🔨️modules/🧵️job/📬️outcome/📦️builder/📦️packages/🦀️rust/../../../../♻️retirement/📄️payload/🧱️payload-owner/🦀️.rs:29:11
```

## Error 6 (🔨️modules/⚡️simulation/⚙️engine/🧪️sim/♻️restore/🧪️tests/🔬️unit/🦀️.rs:65)

```text
error[E0308]: mismatched types
  --> 🔨️modules/⚡️simulation/⚙️engine/🧪️sim/♻️restore/🧪️tests/🔬️unit/🦀️.rs:65:380
   |
65 | ...demand,|loan|payload.close_step(loan))?;Ok(())}).unwrap();}bytes}
   |                 ^^^^^^^^^^^^^^^^^^^^^^^^ expected `Result<RetainedCloneStep, ValueError>`, found `RetainedWorkOutcome`
   |
   = note: expected enum `Result<semio_framework_value::RetainedCloneStep, ValueError>`
            found struct `RetainedWorkOutcome`
```

## Error 7 (🔨️modules/⚡️simulation/⚙️engine/🧪️sim/♻️restore/🧪️tests/🔬️unit/🦀️.rs:260)

```text
error[E0616]: field `builder_retiring` of struct `sim::EnergyJobAuthority` is private
   --> 🔨️modules/⚡️simulation/⚙️engine/🧪️sim/♻️restore/🧪️tests/🔬️unit/🦀️.rs:260:45
    |
260 |     assert!(job.wire_build.is_none() && job.builder_retiring.is_none());
    |                                             ^^^^^^^^^^^^^^^^ private field
```
