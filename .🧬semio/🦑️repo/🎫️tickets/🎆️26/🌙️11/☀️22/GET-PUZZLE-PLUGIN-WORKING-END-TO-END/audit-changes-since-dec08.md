# 🔎 Audit of Puzzle Plugin Changes Since 2026-12-08 13:00

Read-only audit. No builds run, no ticket tools called, no files edited.
Scope: `✏️s/🔌️plugins/🧩️puzzle`, `✏️s/🧑‍💻dev/🧩️puzzle`, `🌎️hub/🧩️compositions/🧩️puzzle`.

## 📊 Scope Summary

| Path | Files modified after 2026-12-08T13:00 | Notes |
|---|---|---|
| `✏️s/🔌️plugins/🧩️puzzle` | 148 (123 tracked, 28 untracked) | 2d, 3d, 5d artifacts; Cargo.lock churn; latest edits 2026-12-10 06:58 |
| `✏️s/🧑‍💻dev/🧩️puzzle` | 0 | Exists, untouched in window |
| `🌎️hub/🧩️compositions/🧩️puzzle` | 0 | Exists, untouched in window |

`git diff HEAD --stat` for the plugin path: 123 files changed, 3497 insertions, 954 deletions. Plus `✏️s/🔌️plugins/🧩️puzzle/🏭️bridge/Cargo.lock` shows in git diff but has no mtime in the window (earlier change).

Changed content is almost entirely Rust (`🦀️.rs`, `Cargo.toml`, `Cargo.lock`) plus JSON fixtures. No TypeScript (`🟦️.ts`) file in the plugin was touched in the window.

## 🧩 Changed Areas

- **3d editor (`🧊️3d/…/✏️editor`)**: precompute/fill (`⏳️precompute/🪣️fill/…`), collision engine, snapshot conversion, play-app, retained commands, import-snapshot work, tests. Largest churn: `⚙️collision-engine/🦀️.rs` (+/-258), `🪣️fill` tests.
- **2d editor (`◻️2d/…/✏️editor`)**: snapshot split into sub-modules, panels, edit-mode windows, retained command kits, `🧰️kit`, import/export tests.
- **5d editor (`🖐️5d/…/✏️editor`)**: mirrors 3d (play-app, dispatch, import-snapshot, precompute, session, retained).
- **Schema (`🧬️schema/🔺️diff`, `📚️document-model`, `🧱️records`, `🧱️document-records`, `🗿️artifact-identity`)** in 2d, 3d, 5d: Rust diff/record changes, new retained-test crates, fixtures `📋️lists.json` and `🔣️.json`.
- **Viewer (`👁️viewer/🎭️modes/👁️view/🪟️windows`)**: 2d, 3d, 5d window files and new unit tests.
- **Command retained (`🎮️commands/🧵️retained`, `🎮️commands/📤️jobs`)**: new `📥️json-parse` module (untracked).

## ✅ Checks That Passed

- No merge-conflict markers, `todo!()`, `unimplemented!()`, `FIXME`, `XXX`, `dbg!` in changed files.
- All changed JSON and TOML files parse.
- Every `mod x;` and every `#[path = "..."]` in changed Rust files resolves to an existing file.
- Every changed `Cargo.toml` `path = ...` dependency exists; every member listed in the 2d, 3d, 5d workspaces has a manifest.
- Every `semio_*` crate root used in changed Rust resolves to a package in the repo (only false positive was a method `semio_compose_rs`, defined in `🧮️pose-math/🦀️.rs`).
- Import-related types (`Puzzle3dImport*`, `Puzzle5dImport*`) used in changed files are all defined.
- Test helpers referenced as `import_snapshot::puzzle5d_decode_document`, `puzzle5d_import_value`, `puzzle3d_import_value` exist.
- Longest changed path is 150 characters relative to the repo root (about 170 absolute). Under the 256 limit.
- Doc-comment blocks: all block-start `///` / `//!` lines start with an emoji except one continuation line.
- No changed or new file contains an i18n/locale resource (`📨️messages` directories are unchanged), so no en/de gap is introduced here.

## 🚩 Suspected Breakages (Top 10)

1. **Removed free function `import_snapshot` in 3d import command**: `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🧊️document/📥️import-snapshot/🦀️.rs` no longer defines `pub fn import_snapshot`. Grep finds no remaining bare callers, so it is consistent. But `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🧊️3d/…/✏️editor/🦀️.rs:39` still does `use …_commands_document::import_snapshot;` and the symbol is unused. Expect an unused-import warning, and a hard error if warnings are denied.

2. **Unused import in 5d editor**: `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🖐️5d/…/✏️editor/🦀️.rs:25` imports `import_snapshot` in a `use crate::editor::puzzle5d::commands::{…}` list with no call site. Same class of warning as item 1.

3. **Removed `refuse` free functions (3d and 5d)** from the import command modules, now methods on `🧵️retained/🎬️action/📥️import-snapshot-work/🦀️.rs` (3d) and `🧵️retained/📥️import-snapshot-work/🦀️.rs` (5d). No bare `refuse(` callers remain. Verify that `Emit` return types match at the call sites.

4. **Half-verified `apply` rewrite in diff schema (2d and 5d)**: `✏️s/…/🧬️schema/🔺️diff/🦀️.rs` (2d: `◻️2d/…`, 5d: `🖐️5d/…`) changed `Some(artifact) => artifact.to_snapshot()` to `Some(item) => { … }` (around line 736). The `replacement`/`source` borrow pattern (`replacement.as_ref().unwrap_or(base)` then `match replacement`) needs a compile check. Nothing was built, so this is unverified.

5. **Schema-first drift, diff fixtures**: `🧬️schema/🔺️diff/🧪️tests/🧬️retained/🧫️fixtures/📋️lists.json` and `🔣️.json` changed in 2d, 3d and 5d (3d: `🧊️3d/…/🧫️fixtures/`). The TypeScript sibling `🧬️schema/🔺️diff/🟦️.ts` was not changed. The new retained-diff laws (`🧪️tests/🧬️retained/🦀️.rs`, 2d/3d/5d, the largest test file at ~41 KB in 3d) need a matching TS or fixture-parity check.

6. **Untracked, possibly unreferenced new modules**: 28 untracked files in the plugin. Several are referenced by only one file or by no file under the expected name, for example `🧬️schema/🔺️diff/🧪️tests/🧬️retained/🦀️.rs` and `🧬️schema/🔺️diff/🧪️tests/🧬️retained/📦️packages/🦀️rust/🦀️.rs` (136-byte doc-only crate roots, 2d, 3d, 5d). `🎮️commands/🧵️retained/📥️json-parse/🦀️.rs` is referenced once. Confirm each is wired into a `mod`/`#[path]`/workspace member, or it is dead code. New `Cargo.toml` manifests are listed in their workspace `members`.

7. **Cargo.lock churn across all three artifact workspaces**: `🗿️artifacts/◻️2d/Cargo.lock` (about 602 KB, mtime 03:52), `🗿️artifacts/🧊️3d/Cargo.lock` (about 385 KB, 03:37), `🗿️artifacts/🖐️5d/Cargo.lock` (about 748 KB, 06:40), plus `🏭️bridge/Cargo.lock` (git-only). These are large regenerations, so unrelated dependency bumps may be hidden in them. Review before merge.

8. **Inline region markers violate the no-comment rule (low)**: `//#region` / `//#endregion` lines were added in `◻️2d/…/🧬️schema/🧱️records/🦀️.rs`, `🖐️5d/…/🧬️schema/🧱️document-records/🦀️.rs`, `🧊️3d/…/🧬️schema/📚️document-model/🦀️.rs` and `🧊️3d/…/✏️editor/⏳️precompute/🧪️tests/🔬️unit/🦀️.rs`. Strictly these are comments in a file, not inside definitions, so severity is low.

9. **Fixture copies edited at different times (unverified)**: `🧬️schema/🔺️diff/🧪️tests/🧬️retained/🧫️fixtures/🔣️.json` and `📋️lists.json` were rewritten separately in 2d (04:11), 3d (03:27 and 04:09) and 5d (06:18 and 06:19). Confirm the three copies are consistent with each other and with the Rust fixture loaders in `🧪️tests/🧬️retained/🦀️.rs`.

10. **Hot-spot files modified late (2026-12-10 00:50 to 06:58)**: `🧊️3d/…/✏️editor/🎮️commands/🦀️.rs`, `🧊️3d/…/✏️editor/🧩️play-app/🦀️.rs`, `🖐️5d/…/✏️editor/✍️artifact-editor/🦀️.rs`, `🖐️5d/…/✏️editor/🧩️entities/🦀️.rs`, `🧊️3d/…/⚙️collision-engine/🦀️.rs` (+/-258 lines, 2026-12-09 00:58). These are the most likely sources of cross-file signature drift (fn signatures changed in one file while callers in another were not updated). Recommend a `cargo check` on 2d, 3d and 5d workspaces. Not run here, per the instruction.

## 🧾 Notes

- No symbol was found referenced after removal except the three import/refuse cases above. The grep sweep for removed `pub fn` / `struct` / `enum` names covered 17 removed-only names.
- Temporary scratch files were written under the session scratchpad during analysis and deleted; no other files were created.
