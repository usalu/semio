# 🩹 First Errors of `semio-plugin-testing-caller` (tests)

Workspace `Cargo.toml`, revision `tree-20261214T1200`, checked on g1-server at 2026-12-14T18:40:09Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-plugin-interpreter-fixtures -p semio-plugin-interpreter-core-laws -p semio-plugin-composition-emission -p semio-plugin-composition-publication -p semio-plugin-publication-mounted -p semio-plugin-publication-mounted-tests -p semio-plugin-extension -p semio-plugin-declared-verdict -p semio-plugin-testing-caller -p semio-plugin-testing-laws -p semio-plugin-testing-instance-laws -p semio-plugin-testing-fixtures-publication -p semio-plugin-testing-fixtures -p semio-plugin-child-group-source-retention-laws -p semio-plugin-child-group-authored-laws -p semio-plugin-child-group-wire-laws -p semio-plugin-child-group-publication-laws -p semio-plugin-testing-acceptance -p semio-plugin-surface-carrier-laws -p semio-plugin-surface-fixture -p semio-plugin-guest-contract -p semio-plugin-instance-original-typing -p semio-plugin-instance-initialization -p semio-plugin-native-identity-tests`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️testing/🎟️caller/📦️packages/🦀️rust/../../🦀️.rs:17)

```text
error[E0433]: cannot find `LawHygiene` in `semio_framework_job`
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️testing/🎟️caller/📦️packages/🦀️rust/../../🦀️.rs:17:36
   |
17 |   let hygiene=semio_framework_job::LawHygiene::admit();semio_framework_job::register_law_reset("fixture-deadline-after-reads",||{FIX...
   |                                    ^^^^^^^^^^ could not find `LawHygiene` in `semio_framework_job`
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️testing/🎟️caller/📦️packages/🦀️rust/../../🦀️.rs:13)

```text
error[E0425]: cannot find type `LawHygiene` in crate `semio_framework_job`
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️testing/🎟️caller/📦️packages/🦀️rust/../../🦀️.rs:13:190
   |
13 | ...hosted:bool,_hygiene:semio_framework_job::LawHygiene}
   |                                              ^^^^^^^^^^ not found in `semio_framework_job`
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️testing/🎟️caller/📦️packages/🦀️rust/../../🦀️.rs:17)

```text
error[E0425]: cannot find function `register_law_reset` in crate `semio_framework_job`
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️testing/🎟️caller/📦️packages/🦀️rust/../../🦀️.rs:17:77
   |
17 |   let hygiene=semio_framework_job::LawHygiene::admit();semio_framework_job::register_law_reset("fixture-deadline-after-reads",||{FIX...
   |                                                                             ^^^^^^^^^^^^^^^^^^ not found in `semio_framework_job`
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️testing/🎟️caller/📦️packages/🦀️rust/../../🦀️.rs:17)

```text
error[E0433]: cannot find `LawHygiene` in `semio_framework_job`
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️testing/🎟️caller/📦️packages/🦀️rust/../../🦀️.rs:17:36
   |
17 |   let hygiene=semio_framework_job::LawHygiene::admit();semio_framework_job::register_law_reset("fixture-deadline-after-reads",||{FIX...
   |                                    ^^^^^^^^^^ could not find `LawHygiene` in `semio_framework_job`
```

## Error 5 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️testing/🎟️caller/📦️packages/🦀️rust/../../🦀️.rs:13)

```text
error[E0425]: cannot find type `LawHygiene` in crate `semio_framework_job`
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️testing/🎟️caller/📦️packages/🦀️rust/../../🦀️.rs:13:190
   |
13 | ...hosted:bool,_hygiene:semio_framework_job::LawHygiene}
   |                                              ^^^^^^^^^^ not found in `semio_framework_job`
```

## Error 6 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️testing/🎟️caller/📦️packages/🦀️rust/../../🦀️.rs:17)

```text
error[E0425]: cannot find function `register_law_reset` in crate `semio_framework_job`
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️testing/🎟️caller/📦️packages/🦀️rust/../../🦀️.rs:17:77
   |
17 |   let hygiene=semio_framework_job::LawHygiene::admit();semio_framework_job::register_law_reset("fixture-deadline-after-reads",||{FIX...
   |                                                                             ^^^^^^^^^^^^^^^^^^ not found in `semio_framework_job`
```
