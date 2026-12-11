# 🩹 First Errors of `semio-s-artifact-stdio-csv-mutations` (tests)

Workspace `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📊️csv/Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m06 at 2026-12-09T02:47:03Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path ✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📊️csv/Cargo.toml --jobs 1 -p semio-s-artifact-stdio-csv-editor -p semio-s-artifact-stdio-csv-io-registry -p semio-s-artifact-stdio-csv-schema -p semio-s-artifact-stdio-csv-snapshot -p semio-s-artifact-stdio-csv-mutations -p semio-s-artifact-stdio-csv`

## Error 1 (🏅️standards/🔖️rfc4180/🪆️subsets/✳️any/🧬️schema/🧬️mutations/📦️packages/🦀️rust/🪞️mirror/././././././../../../../../📚️examples/🎬️demo/🧪️tests/🔬️unit/🦀️.rs:68)

```text
error[E0433]: cannot find module or crate `test_support` in this scope
  --> 🏅️standards/🔖️rfc4180/🪆️subsets/✳️any/🧬️schema/🧬️mutations/📦️packages/🦀️rust/🪞️mirror/././././././../../../../../📚️examples/🎬️demo/🧪️tests/🔬️unit/🦀️.rs:68:5
   |
68 |     test_support::assert_subset_roundtrip::<CsvAnyRoundtrip>(&asset, None).await;
   |     ^^^^^^^^^^^^ use of unresolved module or unlinked crate `test_support`
   |
   = help: if you wanted to use a crate named `test_support`, use `cargo add test_support` to add it to your `Cargo.toml`
```
