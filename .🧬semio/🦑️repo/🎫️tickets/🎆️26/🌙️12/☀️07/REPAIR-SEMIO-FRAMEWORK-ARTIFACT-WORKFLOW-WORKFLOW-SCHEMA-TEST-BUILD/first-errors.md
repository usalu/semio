# 🩹 First Errors of `semio-framework-artifact-workflow-workflow-schema` (tests)

Workspace `Cargo.toml`, revision `rollback-CM4b-20261206T173852-1a1b8a-20261206T173852-d0c66e`, checked on g1-m06 at 2026-12-07T18:17:01Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-framework-artifact-workflow-run-admission -p semio-framework-artifact-workflow-run -p semio-framework-artifact-workflow-run-tests -p semio-framework-artifact-workflow-workflow -p semio-framework-artifact-workflow-workflow-snapshot -p semio-framework-artifact-workflow-workflow-graph -p semio-framework-artifact-workflow-workflow-schema-laws -p semio-framework-artifact-workflow-workflow-schema -p semio-plugin-time-travel -p semio-plugin-time-travel-turns -p semio-plugin-time-travel-panel -p semio-plugin-tool-run-operations -p semio-plugin-tool-run -p semio-plugin-tool-run-turns -p semio-plugin-operation -p semio-plugin-store-stage-laws -p semio-plugin-store-lifecycle -p semio-plugin-reactor-tasks -p semio-plugin-reactor-context -p semio-plugin-runtime-instances -p semio-plugin-runtime-exchange -p semio-plugin-runtime-ops-raw-media -p semio-plugin-runtime-ops-document -p semio-plugin-runtime-ops`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🔁️workflow/🗿️artifacts/🔁️workflow/🧬️schema/🧬️mutations/🧪️tests/🔬️unit/🦀️.rs:44)

```text
error[E0432]: unresolved imports `crate::workflow_mutations::tests::sample_workflow_snapshot`, `crate::workflow_mutations::tests::stale_ports_snapshot`, `crate::workflow_mutations::tests::workflow_edge`, `crate::workflow_mutations::tests::workflow_node`
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔁️workflow/🗿️artifacts/🔁️workflow/🧬️schema/🧬️mutations/🧪️tests/🔬️unit/🦀️.rs:44:44
   |
44 |     use crate::workflow_mutations::tests::{sample_workflow_snapshot, stale_ports_snapshot, workflow_edge, workflow_node};
   |                                            ^^^^^^^^^^^^^^^^^^^^^^^^  ^^^^^^^^^^^^^^^^^^^^  ^^^^^^^^^^^^^  ^^^^^^^^^^^^^ no `workflow_node` in `workflow_mutations::tests`
   |                                            |                         |                     |
   |                                            |                         |                     no `workflow_edge` in `workflow_mutations::tests`
   |                                            |                         no `stale_ports_snapshot` in `workflow_mutations::tests`
   |                                            no `sample_workflow_snapshot` in `workflow_mutations::tests`
```
