# Daemon crate source boundary

Problem: `semio-framework-repo-dashboard-daemon` exceeded its source boundary (21 of 32 files, 307477 of 262144 bytes) before the compiler. The counted closure of a test build is the lib entry plus every `#[path]` module and `include_str!` file.

## Split

1. `semio-framework-process-machine-state` (new, `🧰️framework/🔨️modules/🏃️process/🏗️build/🏠️machine-state/📦️packages/🦀️rust`): the former `#[path]` module shared by the daemon and `repo-cli`. `normalize`, `declared`, `shared_root`, `path` are now `pub`. Dependents use it as an extern crate (`machine_state::path`); the `mod machine_state` includes and the `use ...machine_state` imports were removed (no re-export shim). Concurrent lease resolution changes (`shared_root`, `shared.json`) were preserved untouched.
2. `semio-framework-repo-dashboard-daemon-laws` (new, `🌀️daemon/🧪️tests/🏛️laws/📦️packages/🦀️rust`, same shape as `terminal-laws`): the unit and integration test trees (125 kB plus features and fixtures) moved out of the daemon lib. Files stay in place; only the including crate changed. The daemon lib keeps its inline delivery and fleet tests.

Estimated closures afterwards: daemon about 148 kB / 11 files, laws about 199 kB / 20 files.

## Wiring

Root `Cargo.toml` members, `Cargo.lock`, `📋️build-owners.json`, `project.json` of the laws crate, dashboard `task-routes` (unit crate list, `process-deadline` route now runs in the laws crate), dispatch fixture, test-file route test (now uses the `run-record` `#[path]` module, included by `semio-framework-repo-cli`).

## Verification status (blocked, not yet green)

After the 09:31 kernel panic every `repo` command, including `repo doctor`, `repo test-file` (Rust and TS files) and `repo cargo`, ends with `Unexpected error: exact managed workspace Source binding required`. Earlier in the session the same front door failed on a transient empty `owned-execution/🧬️schema/📤️stream.json` and on `SEMIO_INSTALLED_DRIFT` (typescript 5.9.3 -> 1.0.0), which cleared by itself. The current failure is independent of this change (it also hits an untouched TS test file). Nothing compiled yet, so the following remain to be run once the front door works, one at a time: `repo test-file` on the machine-state `🦀️.rs` (incl. `shared_store_root_vectors`), the daemon `🦀️.rs`, the daemon-laws `🦀️.rs`, then a repo-cli compile. `run-daemon-tests.sh` in this folder runs the first three with retries.

## Update 2026-12-08: launcher choice, cargo ingress, status

- `readyRepoBinaryV1` (`🚦️ready/🟦️.ts`) now picks the first `repo` whose `--version` passes `launcherVerdictV1` against `minimumLauncher` (`🚀️launcher/🔖️current`), so a bootstrap seed or older launcher in either directory loses whatever the directory order. New `probeLauncherBinaryV1` in the launcher module; the unused duplicate `🚦️ready/🔎️repo/🟦️.ts` was removed (no references anywhere in the tree). Test: both orders, seed in either directory, no current launcher, Windows directory; `fakeHome` derives its `--version` answer from `minimumLauncher`. `repo test-file` on the ready test: 63 pass, 0 fail. `current-launcher` test: 4 pass.
- Why the cargo ingress refuses inherited `SEMIO_SOURCE_SNAPSHOT*`: `build_request::read` (`⌨️command/🛂️admission`) admits only an ordinary external call; a call inside a Script envelope or source snapshot carries `SEMIO_SCRIPT_PROCESS_INVOCATION` / `SEMIO_SOURCE_SNAPSHOT*` and must not claim an ordinary ingress. Every other native fast path declines such a call (returns `None`) so the full front door serves it, but the cargo gate printed the refusal and exited 2. Fix: `inherited_snapshot` in the admission module (with a unit test) and the cargo gate now declines instead of refusing. The native cargo worker (`--run-owned-test-file-cargo-v1`) is the normal route of a cargo test file and never re-enters this gate; the refusal only appears when the worker answers 75 (unavailable) and the file falls back to `repo cargo`. Reproduced by hand: the same `repo cargo` call is admitted without the variable and refused with it.
- Not yet verified: the Rust unit test of `inherited_snapshot`, machine-state (`shared_store_root_vectors`), daemon, daemon-laws, plane-read and repo-cli. The native `repo` rebuild (`🔩️native/🥾️bootstrap/🐚️.sh setup`) failed in graph inference with `build.observation.field-absent /package/metadata/semio/cargo-execution` while another agent was splitting the cargo native crates (`🛤️native/ledger`, `jobserver`, `growth`, `seeded-lane`, repo-cli dependency list); the cause is outside this change. Rerun the bootstrap, then the five runs, once that split settles.
