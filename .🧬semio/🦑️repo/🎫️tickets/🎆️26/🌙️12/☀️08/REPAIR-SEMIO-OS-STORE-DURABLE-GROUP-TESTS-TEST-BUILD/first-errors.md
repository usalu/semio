# 🩹 First Errors of `semio-os-store-durable-group-tests` (tests)

Workspace `Cargo.toml`, revision `tree-20261223T0000`, checked on g1-server at 2026-12-23T06:51:05Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-os-store-sync-native -p semio-os-store-sync-tests-1 -p semio-os-store-sync-tests-2 -p semio-os-store-backbone -p semio-os-store-read -p semio-os-store-engine-command -p semio-os-store-engine-replay -p semio-os-store-schema-exports -p semio-os-store-text-io -p semio-os-store-space-member -p semio-os-store-composition -p semio-os-store-engine-member-group -p semio-os-store-durable-group-wire -p semio-os-store-durable-group -p semio-os-store-durable-group-commit -p semio-os-store-durable-group-testing -p semio-os-store-durable-group-tests -p semio-os-store-member-open-store -p semio-os-store-member-open -p semio-os-store-member-open-tests -p semio-os-store-testing-doubles -p semio-os-store-testing-fixtures -p semio-os-store-testing-prelude -p semio-os-store-tests-05`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧩️composition/🗄️durable-group/🧪️tests/🥧️companion/../🔬️unit/🦀️.rs:39)

```text
error: couldn't find file `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧩️composition/🗄️durable-group/🧪️tests/🥧️companion/../🔬️unit/🔁️recovery-over-history-laws/🦀️.rs`
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧩️composition/🗄️durable-group/🧪️tests/🥧️companion/../🔬️unit/🦀️.rs:39:1
   |
39 | include!("🔁️recovery-over-history-laws/🦀️.rs");
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```
