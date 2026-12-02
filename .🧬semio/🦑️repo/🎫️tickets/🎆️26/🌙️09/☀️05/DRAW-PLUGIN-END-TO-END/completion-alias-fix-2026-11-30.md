# Completion alias dropped at typed command start (2026-11-30)

## Owner type
`CompletionCell<A>` (`🔌️plugin/📜️declaration/🧩️app/🛬️lifted/♻️retirement/🦀️.rs`, the `inner` of `ArtifactToolCompletion<A>`). Its `Drop` asserts `original completion alias reached Drop without its explicit retirement return` when the LAST alias of a cell is dropped while the cell still holds a payload (completion value or authoring effect).

## Dropping path
`start_typed_command_operation` (`🧵️instance/📨️dispatch/📥️staging/⌨️typed-command/🦀️.rs`) created the cell and immediately called `completion.install_authoring_identity(...)`, which puts an `OriginalAuthoringEffect` into the cell (payload from birth). It then ran fallible steps with `?`: `snapshot_read()` (issuer exhaustion `no admitted vacant slot`), `presence_store.local_read()`, window config duplicates, `capture_original_view_for`, `ArtifactOwnedContextHandle::admit(..).admitted()`. Any refusal there dropped the local `completion` as the sole alias with the authoring payload held -> panic in `reactor.poll` -> dead guest. A gesture continuation mounting while the previous press still holds snapshot-read slots / is stale refuses on exactly these steps (the observed `job-lost`/`stale-document` followed by the panic). Once mounted, the mounted owner (`MountedTypedCommandFullOperation.completion` -> `completion_retirement`) and the job (`completion_retirement`) retire their aliases through the typed cursor; those paths were audited and hold the alias until retirement.

## Fix
The identity pause + `install_authoring_identity` moved to directly before the mount (after the last fallible step, before `ArtifactOwnedToolJobRequest::new` / `insert_admitted`). Before the install the cell is vacant, so an early fault drops it harmlessly and the command ends as the named refusal with terminal-empty ownership. Between the install and the insert there is no `?` left. The preview path (`🧷️command-routes/.../🚦️actions`) never installs an authoring effect and is unaffected.

## Law
`a_typed_command_faulting_at_start_never_drops_a_completion_alias_holding_its_authoring_effect` (`🧪️tests/🛟️typed-start-fault-completion-alias/🦀️.rs`, mounted in `🧷️companions/🪛️tests-09-2/🦀️.rs`, package `semio-plugin-tests-09-2`): source-anchored (the repo's convention for ordering laws): install precedes the mount, every fallible step precedes the install, no `?` between install and insert. A behavioural end-to-end law (a faulted start followed by a succeeding command on the same instance) was not added: the browser e2e (`e2e-*tools*`) is the behavioural check.

## Results
4 runs, none reached a test result; the law and fix are UNVERIFIED by execution.
- alias-1: source snapshot never settled (replica churn), no compile.
- alias-2 (snapshot mode off): `semio-plugin-tests-11-2` was already over its 262144-byte source boundary (264826; about 262944 without the law), so the law moved out of it.
- alias-3 (`-p semio-plugin-tests-09`): 30 pre-existing errors in its `app-commands` host (missing `semio_framework_dsl_record`, `app_commands!`); none in the law.
- alias-4 (`-p semio-plugin-tests-09-2`): compile error from another agent's in-progress edit, `🧪️tests/🔬️plugin-runtime-plugin-builder-contract-part-5/🎚️selection-modes-verbs-and-hover/🦀️.rs:447` (stray doc comment after an unclosed fn tail). Not from this ticket.
Next step: once that part-5 file compiles, run `-p semio-plugin-tests-09-2 -- a_typed_command_faulting_at_start` with `SEMIO_SOURCE_SNAPSHOT_MODE=off`. The law reads the dispatch tree via `CARGO_MANIFEST_DIR` at run time (`../../../../🧵️instance/📨️dispatch/🦀️.rs`).
