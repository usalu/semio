# 🚉️ Round 11 landing after the capture (12-21)

## What lands
18 batches, all TypeScript, JSON and Python. Nothing is Rust, and no JSON is included by Rust (checked with `rg include_str`).
- Batches 1–6: worker tools (remote-operation states and causes, the Python environment for tests).
- Batches 7–16: worker room S0–S8.
- Batches 17–18: faster start, Stage 0.

The manifest with the base and new sha of every file, the lander and the import check are in `/private/tmp/claude-501/s/894398857286/scratchpad/landing/`. The shared list is `round11-landing-batches.md` in the session notes.

## Stopped twice, nothing kept (12-21 01:27 and 01:28)
The import check after batch 1 failed both times and the lander rolled the batch back. The sibling checked that the install's staged copy (`~/.l/3f08/c/1612e9a7b236`) still has the live schema (`e2acca0e6699`) and policy (`539d59ce0244`).
1. **Order:** `🚦️states` needs the new `📐️policy`. The policy now lands in batch 1.
2. **Defect in the prepared remote-operation policy:** the merge at 12-20 20:46 (`worker-tools/merge/resolved2.ts`) had replaced `remoteMeasuredMemoryMegabytesV1`, which `📏️measured` imports, with a second copy of `remoteMemoryFloorMegabytesV1`, and had duplicated an import.
   - The mirror tests missed it because `📏️measured` was a symlink in the mirror and so loaded the live policy.
   - The policy is rebuilt from the live `539d59ce` plus only the intended hunks: states and ETA text, cause and capture on the result, failure tail, retained source, artifacts, and the `output` argument kind.
3. **Process Matrix registration stays closed:** the clone run also showed that the restored `rows.set(processMatrix.registration…)` contradicts the current test "the default client and worker table keep the staged Process Matrix registration closed" (g1-m03, 12-20 12:05). That hunk and its import are dropped. The command-side Process Matrix handling from the lost `ddf2cefe` stays; it only acts on that operation id.

## Verification on a full clone without symlinks
- **Setup:** APFS clonefile copy of `🧰️framework` (67430 files), all 18 batches applied.
- **Imports:** every changed module and the 10 entry points load.
- **Tests:** 245 test files run one by one, 1265 pass and 33 fail. Every failure was rerun:
  - **Same failures on the live tree, 18 files:** worker blob-cache vectors, target platform, replica, placement-budget, placement, sealed-receive, tools-grace handoff, dependency-capacity (2 files), refresh, stage-completion, workers, lease, unit-admission, fleet, content-retry, disk, stage-claim run.
  - **Same failures in an unchanged clone, from the clone setup, 4 files:** ready scopes, ready main suite, stage-quiet (`repo` finds no repository in the clone), sealed-fallback.
  - **Fixed by dropping the Process Matrix hunk, 2 files:** dedicated-policy (3/3 after the fix) and the process-matrix suite (10/10).
  - **Held back, 1 file:** `📏️task-tree/forms.test.ts` passes 2 of 5 runs in a row under load 40. It fails in both directions, with an untouched buffer read at 110 MB and a held buffer at 83 MB. Outside the test runner, the same holder reads 5 MB and 105 MB consistently. The test is not landed and is a follow-up. `holder.ts` lands, because `📏️task-tree/🟦️.test.ts` uses it.
- **After the policy fix:** the 49 remote-operation and toolchain test files were run again. Only the earlier live failures remain, plus two live contradictions that are not ours: the command test "local Process fallback…" and the catalogue test expecting `dev process-matrix`.
- **Ready main suite:** it cannot run in a clone, and it passes on the live tree (76/76). It runs on the live tree right after landing, and batch S4 is rolled back if it fails.

## Landed (12-21 02:18)
- **Landing:** after the sibling's "published" (02:17, sources a645ae1561a5), all 18 batches landed back to back by 02:18:23. No batch drifted, and imports were ok before and after each one.
- **Live tree afterwards:** readiness main suite 76/76, grants-mirror 2/2, states 6/6, cause 8/8, scheduler 42/42, `🏛️sealed/🌳️state` 11/11.
- **Rollback:** copies are in `/private/tmp/claude-501/s/894398857286/scratchpad/landing/rollback/`. Use `python3 land.py rollback <batch>` in reverse order.
- **Waiting for "promoted":** R1, then S9 with the scheduler restart and check C2, then S10 to S12, the faster-start switch-over (Stage 1), and the post-install test-file steps.

## Two duplicate imports that the import check missed (12-21 03:16–03:25)
- The sibling's install stopped at 03:16 because sealing refused `🛰️sidecar/🚦️ready/🟦️.ts` (ba9ee14f9819, batch S4) with "BUILD_HOST_CAPACITY_POLICY_V1 has already been declared". The admission merge had added a second import from `🌡️host-capacity/🎛️control/🟦️.ts` next to the existing one from `🌡️host-capacity/🟦️.ts`.
  - Someone on g1-server removed the added line at 03:17:20 (sha 045885af6287), which is the correct fix.
- The same check found a second one: `⌨️command/🟦️.ts` (batch 3) imported `remoteRequestMemoryMegabytesV1` twice from `../📏️measured/🟦️.ts`. I removed one: 2c0b883247c5 → ae7c2d4e1436.
- **Why the import check missed both:** bun's transpiler silently drops a repeated named import, so `await import()` succeeds. V8, which the sealed node loader uses, rejects the module.
- **What changed:** `land.py` now also runs `strict/parse.mjs` before and after every batch. It strips types the way the loader does (`stripTypeScriptTypes`, transform mode), then compiles each file as `vm.SourceTextModule` without running it.
  - All 60 round 11 TypeScript files pass it.
  - The agents building Stage 1 and the serve predicate were told to run it.
