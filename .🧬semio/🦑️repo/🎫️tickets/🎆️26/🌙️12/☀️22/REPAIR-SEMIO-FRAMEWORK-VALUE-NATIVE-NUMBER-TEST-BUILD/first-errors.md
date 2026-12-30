# 🩹 First Errors of `semio-framework-value-native-number` (tests)

Workspace `🧰️framework/Cargo.toml`, revision `tree-20261222T0000`, checked on g1-m02 at 2026-12-22T06:03:10Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path 🧰️framework/Cargo.toml --jobs 4 -p semio-framework-value-paged-text -p semio-framework-value -p semio-framework-value-paged -p semio-framework-value-sort -p semio-framework-value-snapshot-read -p semio-framework-value-snapshot-read-registry -p semio-framework-value-snapshot-projection -p semio-framework-value-read -p semio-framework-value-source-hold -p semio-framework-value-native-ordered-engine -p semio-framework-value-ordered -p semio-framework-value-native-encoding -p semio-framework-value-native-encoding-action-tests -p semio-framework-value-native-encoding-tests -p semio-framework-value-native-decoding-retirement -p semio-framework-value-native-decoding-loan -p semio-framework-value-native-receiving-frame -p semio-framework-value-native-shared-slots -p semio-framework-value-native-shared-field -p semio-framework-value-native-decode-handoff -p semio-framework-value-native-decoding -p semio-framework-value-native-outcome -p semio-framework-value-native-number -p semio-framework-value-native-decoding-tests`

## Error 1 (🔨️modules/🌱️value/🛬️decode/🔢️number/📦️packages/🦀️rust/../../🧪️laws/🦀️.rs:18)

```text
error[E0308]: mismatched types
   --> 🔨️modules/🌱️value/🛬️decode/🔢️number/📦️packages/🦀️rust/../../🧪️laws/🦀️.rs:18:156
    |
 18 | ...p();let denied=observed(||work.close_step(RetainedCloneGrant{maximum_items:0,..g}));assert_eq!(denied.work,0);assert_eq!(denied....
    |                                   ---------- ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ expected `&mut RetainedAllocationEffect<'_>`, found `RetainedCloneGrant`
    |                                   |
    |                                   arguments to this method are incorrect
    |
note: method defined here
   --> 🔨️modules/🌱️value/🛬️decode/🔢️number/📦️packages/🦀️rust/../../🦀️.rs:189:9
    |
189 |  pub fn close_step(&mut self,effect:&mut crate::RetainedAllocationEffect<'_>)->RetainedWorkOutcome{let g=effect.grant();
    |         ^^^^^^^^^^           -----------------------------------------------
```

## Error 2 (🔨️modules/🌱️value/🛬️decode/🔢️number/📦️packages/🦀️rust/../../🧪️laws/🦀️.rs:18)

```text
error[E0308]: mismatched types
   --> 🔨️modules/🌱️value/🛬️decode/🔢️number/📦️packages/🦀️rust/../../🧪️laws/🦀️.rs:18:369
    |
 18 | ...ore);observed(||work.close_step(g)).result.unwrap();assert!(turn+1<10)}assert!(work.terminal_is_empty());
    |                         ---------- ^ expected `&mut RetainedAllocationEffect<'_>`, found `RetainedCloneGrant`
    |                         |
    |                         arguments to this method are incorrect
    |
note: method defined here
   --> 🔨️modules/🌱️value/🛬️decode/🔢️number/📦️packages/🦀️rust/../../🦀️.rs:189:9
    |
189 |  pub fn close_step(&mut self,effect:&mut crate::RetainedAllocationEffect<'_>)->RetainedWorkOutcome{let g=effect.grant();
    |         ^^^^^^^^^^           -----------------------------------------------
```

## Error 3 (🔨️modules/🌱️value/🛬️decode/🔢️number/📦️packages/🦀️rust/../../🧪️laws/🦀️.rs:41)

```text
error[E0308]: mismatched types
   --> 🔨️modules/🌱️value/🛬️decode/🔢️number/📦️packages/🦀️rust/../../🧪️laws/🦀️.rs:41:450
    |
 41 | ...);observed(||work.close_step(grant())).result.unwrap();assert!(work.terminal_is_empty());
    |                      ---------- ^^^^^^^ expected `&mut RetainedAllocationEffect<'_>`, found `RetainedCloneGrant`
    |                      |
    |                      arguments to this method are incorrect
    |
note: method defined here
   --> 🔨️modules/🌱️value/🛬️decode/🔢️number/📦️packages/🦀️rust/../../🦀️.rs:189:9
    |
189 |  pub fn close_step(&mut self,effect:&mut crate::RetainedAllocationEffect<'_>)->RetainedWorkOutcome{let g=effect.grant();
    |         ^^^^^^^^^^           -----------------------------------------------
```

## Error 4 (🔨️modules/🌱️value/🛬️decode/🔢️number/📦️packages/🦀️rust/../../🧪️laws/🦀️.rs:58)

```text
error[E0308]: mismatched types
   --> 🔨️modules/🌱️value/🛬️decode/🔢️number/📦️packages/🦀️rust/../../🧪️laws/🦀️.rs:58:41
    |
 58 |   let result=observed(||work.close_step(denied));assert_eq!(result.work,0);assert_eq!(result.result.unwrap().progress(),Default::de...
    |                              ---------- ^^^^^^ expected `&mut RetainedAllocationEffect<'_>`, found `RetainedCloneGrant`
    |                              |
    |                              arguments to this method are incorrect
    |
note: method defined here
   --> 🔨️modules/🌱️value/🛬️decode/🔢️number/📦️packages/🦀️rust/../../🦀️.rs:189:9
    |
189 |  pub fn close_step(&mut self,effect:&mut crate::RetainedAllocationEffect<'_>)->RetainedWorkOutcome{let g=effect.grant();
    |         ^^^^^^^^^^           -----------------------------------------------
```

## Error 5 (🔨️modules/🌱️value/🛬️decode/🔢️number/📦️packages/🦀️rust/../../🧪️laws/🦀️.rs:60)

```text
error[E0308]: mismatched types
   --> 🔨️modules/🌱️value/🛬️decode/🔢️number/📦️packages/🦀️rust/../../🧪️laws/🦀️.rs:60:29
    |
 60 |  observed(||work.close_step(grant())).result.unwrap();assert!(work.terminal_is_empty());
    |                  ---------- ^^^^^^^ expected `&mut RetainedAllocationEffect<'_>`, found `RetainedCloneGrant`
    |                  |
    |                  arguments to this method are incorrect
    |
note: method defined here
   --> 🔨️modules/🌱️value/🛬️decode/🔢️number/📦️packages/🦀️rust/../../🦀️.rs:189:9
    |
189 |  pub fn close_step(&mut self,effect:&mut crate::RetainedAllocationEffect<'_>)->RetainedWorkOutcome{let g=effect.grant();
    |         ^^^^^^^^^^           -----------------------------------------------
```
