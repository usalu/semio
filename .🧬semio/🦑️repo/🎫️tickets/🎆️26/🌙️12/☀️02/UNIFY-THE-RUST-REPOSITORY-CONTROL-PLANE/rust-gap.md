# Rust command coverage audit

The shared build operation catalogue `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⚙️operations/🔣️catalog.json` declares no `nativeHandlers` for `run`, `run-many`, or `affected`. The generated dispatcher (`…/📚️library/🏗️build/🗂️queries/🏭️catalogues/🦀️.rs`, `write_native_dispatch`) only registers declared handlers; `…/⌨️cli/🧭️repo-cli/🚪️entrypoint/🦀️.rs`, `run_native_build`, returns `None` when none exists. The unified process (`…/⌨️cli/🚪️entrypoint/🦀️.rs`, main) then follows the build runtime/handoff path. This establishes missing Rust ownership, not that every machine fails: a backend may still serve it.

The human dashboard group action calls `repo run-many -t <targets> -p <projects>` (`…/🎛️dashboard/🎮️registry/🚀️resolve-and-launch/🦀️.rs:161`). The public MCP policy (`…/🔌️mcp/🖼️assets/🏗️build-surface.json`) advertises `run`, `test_target`, `run_many`, and `affected`; `BuildTool::plan` (`…/🔌️mcp/🧷️invocation/🦀️.rs:74`) produces their repo operation argv. The absence therefore affects both public surfaces; the catalogue coverage check verifies exposure or exclusion, not execution ownership.

## Recommended bounded repair

Implement native `run-many` dispatch as a catalogue-registered handler and give it the same neutral task planning/execution path as `run`, rather than treating exposure as evidence of native execution. Preserve both dashboard short flags `-t`/`-p` and MCP generated `--targets=…`/`--projects=…`, output, cancellation, progress, backend policy and error semantics. `run-many` is the dashboard group action and the MCP batch task, so it is a useful first vertical slice; `run` and `affected` remain separate documented gaps.

## Independent parity test

Add language-neutral fixture cases for a tiny isolated project graph with two projects and multiple targets, one filtered group and one invalid target. Invoke the public dashboard-equivalent short argv and MCP-derived long argv in separate native processes, assert equivalent task selection, exit status, cancellation, and observable results; compare planned tasks and successful output with a separately invoked existing third-party Nx implementation on the same fixture, including the failing case. Ensure the native handler is proven by native dispatch instrumentation or a test-only handler hook, since equality while falling back does not prove Rust coverage. Existing unit vectors in `…/🎛️dashboard/🎮️registry/🧪️tests/🔬️unit/🦀️.rs` assert construction only and do not establish native execution.

This audit is based on source inspection; no public command was executed and no execution parity is claimed.
