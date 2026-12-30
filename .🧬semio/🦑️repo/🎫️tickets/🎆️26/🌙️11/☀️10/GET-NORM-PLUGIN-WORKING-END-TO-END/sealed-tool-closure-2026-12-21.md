# Sealed tool closure fault (blocker g1-m08-488), 2026-12-21

## Root cause
The repo tool snapshot closure has roots `🧰️framework`, `.storybook`, `🏢️semio-tech`, `🧪️tests` (`📸️snapshot/🔣️.json`). Two framework modules reached files outside them through literal (lazy) imports, so every promotion capture failed with `fault.outside-closure` and every command ran the previous sealed snapshot:
1. `🛠️dev/🟦️.ts` imported `🌎️hub/…/👷️dev-owner/📸️child` (process-matrix child) and `🌱️birth/🟦️.ts` imported hub `freeLoopbackPort`.
2. `🧾️process-matrix/🟦️.ts` (remote operation) imported `✏️s/🔌️plugins/🏭️process/🧪️tests/👥️two-human/conformance.ts` (found by the new closure test; hidden behind the hub fault).

## Fix (dependency inversion, closure not widened)
- `dev process-matrix` is a package-owned registry route (owner `🌎️hub/📦️packages/🦀️rust`, loader `loadProcessMatrixOwnerV1`, class `DevProcessMatrixScript` in hub `📸️child/🟦️.ts`); `DevScript` loads it via `loadRootCommandOwnerV1` after validating the launch.
- New framework allocator `🔨️modules/🏃️process/🌐️loopback-port/🟦️.ts` (`freeLoopbackPortV1`); hub alias removed, all hub callers use it.
- `verifyProcessConformanceV1` moved into the framework (`🧾️process-matrix/✅️conformance/🟦️.ts`); the plugin imports it.
- Loudness: `SnapshotFaultErrorV1` carries the capture lineage and names the importer/specifier (new `fault.imported-by` text, en/de); the blocked row is keyed by the importer; a fault-caused block prints the distinct `faulted` message (en/de, schema entry added) saying every command runs STALE code. Warning, not hard failure, so the tool stays repairable.

## Tests (bun, direct): 11 + 13 pass
`🗂️registry/🧪️tests/snapshot-closure.test.ts` (closure of every root command inside snapshot roots, Bun scanImports cross-check, route owner), capture-origin fault case, fault tests, loopback-port test, plugin `conformance.test.ts`, `process-matrix.test.ts`.

## Not verified
`repo fleet status --section=sealed --detail` after promotion and `repo schema twins check --under "✏️s/🔌️plugins/📕️norm"`: the capacity queue never admitted the run (run 20261221T213324159Z-36513-7j7hub, waiting 300s+ behind graph-plan/sync/gc). Rerun with `SEMIO_REPO_SEAL=promote` when capacity frees.
