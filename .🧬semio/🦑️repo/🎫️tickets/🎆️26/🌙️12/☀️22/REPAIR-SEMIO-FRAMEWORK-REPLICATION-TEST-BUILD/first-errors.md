# 🩹 First Errors of `semio-framework-replication` (tests)

Workspace `🧰️framework/Cargo.toml`, revision `tree-20261222T0000`, checked on g1-m02 at 2026-12-22T06:04:50Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path 🧰️framework/Cargo.toml --jobs 4 -p semio-framework-replication-retained -p semio-framework-replication-retained-key -p semio-framework-replication-retained-selection-index -p semio-framework-replication-retained-diff -p semio-framework-replication-retained-field -p semio-framework-replication-retained-field-prep -p semio-framework-replication-format -p semio-framework-replication-command-ingress -p semio-framework-replication-local-interaction -p semio-framework-replication-presence -p semio-framework-replication-frames -p semio-framework-replication-interaction -p semio-framework-replication -p semio-framework-replication-crypto -p semio-framework-replication-causal -p semio-framework-replication-history -p semio-framework-replication-history-index -p semio-framework-replication-history-tests -p semio-framework-replication-wire-core -p semio-framework-dispatch-macros -p semio-framework-machine-derive -p semio-framework-machine -p semio-framework-hash -p semio-framework-number`

## Error 1 (🔨️modules/📡️replication/📦️packages/🦀️rust/../../🎮️mutation/🧳️retained/🔺️diff/🪢️sequence/🧪️tests/🦀️.rs:8)

```text
error[E0252]: the name `Severity` is defined multiple times
 --> 🔨️modules/📡️replication/📦️packages/🦀️rust/../../🎮️mutation/🧳️retained/🔺️diff/🪢️sequence/🧪️tests/🦀️.rs:8:5
  |
2 | use semio_framework_replication_mutation::Severity;
  |     ---------------------------------------------- previous import of the type `Severity` here
...
8 | use semio_framework_replication_mutation::Severity;
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ `Severity` reimported here
  |
  = note: `Severity` must be defined only once in the type namespace of this module
```
