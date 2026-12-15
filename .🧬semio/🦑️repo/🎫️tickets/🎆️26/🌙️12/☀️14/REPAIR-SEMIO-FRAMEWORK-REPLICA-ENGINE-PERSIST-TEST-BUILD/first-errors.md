# 🩹 First Errors of `semio-framework-replica-engine-persist` (tests)

Workspace `Cargo.toml`, revision `tree-20261214T0000`, checked on g1-server at 2026-12-14T06:05:15Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-framework-repo-coordinator -p semio-framework-repo-codebase -p semio-framework-repo-languages -p semio-framework-repo-launcher-workspaces -p semio-framework-repo-move -p semio-framework-replica-git -p semio-framework-replica-tiers -p semio-framework-replica-journal -p semio-framework-replica-undo -p semio-framework-replica-engine -p semio-framework-replica-daemon -p semio-framework-replica-watcher -p semio-framework-replica-engine-persist -p semio-framework-replica-state -p semio-framework-replica-book -p semio-framework-replica-native -p semio-framework-replica-rules -p semio-framework-replica-lock -p semio-framework-replica-engine-gate -p semio-framework-replica-supervisor -p semio-framework-replica-engine-follow -p semio-framework-replica-apply -p semio-framework-replica-entry -p semio-framework-replica-converge`

## Error 1 (🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/💽️engine-persist/📦️packages/🦀️rust/../../🦀️.rs:113)

```text
error[E0433]: too many leading `super` keywords within `crate`
   --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/💽️engine-persist/📦️packages/🦀️rust/../../🦀️.rs:113:218
    |
113 | ...(path, _)| path.as_str()).filter(|path| super::proof_row(path) && !self.uncounted.contains(*path));
    |                                            ^^^^^ this `super` would go above the crate root
```

## Error 2 (🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/💽️engine-persist/📦️packages/🦀️rust/../../🦀️.rs:113)

```text
error[E0433]: too many leading `super` keywords within `crate`
   --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/💽️engine-persist/📦️packages/🦀️rust/../../🦀️.rs:113:218
    |
113 | ...(path, _)| path.as_str()).filter(|path| super::proof_row(path) && !self.uncounted.contains(*path));
    |                                            ^^^^^ this `super` would go above the crate root
```
