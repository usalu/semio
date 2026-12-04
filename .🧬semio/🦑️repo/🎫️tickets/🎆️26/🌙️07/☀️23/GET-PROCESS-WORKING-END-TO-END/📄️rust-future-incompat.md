# Rust Future-Incompatibility Fixes

Moved 23 top-level `value` derive helpers after `NativeReceive` derives across the four reported UI-contract files. A structural check verified the reordered declarations and found no remaining matching inverted pairs in those files.

Explicitly re-exported the reactor `operation_progress` module in the plugin app facade. Seven tracked consumers of the facade route all use `operation_progress_controls`, which that module defines; the declaration module exports a different `operation_progress` module.

A small independent rustc fixture was prepared, but repo capacity admission queued even light compiler execution because the host was under memory and swap pressure. Both attempts were canceled to avoid interfering with the active build. Compiler verification remains outstanding; the held build uses an earlier source snapshot.
