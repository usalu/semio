# EN 1998 land blockers: findings 2026-12-07

Context: landing the EN 1998 model carve (`en1998-model-carve-2026-12-06.md`). The carve itself compiled nowhere yet; every blocker below sits in the land and dependency tooling.

## 1 Stale locks in the stage (not a registry problem)

- The yanked `pin-project-lite 0.2.17` came from the stage, not from the repo. `stage3` held copies of the live `Cargo.lock` files taken before the live locks moved to 0.2.19; the textual carve edit was applied on top of those copies.
- Same cause for the land check refusals "Stale base: ... Cargo.lock changed in the live tree since it was staged" (hub, build-owners, en1998, fixture-sweep): the checkout bases age while the host is busy.
- Fix: the carve edit to each lock is the minimum the carve needs (the model's dependency list plus six new package blocks, inserted in name order) and is applied by `en1998-carve/apply.py` to the live file read at that moment. `en1998-carve/restage.sh` now deletes the stage, checks out the live files again and re-applies the edit; the pipeline calls it immediately before every land check and before `repo land`, so no lock copy lives longer than one check.

## 2 Offline registry gap (geo, fast-srgb8, axum, vello, serde 1.0.228)

Root cause chain, in order of discovery:

1. The tool text says "Run `repo run workspace:deps-cargo` once with network access".
2. `repo run workspace:deps-cargo` did nothing: it ended `rc=0` with no output. Its first step, the import gate of the command implementation (`⚡️caching/🚧️import-gate`), refused with "`🚦️ready/🟦️.ts` imports `🩺️doctor/🔎️probes/💾️storage/🟦️.ts`, which is not there", and the command still exits 0 (a second defect: a refused import gate should exit non-zero). So no workspace was ever fetched.
3. The refusal was false. `ready/🟦️.ts` contains no such import. The gate walks the closure through `nxBuildEngineClosureOfV1`, which answers a file's references from a per-user memo (`~/Library/Caches/semio/nx-engine-references/<root hash>.json`) keyed by the file stamp (dev:ino:size:mtimeNs). For this file the memo recorded text digest `783065ea...` for the current stamp while the file's real digest is `90c21b98...`; it listed two doctor imports that an older version of the file had. A same-size rewrite that keeps inode and mtime (the replica copy does this) defeats a stamp-only key.
4. Fix applied: removed the one poisoned memo file of this checkout (a pure cache; it is rebuilt from the sources). `nxBuildEngineClosureV1()` then returns 3588 files without a refusal.
5. `repo run workspace:deps-cargo` now has to run for real; it drives `🏗️native/📜️script.ts sync cargo`, which runs a fetch for each workspace returned by `discoverCargoWorkspaces` (241 workspaces). Calling that script directly is refused (it needs the parent script invocation), so the `repo run` target is the only entry.

Remaining gap to check after the sync: 42 workspaces that own a `Cargo.lock` are not returned by `discoverCargoWorkspaces` (for example every `🏭️bridge` workspace under `✏️s/🔌️plugins/*`, plus `🏗️fem/⚙️engine/🧱️material`, `📍node`, `🗄️stdio/...`). If a crate they alone need is missing, discovery must be extended; hub and fixture-sweep are in the discovered set, so their `geo` and `fast-srgb8` gaps were purely the sync not having run.

Suggested follow-ups for the tooling owners (not done here): make the import gate exit non-zero on refusal; make the references memo verify the text digest (or include the content digest in the stamp) before trusting a stamp.

## 3 Exit 137 of the land check

- `.cache/f/ready/kills.log` has no entry for the run, so the warden did not kill it.
- `.cache/f/sidecars/compile-health.log` at 07:43:27Z: "ready: event loop stalled for 3074018 ms" (about 51 minutes) and "the readiness supervisor's event loop stood still for 3075 s ... the launcher asks it to hand its work back (SIGTERM), then ends it", followed by worker reconnects and "memory admission waited for 10 min". The whole host stood still for 51 minutes (sleep or memory thrash), and the processes of that period were ended on wake-up; the land check was one of them.
- Avoidance: the pipeline now runs under `caffeinate -ims` (no idle or system sleep while it runs) and treats 137 as retryable like a capacity timeout.

## 4 Land check history

Earlier gate failures that were not defects of the carve: overlay path escape in the Rust gate (fixed and promoted, `cargoManifestRelativeV1`), "files changed while it ran", capacity timeouts, the lane-pool queue crash (fixed by the coordinator), and the limits gate's 200 lock complaints (assumed to come from lock copies that were not produced by cargo; to be re-read once the locked checks pass).

Status of the final run is in `🗑️generated/en1998-carve/pipeline.log`.
