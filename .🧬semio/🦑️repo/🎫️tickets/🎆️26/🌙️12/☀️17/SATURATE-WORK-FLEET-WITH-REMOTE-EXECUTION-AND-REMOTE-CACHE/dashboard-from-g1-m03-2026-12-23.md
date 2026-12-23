# Dashboard from g1-m03: what a stage needs (2026-12-23)

Copy (read only over `repo fleet mesh`, sha256 per file): `~/.local/share/semio/unpublished-edits-2026-12-23/g1-m03-dashboard-20261223T1859Z/` (`tree/`, `manifest.json`, `closure.json`, `classes.json`, `merge.json`, `outside-classes.json`, `crates.json`).

## Verdict

**The `🎛️dashboard` folder cannot be landed alone.** It sits on top of g1-m03's unpublished repo-tool work outside the folder. No stage was made: a partial one would not compile and the landing queue could pick it up.

## Completeness

Every path the web, gateway and dashboard crates name (transitively: 294 crates, 3918 paths) is in the copy, except:
- 4 test fixtures missing on g1-m03 **and** on live (string-token, own-recovery, ordering `🔣️.json`, receiving/work bank `🦀️.rs`)
- 2 test fixtures too large for `mesh read`, both present live (host-capacity and fleet-status fixtures)

## g1-m03 is still in use

The newest file there was written today 17:54 UTC; 14 files changed since the first copy (console gateway, mobile app, fleet schema).

## Inside `🎛️dashboard` (971 files)

| Class | Files | Decision |
|---|---|---|
| new on live | 513 | take as they are |
| differ, live unchanged since g1-m03's base | 121 | take g1-m03's |
| `🖥️terminal/🌐️labels/🦀️.rs` | 1 | three-way merge, clean, both sides kept |
| `🖥️terminal/📡️sessions/🦀️.rs` | 1 | **open**: 13 conflicts. Live is 1372 lines, g1-m03 304; its 40 added lines are mostly `pub` for a crate split |
| same | 335 | nothing |
| only on live (`🖥️terminal/📂️sources/🦀️.rs`, two `Cargo.lock`) | 3 | keep; but g1-m03's `🧱️core` no longer names `sources`, to be settled in the Rust slot |

The older 201-file copy showed 16 differing files; the whole folder shows 123.

## Outside the folder (named by the crates)

| Class | Files |
|---|---|
| both-uncommitted | 14 |
| g1-m03-edited | 510 |
| g1-m03-older | 52 |
| g1-m03-other-but-older-mtime | 20 |
| new | 304 |

`g1-m03-edited` = live equals a committed version and g1-m03 wrote later. Not yet checked for live having moved past g1-m03's base. `Cargo.toml`: add members only; g1-m03 lacks many newer hub members (pixels and others).

### New crates

Outside: `🔨️modules/🏃️process/🪓️termination/🧱️job-limit`, `🛍️products/🦑️repo/🔨️modules/⌨️cli/📇️commands`, `🛍️products/🦑️repo/🔨️modules/⌨️cli/🚥️outcome`, `🛍️products/🦑️repo/🔨️modules/📇️tree-index`, `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/🚪️removal-door`, `🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🚶️walk`

Dashboard: `🎛️console/⌨️terminal`, `🎛️console/🌐️web`, `🎛️console/📡️fleet`, `🎛️console/🖥️host`, `🎛️console/🗂️projects`, `🎛️console/🛂️gateway`, `🎛️console/🧠️kernel`, `🎛️console/🪟️view`, `🖥️terminal/🌊️flow`, `🖥️terminal/🏗️work/📥️read`, `🖥️terminal/🏗️work`, `🖥️terminal/🚧️blockers-view`

### Direct dependencies of the dashboard crates that differ

| Crate | State |
|---|---|
| `🔨️modules/🏃️process/🏗️build/🏠️machine-state` | 7 changed |
| `🔨️modules/🏃️process/🏗️build/📜️run-record` | 6 changed |
| `🔨️modules/🏃️process/🪓️termination` | 14 changed |
| `🔨️modules/🏃️process/🪪️agent-sessions` | 10 changed |
| `🔨️modules/📁️filesystem/🏷️file-claims` | 6 changed |
| `🔨️modules/📁️filesystem/📝️workspace` | 2 changed |
| `🔨️modules/🖱️ui/⌨️tui/📺️terminal` | 4 changed |
| `🔨️modules/🖱️ui/🎨️styling` | 1 changed |
| `🔨️modules/🗜️deflate` | 4 changed |
| `🔨️modules/🧬️schema/✅️validator` | 3 changed |
| `🛍️products/🦑️repo/🔨️modules/⌨️cli/📇️commands` | NEW |
| `🛍️products/🦑️repo/🔨️modules/⌨️cli/🚥️outcome` | NEW |
| `🛍️products/🦑️repo/🔨️modules/🌳️tree` | 1 changed |
| `🛍️products/🦑️repo/🔨️modules/🎫️tickets` | 13 changed |
| `🛍️products/🦑️repo/🔨️modules/🎯️goals` | 9 changed |
| `🛍️products/🦑️repo/🔨️modules/🏠️workspace` | 8 changed |
| `🛍️products/🦑️repo/🔨️modules/📐️model` | 7 changed |
| `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache/🛰️fleet/📡️http` | 8 changed |
| `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready` | 5 changed |
| `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/⌨️command` | 40 changed |
| `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🦀️rust` | 37 changed |
| `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗓️scheduler/⌨️command` | 11 changed |
| `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status/📥️readers` | 34 changed |
| `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🛫️prelaunch` | 6 changed |
| `🛍️products/🦑️repo/🔨️modules/📜️statutes` | 16 changed |
| `🛍️products/🦑️repo/🔨️modules/📝️todos` | 12 changed |
| `🛍️products/🦑️repo/🔨️modules/📡️events` | 13 changed |
| `🛍️products/🦑️repo/🔨️modules/🗂️codebase` | 18 changed |
| `🛍️products/🦑️repo/🔨️modules/🚧️blockers` | 13 changed |
| `🛍️products/🦑️repo/🔨️modules/🧑️contributors` | 6 changed |
| `🛍️products/🦑️repo/🔨️modules/🧩️providers` | 12 changed |

## Options

1. **Wave (recommended):** publish g1-m03's repo-tool work (dashboard plus the crates above) as one wave, merged by one owner with a Rust slot. It overlaps the saving of g1-m03's files by the recovery session, so one of the two should own it.
2. **Port:** adapt the console to live's crate APIs. Much more hand work, and g1-m03 diverges further.

Either way the command registration is in `🎛️dashboard/🦀️.rs` (`web`, `tui`, `cli` verbs, `console::run`); it needs the new `📖️texts` and outcome crate. `Cargo.lock` can only be written by a Cargo run in the slot.
