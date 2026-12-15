# SPL: replica engine crate split (14 Dec 2026)

M = 🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica

## A. The limit
- Declared per crate in `Cargo.toml` under `[package.metadata.semio.rust-source-boundary]` (`maxSourceBytes = 262144`, `maxSourceFiles = 32`, `maxActiveLines = 4000`); enforced by the repo source-boundary check over the authored non-test Rust reached from the lib root via `mod`/`#[path]`. `crate-size.py <root> <Cargo.toml>` in this ticket reproduces the count.
- Engine before: 261954 of 262144. After: 196322 (25.1 percent headroom, 7 files).

## A. The split (domain seams, no re-export layers)
Two crates existed at HEAD as unregistered, unused copies (`🧱️engine-base`, `🚪️engine-gate`); they are now wired and the engine's own copies are deleted. Two crates are new.
- `M/🧱️engine-base` (semio-framework-replica-engine-base): Error, Kill, Settings, Known, `policy`, `wall`, plus `absolute`, `mtime_of`, `executable_of` (moved out of the engine root).
- `M/🚪️engine-gate` (-gate): the delete-breaker Gate (engine `🧯️gate` removed, was byte-equal to the crate apart from imports).
- `M/💽️engine-persist` (-persist, new): Loaded, StatePaths, load_state, Snapshot (fields pub), Saving, `to_state`. The engine keeps `💽️persist/🦀️.rs` with only `Replica::snapshot`/`save_state*`.
- `M/🛬️engine-follow` (-follow, new): the apply of the manifest to the worktree (put, link, remove, prune, stage_ahead, release_stale, restore_torn, apply_class/key, select_behind, Budget, Followed) over a trait `Follower` that exposes the replica fields an apply touches (accessors; `miss`, `want_blob`, `absorb_loose`, `edited_after_rebaseline` stay in the engine). The engine keeps `🛬️follow/🦀️.rs` (module `turn`): `impl Follower for Replica` and `Replica::follow_once/follow_within`.
- Importers updated directly: daemon (`🦀️.rs`, `📡️tiers`, tests), cli verbs verify, seed-join, identity, status facts; engine tests (`🧪️.rs` glue re-exports base and follow for the scenario file only). Cargo.toml (workspace members), Cargo.lock, `📋️build-owners.json`, the five consumer Cargo.toml files.
- Not a pure move: in follow every `replica.field` became `replica.field()`/`field_mut()`; six `files.insert(.., Known{ entry: manifest[..] ..})` sites became one `learn` helper (borrow rule), `stage_ahead` clones sha/bytes before mutating the apply state.

## B. Verification
FLIGHT 80 LANDED 07:05; one cargo at a time via `spl-run.sh` (logs in 🗑️generated/spl, removed after).
- check --tests: tiers, engine (+ gate/base/persist/follow as deps), daemon, apply: rc=0. FLY80 fixed three compile errors of the uncompiled split (stray `&` on iterators, hash dependency, borrow); I removed the unused imports.
- PRB Rust pieces (probation_put_verdict via tiers test; refuse_retired_puts and the two new scenarios inside the engine scenarios), SED Rust pieces (seed 3/0, attest 20/0, Replica::adopt scenarios inside engine): green.
- 3 runs each: tiers 24/0, apply 23/0, engine scenarios 139/0 (11 ignored), daemon --lib 44/0. All 12 green.
- TS: 🧭️rebaseline 11/0, ♻️retirement-lift 3/0, 🛰️snapshot-upgrade 6/0, 🟦️ replica 90/0.

## B. Failure fixed at its root (rebaseline edits)
Two engine scenarios (lifted-retirement resync, receive-only restart) failed since another lane's applied-stamp clause in `Replica::edited_after_rebaseline(path, target)` plus a new scenario (an edit before the marker on top of the applied head is kept). Coordinator decision, implemented: an edit before the marker on top of the applied row is kept and published when the applied row is still the fleet head (fast-forward, same as PRB base == head), and is set back with its bytes under lost/ when the head moved past the applied row. Rust already had that rule; the TS twin lacked it: new `editedAfterRebaselineV1` in 🛬️materialise/🟦️.ts (used by `rebasedCopyV1` and by the publish restore in replica 🟦️.ts). The old scenarios (2 Rust, 3 TS) never advanced the head; they now publish a.txt "two" from the mesh and expect it. New TS tests cover both branches.

## Not done
- No Rust twin test in tiers/fixtures for the rule (no schema or fixture expresses rebaseline edit verdicts).
- `Follower` trait has 26 accessors; a later refactor could group the apply fields into a struct owned by the follow crate.
- Install needs a flight: new crates (Cargo.toml, Cargo.lock, build-owners.json), importers, TS materialise/replica.

