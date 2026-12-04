# Cargo Lock Export Bootstrap Investigation

The live Process tool runner imports `cargoFrozenLockCommandV1` from cargo-grant and uses it to bypass admission. The cargo-grant module exports neither that function nor `cargoLockCommandV1`, which the live repo host-capacity module also imports. `repo tools list --json` reproduced the missing frozen export on 2026-12-04.

The repo light-cargo tests define the generic lock-only predicate as `update` or `generate-lockfile`, excluding compiling, fetching, and metadata commands. The frozen predicate has a separate role in Process admission; replacing it with the generic predicate without its contract risks changing concurrency behavior. The owner and callers were being refactored concurrently, so no source edit was made.

A subsequent live edit retained admission and classified frozen lock commands as `tool-query` / `script`. The Process tool-run test now contains an independent SQLite oracle defining the frozen predicate: Cargo subcommand `update` or `generate-lockfile`, and before the `--` boundary either `--frozen` or both `--locked` and `--offline`. Its capacity fixtures exercise both positive and negative cases. The owner still lacked both exports when checked after this edit.

## Repair and Verification

Added schema-owned `lockCommands` and the generic and frozen predicates in `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🦀️cargo-grant/🧬️schema/🔣️.json` and `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🦀️cargo-grant/🟦️.ts`. Live `repo tools list --json` exited zero. The Process tool-run suite passed 18 tests including the SQLite oracle; the repo light-cargo suite passed 2 tests including the Python oracle with the managed Python binding. The canonical `repo test-file` remained at an unrelated edit-health gate and was cancelled after verifying it had no child processes.
