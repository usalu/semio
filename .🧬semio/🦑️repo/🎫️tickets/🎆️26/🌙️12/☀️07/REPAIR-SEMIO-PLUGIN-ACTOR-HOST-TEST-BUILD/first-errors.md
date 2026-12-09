# 🩹 First Errors of `semio-plugin-actor-host` (tests)

Workspace `Cargo.toml`, revision `rollback-CM4b-20261206T173852-1a1b8a-20261206T173852-d0c66e`, checked on g1-m06 at 2026-12-07T18:21:59Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-plugin-runtime-ops-surface -p semio-plugin-runtime-ops-wire -p semio-plugin-reactor-jobs -p semio-plugin-reactor-surfaces -p semio-plugin-reactor-core -p semio-plugin-reactor-lifecycle -p semio-plugin-reactor-receiving-source -p semio-plugin-reactor-staged-forms -p semio-plugin-reactor-receiving-completed -p semio-plugin-reactor-turn -p semio-plugin-reactor-extension-ingress -p semio-plugin-reactor-turn-tests -p semio-plugin-reactor-turn-limits -p semio-plugin-reactor-app -p semio-plugin-reactor-wit-bridge -p semio-plugin-reactor-patches -p semio-plugin-actor-host -p semio-plugin-command -p semio-plugin-mounted-owner -p semio-plugin-builder -p semio-plugin-plugin-program -p semio-plugin-app-builder -p semio-plugin-ownership -p semio-plugin-peer`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐host/../📡️backbone/🔗️binding/🧪️tests/🔬️unit-standalone/🦀️.rs:12)

```text
error[E0433]: cannot find `PagedBytes` in `semio_framework_value`
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐host/../📡️backbone/🔗️binding/🧪️tests/🔬️unit-standalone/🦀️.rs:12:73
   |
12 | ...velopes: semio_framework_value::PagedBytes::try_from_slice(&[0xdd]).expect("bounded fixture envelope") }, "01010001000801dd", true),
   |                                    ^^^^^^^^^^ could not find `PagedBytes` in `semio_framework_value`
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐host/📮️requests/🧪️tests/🔬️unit/🦀️.rs:238)

```text
error[E0308]: mismatched types
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐host/📮️requests/🧪️tests/🔬️unit/🦀️.rs:238:99
    |
238 |             semio_framework_job::close_original_retained_step(cx,demand,|loan|receiver.close_step(loan))?;
    |                                                                                        ---------- ^^^^ expected `&mut RetainedAllocationEffect<'_>`, found `RetainedCloneGrant`
    |                                                                                        |
    |                                                                                        arguments to this method are incorrect
    |
note: method defined here
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐host/📮️requests/🫴️retained/🦀️.rs:94:12
    |
 94 |     pub fn close_step(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, Val...
    |            ^^^^^^^^^^            ----------------------------------------------------------------
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐host/📮️requests/🧪️tests/🔬️unit/🦀️.rs:238)

```text
error[E0308]: mismatched types
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐host/📮️requests/🧪️tests/🔬️unit/🦀️.rs:238:79
    |
238 |             semio_framework_job::close_original_retained_step(cx,demand,|loan|receiver.close_step(loan))?;
    |                                                                               ^^^^^^^^^^^^^^^^^^^^^^^^^ expected `RetainedWorkOutcome`, found `Result<RetainedCloneStep, ValueError>`
    |
    = note: expected struct `RetainedWorkOutcome`
                 found enum `Result<RetainedCloneStep, JsonBorrowError>`
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐host/📮️requests/🧪️tests/🔬️unit/🦀️.rs:245)

```text
error[E0308]: mismatched types
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐host/📮️requests/🧪️tests/🔬️unit/🦀️.rs:245:36
    |
245 |     assert_eq!(receiver.close_step(zero).unwrap().progress(),RetainedCloneProgress::default());
    |                         ---------- ^^^^ expected `&mut RetainedAllocationEffect<'_>`, found `RetainedCloneGrant`
    |                         |
    |                         arguments to this method are incorrect
    |
note: method defined here
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐host/📮️requests/🫴️retained/🦀️.rs:94:12
    |
 94 |     pub fn close_step(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, Val...
    |            ^^^^^^^^^^            ----------------------------------------------------------------
```

## Error 5 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐host/../⚛️reactor/🧵️executor/♻️wake/🧪️tests/🦀️.rs:13)

```text
error[E0308]: mismatched types
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐host/../⚛️reactor/🧵️executor/♻️wake/🧪️tests/🦀️.rs:13:44
   |
13 |  let(step,heap)=observe(||owner.close_step(grant).unwrap());assert!(step.progress().fits(grant));assert_eq!((step.progress().retaine...
   |                                 ---------- ^^^^^ expected `&mut RetainedAllocationEffect<'_>`, found `RetainedCloneGrant`
   |                                 |
   |                                 arguments to this method are incorrect
   |
note: method defined here
  --> 🧰️framework/🔨️modules/🧵️job/👷️worker/📦️packages/🦀️rust/../../../♻️retirement/🔔️wake/🦀️.rs:8:5
   |
 8 |  fn close_step(&mut self,effect:&mut semio_framework_value::retained_clone::RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,...
   |     ^^^^^^^^^^
```

## Error 6 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐host/../⚛️reactor/🧵️executor/♻️wake/🧪️tests/🦀️.rs:14)

```text
error[E0308]: mismatched types
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐host/../⚛️reactor/🧵️executor/♻️wake/🧪️tests/🦀️.rs:14:44
   |
14 |  let(step,heap)=observe(||owner.close_step(grant).unwrap());assert_eq!(step.progress(),Default::default());assert_eq!(heap,(0,0));as...
   |                                 ---------- ^^^^^ expected `&mut RetainedAllocationEffect<'_>`, found `RetainedCloneGrant`
   |                                 |
   |                                 arguments to this method are incorrect
   |
note: method defined here
  --> 🧰️framework/🔨️modules/🧵️job/👷️worker/📦️packages/🦀️rust/../../../♻️retirement/🔔️wake/🦀️.rs:8:5
   |
 8 |  fn close_step(&mut self,effect:&mut semio_framework_value::retained_clone::RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,...
   |     ^^^^^^^^^^
```

## Error 7 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐host/../⚛️reactor/🧵️executor/♻️wake/🧪️tests/🦀️.rs:17)

```text
error[E0308]: mismatched types
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐host/../⚛️reactor/🧵️executor/♻️wake/🧪️tests/🦀️.rs:17:602
   |
17 | ...p)=observe(||owner.close_step(denied).unwrap());assert_eq!(step.progress(),Default::default());assert_eq!(heap,(0,0));}
   |                       ---------- ^^^^^^ expected `&mut RetainedAllocationEffect<'_>`, found `RetainedCloneGrant`
   |                       |
   |                       arguments to this method are incorrect
   |
note: method defined here
  --> 🧰️framework/🔨️modules/🧵️job/👷️worker/📦️packages/🦀️rust/../../../♻️retirement/🔔️wake/🦀️.rs:8:5
   |
 8 |  fn close_step(&mut self,effect:&mut semio_framework_value::retained_clone::RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,...
   |     ^^^^^^^^^^
```

## Error 8 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐host/../⚛️reactor/🧵️executor/♻️wake/🧪️tests/🦀️.rs:18)

```text
error[E0308]: mismatched types
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐host/../⚛️reactor/🧵️executor/♻️wake/🧪️tests/🦀️.rs:18:44
   |
18 |  let(step,heap)=observe(||owner.close_step(grant).unwrap());assert!(step.progress().fits(grant));assert_eq!((step.progress().retaine...
   |                                 ---------- ^^^^^ expected `&mut RetainedAllocationEffect<'_>`, found `RetainedCloneGrant`
   |                                 |
   |                                 arguments to this method are incorrect
   |
note: method defined here
  --> 🧰️framework/🔨️modules/🧵️job/👷️worker/📦️packages/🦀️rust/../../../♻️retirement/🔔️wake/🦀️.rs:8:5
   |
 8 |  fn close_step(&mut self,effect:&mut semio_framework_value::retained_clone::RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,...
   |     ^^^^^^^^^^
```
