# NTB: why m12, m14, m20 sit in native 1/5 for 20+ minutes (fixed: native now adopts the fleet's green generation)

## Measured (fleet store, read only, 14 Dec 18:3x to 18:50)
- Native duration, from `origins/<o>/ready-timings.json` (last 40 runs per worker): g1-m14 has 40 native runs and not one `ok`: 20 runs of 264 to 1380 s, all `stage-failed` (exit 1) except one `interrupted` (SIGTERM, 1380 s, 14 Dec 09:36); last five 14 Dec: 1062, 795, 336, 379, 449 s. g1-m19: one ok, 2196 s (8 Dec). g1-m04: ok 720 s. m12 and m20 have no native row in their window; their live logs show the cargo build of `repo` at 1140 s and 560 to 1370 s into the attempt.
- Contrast: the stage `repo-mcp` (same `repo run repo-mcp:install`) on m12 finishes ok in 45 s when it adopts a green generation, and compiles nothing.
- Landings do not restart native by digest: the native stage digest covers only bootstrap schema, global.json and two launcher files. It restarts for other reasons: (1) m14/m12 attempts end with exit 75 (`repo run repo-mcp:install needs an implementation sealed from the current live tree ... status unstable`, promotion of ~4000 files per entry point, 7 to 70 s each, tree changed during capture by the lanes), (2) a stage after native refusing with a stale-launcher signature sends native again (`readyBootstrapRerunV1`), which after every landing that changes a contract file means a full compile, (3) supervisor restarts (the 09:36 SIGTERM).
- Evidence the build is redundant: green receipts in `v1/fleet/green/darwin-arm64` (25 since 13 Dec 04:36, flight 83 by g1-server 14 Dec 14:28 with the current contract digests) exist and were verified (digest, smoke). m20 (18:23), m14 (18:39) and m12 (18:40) each COMPILED and published their own receipt (`[green] generation 0abe1c72bb91 ... published` in m12's native log) instead of adopting the g1-server one.

## Root cause
`readyStageSourceEnvironmentV1` set `SEMIO_REPO_INSTALL_SOURCE=green` only for the stage with `installsBinary` (`repo-mcp`). The stage `native` runs the bootstrap, whose `repo_bootstrap` runs `repo run repo-mcp:install` itself, without that variable: it always compiled the live tree (`repo-release` build, 10 to 35 min on a 16 GB mini, 3 minis in parallel). The adoption machinery already existed (`🟢️green-generation`: receipt per host class, selection by contract digests, payload restored by content digest, every file checked against its receipt, smoke `--help`, publish only when staged, cancellation via `check()`, en/de texts); native just never used it.

## Done
- Schema first: `🛰️sidecar/🚦️ready/🧬️schema/🔣️.json` Stages: new `greenSource: true` on `native` and `repo-mcp` (separate from `installsBinary`, which keeps generation and supersede semantics). Stage digests are unchanged, so no worker restarts its stages because of this.
- `🟦️.ts`: `ReadyStageV1.greenSource`, `readyStageSourceEnvironmentV1` keyed by it, applied before the bootstrap/repo branch in `readyStageCommandV1` so the bootstrap's own install inherits it (docstring updated).
- Test first (red: `native` env undefined, `greenSource` missing), then green: the stage table, the env for native, none for `tools` or for `installsBinary` alone.
- Sidecar launcher-seed test fixed: root cause was real, `currentLauncherBinaryV1` accepted a bootstrap seed because it only checked the version; now `current && !seed` (a seed runs no native command). The docstring already promised that.
- Verified: `repo test-file` sidecar ready suite 72 pass 0 fail (was 71/1); binary-generation 4/0.

## Not done / answers
- "Newer landing aborts native needlessly when only non-native files changed": no. In-flight stage kills by code change look only at two semantics pointers (selected-exchange revision, observation stamp) plus the 15 min stale-waiting rule. The real abort sources are exit 75 (live-tree sealing unstable) and the stale-launcher resend. The exit 75 churn is a separate defect of `🏛️sealed/📤️promotion` (up to 13 sequential promotions on a tree 20 lanes edit); not changed here, a lane should bound it (retry after a quiet window and reuse the last stable snapshot).
- Fleet-fetch of the g1-server artifact is thereby the existing path; no new fetch protocol was built. Not run: a live worker (needs the INSTALL REQUEST and a sidecar restart); the three currently running compiles continue and will publish receipts; after the install the next native run adopts (`[green] installing the green generation ...`).
- A native adoption on a first-boot machine needs the seed launcher to run `repo run repo-mcp:install`; unchanged bootstrap path, not exercised.

## INSTALL REQUEST (NTB)
Ready sidecar: `🛰️sidecar/🚦️ready/🧬️schema/🔣️.json`, `🟦️.ts`, `🧪️tests/🟦️.ts`. TS only, no Rust rebuild. Each worker's sidecar must restart to pick it up; do not lift retirements for it.
