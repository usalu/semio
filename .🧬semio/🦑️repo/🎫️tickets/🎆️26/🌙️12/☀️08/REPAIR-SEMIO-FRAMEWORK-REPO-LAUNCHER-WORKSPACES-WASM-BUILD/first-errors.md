# 🩹 First Errors of `semio-framework-repo-launcher-workspaces` (wasm)

Workspace `Cargo.toml`, revision `OPS1c-20261208T120747-79edd9`, checked on g1-m01 at 2026-12-08T13:29:52Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --lib --target wasm32-wasip2 --message-format=json --jobs 1 -p semio-framework-repo-test-file-plan -p semio-framework-repo-typecheck-observations -p semio-framework-repo-graph-producer -p semio-framework-repo-graph-registry -p semio-framework-repo-library-build-graph -p semio-framework-repo-cas-status -p semio-framework-repo-fleet-status-reader-replica -p semio-framework-repo-fleet-status-reader-build-state -p semio-framework-repo-fleet-status-readers -p semio-framework-repo-fleet-status-reader-workers -p semio-framework-repo-limits-inventory -p semio-framework-repo-library-build-unit-exec -p semio-framework-repo-library-build-unit-inventory -p semio-framework-repo-tool-report -p semio-framework-repo-cache-status -p semio-framework-repo-preflight -p semio-framework-repo-semantic-census -p semio-framework-repo-todos -p semio-framework-repo-graphql-fs -p semio-framework-repo-codebase -p semio-framework-repo-launcher-workspaces -p semio-framework-replica-git -p semio-framework-replica-journal -p semio-framework-replica-undo`

## Error 1 (🧰️framework/🛍️products/🦑️repo/🔨️modules/🚀️launcher/📦️workspaces/📦️packages/🦀️rust/../../🔗️publication/🦀️.rs:2)

```text
error[E0432]: unresolved import `super::same_file`
  --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/🚀️launcher/📦️workspaces/📦️packages/🦀️rust/../../🔗️publication/🦀️.rs:2:96
   |
 2 | use super::{ENDPOINT, MAX_MANIFEST, MAX_WORKSPACES, allowed_path, bounded_file, relative_name, same_file};
   |                                                                                                ^^^^^^^^^ no `same_file` in the root
   |
note: found an item that was configured out
  --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/🚀️launcher/📦️workspaces/📦️packages/🦀️rust/../../🦀️.rs:76:8
   |
75 | #[cfg(unix)]
   |       ---- the item is gated here
76 | pub fn same_file(left: &Metadata, right: &Metadata) -> bool {
   |        ^^^^^^^^^
note: found an item that was configured out
  --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/🚀️launcher/📦️workspaces/📦️packages/🦀️rust/../../🦀️.rs:82:8
   |
81 | #[cfg(windows)]
   |       ------- the item is gated here
82 | pub fn same_file(left: &Metadata, right: &Metadata) -> bool {
   |        ^^^^^^^^^
```

## Error 2 (🧰️framework/🛍️products/🦑️repo/🔨️modules/🚀️launcher/📦️workspaces/📦️packages/🦀️rust/../../🔗️publication/🦀️.rs:250)

```text
error[E0425]: cannot find function `prepare_parent` in this scope
   --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/🚀️launcher/📦️workspaces/📦️packages/🦀️rust/../../🔗️publication/🦀️.rs:250:5
    |
250 |     prepare_parent(endpoint, parent)?;
    |     ^^^^^^^^^^^^^^ not found in this scope
```

## Error 3 (🧰️framework/🛍️products/🦑️repo/🔨️modules/🚀️launcher/📦️workspaces/📦️packages/🦀️rust/../../🔗️publication/🦀️.rs:256)

```text
error[E0425]: cannot find function `create_link` in this scope
   --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/🚀️launcher/📦️workspaces/📦️packages/🦀️rust/../../🔗️publication/🦀️.rs:256:11
    |
256 |     match create_link(real_root, parent, &facts, plan, cancelled) {
    |           ^^^^^^^^^^^ not found in this scope
```

## Error 4 (🧰️framework/🛍️products/🦑️repo/🔨️modules/🚀️launcher/📦️workspaces/📦️packages/🦀️rust/../../🦀️.rs:95)

```text
error[E0425]: cannot find function `same_file` in this scope
  --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/🚀️launcher/📦️workspaces/📦️packages/🦀️rust/../../🦀️.rs:95:30
   |
95 |     if !opened.is_file() || !same_file(&before, &opened) || opened.len() != before.len() { return None; }
   |                              ^^^^^^^^^ not found in this scope
   |
note: found an item that was configured out
  --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/🚀️launcher/📦️workspaces/📦️packages/🦀️rust/../../🦀️.rs:76:8
   |
75 | #[cfg(unix)]
   |       ---- the item is gated here
76 | pub fn same_file(left: &Metadata, right: &Metadata) -> bool {
   |        ^^^^^^^^^
note: found an item that was configured out
  --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/🚀️launcher/📦️workspaces/📦️packages/🦀️rust/../../🦀️.rs:82:8
   |
81 | #[cfg(windows)]
   |       ------- the item is gated here
82 | pub fn same_file(left: &Metadata, right: &Metadata) -> bool {
   |        ^^^^^^^^^
```

## Error 5 (🧰️framework/🛍️products/🦑️repo/🔨️modules/🚀️launcher/📦️workspaces/📦️packages/🦀️rust/../../🦀️.rs:99)

```text
error[E0425]: cannot find function `same_file` in this scope
  --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/🚀️launcher/📦️workspaces/📦️packages/🦀️rust/../../🦀️.rs:99:64
   |
99 |     (buffer.len() as u64 == opened.len() && after.is_file() && same_file(&opened, &after)
   |                                                                ^^^^^^^^^ not found in this scope
   |
note: found an item that was configured out
  --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/🚀️launcher/📦️workspaces/📦️packages/🦀️rust/../../🦀️.rs:76:8
   |
75 | #[cfg(unix)]
   |       ---- the item is gated here
76 | pub fn same_file(left: &Metadata, right: &Metadata) -> bool {
   |        ^^^^^^^^^
note: found an item that was configured out
  --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/🚀️launcher/📦️workspaces/📦️packages/🦀️rust/../../🦀️.rs:82:8
   |
81 | #[cfg(windows)]
   |       ------- the item is gated here
82 | pub fn same_file(left: &Metadata, right: &Metadata) -> bool {
   |        ^^^^^^^^^
```
