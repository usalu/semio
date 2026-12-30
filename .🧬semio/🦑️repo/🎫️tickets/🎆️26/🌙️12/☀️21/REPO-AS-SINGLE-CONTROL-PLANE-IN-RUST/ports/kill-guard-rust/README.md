# 🦀️ kill-guard-rust — the signal rule for the Rust twins

`bash apply.sh --apply` (without `--apply`: check only). **Not compiled, no Rust test ran** (parsed with rustfmt only). For the first compile after the install.

- The Rust guard `🚦️guard/🦀️.rs` was in no crate (no `mod` line), so it was never compiled and its tests never ran. `pub mod guard;` adds it to the crate `semio-framework-process-owned-child` (`🔨️modules/🏃️process/🪓️termination/📦️packages/🦀️rust`), where its old and new tests run for the first time; expect findings in the old ones too.
- `deliver` also refuses the sender, its parent, its own group and a group whose id does not lead it. New: `refused_target`, `tree_target` (tested against the TypeScript kill-tree `🔣️.json`), `deliver_tree`.
- `slots.rs` signals through `deliver_tree`; new crate dependency `semio-framework-process-owned-child` (`Cargo.toml`, `Cargo.lock` edited by hand).
- Twins with their own child groups keep their raw calls and get a `> 1` rule: `drive_tool` interrupt handler, admitted unix run, shell sentinel.
- Untouched: `📜️run-record` `kill(-pid, …)` (own child).
