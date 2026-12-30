# 🩹 First Errors of `semio-build-scheduler` (tests)

Workspace `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/📦️packages/🦀️rust/Cargo.toml`, revision `tree-20261222T0000`, checked on g1-m02 at 2026-12-22T06:07:58Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path 🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/📦️packages/🦀️rust/Cargo.toml --jobs 4 -p semio-build-scheduler`

## Error 1 (../../../../../🪓️termination/🎟️admitted/🧪️tests/🦀️.rs:63)

```text
error[E0433]: cannot find `capture_text` in `crate`
  --> ../../../../../🪓️termination/🎟️admitted/🧪️tests/🦀️.rs:63:45
   |
63 |             let (observed, output) = crate::capture_text::tail(command, 64, &cancelled).unwrap();
   |                                             ^^^^^^^^^^^^ could not find `capture_text` in the crate root
```
