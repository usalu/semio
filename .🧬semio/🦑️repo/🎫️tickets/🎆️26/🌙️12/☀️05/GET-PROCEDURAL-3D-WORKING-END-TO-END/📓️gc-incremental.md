# Rust cache gc: bounded and reclaimable cargo incremental

## Incident, root cause

`repo cache gc --area=rust --reclaim=...` freed ~0 on a full 30 GiB image. Reproduced with `--dry-run`: the one lane (`p009905`) is held by a live compiler, so every stage skips it ("lane ... is in use", "lanes: 1 held").

- Native `reclaim` only removed sessions idle for an hour or superseded by a newer session of the same crate; the **newest session of every crate stayed forever**, so a lane that is compiled continuously grew without bound (8.7 GiB of a 26 GiB lane).
- `incrementalProfileBudgetBytes` (4 GiB) existed in the native policy but **nothing read it**.
- The TS collector (`collectIncrementalV1`) did bound a lane (4 GiB) but its `compilerActive` guard marked **every session of a compiling profile held**, which defeated the per-session rustc lock.
- The hard-watermark ladder of `repo cargo` (`compiler-temporaries, unit-hashes, idle-lanes, budget`) had no incremental stage at all.

## Rule (all lanes)

Safety unit is the session, not the lane: rustc locks `s-<stamp>-<id>.lock` for the whole compile and the collector re-takes it right before removal (held means skipped; `-working` and sessions younger than 10 min are never eligible).

1. **Lane budget** (`incrementalLaneBudgetBytes`, 4 GiB, renamed from the unused profile key): the least recently used unlocked sessions of a lane go until it fits. Applies to busy lanes too, so one lane cannot fill the image.
2. **Pressure / watermark**: unlocked sessions of lanes no live process holds (no lane claim, no restart hold, no compiler lock) go oldest first until the need is covered. Sessions of a held lane are never taken for pressure.
3. Reports freed (or, dry run, planned) bytes, per lane, en/de.

## Changes

Native (Rust):
- new `unit-hashes/🌱️incremental/🦀️.rs` (pure `plan`, `reclaim`, `reclaim_within`, `render`), wired as stage `incremental` in `stages()` (after unit hashes, before budget; runs even with need 0 for the lane budget), `Collection.incremental`, `collected_bytes`, `render_collection`.
- hard-watermark ladder in `🏗️build/⌨️command/🦀️cargo/🛤️session/🪝️hooks/🦀️.rs`: new step `incremental` between `unit-hashes` and `idle-lanes`.
- schema `🧬️schema/🔣️.json`: `incrementalLaneBudgetBytes`, stage `incremental`, messages `incremental`, `incrementalPlanned`, stage names (en/de).

TS (`repo cache gc` path, `⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/🌱️incremental`):
- sessions carry `busy` (compiler active in profile) separate from `held` (own lock); lane budget and idle-superseded apply to busy sessions, share budget and pressure only to non-busy; recheck of the profile guard only for pressure removals.
- Python oracle now also implements the lane budget and `busy` (it lacked the lane rule); schema `Session.busy`.

## Second gap: idle whole target directories (reserved default lane)

`repo cache gc --area=rust --reclaim=12GiB` freed 0 while the default lane `d` held 11 GiB of idle `build/`. Cause: `d` is a reserved lane (no pool trim or idle-lane retirement touches it) and the only stage that could take its units, the unit budget, needs units older than 24 h.

New last-resort stage `idle-targets` (`unit-hashes/🏜️idle-targets/🦀️.rs`): under a need, the `build`, `deps`, `.fingerprint`, `incremental` directories of whole idle profiles go, least recently used first, reserved default lane included. Never: a lane with live markers or pool claim or restart hold, a profile whose compiler lock or any unit lock is held, or anything changed within 30 min. Liveness is re-checked under the lane claim right before removal (the pool is not re-read there: it would count our own claim as held). Idleness is observed before the other stages run (they remove units and touch the very directories that decide it). Wired into `stages()` (after the stale-target stage, only for the rest of the need) and as the last step of the `repo cargo` hard-watermark ladder. Messages `idleTargets`, `idleTargetsPlanned`, policy `idleTargetDirectories`, stage name en/de.

Tests: `idle-targets.json` (6 vectors) + `🐍️idle_targets.py` oracle; Rust tests for oldest-first removal incl. default lane with young/held/compiling profiles untouched, and the `--reclaim` stage in `stages()`.

## Tests

- language-agnostic vectors: `unit-hashes/🧪️tests/🧫️fixtures/incremental.json` (+ independent SQLite oracle `🐍️incremental.py`); TS fixture `🌱️incremental/🧪️tests/🧫️fixtures/🔣️.json` (3 new vectors).
- Rust filesystem tests: lane never above budget and held-lock session never removed; pressure frees idle lane oldest first, nothing under a held lane, report names the freed bytes (planned == freed); stage order and byte accounting in `stages`.

## Results

- TS `🌱️incremental/🧪️tests/🟦️.ts` via `repo test-file`: 7 pass, 0 fail (vectors incl. 3 new ones agree with planner and Python/SQLite oracle).
- Python oracle `🐍️incremental.py` agrees with all 10 hand-authored vectors of `incremental.json`.
- Rust `repo cargo test -p semio-framework-repo-cargo-unit-hashes --lib` (under `repo capacity run --memory=1500`): 65 passed, 0 failed (after the second gap), including the new incremental and idle-target tests and the existing ladder/collection tests.

## Deployment

`repo run repo-mcp:install` was run after the tests so the native binary carries the Rust side.
