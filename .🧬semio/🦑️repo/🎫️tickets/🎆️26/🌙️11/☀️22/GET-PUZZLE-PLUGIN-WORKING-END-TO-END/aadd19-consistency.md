# aadd19 - consistency after hand-syncs

Scripts: `aadd19-dry.py` (fleet head = newest snapshot + later journal; lists puts missing locally), `aadd19-add.py` (pure add), `aadd19-members.py`, `aadd19-locks.sh`. Outputs in `🗑️generated/aadd19-*`.

## 1. Missing files added (all prefixes)
- Fleet head 1,137,296 entries; 584,441 puts absent locally. 584,128 are `.git/*` (never shared, skipped).
- 323 non-git candidates: **310 added** (`🗑️generated/aadd19-added.json`), 13 skipped as locally deleted per `afr14-compare` (the energy bestest-600ff/900ff example files under `✏️s/🔌️plugins/🔋️energy/...`).
- Added by area: ~149 `🧰️framework/🛍️products` (incl. repo prelaunch crate `🛫️prelaunch/📦️packages/🦀️rust`), ~65 `🧰️framework/🔨️modules`, ~92 ticket files under `.🧬semio/🦑️repo`, a few `✏️s` (layout receiving, puzzle renderer-boot-variants).
- Our own deletions (`🧊️cold-run.json`, AM3D14 probe) are not in the fleet-missing set, nothing to skip. No existing file replaced or deleted.

## 2. Workspace members
293 workspaces (root, `✏️s`, `🧰️framework`, `🌎️hub`) checked (`🗑️generated/aadd19-members.json`): **no member missing**; root `Cargo.toml` loads again.

## 3. Lock refresh
`cargo update --workspace --offline` then `cargo metadata --offline --locked` per workspace (toolchain/env of `eng13-test-ret.sh`): see `🗑️generated/aadd19-lock-results.tsv` (ok / refreshed / FAIL counts in the chat report).
- Pre-images: `🗑️generated/aadd19-<sha10 of dir>.lock.pre`, map in `aadd19-lock-pre-map.json`. Caveat: my first naming collided and overwrote pre-images. 66 are true captures; for the other 99 the lock is gitignored (`**/📦️packages/**/Cargo.lock`, generated) so no pre-image exists (marked `unavailable`). They are regenerable.
- FAIL (30): offline registry lacks crates (`jiff-tzdb-platform`, `portable-pty`, `lzma-rust2`, `rand 0.10.4`, `rangemap`, `arboard`, serde 1.0.230 pinned, ...). Needs network or crate vendoring; not fixable offline. Workspaces listed in the tsv.

## 4. TS/bun
`repo dependencies ensure` (`🗑️generated/aadd19-ensure.log`) reports no stale lock; it is reinstalling the owner generations `♻️mit-bestand`, `🎓️teaching`, `🏢️semio-tech` ("missing or incomplete") and waits on a fleet install. `dependencies lock` was not needed so far.
