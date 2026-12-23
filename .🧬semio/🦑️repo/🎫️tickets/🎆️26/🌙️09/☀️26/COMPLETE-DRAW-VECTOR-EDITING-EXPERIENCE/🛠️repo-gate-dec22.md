# 🛠️ Repo gate on g1-m10, 2026-12-22

## Install (`repo run repo-mcp:install`)
- The run of 15:59 UTC (`dfho65`) printed `cli-release.kept verdict wait`: an automatic source (readiness supervisor, `SEMIO_REPO_INSTALL_SOURCE=green`) never compiles on a fleet worker without a fitting group-server release, so no release receipt existed. An explicit install has no source and compiles locally; no promoted native release can be adopted (the record carries no release members).
- 16:03 UTC (`oh7lsf`): `capacity.cargo-orchestration-grant why=gone` right after an 11 s queue wait. Only occurrence among 24 admissions; cause not yet proven.
- 16:11–16:25 UTC: exit 75, promotion busy (contention with other local runs).
- 16:26 UTC (`1s78ry`): `Original resource loan deadline exhausted` about 30 s into the nested build child (fault `10d7d32a`). The loan is not yet identified: the message named no window. Change: the expiry now names the expired window, its command and how long it was held (`…/📥️invocation/🏃️process/🟦️.ts`, test `⏳️admission`).

## test-file (every run that reads a source snapshot)
- Exit 1 before any test: `No sealed partition group … source-foreign`.
- Cause: the snapshot root `~/.l/3f08/s/repo-4` links `.🧬semio` to the live checkout, so snapshot and live tree shared `current.json` and `partition.sqlite`. Live promotions replaced the pointer the snapshot run had just written; every group then named the other source root. Among 40 recent test-file runs exactly the snapshot-reading ones show it.
- Change: a declared snapshot root keeps its own store (`implementation/source/<key>`), `sealedStoreDirectoryV1` is the one place that says where (`🏛️sealed/🟦️.ts`, `🔀️partition/📌️retention`, `📤️promotion`). The identity check is unchanged.

## Memory
- The coordinator saw `repo test-file …⏳️admission` (pid 17361) at 9102 MB against 2048 MB reserved around 17:33 local (pressure warn, 5.2 GB swap). Possible cause of stalls during promotion / strict parse; not yet measured by me.

## Later the same day
- Run `7r2hfc`: blocked before the snapshot's compile by the missing member `🔲️pixels/🪄️materialize` (delivery delay; the coordinator fetched it through the mesh). Change: the release build now waits for members the manifest names and names them, EN/DE (`awaitWorkspaceMembersV1` in `🔒️lock-settle`, test `member-wait.test.ts`, caller in `💻️client/🔌️mcp/🔨️build/📦️release`).
- Run `install-4`: E0432, `finding_text_maximum` imported from the journal crate by `delete-breaker`, `durable` and `module-hold` but defined in the engine's faults. Change: moved into `📒️journal/🚧️faults`, engine faults imports it.
- Replica slowness (read-only look, `sample 1006`): the daemon is one loop and sat in one publish pass, hashing and storing blobs one by one on the NFS store, so incoming files waited. Details and fix: `🛰️fleet-no-cut-dec22.md`.

## Stale compiled crates across snapshot roots (blocker g1-m10-700)
- Cargo reused an rlib as fresh after a source changed: dep-info named the earlier per-snapshot root. Change: `announcedSnapshotRebaseV1` (`🏗️native-build/🔀️snapshot-rebase`) re-points dep-info at the current tree before every cargo spawn, drops units it cannot re-point, and prints the counts.
- The release preflight runs `cargo check --keep-going`, so one run reports every failing crate.

## Outcome
- Install: `install-8` EXIT=0 (generation `7b18a53b35d4`). `repo_dispatch` passed on the broker's retry.
- `repo cargo` form that works: `repo cargo --store=shared --configuration=prototype [--parallelism=1] -- check … --manifest-path <draw>/Cargo.toml`. `repo cargo` settles the Cargo lock itself; `repo dependencies lock` covers only the JavaScript store.
- The framework here was hours behind the fleet; missing and outdated files were fetched (`fetch-missing-rust.py`, `catch-up.py`). One framework fix: E0507 in `🏪️store/…/📬️store-owners-batch-fold-and-history`.
- Draw libraries: repair rounds `check-11` … `check-19` went down to the last library (`drawing-editor`).
- Capacity: `--parallelism=1` lowers the cargo request from 1920 MB to 1136 MB.

## Libraries, guest build and source boundary (Dec 23)

- Native libraries: 28 of 29 draw crates passed (`check-22.log`); the root crate `semio-s-artifact-draw-drawing` is still unchecked (memory growth 4325 MB refused).
- guest-1 cancelled (143), guest-2 "Original parent Script process invocation required", guest-3 stale snapshot root (E0432), guest-4 stale `🌎️hub/Cargo.toml`, guest-6 `EXIT=1 03:17:50`.
- guest-6 built the describe tool, then refused the draw guest: `process.source.boundary-exceeded semio-s-artifact-draw-drawing-editor bytes 262892 > 262144`. Estimated full closures over the limit: editor-tool 361832, editor 350307, model 342285, scene 287783. Policy: `📚️library/⚡️caching/🔣️policy.json` `storage.sourceBoundary`. Open decision: split the crates or add a unit limit.
- Catch-up: 102 manifests taken and kept; five conflicting `Cargo.toml` compared, nothing of ours missing; paint restored. A conflict is never overwritten; a changed group is taken whole or not at all.
- Replica queue: loop turns of 1.5 to 17 minutes spent in `publish` (`~/Library/Logs/semio-fleet-replica.log`).
- Prepared, not started: `replica-tests.sh`, then `draw-test-targets.sh`.
- Live locks of main, draw and hub need an update; leave them until the replica queue moves.
