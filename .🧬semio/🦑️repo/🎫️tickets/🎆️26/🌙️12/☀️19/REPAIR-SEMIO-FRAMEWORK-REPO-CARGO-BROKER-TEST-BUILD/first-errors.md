# 🩹 First Errors of `semio-framework-repo-cargo-broker` (tests)

Workspace `Cargo.toml`, revision `tree-20261221T1200`, checked on g1-m13 at 2026-12-21T14:19:37Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-framework-repo-cargo-generated-sources -p semio-framework-repo-cargo-base -p semio-framework-repo-cargo-capture -p semio-framework-repo-cargo-lock -p semio-framework-repo-cargo-image-shards -p semio-framework-repo-cargo-unit-hashes-headroom -p semio-framework-repo-cargo-unit-hashes-kick -p semio-framework-repo-cargo-unit-hashes -p semio-framework-repo-cargo-unit-hashes-policy -p semio-framework-repo-cargo-unit-hashes-relief -p semio-framework-repo-cargo-gc-once -p semio-framework-repo-cargo-lanes -p semio-framework-repo-cargo-broker -p semio-framework-repo-cargo-spill -p semio-framework-repo-cargo-receipts -p semio-framework-repo-command-new -p semio-framework-repo-cli-build-request -p semio-framework-repo-cargo-request -p semio-framework-repo-profile -p semio-framework-repo-build-catalogue -p semio-framework-repo-remote-cache-staleness -p semio-framework-repo-remote-cache-status -p semio-framework-repo-fleet-sealed -p semio-framework-repo-fleet-http`

## Error 1 (🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🛰️broker/🔖️attempt/🧪️tests/🔌️growth.rs:53)

```text
error: couldn't read `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🛰️broker/🔖️attempt/🧪️tests/compiler-birth.tsv`: No such file or directory (os error 2)
  --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🛰️broker/🔖️attempt/🧪️tests/🔌️growth.rs:53:16
   |
53 |     for row in include_str!("compiler-birth.tsv").lines().skip(1) {
   |                ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

## Error 2 (🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🛰️broker/🔖️attempt/🧪️tests/🔌️growth.rs:21)

```text
error[E0053]: method `acquire` has an incompatible type for trait
  --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🛰️broker/🔖️attempt/🧪️tests/🔌️growth.rs:21:92
   |
21 | ...ed: &(dyn Fn() -> bool + Send + Sync)) -> Option<Funding> {
   |        ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ expected `Arc<dyn Fn() -> bool + Send + Sync>`, found `&dyn Fn() -> bool + Send + Sync`
   |
note: type in trait
  --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🛰️broker/🔖️attempt/🔌️growth.rs:47:105
   |
47 |     fn acquire(&self, parent: &ParentBook, unit: &str, extra_megabytes: u64, wait: Duration, cancelled: Cancelled) -> Option<Funding>;
   |                                                                                                         ^^^^^^^^^
   = note: expected signature `fn(&Port, &ParentBook, &_, _, Duration, std::sync::Arc<(dyn Fn() -> bool + Send + Sync + 'static)>) -> Option<_>`
              found signature `fn(&Port, &ParentBook, &_, _, Duration, &dyn Fn() -> bool + Send + Sync) -> Option<_>`
help: change the parameter type to match the trait
   |
21 -     fn acquire(&self, parent: &ParentBook, unit: &str, extra: u64, _: Duration, cancelled: &(dyn Fn() -> bool + Send + Sync)) -> Option<Funding> {
21 +     fn acquire(&self, parent: &ParentBook, unit: &str, extra: u64, _: Duration, cancelled: std::sync::Arc<(dyn Fn() -> bool + Send + Sync + 'static)>) -> Option<Funding> {
   |
```
