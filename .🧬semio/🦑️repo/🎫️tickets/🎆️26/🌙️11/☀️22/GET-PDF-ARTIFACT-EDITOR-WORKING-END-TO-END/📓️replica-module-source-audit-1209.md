# Replica Module Source Audit — 2026-12-09

The module preflight names `replica-verbs/🏷️intend/🦀️.rs` and `replica-verbs/🗑️restore/🦀️.rs`. Both directories and files are absent. The live `replica-verbs/🦀️.rs` declares both modules and invokes their `run` handlers.

Read-only Git history for both exact paths and their declaring parent returned no entries. A search of the live repository and compile-health snapshots found no alternate matching Rust module. The replica delete-breaker includes intent ledger primitives and the replica engine has other restore operations, but these do not prove the missing CLI handlers' source or complete behavior. The installed `repo replica` reports neither `intend` nor `restore` as a known subcommand.

No product files were created or changed: an exact relocation or authoritative prior handler was not established. Re-run the module preflight after the original shared-worktree owner supplies the handlers. No build was started by this audit.
