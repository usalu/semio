# Settle helper users (2026-11-30)

Status: PARTIAL. Runner paused by the coordinator at 04:10 (killed shells and the running `repo cargo` for `semio-hub-space-laws`). Do not restart until the coordinator says so. Only 1 of 117 packages has a result.

## 1. Call sites
- `settle_registered_typed_operation_within`: 6 direct call sites, plus its definition in `artifact-app-laws/registered-app-construction-and-typed-operation-settlement/🦀️.rs`.
- `settle_registered_typed_operation` (wrapper that calls `_within`): about 396 call sites in 199 files, plus the 6 direct files.
- Total: 211 Rust files that name either helper. Ticket-folder copies (`.🧬semio/.../tickets/...`) are excluded because they are not compiled.
- File list: `$T/🗑️generated/settle-users-files.txt`.

## 2. Mapping to targets
- Cargo metadata was exported per owning manifest (81 manifests, plus their `📦️packages/🦀️rust` siblings: 290 total). Mapping followed `mod`, `#[path]` and `include!` chains from each target root.
- 195 of 211 files map to 138 targets. Eight generation3d standards files in `semio-s-composition-laws` were mapped by hand, because the resolver does not follow inline `#[path=".."]` bases. The remaining files are ticket-folder copies.
- Transitive helpers that call the wrapper without naming it were NOT followed (for example `settle_extension_invocations`). The enclosing-fn list is in `$T/🗑️generated/settle-enclosing-fns.txt`.
- Excluded: `semio-s-artifact-sourcing-curation-editor-tests` (run by another agent).
- Grouped run list: 144 targets become 117 packages in `$T/🗑️generated/settle-packages.tsv`.

## 3. Results

Fleet offload: confirmed real for package 1. The log has `[compile-units] cargo test: fleet-sized 23 jobs = 5 local + 18 remote (22 idle on the fleet ...)`, at line 3249 of `$T/🗑️generated/settle-fleet-1.log`.

| crate | target(s) | result | failure class |
|---|---|---|---|
| semio-hub-space-app | lib | FAILED to compile (rc 101), tests not run | build error, not a grant/receipt refusal |
| 116 others | — | not run (runner paused) | — |

Failure detail for semio-hub-space-app: 34 `error` lines in the fleet log. Examples: `E0422 cannot find struct WorkflowEngagementInputSetting` (3x), `E0061` wrong argument counts (12x), `E0308` mismatched types (3x). The first error is at `🌎️hub/.../🪐️space/🧪️tests/🔬️unit/🦀️.rs:174`, a test module that uses `super::*` and lacks the import for `semio_hub_space_foundation::config::WorkflowEngagementInputSetting`. That file was last modified 2026-11-26. The type is defined at `🌎️hub/.../🪐️space/🎚️config/🦀️.rs:276`, last modified 2026-11-22. This is a stale test in the current tree, not a result of the helper narrowing: the failure is a missing import and argument-count drift, not a grant or receipt refusal. I did not edit anything.

## 4. Open items
- 116 packages not run. Resume only on the coordinator's word.
- semio-hub-space-app does not compile on the current tree (stale space test file, see above). Its tests cannot be judged for the narrowing until that is fixed by its owner.
- Transitive helpers (section 2) are not covered.
- Local runs use `--memory=3072`, one at a time, after the fleet attempt; the fleet step itself queues through capacity.
