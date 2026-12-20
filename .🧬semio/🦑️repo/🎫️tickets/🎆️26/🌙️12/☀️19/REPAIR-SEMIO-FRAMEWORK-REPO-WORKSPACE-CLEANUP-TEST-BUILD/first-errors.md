# 🩹 First Errors of `semio-framework-repo-workspace-cleanup` (tests)

Workspace `Cargo.toml`, revision `tree-20261219T1200`, checked on g1-m11 at 2026-12-19T14:47:48Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-framework-repo-library-build-unit-planner -p semio-framework-repo-scheduler-identity -p semio-framework-repo-task-model -p semio-framework-repo-native-tools -p semio-framework-repo-tool-report -p semio-framework-repo-task-cache-status -p semio-framework-repo-cache-status -p semio-repo-cache-gc-in-use -p semio-repo-cache-gc-idle -p semio-framework-repo-doctor -p semio-framework-repo-dependency-facts -p semio-framework-repo-preflight -p semio-framework-repo-discovery -p semio-framework-repo-js-regex -p semio-framework-repo-ecma-command-routes -p semio-framework-repo-semantic-census -p semio-framework-repo-schema-catalog -p semio-framework-repo-agent-clients -p semio-framework-repo-workspace-cleanup -p semio-framework-repo-statutes -p semio-framework-repo-todos -p semio-framework-repo-events -p semio-framework-repo-mcp -p semio-framework-repo-mcp-front`

## Error 1 (🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧼️workspace-cleanup/🧪️tests/🦀️.rs:21)

```text
error: couldn't read `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧼️workspace-cleanup/🧪️tests/../🛡️protection/🧪️tests/native-backends.json`: No such file or directory (os error 2)
  --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧼️workspace-cleanup/🧪️tests/🦀️.rs:21:47
   |
21 |     let fixture: Value = serde_json::from_str(include_str!("../🛡️protection/🧪️tests/native-backends.json")).unwrap();
   |                                               ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```
