# 🩹 First Errors of `semio-plugin-operation` (tests)

Workspace `Cargo.toml`, revision `tree-20261219T1200`, checked on g1-m07 at 2026-12-19T17:55:31Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-renderer-wgpu-icon-export -p semio-renderer-projected-linework -p semio-renderer-wgpu-dock-laws -p semio-framework-artifact-workflow-run-admission -p semio-framework-artifact-workflow-run -p semio-framework-artifact-workflow-run-tests -p semio-framework-artifact-workflow-workflow -p semio-framework-artifact-workflow-workflow-snapshot -p semio-framework-artifact-workflow-workflow-graph -p semio-framework-artifact-workflow-workflow-schema-laws -p semio-framework-artifact-workflow-workflow-schema -p semio-plugin-time-travel -p semio-plugin-time-travel-turns -p semio-plugin-time-travel-panel -p semio-plugin-tool-run-operations -p semio-plugin-tool-run -p semio-plugin-tool-run-turns -p semio-plugin-operation -p semio-plugin-store-stage-laws -p semio-plugin-store-lifecycle -p semio-plugin-reactor-tasks -p semio-plugin-reactor-context -p semio-plugin-runtime-instances -p semio-plugin-runtime-exchange`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/♻️cancellation/🎟️issuer/🧪️tests/📜️contract/🦀️.rs:72)

```text
error[E0609]: no field `pending_close_owner` on type `issuer::ToolCancellationIssuer`
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/♻️cancellation/🎟️issuer/🧪️tests/📜️contract/🦀️.rs:72:32
   |
72 |         assert!(fixture.issuer.pending_close_owner.is_some());
   |                                ^^^^^^^^^^^^^^^^^^^ unknown field
   |
   = note: available fields are: `state`, `app_scope`, `publication_scope`, `app_generation`, `active`
help: a field with a similar name exists
   |
72 -         assert!(fixture.issuer.pending_close_owner.is_some());
72 +         assert!(fixture.issuer.pending_close.is_some());
   |
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/♻️cancellation/🎟️issuer/🧪️tests/📜️contract/🦀️.rs:76)

```text
error[E0609]: no field `pending_close_owner` on type `issuer::ToolCancellationIssuer`
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/♻️cancellation/🎟️issuer/🧪️tests/📜️contract/🦀️.rs:76:32
   |
76 |         assert!(fixture.issuer.pending_close_owner.is_some());
   |                                ^^^^^^^^^^^^^^^^^^^ unknown field
   |
   = note: available fields are: `state`, `app_scope`, `publication_scope`, `app_generation`, `active`
help: a field with a similar name exists
   |
76 -         assert!(fixture.issuer.pending_close_owner.is_some());
76 +         assert!(fixture.issuer.pending_close.is_some());
   |
```
