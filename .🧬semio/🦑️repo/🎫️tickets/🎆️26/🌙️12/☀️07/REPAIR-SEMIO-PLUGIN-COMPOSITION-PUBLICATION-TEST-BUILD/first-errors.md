# 🩹 First Errors of `semio-plugin-composition-publication` (tests)

Workspace `Cargo.toml`, revision `tree-20261219T1200`, checked on g1-m03 at 2026-12-19T21:25:49Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-plugin-composition-emission -p semio-plugin-composition-publication -p semio-plugin-publication-mounted -p semio-plugin-publication-mounted-tests -p semio-plugin-extension -p semio-plugin-declared-verdict -p semio-plugin-testing-caller -p semio-plugin-testing-laws -p semio-plugin-testing-instance-laws -p semio-plugin-testing-fixtures-publication -p semio-plugin-testing-fixtures -p semio-plugin-child-group-source-retention-laws -p semio-plugin-child-group-authored-laws -p semio-plugin-child-group-wire-laws -p semio-plugin-child-group-publication-laws -p semio-plugin-testing-acceptance -p semio-plugin-surface-carrier-laws -p semio-plugin-surface-fixture -p semio-plugin-guest-contract -p semio-plugin-instance-original-typing -p semio-plugin-instance-initialization -p semio-plugin-native-identity-tests -p semio-plugin-instance-natural-publication -p semio-plugin-instance-close-maintenance`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧩️composition/📬️publication/🤝️group/🧪️tests/🦀️.rs:5)

```text
error[E0046]: not all trait items implemented, missing: `prepared_operation_envelope_actor`
 --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧩️composition/📬️publication/🤝️group/🧪️tests/🦀️.rs:5:1
  |
5 | impl ErasedMemberStoreOneItemPublication for NativeClose {
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ missing `prepared_operation_envelope_actor` in implementation
  |
  = help: implement the missing item: `fn prepared_operation_envelope_actor(&self, _: usize) -> std::option::Option<&str> { todo!() }`
```
