# Repository installer generation hold

The native installer prerequisite failed across three source cuts. Earlier cuts contained unresolved `measure_trees` and `domain_of` references whose live callers or definitions already changed. Run `20261209T115023194Z-69775-nfcjfj`, source cut `246ed891940f`, failed against a remaining live installation implementation gap. The owned Cargo capture `q486800/semio-cargo-logs/cargo-artifacts-IrF1Qn.log` records unresolved `retirement::Hold` and `retirement::held`; `hold_running_generation` already calls `Store::hold`. The current Rust module defined all their callers and existing same-process and cross-process contract tests, while their implementations were absent.

The repair defines the hold directory in the retirement contract. It acquires a physical, bounded, per-process shared file lock under the current installer publication lock. Existing retirement and unreadable-discard checks inspect the same directory and fail closed on inaccessible holders. The lock lifetime is the returned guard. A live guard blocks retirement and the OS releases its lock after process termination. The existing installer lock serializes hold creation with the retirement decision. Existing process-executable and pointed-generation checks continue to apply.

The exact same-process and cross-process retirement tests and the native Typecheck discovery fixture were scheduled together in `20261209T121243612Z-9371-ntwtzf`. This is also the normal current-source installation ingress that the managed CAD typecheck requires. No installation or native test pass has been claimed.

## Changed files

- `🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/📥️installation/🧬️generation/🧹️retirement/🧬️schema/🔣️.json`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/📥️installation/🧬️generation/🧹️retirement/🦀️.rs`

A separate audit found that staged replacement of an unreadable generation also removed its directory and had omitted the hold check. That path now refuses with `WouldBlock` while the generation is held and leaves the published files intact. Releasing the hold lets normal stage repair proceed. The installed CLI also propagates hold acquisition errors through its installation refusal instead of continuing silently when it recognizes a managed generation. The Rust fixture now covers both held refusal and unheld repair. Its language-neutral expected outcomes passed an independent AJV and SQLite check in `20261209T122359153Z-24921-ywamax`. The expanded native regression still needs the owned Rust test verdict.

Additional changed paths

- `🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/📥️installation/🧬️generation/🦀️.rs`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/📥️installation/🧬️generation/🧪️tests/🔣️.json`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/📥️installation/🧬️generation/🧪️tests/🦀️.rs`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🚪️entrypoint/🦀️.rs`

The normal installer succeeded in run `20261209T121243612Z-9371-ntwtzf`. Its command reports “repo installed; continuing with the new binary.” The requested Rust regressions then entered their own Cargo capacity request. The managed one-job CAD engine typecheck has started separately under `20261209T123415202Z-47810-i7za26`. These are still active acceptance checks.
