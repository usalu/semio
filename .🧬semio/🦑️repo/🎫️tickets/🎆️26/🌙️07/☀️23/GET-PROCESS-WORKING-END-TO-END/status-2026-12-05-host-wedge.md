# Process End-to-End Status · 2026-12-05 11:20 CET

## Host wedge (blocks every local build and test)

Since about 08:50 macOS refused to exec non-platform binaries from the repo's APFS cache images mounted under `~/Documents/semio/.cache/b/*/m` (Documents privacy protection). A fresh image mounted under `~/Documents` hung at exec; the same image under `/private/tmp` ran instantly. Every `repo` command and every rustc spawn hung, which looked like a frozen capacity queue. [Analysis and fix](cache-image-tcc-exec-hang-2026-12-05.md)

The live remount left the host wedged: `diskarbitrationd` spins at ~98 %, `fseventsd`, `runningboardd` and five bun processes are in uninterruptible state, `hdiutil attach` fails, load is ~40. The `t` (toolchains) and `o` images cannot be reattached. Only a reboot clears this. After the reboot, run the four migration steps at the end of the analysis file, then rerun the queued gates.

## Landed fixes (source, tested where the host allowed)

| Area | Fix | Evidence |
| --- | --- | --- |
| Cache images | State directory for checkouts in protected folders moves to `~/Library/Caches/semio/state/<hash>`; exec probe fails fast with en/de diagnostic | [cache-image-tcc-exec-hang](cache-image-tcc-exec-hang-2026-12-05.md) |
| V11 publication | Five components published and activated; Firefox 161 `about:home` fix; X18, P9, tutorial-recording, viewer-copy scenario fixes; Chromium full-browser launch | [v11-publication-resume](v11-publication-resume-2026-12-04.md) |
| Document size | Host limit derived from the store; oversize member refused before load with typed fault; refusal ends load immediately | [document-size-limit](document-size-limit-2026-12-05.md) |
| Cold laws | 13.8 GiB was an admission formula; cache-first precompile; multiplier 48 → 16 (unmeasured) | [cold-law-memory](cold-law-memory-2026-12-05.md) |
| Capacity gate | Broker livelock fix; fair backfill with 300 s starvation window; stale capacity tests repaired | [broker-admission-livelock](broker-admission-livelock-2026-12-05.md) |
| Graph host | Stale predecessor reaped after 60 s without progress; launchd boot guard; headroom reclaim-and-retry | [repo-orchestrator-spin](repo-orchestrator-spin-2026-12-05.md) |
| Graph slice | Learned booking adapts after three loads | [graph-slice-memory](graph-slice-memory-2026-12-05.md) |
| semio MCP | Zeroed code signature (ENOSPC, Nov 30) detected; publication fsynced and verified before rename | [semio-os-mcp-launch](semio-os-mcp-launch-2026-12-05.md) |
| Dev server | `process3d` allowed in the source-cut schema; bilingual busy-port messages | [process3d-dev-serving](process3d-dev-serving-2026-12-04.md) |
| Descriptors | Demonstrator descriptor regenerated and fresh; kernel history notice count 110 → 111 | [native-gates-rerun](native-gates-rerun-2026-12-04.md) |
| Stdio STEP crate | Fixture tests moved to their own target, crate back under its source boundary | step round-trip work in progress |
| Stall watchdog | Reads OS memory pressure when no warden state is live | step round-trip work in progress |

## Open after reboot

1. Finish the cache-image migration and verify `repo --version`, `repo capacity status`, a small `repo run`.
2. Native verdicts: document-size host/plugin/viewer/kernel suites, cold-law precompile probe, stdio STEP and process3d mesh-import round-trip test, all rust acceptance gates (`rust:bridge` passed), ts gates.
3. STEP round trip drops the cut: root cause not yet found (writer and export path read correct).
4. Republish `semio-os-mcp` and confirm `tools/list`.
5. V12 rebuild with a source holder that outlives the controllers, then grouped Firefox, mounted Viewer, Chromium and cold gates.
6. Process3D dev server: supervisor `dev-process3d-supervisor.sh` retries; last build reached ~1478/1500 units. Editor behaviour already verified in the browser (load, select, live edit, History, example switch).
