# Connected Release Prep (read-only audit, 2026-12-06 08:30)

Scope: `connected-pdf-owner.ts`, `probe-connected-pdf-peers.ts`, their imports, and the inputs they read. No source file edited, no build run.

## Verdict

The connected run cannot start as written. Two blockers exist: the activation root it reads is missing, and the component proof it checks was made for an older build. The r35 command also has path bugs. The r46 browser build is still running.

## 1. Inputs and where they live

Env vars read by `connected-pdf-owner.ts`:

| Input | Required | Source | State |
|---|---|---|---|
| `PDF_CONNECTED_COMPONENT_PROOF` | yes (unless auth-only) | `🗑️generated/transpile-export-command-gBLwbW/verified-components.json` (Dec 4 00:06) | exists, but made from the Dec 4 build |
| `connected-activation-root` file (or `PDF_CONNECTED_REUSE_ACTIVATION_ROOT`) | yes | `🗑️generated/connected-activation-root` (Dec 4 00:13) | file exists, but points to `🗑️generated/s-local-7PvroK`, which **does not exist** |
| `PDF_CONNECTED_SOURCE_ROOT` | optional (retained native source) | `/Users/ueli/Documents/semio/.cache/s/738ecdfe3adf` | exists; digest matches `r33-release-source-verified.json` (173286 files, 1789959142 bytes) |
| `PDF_CONNECTED_SNAPSHOT_SOURCES` | optional | none | not set in r35 |
| `PDF_ACCEPTANCE_CONNECTED_REPORT` | only for acceptance post-check | none | not set |

Status of the last inputs:

- r32: `r32-release-source-verified.json` (cut `83093a6b0617`) exists, cut dir exists in `.cache/s`.
- r33: cut `738ecdfe3adf` exists and is the r35 source. Its `.cache/s/.holders` entry exists.
- r35: no `r35-connected.log` exists. Only `r35-check-solo.log` (Dec 5) and `r35-gates2.log`. The run was never started. The note's "queued" state is stale.
- r36: no artifacts found under `🗑️generated`.
- The `transpile-export-command-gBLwbW` directory holds three staged component dirs (`semio-hub-stdio-pdf-1-4`, `-1-7-editors`, `-1-7-viewers`), each with `component.wasm` and `out/`. Their proof `files` map has 16 entries (9 wasm, `.js`, `🔣️.json`, `🛂️.descriptor.semio`), which matches the `productFingerprint` shape.

## 2. Can inputs be regenerated from r46?

- r46 (`🗑️generated/a-MqAP5w`) is still running. Process pid 36688 (`repo run @semio-tech/framework-os-dev:plugin -- stdio-pdf-1-7`) has been up about 1h17m. The directory holds only `build-browser-plugin.log` (2.6 MB, live) and a `.log.err` (13 MB). No wasm or descriptor output exists yet.
- The build step in `acceptance.ts` (lines ~153-163) uses `SEMIO_BUILD_MODE=prototype`, `SEMIO_PLUGIN=stdio-pdf-1-7`, `SEMIO_RENDERER=react`, `SEMIO_PLUGIN_CATALOG=✏️s`. Its output then goes through `stage-pdf-component.ts <wasm> <transpile> <descriptor>`. That step writes `verified-components.json` into `transpile/` and stages the component into the activation.
- So the browser components are prototype-built and staged, not release-built. The connected owner only needs the staged proof to match the activation.
- The MCP/native side is built in release mode by the owner itself (`buildSnapshotMcpArtifact` or `buildMcpArtifactV1`, using `withAdmittedPublishedCargoExecutableV1(... "release" ...)`). The owner refuses to run unless `SEMIO_BUILD_MODE=release`. This is a deliberate split, not a defect.
- Conclusion: the proof and activation must be regenerated after r46 finishes. The Dec 4 proof will not match a new build, and `connected-pdf-owner.ts` line 45 would throw "Connected PDF activation differs from the verified browser component receipt". Regeneration path: r46 build finishes, then `stage-pdf-component.ts` (via acceptance's `PDF_ACCEPTANCE_WASM_DIR` / `PDF_ACCEPTANCE_DESCRIPTOR_DIR`), then `activate-connected-space.ts` (which writes a new `connected-activation-root`, and `PDF_CONNECTED_COMPONENT_CUSTODY` and `PDF_CONNECTED_COMPONENT_PROOF` are read there).
- I could not confirm how `.cache/s/<digest>` snapshots are produced for fresh source. `connected-pdf-source.ts` requires an existing one (`requireCheckoutSnapshotRootV1`). So "fresh source" needs a new snapshot cut first. The r33 cut is from Dec 4 and does not include later source changes (for example `action-ingress-fixed.rs` is Dec 6). That step is not verified here.

## 3. Ordered commands (corrected)

The r35 note's command is broken. `$PWD/$T` with an absolute `T` yields `/repo//Users/...`, and `../../../$T/...` yields `../../..//Users/...`. Use absolute paths only:

```sh
ROOT=/Users/ueli/Documents/semio
T="$ROOT/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PDF-ARTIFACT-EDITOR-WORKING-END-TO-END"
cd "$ROOT"
# 0. wait for r46 to finish (check $T/🗑️generated/a-MqAP5w and the pid 36688 is gone)
# 1. new source cut from fresh tree (snapshot mechanism not verified; see section 2)
# 2. prototype browser build + stage + proof (acceptance.ts path, PDF_ACCEPTANCE_WASM_DIR/DESCRIPTOR_DIR)
# 3. activation with the new proof (writes $T/🗑️generated/connected-activation-root)
SEMIO_BUILD_MODE=prototype SEMIO_PLUGIN_CATALOG="$ROOT/✏️s" PDF_CONNECTED_COMPONENT_PROOF="$T/🗑️generated/<new>/verified-components.json" \
  bun "$T/activate-connected-space.ts"
# 4. connected release run
PDF_CONNECTED_COMPONENT_PROOF="$T/🗑️generated/<new>/verified-components.json" \
PDF_CONNECTED_SOURCE_ROOT="$ROOT/.cache/s/<fresh-digest>" \
SEMIO_BUILD_MODE=release SEMIO_REPO_SEAL=live SEMIO_OFFLOAD=never SEMIO_UNIT_CACHE_REMOTE=off SEMIO_SOURCE_SNAPSHOT_MODE=on SEMIO_CACHE_BUDGET_BYTES=120GiB \
  repo --tool=semio exec --projects=os-hub -- repo "$T/connected-pdf-owner.ts" run > "$T/🗑️generated/r35-connected.log" 2>&1
```

Notes on the commands:
- Step 3 (`activate-connected-space.ts`) takes `--space-only` optionally. Its exact env set (reseed/custody/reuse vars) was not fully traced. Treat the command above as a sketch.
- `<new>` and `<fresh-digest>` are placeholders. They depend on steps 1-3, which have not been run.

## 4. Expected duration and memory

- Machine: 16 GiB RAM (`hw.memsize` 17179869184). Disk: 17 GiB free of 228 GiB (92% used).
- Disk is the first risk. Each source cut is about 1.8 GB, the three component `.wasm` files total about 460 MB, and `SEMIO_CACHE_BUDGET_BYTES=120GiB` exceeds free space. Free space before the run.
- The release MCP cargo build is the heaviest step. Per the project memory rule (16 GB Mac: at most 2 cargo processes x 3 jobs, wait on low memory), it needs the capacity gate. The owner uses `scriptCompilerAdmissionControlV1`, so admission is handled, but the run is not safe to start while r46 holds a capacity slot.
- Duration: I could not measure. Release cargo plus the Hub, two browsers, and the journey probably takes tens of minutes. The r46 build alone has run over 75 minutes.

## 5. Defects that would fail the run

1. `connected-activation-root` points to a missing `🗑️generated/s-local-7PvroK`. `productFingerprint` will throw ENOENT. Fix by regenerating the activation (step 3), or set `PDF_CONNECTED_REUSE_ACTIVATION_ROOT` to an existing one.
2. The proof is from the Dec 4 build (`transpile-export-command-gBLwbW`). Its file hashes will not match a new activation. The owner throws at line 45 unless the proof is regenerated.
3. The r35 command path construction is broken (see section 3). `$PWD/$T` and `../../../$T` do not resolve.
4. The r35 note's "R33 cut `738ecdfe3adf`" is stale relative to fresh source. It needs a new snapshot cut.
5. `connected-pdf-owner.ts` imports `@semio-tech/process/*`, `@semio-tech/repo-lib/*` and `@semio-tech/framework-os/...` as workspace symlinks. All resolve in `node_modules/@semio-tech` (checked). Relative imports from the ticket folder all resolve to the repo root (checked: all `../../../../../../../` paths exist, plus `browser-fingerprint.ts`, `connected-pdf-source.ts`, `run-connected-pdf-native.ts`, `connected-runtime-path.ts`, `journey-kit.ts`, `editor-core-observer.ts`, `probe-pdf-live-export.ts`, `connected-pdf-evidence.mjs`). `connected-runtime-path.ts` reads the instance schema JSON, which exists. No renamed or missing module found in the owner or probe.
6. `run-connected-pdf-native.ts` imports `hubSeedTrustedCatalog` and related symbols from repo paths, which exist. Its symbol exports were not checked one by one.
7. `acceptance.ts` expects a connected report and `connected-pdf-peers.json`. The probe writes to `out` and then `acceptance.ts` reads `dirname(PDF_ACCEPTANCE_CONNECTED_REPORT)`. The report path is not set by the r35 command, so the connected proof is never checked by acceptance. Set it after the run.

## Next steps

- Wait for the r46 build to finish (pid 36688, log `🗑️generated/a-MqAP5w/build-browser-plugin.log`).
- Confirm free disk space (need more than 17 GiB) and clear the old `.cache/s` cuts (`83093a6b0617`, `f7e6222e6d6b`) only after checking their holders.
- Regenerate the staged proof and activation, then fix the r35 command paths and run it.
