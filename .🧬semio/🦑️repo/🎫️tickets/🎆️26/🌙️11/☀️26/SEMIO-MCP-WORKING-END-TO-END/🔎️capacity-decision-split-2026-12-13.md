# Source boundary blocker of the repo reinstall, 2026-12-13

## Finding 1: capacity-decision

The admission that runs in the installed (outdated) `repo` binary counts files reached by `include_str!` as authored bytes. The crate was 107,939 bytes of Rust plus the 166,086-byte full capacity schema, over the 262,144 bytes limit. Splitting by taxonomy was not needed.

Fix: `📏️decision/🦀️.rs` now embeds the compact runtime subset `🧬️schema/🗜️runtime/🔣️.json` (18 KB, already used by the gate crate, `Protocol` identical to the full schema) instead of `🧬️schema/🔣️.json`. The crate is now about 126 KB, with 11 Rust files plus one embedded file.

## Finding 2: replica-engine (next in line)

`semio-framework-replica-engine` was 260,656 bytes of Rust plus 7,236 bytes embedded, which is 267,892 bytes. Real split, along its own folders:

- New crate `semio-framework-replica-engine-base` (`replica/🧱️engine-base`): `Error`, `Kill`, `Settings`, `Known`, `wall`, `policy` and the engine schema embed.
- New crate `semio-framework-replica-engine-gate` (`replica/🚪️engine-gate`): the former `⚙️engine/🧯️gate` module, depending on base.
- The engine re-exports both (`pub use ... as gate`, `pub use ...base::{...}`), so no caller path changes. Both crates are registered in the root `Cargo.toml` and in the engine manifest.
- Visibility widened to `pub`: `Kill::point`, `Settings::mutate`, `Known::racy`.

## Finding 3: mixed tree

`💽️persist` calls `book::load::replay_previous` and `state::checkpoint::write_checkpoint_kept`. The live tree held the HEAD~1 versions of those two Rust files. They were restored from HEAD (additive, `write_checkpoint` stays as a wrapper).

## Backups

`🗑️generated/flight67-backup/capacity-split/` holds the originals: decision lib, engine lib, gate, engine manifest, root `Cargo.toml`, book load and state checkpoint.
