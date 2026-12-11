# Stale Cargo Launcher Tree Restored From Git, December 8, 2026

## Symptom

`repo run repo-mcp:install`, run to rebuild the native repo command, failed with `Cargo workspace member has a missing or duplicate name: 🧰️framework/…/🏗️build/⌨️command/🦀️cargo/📥️request/📦️packages/🦀️rust/Cargo.toml`.

## Findings

- Two manifests named `semio-framework-repo-cargo-request`:
  - **Canonical**: `📚️library/🏗️build/⌨️command/🦀️cargo/📥️request/📦️packages/🦀️rust`. It is the root `Cargo.toml` member, and `🎛️commands/🧩️os` and `⌨️cli` depend on it.
  - **Stale**: `📚️library/🏃️process/🦀️cargo/🚪️launcher/📥️request/📦️packages/🦀️rust`. Neither a workspace member nor depended on. Its `[lib]` path points at a separate `🚪️launcher/📥️request/🦀️.rs`.
- The whole `🏃️process/🦀️cargo/🚪️launcher` tree (51 files) matches git HEAD's 51 tracked files exactly. Every file has the birth time **10:19:29**. A peer had moved the request crate to `🏗️build/⌨️command/🦀️cargo/📥️request` and removed the old manifest. Something then recreated HEAD's version of the tree.
- The TypeScript part of `🚪️launcher/📥️request` (`🟦️.ts`, `🔍️inspection`) is still live: `🚪️launcher/🟦️.ts` imports it.
- The replica deletion guard holds no burst (`.cache/f/held-deletions.json` is absent). The restorer is unknown. 270 files across the tree have birth times between 10:19:00 and 10:20:30, many of them ordinary peer edits.

## Action

- I removed exactly the stale crate files: `🚪️launcher/📥️request/📦️packages/🦀️rust/Cargo.toml`, `🚪️launcher/📥️request/🦀️.rs` and the two then-empty folders. The TypeScript stayed.
- A full-tree scan finds no other duplicate package names.

## Risk

If the 10:19:29 restore wrote HEAD's version over newer peer edits in `🚪️launcher` (TypeScript), those edits are reverted. The owners of `🏃️process/🦀️cargo/🚪️launcher` should check their recent changes. Long term, restore-from-git must never run on the shared worktree. Every restore must go through the replica journal, which knows the current version, never through a stale snapshot.
