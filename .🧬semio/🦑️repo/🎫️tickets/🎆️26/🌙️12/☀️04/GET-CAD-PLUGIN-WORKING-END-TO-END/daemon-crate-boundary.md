# Daemon crate source boundary

Problem: `semio-framework-repo-dashboard-daemon` exceeded its source boundary (21 of 32 files, 307477 of 262144 bytes) before the compiler. The counted closure of a test build is the lib entry plus every `#[path]` module and `include_str!` file.

## Split

1. `semio-framework-process-machine-state` (new, `🧰️framework/🔨️modules/🏃️process/🏗️build/🏠️machine-state/📦️packages/🦀️rust`): the former `#[path]` module shared by the daemon and `repo-cli`. `normalize`, `declared`, `shared_root`, `path` are now `pub`. Dependents use it as an extern crate (`machine_state::path`); the `mod machine_state` includes and the `use ...machine_state` imports were removed (no re-export shim). Concurrent lease resolution changes (`shared_root`, `shared.json`) were preserved untouched.
2. `semio-framework-repo-dashboard-daemon-laws` (new, `🌀️daemon/🧪️tests/🏛️laws/📦️packages/🦀️rust`, same shape as `terminal-laws`): the unit and integration test trees (125 kB plus features and fixtures) moved out of the daemon lib. Files stay in place; only the including crate changed. The daemon lib keeps its inline delivery and fleet tests.

Estimated closures afterwards: daemon about 148 kB / 11 files, laws about 199 kB / 20 files.

## Wiring

Root `Cargo.toml` members, `Cargo.lock`, `📋️build-owners.json`, `project.json` of the laws crate, dashboard `task-routes` (unit crate list, `process-deadline` route now runs in the laws crate), dispatch fixture, test-file route test (now uses the `run-record` `#[path]` module, included by `semio-framework-repo-cli`).
