# 🩹 First Errors of `semio-plugin-decl-surface` (tests)

Workspace `Cargo.toml`, revision `rollback-CM4b-20261206T173852-1a1b8a-20261206T173852-d0c66e`, checked on g1-m06 at 2026-12-07T18:27:46Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-plugin-job-child-vcs -p semio-plugin-job -p semio-plugin-host-configuration -p semio-plugin-job-receiving -p semio-os-plugin-registry-schema -p semio-plugin-decl-media -p semio-plugin-decl-staged-form -p semio-plugin-decl-views -p semio-plugin-decl-tool-contract -p semio-plugin-original-job-ownership -p semio-plugin-decl-clipboard-staging -p semio-plugin-decl-registry -p semio-plugin-decl-emission -p semio-plugin-decl-app -p semio-plugin-decl-natural-file-media -p semio-plugin-decl-app-tests -p semio-plugin-decl-views-child-tests -p semio-plugin-decl-surface -p semio-plugin-decl-child-row -p semio-plugin -p semio-plugin-interaction -p semio-plugin-host-effects -p semio-plugin-host-guest-runtime -p semio-plugin-host-imports`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🪟️surface/🧬️artifact-codec-table-and-replay/🦀️.rs:247)

```text
error[E0432]: unresolved import `store::os_store::snapshot_read::SnapshotReadRegistryHandle`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🪟️surface/🧬️artifact-codec-table-and-replay/🦀️.rs:247:56
    |
247 |     use store::os_store::snapshot_read::{SnapshotRead, SnapshotReadRegistryHandle};
    |                                                        ^^^^^^^^^^^^^^^^^^^^^^^^^^ no `SnapshotReadRegistryHandle` in `os_store::component::snapshot_read`
    |
    = help: consider importing one of these structs instead:
            crate::protocol::SnapshotReadRegistryHandle
            semio_os_kernel::SnapshotReadRegistryHandle
help: a similar name exists in the module
    |
247 -     use store::os_store::snapshot_read::{SnapshotRead, SnapshotReadRegistryHandle};
247 +     use store::os_store::snapshot_read::{SnapshotRead, snapshot_read_registry_handle};
    |
```
