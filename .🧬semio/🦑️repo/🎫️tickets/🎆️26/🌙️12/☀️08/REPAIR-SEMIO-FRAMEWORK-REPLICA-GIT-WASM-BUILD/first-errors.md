# 🩹 First Errors of `semio-framework-replica-git` (wasm)

Workspace `Cargo.toml`, revision `OPS1c-20261208T120747-79edd9`, checked on g1-m01 at 2026-12-08T13:29:52Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --lib --target wasm32-wasip2 --message-format=json --jobs 1 -p semio-framework-repo-test-file-plan -p semio-framework-repo-typecheck-observations -p semio-framework-repo-graph-producer -p semio-framework-repo-graph-registry -p semio-framework-repo-library-build-graph -p semio-framework-repo-cas-status -p semio-framework-repo-fleet-status-reader-replica -p semio-framework-repo-fleet-status-reader-build-state -p semio-framework-repo-fleet-status-readers -p semio-framework-repo-fleet-status-reader-workers -p semio-framework-repo-limits-inventory -p semio-framework-repo-library-build-unit-exec -p semio-framework-repo-library-build-unit-inventory -p semio-framework-repo-tool-report -p semio-framework-repo-cache-status -p semio-framework-repo-preflight -p semio-framework-repo-semantic-census -p semio-framework-repo-todos -p semio-framework-repo-graphql-fs -p semio-framework-repo-codebase -p semio-framework-repo-launcher-workspaces -p semio-framework-replica-git -p semio-framework-replica-journal -p semio-framework-replica-undo`

## Error 1 (🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🌿️git/📦️packages/🦀️rust/../../🩹️heal/🦀️.rs:32)

```text
error[E0425]: cannot find value `made` in this scope
  --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🌿️git/📦️packages/🦀️rust/../../🩹️heal/🦀️.rs:32:5
   |
32 |     made
   |     ^^^^ not found in this scope
```
