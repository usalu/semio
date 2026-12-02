# EN 1998 nested suite, 2026-12-01

The last completed six-target test (`en1998-fix/c1`) preceded the changes documented in `nested-en1998-green-2026-11-30.md`. Its 18 compliance failures, one inference failure, and one mutation-vector failure therefore cannot establish current behavior. The scope-aware leaf influence test and scene goldens remain unverified. The current workspace test, already started by the coordinator, captured snapshot `sha256:b687f0597757`; its output is in `🗑️generated/codex-en1998-workspace.log`. It has not yet produced a test result.

The scene golden tests resolve their output path from the compiled `CARGO_MANIFEST_DIR`. A repository snapshot build writes into that snapshot, not automatically to the live tree; review and transfer intended changes or run against the live tree if golden regeneration is needed. No EN 1998 source or fixture was changed in this investigation.
