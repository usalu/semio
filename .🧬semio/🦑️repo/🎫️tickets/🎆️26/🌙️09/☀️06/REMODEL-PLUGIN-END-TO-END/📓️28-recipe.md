# 📓 28 recipe: how the 27 December release, candidate and install were produced

Read-only reconstruction. No build, install, lease or process was started. Sources: ticket scripts and logs, `~/.codex/sessions/2026/12/27/*.jsonl`, and the repo run records in `/Users/ueli/Documents/semio/.cache/f/runs/<id>/run.json`.

## How to read the evidence

- **Literal**: the exact text appears in a log, script or run record.
- **Inferred**: built from the script logic, not from a recorded invocation.
- Run records store only the first 200 characters of each command. Any environment assignments beyond that are lost. The Codex transcripts hold the full text of only some commands, and none of the 09:05 to 09:51 UTC release commands.
- The literal phrase `components describe` in the Codex transcripts is only in doc reads and code reads, not in an invocation. The only full describe invocations found are `repo run workspace:components ... -- describe remodel --profile release --facet browser --snapshot-sources` (13:22 UTC, live tree) and the `playground-component.sh` line 34 below.

## Variables

```sh
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END"
L="/Users/ueli/Documents/semio"
R="$HOME/.rb/rc-bdc1"
P="$HOME/.rb/pg"
SRC_BDC="$HOME/.l/3f08/c/bdc1dbcff86d"
SNAP_8FEE="$HOME/.rb/o/9832/c/8fee71f62341"
SNAP_870="$HOME/.rb/o/9832/c/870cd5940c91"
CORE_8FEE="d31ee5767553d4cd900ae257cf53bb448622d26b1c88b30a0d88e7cf834a5919"
PAGES="$HOME/Documents/remodel.semio-tech.com"
HELD_STORE="<value not recovered, see gaps>"
```

Paths checked to exist on 27 December at 23:58 CET: every script listed below, `🗑️generated/retained-release-launcher/{bun,repo}`, the candidate folder, `$SNAP_8FEE` and `$SNAP_870` (the 06:42 retry note), `$PAGES` (a git checkout with `.nojekyll`). The `$SRC_BDC` checkout and the `🧫️replay-census-relocation.json` fixture were also seen. Server `http://127.0.0.1:51619/` answered 200. Missing: `📜️folder-guest-probe.ts` at that path, but `folder-guest-probe.ts` exists at the ticket root, which is the path `release-build-1226.sh` line 48 uses.

## (a) Optimized component 8fee71 from R, 09:37 to 10:46 UTC

### a1. Retained source and build input R (done before 09:37, not re-run)

Literal from `📝️release-resume-custody.md` and `📓️retained-release-source-2026-12-27.md`: R is derived from the managed checkout `$SRC_BDC` (digest bdc1dbcf…). The script `🐍️prepare-retained-remodel-release.py` builds it. It takes the source and a destination; the source must have `.snapshot.json` with the bdc1 digest, the destination must be `~/.rb/rc-bdc1`, and it must run with the live tree as the current directory (line 52 reads `Path.cwd()/new_census`).

```sh
cd "$L" && python3 -I "$T/🐍️prepare-retained-remodel-release.py" "$SRC_BDC" "$R"
```

Inferred, not re-run, because `$R` already exists. The script refuses an existing destination.

### a2. Private launcher

Literal files: `$T/🗑️generated/retained-release-launcher/bun` (sh shim, 2,305 bytes) and `$T/🗑️generated/retained-release-launcher/repo` (Mach-O arm64, 460,512 bytes, sha256 `aca2df803855a168c74dad1b3874e53bc3147c2c011e1d54f83deaa1abad4b83`). Both date from 04:52. The shim reads `SEMIO_TOOL_REPO` and `SEMIO_WORKSPACE_ROOT`, and calls `"$SEMIO_TOOL_REPO" tools exec --light bun -- "$@"` when that binary is executable.

```sh
export SEMIO_TOOL_REPO="$T/🗑️generated/retained-release-launcher/repo"
export SEMIO_WORKSPACE_ROOT="$R"
export PATH="$T/🗑️generated/retained-release-launcher:$PATH"
```

Caveat: `playground-component.sh` line 11 calls the absolute runtime `$bun` path, so the shim is bypassed for the describe itself. It is used only for nested `bun` calls that resolve through PATH.

### a3. Component build (describe + optimizer), in R

Literal, `🐍️playground-component.sh` line 34:

```
"$bun" ./📜️script.ts components describe remodel --profile release --facet browser "$@"
```

`"$@"` is `--snapshot-root <dir>` when `SEMIO_PLAYGROUND_SNAPSHOT_ROOT` is set, else `--snapshot-sources` (lines 25-29). Lines 15-16 copy the live sources only when `SEMIO_PLAYGROUND_REFRESH` is not `off`, and then run `playground-crates.py`. `cd "$copy"` is line 17. Line 37 runs `playground-stop.sh` only when the copy is `~/.rb/pg`, so it is skipped for R.

Inferred invocation for R with the existing sealed 8fee71 snapshot (the "snapshot root option for a retry"):

```sh
cd "$R"
export SEMIO_LANGUAGE=en SEMIO_PLAYGROUND_COPY="$R" SEMIO_PLAYGROUND_REFRESH=off SEMIO_PLAYGROUND_MODE=release
export SEMIO_PLAYGROUND_SNAPSHOT_ROOT="$SNAP_8FEE" SEMIO_LAND_CACHE="$HELD_STORE"
/usr/bin/lockf -k "$T/🗑️generated/remodel-turn.lock" /usr/bin/lockf -k "$T/🗑️generated/build.lock" \
  repo capacity run --memory=2560 --cpu=2 -- sh "$T/🐍️playground-component.sh"
```

- `SEMIO_PLAYGROUND_SNAPSHOT_ROOT=$SNAP_870` is the retry option for the earlier 870cd5 cut (06:42). For 8fee71 use `$SNAP_8FEE`.
- The lockf wrapper follows `🐍️release-warm-after-emitter-race.sh` lines 9-10. It is inferred, not literal.
- The memory and CPU values are inferred: the 09:xx capacity runs used 1,536 to 2,560 MB and cpu 1, and the warm script uses 1,024 MB and cpu 2.
- `SEMIO_LAND_CACHE` is required by the warm script. Its value was not recovered.

Warning: `🐍️release-warm-after-emitter-race.sh` hard-codes `copy="$HOME/.rb/pg"` (line 13), so it cannot target R as stored. It also requires `SEMIO_PLAYGROUND_SNAPSHOT_ROOT` and `SEMIO_LAND_CACHE` and an emitter-failure log. Its sequence is: check the log for "Actual retained compiler origin or unchanged receipt differs", archive the log to `🗑️generated/release-1226/component-build-ordinary-emitter.log.gz`, run `release-emitter-pin.py --apply`, then run `playground-component.sh`.

### a4. Optimizer step

Literal: the optimizer runs inside the same `components describe` driver under `/Volumes/SemioBuild/state/b/r/m/components/stages/optimize`. The 09:04 check reads its free space. Its host reservation is 5,337 MB (retained source doc, 08:22 and 09:11 entries). No separate optimizer command was recovered. The result is recorded in `🗑️generated/release-1226/` as `final-released-8fee71`, and the 10:46 publication is recorded in the retained-source doc with core `d31ee5767553d4cd900ae257cf53bb448622d26b1c88b30a0d88e7cf834a5919`, 102,446,123 bytes. A later run, `20261227T123326493Z-3881-1bgpi8` (12:33), prints the same core.

### a5. Logs of the attempt

- `🗑️generated/release-1226/retained-head-cleanup-native-0937.log` (169 lines, last write 09:40 UTC): snapshot `8fee71f62341` captured (200,656 files, 1,895 MiB), then `Descriptor emitter is stale ... rebuilding it first`, then `LaneGrowthRefusedV1` for lane `qc7c7da`. The stack trace paths are `/Users/ueli/.rb/rc-bdc1/...`, which shows R was the workspace root.

## (b) Web candidate `candidate-1227-native-8fee71-transfer-progress`

Literal bundle log: `🗑️generated/release-1226/packed-pages-8fee71-transfer-progress-1233.log`. It starts with run `20261227T123326493Z-3881-1bgpi8` at 12:33:26 UTC and ends with exit 0. Its text includes `Examples picker already matches`, `alreadyApplied` for `~/.rb/pg`, `Bundling the Pages site`, `1196 files, 105.9 MB`, and `d31ee576…` as the native core.

The run's `run.json` command is truncated to `repo capacity run --memory=2048 -- repo tools exec --light bun -- …/📜️releas…`, so this run is a `release-browser-pack.ts` step, not `release-build-1226.sh`. Treat the `--bundle-only` wrapper below as the documented route, not a confirmed literal.

Documented route, `🐍️release-build-1226.sh --bundle-only` (lines 8-13 require `SEMIO_REMODEL_NATIVE_SOURCE_ROOT`):

```sh
export SEMIO_REMODEL_NATIVE_SOURCE_ROOT="$SNAP_8FEE"
export SEMIO_REMODEL_CANDIDATE_DIR="$T/🗑️generated/candidate-1227-native-8fee71-transfer-progress"
export SEMIO_REMODEL_SITE_OUTPUT="$T/🗑️generated/site-1227-transfer-progress"
export SEMIO_REMODEL_OPENING_PROGRESS=1 SEMIO_REMODEL_EXPLICIT_IMPORT_PROGRESS=1
repo capacity run --memory=2048 -- sh "$T/🐍️release-build-1226.sh" --bundle-only
```

- `--bundle-only` skips native compilation, holds the locks, and hard-codes the web workspace to `~/.rb/pg`. It applies the web overlays to `~/.rb/pg` before `site-build.sh`.
- `site-build.sh` lines 12-14 switch Vite to `📜️vite-opening-progress-config.mjs` when either flag is `1`. That config loads `📜️pinned-import-progress-overlay.mjs` and `📜️pinned-opening-progress-overlay.mjs`. The flags are inferred from the candidate name; the log does not show them.
- The steps then run `shard-worker-regen.ts`, `build --no-bundle`, `release-browser-pack.ts`, and `audit-remodel-pages.ts` plus `release-shard-worker-activation.mjs` when `SEMIO_REMODEL_MANIFEST_SOURCE_SHA256` is set, and finally `site-publish.py` into the candidate.
- `site-build.sh` line 15 is the Vite call: `repo tools exec --cwd="$dev" bun -- --bun x vite build --configLoader native --base ./ --emptyOutDir --outDir "$SEMIO_REMODEL_SITE_OUTPUT" --mode release --config "$config"`, with `SEMIO_STATIC_SITE=1`, `SEMIO_PLUGIN=remodel` and `SEMIO_RENDERER=react`. The `SEMIO_VITE_CACHE_DIRECTORY` value is `/Volumes/SemioBuild/state/b/p/m/vite-static`.

Result: the candidate exists with `index.html` 11,580 bytes and `🧾️packed.json` 1,229 bytes (13:33). `packed.json` lists the core `d31ee576…`, 102,446,123 bytes, gzip encoding, 26,579,872 encoded bytes.

Local server: the candidate is served on `http://127.0.0.1:51619/`. Its origin was not started by any recovered run record.

## (c) Verification run

Literal script `🐍️release-verify-1226.sh`. Its outputs go under `SEMIO_REMODEL_VERIFY_DIR` (default `🗑️generated/release-1226/verified`), which already contains older runs from 26 December and no `asset-audit.json` or `release-passed.json` at the top level. No verification run for `transfer-progress` was recovered.

```sh
export SEMIO_REMODEL_CANDIDATE_DIR="$T/🗑️generated/candidate-1227-native-8fee71-transfer-progress"
export SEMIO_REMODEL_VERIFY_DIR="$T/🗑️generated/release-1226/verified-transfer-progress"
export SEMIO_REMODEL_EXPECTED_CORE_SHA256="$CORE_8FEE"
export SEMIO_REMODEL_NATIVE_MODULES=/Volumes/SemioBuild/state/b/p/m/browser/release/modules
repo capacity run --memory=3072 -- sh "$T/🐍️release-verify-1226.sh"
```

- The script takes its own lock (line 11). It runs `audit-remodel-pages.ts` (line 26), serves the candidate with `pages-server.mjs`, and runs `journey.mjs` in groups `canonical`, `webkit`, `reopen`, `webkit-reopen`, `shell`, `samples`, `documents`, `media`, `recovery`, `video`, `reconstruct`. Firefox runs only if `SEMIO_REMODEL_FIREFOX_EXECUTABLE` is set.
- Only if every group passed does it re-audit, `cmp` the audit, and write the marker `release-passed.json` (lines 67-81).
- Run `repo capacity run --memory=3072 -- sh …/release-verify-1226.sh` at 09:20 UTC ended with exit 130 (cancelled). No completed transfer-progress verification run was found.

## (d) Installation into `~/Documents/remodel.semio-tech.com`

Literal: `📜️install-remodel-pages.ts` (usage at line 12). Runs with `repo tools exec --light bun --`. Dry-run runs exist on 27 December at 03:14, 03:16, 03:24, 03:27, 10:59, 11:43, 12:38 and 14:12 UTC. Their results were `{"add":38|39,"replace":8|10,"remove":14,"unchanged":1148|1146,"dryRun":true}`. The 14:12 result is `pages-install-preview-transfer-progress-1412.log`. The 03:17 run was a real (non-dry-run) attempt and failed with `ENOENT … release-passed.json`, the marker check at installer line 25. The full argument list is truncated in `run.json`. The reconstructed form is:

Dry run:
```sh
repo tools exec --light bun -- "$T/📜️install-remodel-pages.ts" \
  "$T/🗑️generated/candidate-1227-native-8fee71-transfer-progress" \
  "$PAGES" \
  "$T/🗑️generated/release-1226/verified-transfer-progress/asset-audit.json" \
  --dry-run
```

Real install (coordinator only; `$PAGES` is a git checkout the coordinator writes):
```sh
repo tools exec --light bun -- "$T/📜️install-remodel-pages.ts" \
  "$T/🗑️generated/candidate-1227-native-8fee71-transfer-progress" \
  "$PAGES" \
  "$T/🗑️generated/release-1226/verified-transfer-progress/asset-audit.json"
```

Checks in the installer: the source must lie under `🗑️generated`, the checkout's basename must be `remodel.semio-tech.com`, the checkout must not be inside the source (lines 15-22); outside dry run it requires `release-passed.json` beside the audit with `auditSha256` equal to the audit file's sha256 and `coreSha256` equal to the audit's core (lines 24-31).

Marker file: `release-passed.json` in the same folder as `asset-audit.json`, content `{"coreSha256": "<core>", "auditSha256": "<sha256 of asset-audit.json>"}`. The verify script writes it (line 80) only after all groups pass. It is deleted at the start of every verify run (line 22). Currently absent in `final-released-8fee71`, and none exists for `transfer-progress`.

## Refusals hit on 27 December and how each was passed

| time (UTC) | refusal | how it was passed |
|---|---|---|
| 03:22 | `rg` is not a registered tool (`repo tools exec --light rg`) | replaced by `python` file reads |
| 04:04 | `repo capacity run` for `journey.mjs` exit 130 (SIGINT) | rerun at 04:05 |
| 09:04-09:29 | several runs exit 130 (SIGINT / SIGTERM "Sender unknown") | reruns; the cancelling sender is not identified |
| 09:12 | `Duplicate Cargo workspace members[20]` (describe, live tree) | not passed in that run |
| 09:16 | `release-build-1226.sh --bundle-only` exit 1 | retried 09:17, exit 0 |
| 09:34, 09:48 | `Descriptor emitter prerequisite build failed` (lane growth / "source lacks its actual tracked compiler input") | not recorded as passed |
| 09:37-09:40 | `LaneGrowthRefusedV1`: 7.5 GiB free on the image, 1.7 GiB needed (`retained-head-cleanup-native-0937.log`) | not recorded how; the 10:46 publication succeeded later |
| 10:31 | `[disk] refused: 7.27 GiB free, build needs 13.5 GiB`, "a person has to free space" | not recorded; `repo cache gc --dry-run` at 10:40 only |
| 10:46 | `release-build-1226.sh --bundle-only` exit 1, `[disk] 9.73 GiB free ... waiting for the disk reclaim` | the optimizer published at 10:46 per the retained-source doc; reclaim mechanism not recorded |
| 12:43-12:52 | `bun test` of `browser-bundle/.../packed` exit 1, then passed | rerun |
| 14:17, 14:24 | `authored-core-route.test.mjs` and `local-recovery.test.ts` exit 1, then passed | rerun |
| 14:24, 14:27 | `site-journey-verdict.test.mjs` exit 1, then passed | rerun |
| 14:41 | `large-ar…` test exit 1, passed at 14:42 | rerun |
| doc, first full verification | headless browser killed by the memory warden at 175.7 s (1,385 MB observed, 1,024 MB granted) | the retained-source doc says the reconstruction was rerun in a fresh context |

Passing a refusal means only what the run records show. Where none is recorded, the cell says so.

## Gaps and unverified points

1. The full environment of the 09:05-10:46 release runs is not recoverable. `run.json` stores 200 characters and the transcripts stop at 09:04 for capacity runs.
2. `SEMIO_LAND_CACHE` value (the "held checkout store") was not found.
3. The `--bundle-only` env flags `SEMIO_REMODEL_OPENING_PROGRESS` and `SEMIO_REMODEL_EXPLICIT_IMPORT_PROGRESS` are inferred from the candidate name.
4. Run `3881` at 12:33 is a `release-browser-pack.ts` step, not `release-build-1226.sh` (its truncated command starts with `…/📜️releas`).
5. No transfer-progress verification run and no real install run were found. The only dry runs for the current candidate are the 14:12 run, whose audit argument is not recoverable.
6. The mechanism that freed disk space before the 10:46 publication was not recorded.
7. `T/🗑️generated/native-turn.lock` does not exist yet; `lockf -k` creates it.
8. `T/📜️folder-guest-probe.ts` does not exist; the ticket-root `folder-guest-probe.ts` does.
