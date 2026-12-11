# 🩹 First Errors of `semio-framework-replica-undo` (tests)

Workspace `Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m06 at 2026-12-09T01:22:30Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-framework-repo-move -p semio-framework-replica-journal -p semio-framework-replica-undo -p semio-framework-replica-state -p semio-framework-replica-book -p semio-framework-replica-lock -p semio-framework-replica-delete-breaker -p semio-framework-replica-boundary -p semio-framework-repo-contributors -p semio-framework-repo-providers -p semio-repo-test-host -p semio-framework-repo-yaml -p semio-framework-repo-hooks -p semio-framework-repo-identity`

## Error 1 (🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/↩️undo/📦️packages/🦀️rust/../../🦀️.rs:4)

```text
error[E0432]: unresolved import `semio_framework_replica_journal::event::Kind`
 --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/↩️undo/📦️packages/🦀️rust/../../🦀️.rs:4:115
  |
4 | ...erified, CopyOptions, Sync}, event::{Cursor, Event, Kind, Operation}, hlc::parse_hlc, read::{read_event_spans, read_head}, Cancell...
  |                                                        ^^^^ no `Kind` in `event`
```

## Error 2 (🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/↩️undo/📦️packages/🦀️rust/../../🦀️.rs:126)

```text
error[E0609]: no field `kind` on type `semio_framework_replica_journal::event::Event`
   --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/↩️undo/📦️packages/🦀️rust/../../🦀️.rs:126:66
    |
126 |         if let Some(Kind::Link { target: destination }) = &event.kind {
    |                                                                  ^^^^ unknown field
    |
    = note: available fields are: `hlc`, `path`, `operation`, `base`
```

## Error 3 (🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/↩️undo/📦️packages/🦀️rust/../../🦀️.rs:138)

```text
error[E0609]: no field `kind` on type `semio_framework_replica_journal::event::Event`
   --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/↩️undo/📦️packages/🦀️rust/../../🦀️.rs:138:41
    |
138 |         let executable = matches!(event.kind, Some(Kind::File { executable: Some(true) }));
    |                                         ^^^^ unknown field
    |
    = note: available fields are: `hlc`, `path`, `operation`, `base`
```
