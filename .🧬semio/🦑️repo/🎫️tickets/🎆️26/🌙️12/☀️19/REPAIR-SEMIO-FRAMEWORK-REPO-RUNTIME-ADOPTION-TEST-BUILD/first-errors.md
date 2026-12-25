# 🩹 First Errors of `semio-framework-repo-runtime-adoption` (tests)

Workspace `Cargo.toml`, revision `stage-agent-mesh-20261224T044746-973aaa`, checked on g1-m17 at 2026-12-24T09:16:44Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 3 -p semio-framework-repo-runtime-adoption -p semio-framework-repo-cli-help-catalogue -p semio-framework-repo-cli-help-data -p semio-framework-repo-cli-launcher-context -p semio-framework-repo-cli-tree-source-and-search -p semio-framework-replica-join-verbs -p semio-framework-replica-conflict-verbs -p semio-framework-repo-cli-verbs -p semio-framework-repo-cli-replica-verbs -p semio-framework-replica-verify-verbs -p semio-framework-replica-store-verbs -p semio-framework-repo-cli-replica-verbs-conformance -p semio-framework-repo-tool-process -p semio-framework-repo-cli-session-command -p semio-framework-repo-tree -p semio-framework-repo-dashboard-preferences -p semio-framework-repo-dashboard-daemon -p semio-framework-repo-dashboard-daemon-laws -p semio-framework-repo-dashboard-wire -p semio-framework-repo-dashboard-registry -p semio-framework-repo-dashboard-repo-domain -p semio-framework-repo-dashboard-source-view -p semio-framework-repo-dashboard-fleet -p semio-framework-repo-dashboard-inventory`

## Error 1 (🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🧭️repo-cli/🏃️script-runtime/📥️adoption/📦️packages/🦀️rust/../../🎒️fleet-archive/🧪️tests/🦀️.rs:55)

```text
error[E0422]: cannot find struct, variant or union type `Installation` in this scope
  --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🧭️repo-cli/🏃️script-runtime/📥️adoption/📦️packages/🦀️rust/../../🎒️fleet-archive/🧪️tests/🦀️.rs:55:22
   |
55 |         let stores = Installation { directory: &user, executable: "bun", digest: hash };
   |                      ^^^^^^^^^^^^ not found in this scope
   |
help: consider importing this struct
   |
 2 + use crate::Installation;
   |
```

## Error 2 (🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🧭️repo-cli/🏃️script-runtime/📥️adoption/📦️packages/🦀️rust/../../🎒️fleet-archive/🧪️tests/🦀️.rs:80)

```text
error[E0422]: cannot find struct, variant or union type `Installation` in this scope
  --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🧭️repo-cli/🏃️script-runtime/📥️adoption/📦️packages/🦀️rust/../../🎒️fleet-archive/🧪️tests/🦀️.rs:80:15
   |
80 |     let pin = Installation { directory: &stores.user, executable: stores.executable, digest: stores.archive };
   |               ^^^^^^^^^^^^ not found in this scope
   |
help: consider importing this struct
   |
 2 + use crate::Installation;
   |
```
