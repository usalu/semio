# 🩹 First Errors of `semio-plugin-document-media` (tests)

Workspace `Cargo.toml`, revision `tree-20261227T1200`, checked on g1-m16 at 2026-12-27T20:28:47Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-plugin-component-receipt -p semio-plugin-describe -p semio-plugin-describe-emitter -p semio-plugin-describe-stage -p semio-plugin-document-media -p semio-os-artifact-access -p semio-plugin-abi -p semio-plugin-typing-edit -p semio-plugin-tool-machine -p semio-plugin-scrub-host -p semio-plugin-interpreter-runtime -p semio-plugin-interpreter-instance -p semio-plugin-interpreter -p semio-plugin-interpreter-imports -p semio-plugin-interpreter-fixtures -p semio-plugin-interpreter-core-laws -p semio-plugin-composition-emission -p semio-plugin-composition-publication -p semio-plugin-publication-mounted -p semio-plugin-publication-mounted-tests -p semio-plugin-extension -p semio-plugin-declared-verdict -p semio-plugin-testing-caller -p semio-plugin-testing-laws`

## Landings That Probably Broke It

- agent: stage-compute-3 (`stage-compute-3-20261225T021331-97f256`, 2026-12-25T02:13:31Z)

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🗃️document/🗄️document-archive-load/🧪️tests/🪫️receiver-idle/🦀️.rs:4)

```text
error: couldn't read `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🗃️document/🗄️document-archive-load/🧪️tests/🪫️receiver-idle/../../🧫️fixtures/🪫️receiver-idle/🔣️.json`: No such file or directory (os error 2)
 --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🗃️document/🗄️document-archive-load/🧪️tests/🪫️receiver-idle/🦀️.rs:4:56
  |
4 |     let rows: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/🪫️receiver-idle/🔣️.json")).unwrap();
  |                                                        ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```
