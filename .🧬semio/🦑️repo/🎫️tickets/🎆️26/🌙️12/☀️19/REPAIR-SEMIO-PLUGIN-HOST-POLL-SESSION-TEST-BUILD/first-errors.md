# 🩹 First Errors of `semio-plugin-host-poll-session` (tests)

Workspace `Cargo.toml`, revision `tree-20261219T1200`, checked on g1-m03 at 2026-12-19T18:42:47Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-plugin-decl-viewer-actions -p semio-plugin-decl-media-export-retirement -p semio-plugin-decl-app-tests -p semio-plugin-decl-views-child-tests -p semio-plugin-decl-surface -p semio-plugin-decl-child-row -p semio-plugin -p semio-plugin-interaction -p semio-plugin-host-effects -p semio-plugin-host-guest-runtime -p semio-plugin-host-imports -p semio-plugin-host -p semio-plugin-host-post-turn-relay -p semio-plugin-host-source-json -p semio-plugin-host-codec -p semio-plugin-host-poll-session -p semio-plugin-host-poll-events -p semio-plugin-host-poll -p semio-plugin-host-wake-root -p semio-plugin-host-wake-driver -p semio-plugin-host-wake -p semio-plugin-host-wit -p semio-plugin-host-engine -p semio-plugin-host-operation`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🔁️poll/🎛️session/../🧪️tests/🦀️.rs:225)

```text
error[E0599]: no method named `fixture_decode_receipt` found for struct `GuestPollSession<T, R>` in the current scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🔁️poll/🎛️session/../🧪️tests/🦀️.rs:225:69
    |
225 |         if matches!(exercise, PollExercise::CloseDecode) && session.fixture_decode_receipt() {
    |                                                                     ^^^^^^^^^^^^^^^^^^^^^^
    |
   ::: 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🔁️poll/🎛️session/🦀️.rs:93:1
    |
 93 | pub struct GuestPollSession<T:NativeReceive<DslValue>+RetireOwned+Send+Sync+'static,R:GuestPollFailureReceiving>{
    | ---------------------------------------------------------------------------------------------------------------- method `fixture_decode_receipt` not found for this struct
    |
help: there is a method `fixture_drive_copy` with a similar name
    |
225 -         if matches!(exercise, PollExercise::CloseDecode) && session.fixture_decode_receipt() {
225 +         if matches!(exercise, PollExercise::CloseDecode) && session.fixture_drive_copy() {
    |
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🔁️poll/🎛️session/../🧪️tests/🦀️.rs:233)

```text
error[E0599]: no method named `execution_fuel_spent` found for struct `GuestPollSession<T, R>` in the current scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🔁️poll/🎛️session/../🧪️tests/🦀️.rs:233:46
    |
233 |                 let spent_at_entry = session.execution_fuel_spent().unwrap() + law["calleeEntryInstructions"].as_u64().unwrap();
    |                                              ^^^^^^^^^^^^^^^^^^^^ method not found in `GuestPollSession<bool, semio_plugin_host_poll::GuestPollNoReceiverState>`
    |
   ::: 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🔁️poll/🎛️session/🦀️.rs:93:1
    |
 93 | pub struct GuestPollSession<T:NativeReceive<DslValue>+RetireOwned+Send+Sync+'static,R:GuestPollFailureReceiving>{
    | ---------------------------------------------------------------------------------------------------------------- method `execution_fuel_spent` not found for this struct
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🔁️poll/🎛️session/../🧪️tests/🦀️.rs:237)

```text
error[E0599]: no method named `execution_fuel_spent` found for struct `GuestPollSession<T, R>` in the current scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🔁️poll/🎛️session/../🧪️tests/🦀️.rs:237:32
    |
237 |                     if session.execution_fuel_spent().unwrap() >= spent_at_entry { break; }
    |                                ^^^^^^^^^^^^^^^^^^^^ method not found in `GuestPollSession<bool, semio_plugin_host_poll::GuestPollNoReceiverState>`
    |
   ::: 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🔁️poll/🎛️session/🦀️.rs:93:1
    |
 93 | pub struct GuestPollSession<T:NativeReceive<DslValue>+RetireOwned+Send+Sync+'static,R:GuestPollFailureReceiving>{
    | ---------------------------------------------------------------------------------------------------------------- method `execution_fuel_spent` not found for this struct
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🔁️poll/🎛️session/../🧪️tests/🦀️.rs:240)

```text
error[E0599]: no method named `execution_fuel_spent` found for struct `GuestPollSession<T, R>` in the current scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🔁️poll/🎛️session/../🧪️tests/🦀️.rs:240:36
    |
240 |                 assert_eq!(session.execution_fuel_spent().unwrap(), spent_at_entry);
    |                                    ^^^^^^^^^^^^^^^^^^^^ method not found in `GuestPollSession<bool, semio_plugin_host_poll::GuestPollNoReceiverState>`
    |
   ::: 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🔁️poll/🎛️session/🦀️.rs:93:1
    |
 93 | pub struct GuestPollSession<T:NativeReceive<DslValue>+RetireOwned+Send+Sync+'static,R:GuestPollFailureReceiving>{
    | ---------------------------------------------------------------------------------------------------------------- method `execution_fuel_spent` not found for this struct
```

## Error 5 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🔁️poll/🎛️session/../🧪️tests/🦀️.rs:345)

```text
error[E0599]: no method named `execution_fuel_spent` found for struct `GuestPollSession<T, R>` in the current scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🔁️poll/🎛️session/../🧪️tests/🦀️.rs:345:76
    |
345 |                     if input_calls == 2 { before_input_execution = session.execution_fuel_spent().unwrap(); }
    |                                                                            ^^^^^^^^^^^^^^^^^^^^ method not found in `GuestPollSession<bool, semio_plugin_host_poll::GuestPollNoReceiverState>`
    |
   ::: 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🔁️poll/🎛️session/🦀️.rs:93:1
    |
 93 | pub struct GuestPollSession<T:NativeReceive<DslValue>+RetireOwned+Send+Sync+'static,R:GuestPollFailureReceiving>{
    | ---------------------------------------------------------------------------------------------------------------- method `execution_fuel_spent` not found for this struct
```

## Error 6 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🔁️poll/🎛️session/../🧪️tests/🦀️.rs:348)

```text
error[E0599]: no method named `execution_fuel_spent` found for struct `GuestPollSession<T, R>` in the current scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🔁️poll/🎛️session/../🧪️tests/🦀️.rs:348:80
    |
348 | ...ssion.execution_fuel_spent().unwrap() > before_input_execution {
    |          ^^^^^^^^^^^^^^^^^^^^ method not found in `GuestPollSession<bool, semio_plugin_host_poll::GuestPollNoReceiverState>`
    |
   ::: 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🔁️poll/🎛️session/🦀️.rs:93:1
    |
 93 | pub struct GuestPollSession<T:NativeReceive<DslValue>+RetireOwned+Send+Sync+'static,R:GuestPollFailureReceiving>{
    | ---------------------------------------------------------------------------------------------------------------- method `execution_fuel_spent` not found for this struct
```

## Error 7 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🔁️poll/🎛️session/🦀️.rs:198)

```text
error[E0606]: casting `&mut std::option::Option<std::result::Result<NextRound, semio_framework_job::OriginalTurnFailure>>` as `*mut std::option::Option<std::result::Result<bool, semio_framework_job::OriginalTurnFailure>>` is invalid
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🔁️poll/🎛️session/🦀️.rs:198:16
    |
198 |    let address=(result as*mut Option<Result<bool,OriginalTurnFailure>>)as usize;let bytes=std::mem::size_of_val(result);if !place.a...
    |                ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```
