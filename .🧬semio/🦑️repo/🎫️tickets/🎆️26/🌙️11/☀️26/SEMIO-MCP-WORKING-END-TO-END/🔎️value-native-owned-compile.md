# value-native-owned compile break

## Broken
`semio-framework-value-native-owned` failed with E0119 (conflicting `NativeReceive<_>` for `[_;2]`, `[_;3]`, `[_;4]`) and 3x E0599 (`Self::Receiver::new()` on an unresolved `_`).
The peer's new `native_fixed_array!` macro in `🌱️value/🛬️decode/🧳️owned/🌳️value/👥️tuple/🦀️.rs` also implemented `NativeReceive<I>` for `[T;N]`. The generic `impl NativeReceive<I> for [T;N]` in `🔢️array/🦀️.rs` (`NativeArrayReceiver`) already covers that. The E0599 errors were a consequence of the ambiguity, since `NativeMappedReceiver::new()` exists.

## Intent
The peer's test `fixed_lengths_use_the_generic_array_receiver_and_preserve_tuple_mapping` in `🔢️array/🧪️tests/🦀️.rs` requires both of these:
- `[T;N]` receives through the generic `NativeArrayReceiver`.
- `[T;2..4]: NativeReceiveMap<(T,..)>`, via `from_native`.

## Change
`👥️tuple/🦀️.rs`: `native_fixed_array!` now emits only the `NativeReceiveMap<tuple>` impl. The duplicate `NativeReceive` impl and its `Receiver::new()` call are removed. Nothing else was touched.

## Results
- `repo cargo ... check -p semio-framework-value-native-owned --tests`: the lib compiled. The lib test target then failed only because the array test needed `NativeReceiveMap` for arrays, which the final macro form supplies.
- `repo cargo ... test -p semio-framework-value-native-owned`: 71 passed, 0 failed, including the fixed-lengths array test.
- `repo cargo ... check` on the dependents io-failure-owner, replication-ids, pack, job, io-sqlite-snapshot, replication-edit, pack-json and action-bus: ok.
- `check --workspace --tests` was refused by the repo tool ("Rust source ... entrypoint reads generated input"), unrelated to value. Not run to completion.
- The earlier `receive_original_effect_retaining_work_with` duplicate no longer appears.
- The first attempt hit an unrelated broken peer-edited `.mjs` in the repo tooling; a retry passed.
