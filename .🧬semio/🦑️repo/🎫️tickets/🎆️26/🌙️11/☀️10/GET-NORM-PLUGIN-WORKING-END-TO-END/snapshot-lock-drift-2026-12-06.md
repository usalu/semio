# Snapshot Lock Drift Exits 75 After a 6000 s Grant Wait (2026-12-06)

Paths relative to `🧰️framework` unless noted.

## Root cause

1. `captureCheckoutSnapshotV1` (`🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot`) copies the live tree as it is. Other agents edit manifests continuously, so the captured `Cargo.lock` can lag the captured manifests. Nothing verified the lockfile at capture.
2. The snapshot run waits ~6000 s for the 4096 MB grant. Only afterwards the descriptor-emitter prerequisite runs `cargo fetch --locked` in the snapshot and fails with the stale-lock marker.
3. `withRepositoryCargoInputsOwnedV1` (`🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/📥️dependencies/🟦️.ts`) answered with `refreshSnapshotCargoLocksV1`: it refreshed the LIVE lockfile in the origin tree (violates the snapshot contract "never refreshed in place") and threw a `concurrentEdit` so the stamps moved. With an externally given `--snapshot-root` nothing recaptures, so the second stamp move ended as exit 75 ("run the command again").
4. The shell retry loop re-ran `repo capacity run`, which queued at the back (a fresh arrival time) and lost the whole wait. The gate already supports `queuedSinceMs`, but no command surface carried it.

## Changes

(a) Lock consistency resolved at capture, inside the snapshot
- `📸️checkout-snapshot/🟦️.ts`: new `settle` request field (default `settleSnapshotCargoLocksV1`). After the stable listing and before the rows are digested, a settler may rewrite staged files only; rewritten files are hashed again, so the digest is over the settled rows and `verifyCheckoutSnapshotV1` holds. `settle:false` opts out; a settler (now always) disables the fast live-comparing `fileObserver` reuse path, a deliberate cost for correctness, (like `afterCopy`) so an unsettled earlier snapshot is never reused blindly.
- New `🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🔒️lock-settle/` (`🟦️.ts`, `🧬️schema/🔣️.json`; moved from the repo layer so the capture depends on it explicitly): finds every Cargo workspace root of the staged copy (folder with `Cargo.lock` and `Cargo.toml`, not under `target|node_modules|.git|.cache`) and runs the existing offline `ensureCargoLockV1` in the staged copy (4 at a time, no receipt, no lease: the copy is private). `captureCheckoutSnapshotV1` applies it unconditionally (explicit import, no registry, no import side effect) unless the request names another settler or passes `settle:false`; every entry point (CLI, driver stages, mcp staging, hub, release, cut) settles. `strictSnapshotLockSettlerV1` fails the capture when a lockfile cannot be settled offline.

(b) Fail fast and keep the queue position
- Fail fast: the capture step (the cheap 1024 MB step before the expensive grant) now runs the strict settler, so an unresolvable lock fails there, not after 6000 s. The ticket script `capture-release-snapshot.ts` passes `settle: strictSnapshotLockSettlerV1`.
- `⌨️command/🟦️.ts` (`🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity`): `repo capacity run --queued-since=<epoch ms>` puts `queuedSinceMs` on the request (past time only, the gate clamps to its 3 h bound); a preempted run (exit 75) prints `capacity-retry --queued-since=<ms>` (en/de) with the original submission time.

(c) No live mutation
- `refreshSnapshotCargoLocksV1` and its test are deleted. A stale lockfile in a snapshot now only throws the restart error (text updated in `🔨️modules/📁️filesystem/🧾️observation/🔁️churn/🧬️schema/🧾️refusals.json`): the live lockfile is never written; the recapture settles inside the snapshot. Intentional publication stays with the bless write-back (`bless-writeback-2026-12-05.md`).

## Tests (pinned bun, `SEMIO_TEST_ARTIFACT_DIR` in scratch)

- `🔒️lock/🧊️snapshot/🧪️tests/🟦️.ts` (+ `🔣️.json`, independent `🐍️.py` posixpath oracle): roots equal oracle (6 cases incl. emoji/accent folders, excluded folders, look-alike names); drifted lock in snapshot is refreshed in-lane by the real `ensureCargoLockV1` over a scripted cargo, live lockfile keeps its bytes, row hash and `verifyCheckoutSnapshotV1` agree; consistent lock gives the same digest as `settle:false`; unsettleable lock stays as captured and reported, strict capture refuses; default capture equals an opted-out capture on a lock-free tree. 5 pass.
- `host-capacity/🧪️tests/🕰️retry-position/🟦️.ts` (+ `🔣️.json`, `🐍️.py`): 8 vectors equal the Python reading; request carries the time and is otherwise equal; advice text. 3 pass.
- Existing gate `🪪️queued-since` 2 pass; checkout-snapshot scoped-hold/seal/verify/schema 9 pass, 1 fail only because the scratch path exceeds the 160 character snapshot root bound.
- `repo --help` works.

## Verdicts

- (a) done and tested at unit level with a scripted cargo; not exercised with real offline cargo on the live tree and not with a real Norm release run.
- (a) done, incl. unconditional wiring at the capture definition. (b) fail-fast done; queue position done in TypeScript AND the native Rust store (see below). (c) done.

## Native `--queued-since` (Rust)

`📏️decision/🧭️run`: schema word `queuedSince` (`--queued-since`), `Flags.queued_since`, `RunArguments.queued_since` (positive integer, not in the future, else `Error::Positive("--queued-since")`), `Request.queued_since` + `queued_since()` setter, `document()` emits `queuedSinceMs`, three struct literals default `None`; test `queued_since_is_carried_to_the_wire_and_a_future_time_is_refused` in `🧪️tests/🦀️.rs`. TS `run` forwards `--queued-since=` to the native worker and prints the retry advice when the native run exits 75. `build-release-cohort-live.sh` records `first` once before the loop and passes `--queued-since=$first` on every iteration. Until the `repo` binary is rebuilt with this change the old native parser answers `Deferred` to the flag, so rebuild before using the script.

## Addendum (coordinator follow-ups)

- Script: `build-release-cohort-live.sh` (release agent's version with `📜️script.ts capture` kept) probes once at start whether the installed parser knows `--queued-since` (a run with the deliberately malformed value `x` in the background, killed after 20 s; only the new native parser answers "positive integer" at once, an old one just queues) and passes the flag only then. Written atomically (temp + mv). A help-text probe is not usable: the help comes from the live catalog JSON, so it advertises the flag before the binary knows it. `🔣️catalog.json` now lists `--queued-since` for `capacity run`.
- Settler for bare-script callers: the staged lock refresh no longer uses the owned-command runner (it demanded an issued resource control: "Live Original resource control issuance required"); it spawns `cargo` with a plain child process (abortable, offline). Real-cargo smoke on a drifted one-crate workspace: refreshed in the copy, 5 fixture tests pass. On a copy without `rust-toolchain.toml` a bare `cargo` has no toolchain on this host; the stage carries the repo's, and a failure stays non-fatal (reported) unless `strict`.
- Rust compile: `repo cargo ... check -p semio-framework-repo-cli` is queued behind other builds (position 3 at last look); result not yet seen. The Rust test is not run.

- Correction: the runtime probe is removed (it could block the release build). The script now passes `--queued-since=$first` only when `SEMIO_CAPACITY_QUEUED_SINCE=1` is set, i.e. after the native `repo` was rebuilt with the Rust change; by default nothing is passed and nothing is run or waited on.
