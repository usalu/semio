# 🩹 First Errors of `semio-framework-repo-mcp-front` (tests)

Workspace `Cargo.toml`, revision `tree-20261219T0000`, checked on g1-m10 at 2026-12-19T11:05:12Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-framework-repo-library-build-unit-planner -p semio-framework-repo-scheduler-identity -p semio-framework-repo-task-model -p semio-framework-repo-native-tools -p semio-framework-repo-tool-report -p semio-framework-repo-task-cache-status -p semio-framework-repo-cache-status -p semio-repo-cache-gc-in-use -p semio-repo-cache-gc-idle -p semio-framework-repo-doctor -p semio-framework-repo-dependency-facts -p semio-framework-repo-preflight -p semio-framework-repo-discovery -p semio-framework-repo-js-regex -p semio-framework-repo-ecma-command-routes -p semio-framework-repo-semantic-census -p semio-framework-repo-schema-catalog -p semio-framework-repo-agent-clients -p semio-framework-repo-workspace-cleanup -p semio-framework-repo-statutes -p semio-framework-repo-todos -p semio-framework-repo-events -p semio-framework-repo-mcp -p semio-framework-repo-mcp-front`

## Error 1 (🧰️framework/🛍️products/🦑️repo/🔨️modules/🔌️mcp/🛡️front/🧪️tests/🔁️session-across-restart/🦀️.rs:49)

```text
error: environment variable `CARGO_BIN_EXE_semio-mcp-front-fake-backend` not defined at compile time
  --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/🔌️mcp/🛡️front/🧪️tests/🔁️session-across-restart/🦀️.rs:49:40
   |
49 |         let mut command = Command::new(env!("CARGO_BIN_EXE_semio-mcp-front-fake-backend"));
   |                                        ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   |
   = help: `CARGO_BIN_EXE_semio-mcp-front-fake-backend` may not be available for the current Cargo target
   = help: Cargo sets build script variables at run time. Use `std::env::var("CARGO_BIN_EXE_semio-mcp-front-fake-backend")` instead
```

## Error 2 (🧰️framework/🛍️products/🦑️repo/🔨️modules/🔌️mcp/🛡️front/🧪️tests/🔁️session-across-restart/🦀️.rs:259)

```text
error: environment variable `CARGO_BIN_EXE_semio-mcp-front-fake-backend` not defined at compile time
   --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/🔌️mcp/🛡️front/🧪️tests/🔁️session-across-restart/🦀️.rs:259:40
    |
259 |         let mut command = Command::new(env!("CARGO_BIN_EXE_semio-mcp-front-fake-backend"));
    |                                        ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    |
    = help: `CARGO_BIN_EXE_semio-mcp-front-fake-backend` may not be available for the current Cargo target
    = help: Cargo sets build script variables at run time. Use `std::env::var("CARGO_BIN_EXE_semio-mcp-front-fake-backend")` instead
```
