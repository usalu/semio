# 🩹 First Errors of `semio-plugin-tests-12-2` (tests)

Workspace `Cargo.toml`, revision `tree-20261225T1200`, checked on g1-m17 at 2026-12-25T16:52:35Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-plugin-tests-12 -p semio-plugin-tests-11 -p semio-plugin-tests-08 -p semio-plugin-tests-11-2 -p semio-plugin-tests-05-2 -p semio-plugin-tests-18 -p semio-plugin-tests-16 -p semio-plugin-tests-15 -p semio-plugin-tests-05-5 -p semio-plugin-tests-05-4 -p semio-plugin-tests-13 -p semio-plugin-tests-mounted-fixtures -p semio-plugin-test-support -p semio-plugin-tests-02-2 -p semio-plugin-tests-06-2 -p semio-plugin-tests-14-2 -p semio-plugin-tests-04-2 -p semio-plugin-tests-08-2 -p semio-plugin-tests-09-2 -p semio-plugin-tests-01-2 -p semio-plugin-tests-mounted-grant -p semio-plugin-tests-12-2 -p semio-plugin-tests-07-2 -p semio-plugin-tests-03-2`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🪝️tests-12-2/../../⚛️reactor/🏃️runtime/🔄️exchange/🔀️plugin-exchange/📦️document-archive-commands/🧪️tests/🪪️documentless/🦀️.rs:420)

```text
error[E0308]: mismatched types
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🪝️tests-12-2/../../⚛️reactor/🏃️runtime/🔄️exchange/🔀️plugin-exchange/📦️document-archive-commands/🧪️tests/🪪️documentless/🦀️.rs:420:178
    |
420 | ..., payload: Vec::new(), prepared_ops: document_ops, origin: Vec::new(), prepared_child_ops: child_ops }, 602, &mut identity, &mut...
    |                                         ^^^^^^^^^^^^ expected `Vec<Vec<u8>>`, found `Vec<u8>`
    |
    = note: expected struct `Vec<Vec<u8>>`
               found struct `Vec<u8>`
```
