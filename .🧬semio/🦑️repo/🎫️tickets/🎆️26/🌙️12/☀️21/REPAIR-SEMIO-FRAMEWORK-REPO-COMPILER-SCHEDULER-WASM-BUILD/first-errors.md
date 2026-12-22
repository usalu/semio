# 🩹 First Errors of `semio-framework-repo-compiler-scheduler` (wasm)

Workspace `Cargo.toml`, revision `tree-20261222T0000`, checked on g1-m02 at 2026-12-22T06:09:49Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --lib --target wasm32-wasip2 --message-format=json --jobs 4 -p semio-framework-runtime-language -p semio-framework-capacity-ledger -p semio-framework-capacity-estimates -p semio-framework-capacity-sampling -p semio-framework-warden-pause -p semio-framework-repo-run-record -p semio-framework-checkout-snapshot-lease -p semio-framework-repo-compiler-scheduler -p semio-framework-native-storage-mount-directory -p semio-framework-native-storage-platform-contract -p semio-framework-native-image-attach -p semio-framework-native-image-shard-growth -p semio-framework-native-directory-grow -p semio-framework-native-storage-retirement-file -p semio-framework-native-storage-measurement -p semio-framework-native-storage-metadata -p semio-native-build-component-pass -p semio-framework-process-stdio -p semio-framework-physical-lock -p semio-framework-process-lease-transaction -p semio-framework-process-identity -p semio-framework-tool-registry -p semio-framework-process-owned-child -p semio-framework-agent-sessions`

## Error 1 (🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/📦️packages/🦀️embedded/../../🦀️.rs:1157)

```text
error[E0433]: cannot find module or crate `terminal` in this scope
    --> 🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/📦️packages/🦀️embedded/../../🦀️.rs:1157:40
     |
1157 |     let owned_terminal = owned.map(|_| terminal::Guard::new()).transpose().map_err(|error| error.to_string())?;
     |                                        ^^^^^^^^ use of unresolved module or unlinked crate `terminal`
     |
     = help: if you wanted to use a crate named `terminal`, use `cargo add terminal` to add it to your `Cargo.toml`
```

## Error 2 (🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/📦️packages/🦀️embedded/../../🦀️.rs:1175)

```text
error[E0433]: cannot find module or crate `terminal` in this scope
    --> 🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/📦️packages/🦀️embedded/../../🦀️.rs:1175:17
     |
1175 |         None => terminal::Guard::new().map_err(|error| error.to_string())?,
     |                 ^^^^^^^^ use of unresolved module or unlinked crate `terminal`
     |
     = help: if you wanted to use a crate named `terminal`, use `cargo add terminal` to add it to your `Cargo.toml`
```

## Error 3 (🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/📦️packages/🦀️embedded/../../🦀️.rs:494)

```text
error[E0425]: cannot find type `BrokerStream` in this scope
   --> 🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/📦️packages/🦀️embedded/../../🦀️.rs:494:19
    |
494 |     writer: Mutex<BrokerStream>,
    |                   ^^^^^^^^^^^^ not found in this scope
    |
help: you might be missing a type parameter
    |
493 | struct Broker<BrokerStream> {
    |              ++++++++++++++
```

## Error 4 (🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/📦️packages/🦀️embedded/../../🦀️.rs:529)

```text
error[E0425]: cannot find value `stream` in this scope
   --> 🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/📦️packages/🦀️embedded/../../🦀️.rs:529:9
    |
529 |         stream.write_all(request.as_bytes())?;
    |         ^^^^^^ not found in this scope
```

## Error 5 (🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/📦️packages/🦀️embedded/../../🦀️.rs:530)

```text
error[E0425]: cannot find value `stream` in this scope
   --> 🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/📦️packages/🦀️embedded/../../🦀️.rs:530:9
    |
530 |         stream.flush()?;
    |         ^^^^^^ not found in this scope
```

## Error 6 (🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/📦️packages/🦀️embedded/../../🦀️.rs:531)

```text
error[E0425]: cannot find value `stream` in this scope
   --> 🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/📦️packages/🦀️embedded/../../🦀️.rs:531:22
    |
531 |         let reader = stream.try_clone()?;
    |                      ^^^^^^ not found in this scope
```

## Error 7 (🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/📦️packages/🦀️embedded/../../🦀️.rs:572)

```text
error[E0425]: cannot find value `stream` in this scope
   --> 🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/📦️packages/🦀️embedded/../../🦀️.rs:572:40
    |
572 | ...   Ok(Broker { writer: Mutex::new(stream), lines: Mutex::new(lines), closing, lost, #[cfg(unix)] closer, #[cfg(windows)] reader:...
    |                                      ^^^^^^ not found in this scope
```

## Error 8 (🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/📦️packages/🦀️embedded/../../🦀️.rs:379)

```text
error[E0308]: mismatched types
   --> 🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/📦️packages/🦀️embedded/../../🦀️.rs:379:43
    |
379 |     fn of(child: &std::process::Child) -> ProcessProbe {
    |        --                                 ^^^^^^^^^^^^ expected `ProcessProbe`, found `()`
    |        |
    |        implicitly returns `()` as its body has no tail or `return` expression
```
