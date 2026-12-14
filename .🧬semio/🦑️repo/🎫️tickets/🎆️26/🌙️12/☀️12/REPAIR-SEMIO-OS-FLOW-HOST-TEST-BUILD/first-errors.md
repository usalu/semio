# 🩹 First Errors of `semio-os-flow-host` (tests)

Workspace `Cargo.toml`, revision `tree-20261212T1200`, checked on g1-server at 2026-12-12T19:33:00Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-os-flow-host-read -p semio-os-flow-host -p semio-os-flow-host-core -p semio-os-flow-operators -p semio-framework-artifact-flow-flow-mutation-laws -p semio-framework-artifact-flow-flow -p semio-framework-artifact-flow-flow-snapshot-laws -p semio-framework-artifact-flow-flow-model -p semio-framework-artifact-flow-flow-copy -p semio-framework-artifact-flow-flow-document -p semio-os-flow-component -p semio-os-flow-extensions-laws -p semio-os-flow-extensions -p semio-os-vcs-history-page-stack -p semio-os-vcs -p semio-os-vcs-owned-apply -p semio-os-vcs-entity-identity -p semio-os-vcs-tests -p semio-os-pack-tools -p semio-os-pack -p semio-os-run -p semio-os-run-base -p semio-os-store-retirement -p semio-os-store-engine-checkpoint-graph`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🕸️node-graph-surface-and-dag-edges/🦀️.rs:66)

```text
error: couldn't read `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🕸️node-graph-surface-and-dag-edges/../../../../📚️examples/🗣️.dsl.semio`: No such file or directory (os error 2)
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🕸️node-graph-surface-and-dag-edges/🦀️.rs:66:93
   |
66 | ...ack::snapshot::ArtifactDsl>::parse_dsl(include_str!("../../../../📚️examples/🗣️.dsl.semio")).expect("fixture"));
   |                                           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🕸️node-graph-surface-and-dag-edges/🦀️.rs:225)

```text
error: couldn't read `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🕸️node-graph-surface-and-dag-edges/../../../../📚️examples/🗣️.dsl.semio`: No such file or directory (os error 2)
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/📦️packages/🦀️rust/../../🧪️tests/🔬️unit/🕸️node-graph-surface-and-dag-edges/🦀️.rs:225:90
    |
225 | ...ack::snapshot::ArtifactDsl>::parse_dsl(include_str!("../../../../📚️examples/🗣️.dsl.semio")).unwrap());
    |                                           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```
