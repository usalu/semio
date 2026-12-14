# 🩹 First Errors of `semio-plugin-tests-16` (tests)

Workspace `Cargo.toml`, revision `tree-20261213T0000`, checked on g1-server at 2026-12-13T06:02:00Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-plugin-tests-04 -p semio-plugin-tests-05 -p semio-plugin-tests-14 -p semio-plugin-tests-01 -p semio-plugin-tests-02 -p semio-plugin-tests-12 -p semio-plugin-tests-11 -p semio-plugin-tests-08 -p semio-plugin-tests-11-2 -p semio-plugin-tests-05-2 -p semio-plugin-tests-18 -p semio-plugin-tests-16 -p semio-plugin-tests-15 -p semio-plugin-tests-05-5 -p semio-plugin-tests-05-4 -p semio-plugin-tests-13 -p semio-plugin-test-support -p semio-plugin-tests-02-2 -p semio-plugin-tests-06-2 -p semio-plugin-tests-14-2 -p semio-plugin-tests-04-2 -p semio-plugin-tests-08-2 -p semio-plugin-tests-09-2 -p semio-plugin-tests-01-2`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🥝️tests-16/📦️packages/🦀️rust/../../🦀️.rs:1)

```text
error: queries overflow the depth limit!
  |
  = help: consider increasing the recursion limit by adding a `#![recursion_limit = "256"]` attribute to your crate (`semio_plugin_tests_16`)
  = note: query depth increased by 130 when computing layout of `{async block@🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🥝️tests-16/📦️packages/🦀️rust/../../../../🧪️tests/🔬️plugin-runtime-plugin-builder-contract-part-3/🪦️snapshot-retirement-gesture-and-agent-transaction/🦀️.rs:140:5: 140:48}`
```
