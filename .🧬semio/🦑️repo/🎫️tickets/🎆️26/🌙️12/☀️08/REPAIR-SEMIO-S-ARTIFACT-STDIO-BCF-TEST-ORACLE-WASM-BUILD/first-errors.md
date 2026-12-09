# 🩹 First Errors of `semio-s-artifact-stdio-bcf-test-oracle` (wasm)

Workspace `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/💬️bcf/🔮️oracles/📦️packages/🦀️rust/Cargo.toml`, revision `OPS1c-20261208T120747-79edd9`, checked on g1-m01 at 2026-12-08T13:42:04Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --lib --target wasm32-wasip2 --message-format=json --manifest-path ✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/💬️bcf/🔮️oracles/📦️packages/🦀️rust/Cargo.toml --jobs 1 -p semio-s-artifact-stdio-bcf-test-oracle`

## Error 1 (../../././././../🏅️standards/🔖️2.1/🪆️subsets/🖊️markup/🔮️oracles/🧰️engine/🧬️document-codec-and-json/🦀️.rs:32)

```text
error: type `ViewpointRefRaw` is private
  --> ../../././././../🏅️standards/🔖️2.1/🪆️subsets/🖊️markup/🔮️oracles/🧰️engine/🧬️document-codec-and-json/🦀️.rs:32:43
   |
32 |         let (mut topic, viewpoint_refs) = parse_markup(markup_data)?;
   |                                           ^^^^^^^^^^^^^^^^^^^^^^^^^^ private type
```

## Error 2 (../../././././../🏅️standards/🔖️2.1/🪆️subsets/🖊️markup/🔮️oracles/🧰️engine/🧬️document-codec-and-json/🦀️.rs:36)

```text
error: type `ViewpointRefRaw` is private
  --> ../../././././../🏅️standards/🔖️2.1/🪆️subsets/🖊️markup/🔮️oracles/🧰️engine/🧬️document-codec-and-json/🦀️.rs:36:26
   |
36 |         for reference in &viewpoint_refs {
   |                          ^^^^^^^^^^^^^^^ private type
```
