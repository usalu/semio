# 🩹 First Errors of `semio-framework-value-native-receiver-protocol` (tests)

Workspace `🧰️framework/Cargo.toml`, revision `tree-20261222T0000`, checked on g1-m02 at 2026-12-22T06:03:27Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path 🧰️framework/Cargo.toml --jobs 4 -p semio-framework-value-native-reservation -p semio-framework-value-native-source -p semio-framework-value-native-tree-engine -p semio-framework-value-native-record-machine -p semio-framework-value-native-list-receiver -p semio-framework-value-native-default -p semio-framework-value-native-owned -p semio-framework-value-native-storage -p semio-framework-value-native-shared-engine -p semio-framework-value-native-owned-try-map -p semio-framework-value-native-schema-engine -p semio-framework-value-native-schema -p semio-framework-value-native-receiving-contract -p semio-framework-value-native-receiver-protocol -p semio-framework-value-native-receiving-original -p semio-framework-value-native-decoding-continuation -p semio-framework-value-testing-presence-retirement -p semio-framework-value-testing-allocator -p semio-framework-value-testing-effect-bank -p semio-framework-value-testing-admission -p semio-framework-value-tests -p semio-framework-value-tests-2 -p semio-framework-value-tests-3 -p semio-framework-value-native-dynamic-clone`

## Error 1 (🔨️modules/🌱️value/🛬️decode/🧳️owned/🧬️protocol/📦️packages/🦀️rust/../../../../🏭️construction/📦️effect/🧪️tests/retained-outcome.rs:250)

```text
error[E0599]: no method named `retryable_without_semantic_custody` found for struct `NativeReceivingObservedPoll` in the current scope
   --> 🔨️modules/🌱️value/🛬️decode/🧳️owned/🧬️protocol/📦️packages/🦀️rust/../../../../🏭️construction/📦️effect/🧪️tests/retained-outcome.rs:250:893
    |
250 | ...ssert_eq!(denied_poll.retryable_without_semantic_custody(),fixture["untouchedRetryable"].as_bool().unwrap());assert_eq!(counter....
    |                          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ method not found in `NativeReceivingObservedPoll`
    |
   ::: 🔨️modules/🌱️value/🛬️decode/🧳️owned/🧬️protocol/📦️packages/🦀️rust/🦀️.rs:46:1
    |
 46 | pub struct NativeReceivingObservedPoll{
    | -------------------------------------- method `retryable_without_semantic_custody` not found for this struct
```

## Error 2 (🔨️modules/🌱️value/🛬️decode/🧳️owned/🧬️protocol/📦️packages/🦀️rust/../../../../🏭️construction/📦️effect/🧪️tests/retained-outcome.rs:251)

```text
error[E0599]: no method named `retryable_without_semantic_custody` found for struct `NativeReceivingObservedPoll` in the current scope
   --> 🔨️modules/🌱️value/🛬️decode/🧳️owned/🧬️protocol/📦️packages/🦀️rust/../../../../🏭️construction/📦️effect/🧪️tests/retained-outcome.rs:251:753
    |
251 | ...sert_eq!(refused_poll.retryable_without_semantic_custody(),fixture["refusedRetryable"].as_bool().unwrap());assert_eq!(counter.pr...
    |                          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ method not found in `NativeReceivingObservedPoll`
    |
   ::: 🔨️modules/🌱️value/🛬️decode/🧳️owned/🧬️protocol/📦️packages/🦀️rust/🦀️.rs:46:1
    |
 46 | pub struct NativeReceivingObservedPoll{
    | -------------------------------------- method `retryable_without_semantic_custody` not found for this struct
```

## Error 3 (🔨️modules/🌱️value/🛬️decode/🧳️owned/🧬️protocol/📦️packages/🦀️rust/../../../../🏭️construction/📦️effect/🧪️tests/retained-outcome.rs:252)

```text
error[E0599]: no method named `retryable_without_semantic_custody` found for struct `NativeReceivingObservedPoll` in the current scope
   --> 🔨️modules/🌱️value/🛬️decode/🧳️owned/🧬️protocol/📦️packages/🦀️rust/../../../../🏭️construction/📦️effect/🧪️tests/retained-outcome.rs:252:634
    |
252 | ...);assert_eq!(observed.retryable_without_semantic_custody(),fixture["completedRetryable"].as_bool().unwrap());assert!(observed.ob...
    |                          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ method not found in `NativeReceivingObservedPoll`
    |
   ::: 🔨️modules/🌱️value/🛬️decode/🧳️owned/🧬️protocol/📦️packages/🦀️rust/🦀️.rs:46:1
    |
 46 | pub struct NativeReceivingObservedPoll{
    | -------------------------------------- method `retryable_without_semantic_custody` not found for this struct
```

## Error 4 (🔨️modules/🌱️value/🛬️decode/🧳️owned/🧬️protocol/📦️packages/🦀️rust/../../../../🏭️construction/📦️effect/🧪️tests/retained-outcome.rs:275)

```text
error[E0599]: no method named `retryable_without_semantic_custody` found for struct `NativeReceivingObservedPoll` in the current scope
   --> 🔨️modules/🌱️value/🛬️decode/🧳️owned/🧬️protocol/📦️packages/🦀️rust/../../../../🏭️construction/📦️effect/🧪️tests/retained-outcome.rs:275:819
    |
275 | ...).0);assert_eq!(first.retryable_without_semantic_custody(),fixture["pausedRetryable"].as_bool().unwrap());assert_eq!(first.compl...
    |                          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ method not found in `NativeReceivingObservedPoll`
    |
   ::: 🔨️modules/🌱️value/🛬️decode/🧳️owned/🧬️protocol/📦️packages/🦀️rust/🦀️.rs:46:1
    |
 46 | pub struct NativeReceivingObservedPoll{
    | -------------------------------------- method `retryable_without_semantic_custody` not found for this struct
```

## Error 5 (🔨️modules/🌱️value/🛬️decode/🧳️owned/🧬️protocol/📦️packages/🦀️rust/../../../../🏭️construction/📦️effect/🧪️tests/retained-outcome.rs:276)

```text
error[E0599]: no method named `retryable_without_semantic_custody` found for struct `NativeReceivingObservedPoll` in the current scope
   --> 🔨️modules/🌱️value/🛬️decode/🧳️owned/🧬️protocol/📦️packages/🦀️rust/../../../../🏭️construction/📦️effect/🧪️tests/retained-outcome.rs:276:673
    |
276 | ....0);assert_eq!(second.retryable_without_semantic_custody(),fixture["resumedRetryable"].as_bool().unwrap());assert_eq!(second.com...
    |                          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ method not found in `NativeReceivingObservedPoll`
    |
   ::: 🔨️modules/🌱️value/🛬️decode/🧳️owned/🧬️protocol/📦️packages/🦀️rust/🦀️.rs:46:1
    |
 46 | pub struct NativeReceivingObservedPoll{
    | -------------------------------------- method `retryable_without_semantic_custody` not found for this struct
```
