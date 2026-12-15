# 🩹 First Errors of `semio-framework-replica-engine-follow` (tests)

Workspace `Cargo.toml`, revision `tree-20261214T0000`, checked on g1-server at 2026-12-14T06:05:15Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-framework-repo-coordinator -p semio-framework-repo-codebase -p semio-framework-repo-languages -p semio-framework-repo-launcher-workspaces -p semio-framework-repo-move -p semio-framework-replica-git -p semio-framework-replica-tiers -p semio-framework-replica-journal -p semio-framework-replica-undo -p semio-framework-replica-engine -p semio-framework-replica-daemon -p semio-framework-replica-watcher -p semio-framework-replica-engine-persist -p semio-framework-replica-state -p semio-framework-replica-book -p semio-framework-replica-native -p semio-framework-replica-rules -p semio-framework-replica-lock -p semio-framework-replica-engine-gate -p semio-framework-replica-supervisor -p semio-framework-replica-engine-follow -p semio-framework-replica-apply -p semio-framework-replica-entry -p semio-framework-replica-converge`

## Error 1 (🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🛬️engine-follow/📦️packages/🦀️rust/../../🦀️.rs:152)

```text
error[E0433]: cannot find module or crate `semio_framework_hash` in this scope
   --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🛬️engine-follow/📦️packages/🦀️rust/../../🦀️.rs:152:8
    |
152 |     if semio_framework_hash::sha256_hex(&base) != *base_sha { return Ok(None); }
    |        ^^^^^^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `semio_framework_hash`
    |
    = help: if you wanted to use a crate named `semio_framework_hash`, use `cargo add semio_framework_hash` to add it to your `Cargo.toml`
```

## Error 2 (🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🛬️engine-follow/📦️packages/🦀️rust/../../🦀️.rs:403)

```text
error[E0277]: `&&HashMap<std::string::String, semio_framework_replica_journal::event::Entry>` is not an iterator
   --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🛬️engine-follow/📦️packages/🦀️rust/../../🦀️.rs:403:30
    |
403 | ...) in &replica.manifest() { if !matches!(entry.operation, Operation::Delete) { index.entry(fold_path(name)).or_insert_with(|| nam...
    |         ^^^^^^^^^^^^^^^^^^^ `&&HashMap<std::string::String, semio_framework_replica_journal::event::Entry>` is not an iterator
    |
    = help: the trait `Iterator` is not implemented for `&&HashMap<std::string::String, semio_framework_replica_journal::event::Entry>`
    = note: required for `&&HashMap<std::string::String, semio_framework_replica_journal::event::Entry>` to implement `IntoIterator`
help: consider removing the leading `&`-reference
    |
403 -         for (name, entry) in &replica.manifest() { if !matches!(entry.operation, Operation::Delete) { index.entry(fold_path(name)).or_insert_with(|| name.clone()); } }
403 +         for (name, entry) in replica.manifest() { if !matches!(entry.operation, Operation::Delete) { index.entry(fold_path(name)).or_insert_with(|| name.clone()); } }
    |
```

## Error 3 (🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🛬️engine-follow/📦️packages/🦀️rust/../../🦀️.rs:403)

```text
error[E0308]: mismatched types
   --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🛬️engine-follow/📦️packages/🦀️rust/../../🦀️.rs:403:150
    |
403 | ....entry(fold_path(name)).or_insert_with(|| name.clone()); } }
    |                                              ^^^^^^^^^^^^ expected `String`, found `&str`
    |
help: try using a conversion method
    |
403 -         for (name, entry) in &replica.manifest() { if !matches!(entry.operation, Operation::Delete) { index.entry(fold_path(name)).or_insert_with(|| name.clone()); } }
403 +         for (name, entry) in &replica.manifest() { if !matches!(entry.operation, Operation::Delete) { index.entry(fold_path(name)).or_insert_with(|| name.to_string()); } }
    |
```

## Error 4 (🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🛬️engine-follow/📦️packages/🦀️rust/../../🦀️.rs:486)

```text
error[E0277]: `&&BTreeSet<std::string::String>` is not an iterator
   --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🛬️engine-follow/📦️packages/🦀️rust/../../🦀️.rs:486:17
    |
486 |     for path in &replica.queue() {
    |                 ^^^^^^^^^^^^^^^^ `&&BTreeSet<std::string::String>` is not an iterator
    |
    = help: the trait `Iterator` is not implemented for `&&BTreeSet<std::string::String>`
    = note: required for `&&BTreeSet<std::string::String>` to implement `IntoIterator`
help: consider removing the leading `&`-reference
    |
486 -     for path in &replica.queue() {
486 +     for path in replica.queue() {
    |
```

## Error 5 (🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🛬️engine-follow/📦️packages/🦀️rust/../../🦀️.rs:135)

```text
error[E0502]: cannot borrow `*replica` as immutable because it is also borrowed as mutable
   --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🛬️engine-follow/📦️packages/🦀️rust/../../🦀️.rs:135:64
    |
135 |     replica.files_mut().insert(path.to_owned(), Known { entry: replica.manifest()[path].clone(), mtime_ms: 0.0, seen_ms: None });
    |     -------             ------                                 ^^^^^^^ immutable borrow occurs here
    |     |                   |
    |     |                   mutable borrow later used by call
    |     mutable borrow occurs here
```

## Error 6 (🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🛬️engine-follow/📦️packages/🦀️rust/../../🦀️.rs:164)

```text
error[E0502]: cannot borrow `*replica` as immutable because it is also borrowed as mutable
   --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🛬️engine-follow/📦️packages/🦀️rust/../../🦀️.rs:164:64
    |
164 |     replica.files_mut().insert(path.to_owned(), Known { entry: replica.manifest()[path].clone(), mtime_ms: 0.0, seen_ms: None });
    |     -------             ------                                 ^^^^^^^ immutable borrow occurs here
    |     |                   |
    |     |                   mutable borrow later used by call
    |     mutable borrow occurs here
```

## Error 7 (🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🛬️engine-follow/📦️packages/🦀️rust/../../🦀️.rs:259)

```text
error[E0502]: cannot borrow `*replica` as immutable because it is also borrowed as mutable
   --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🛬️engine-follow/📦️packages/🦀️rust/../../🦀️.rs:259:72
    |
259 | ...   replica.files_mut().insert(path.to_owned(), Known { entry: replica.manifest()[path].clone(), mtime_ms: mtime_of(&meta), seen_...
    |       -------             ------                                 ^^^^^^^ immutable borrow occurs here
    |       |                   |
    |       |                   mutable borrow later used by call
    |       mutable borrow occurs here
```

## Error 8 (🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🛬️engine-follow/📦️packages/🦀️rust/../../🦀️.rs:259)

```text
error[E0502]: cannot borrow `*replica` as immutable because it is also borrowed as mutable
   --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🛬️engine-follow/📦️packages/🦀️rust/../../🦀️.rs:259:153
    |
259 | ...   replica.files_mut().insert(path.to_owned(), Known { entry: replica.manifest()[path].clone(), mtime_ms: mtime_of(&meta), seen_ms: Some(wall(&replica.se...
    |       -------             ------ mutable borrow later used by call                                                                                ^^^^^^^ immutable borrow occurs here
    |       |
    |       mutable borrow occurs here
```
