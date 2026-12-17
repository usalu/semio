# Raster TypeScript Baseline 2026-12-14

## Results

| Check | Command | Result |
| --- | --- | --- |
| Raster pixel selection and decoded image tests | `mcp__repo__test_file` on the two `🟦️.ts` files under `✏️s/🧪️tests/🏘️plugin-composition/🎯️raster-pixel-selection` and `.../🖨️raster-decoded-image` | passed (4 + 3 tests) |
| Typecheck | `mcp__repo__typecheck` on `✏️s/🔌️plugins/🖨️raster/📦️packages/🟦️typescript`, `🧰️framework/📦️packages/🟦️typescript/🖌️raster` and both test folders | passed, 0 errors, 9 files (waited about 85 min for host capacity) |
| `🧰️framework/🔨️modules/🖱️ui/🖼️raster` | typecheck | no TypeScript source below it, nothing to check |
| `@semio-tech/raster-js:test` | `mcp__repo__test_target` twice, then `repo run ... --output=static` in the background | not executed, blocked by infrastructure (below) |
| `test-renderer-contract`, `canonical-architecture` | not attempted | same blocker |

## Failures and diagnosis

1. Run 1 of `test_target` hit host capacity waits and was cut off.
2. Run 2 failed in graph planning with `BUILD_OWNER_MANIFEST_ABSENT`: the registry row for crate `semio-s-artifact-norm-iso16757-model-catalogue` at `.../🪆️subsets/✳️any/🧬️schema/📸️snapshot/🧩️catalogue-model/📦️packages/🦀️rust/Cargo.toml` pointed at a path that no longer exists. That is another agent's iso16757 rename (the crate is now `semio-s-artifact-norm-iso16757-model` under `📸️snapshot/📦️packages/🦀️rust`). Not raster code; no raster file is involved.
3. Third run (CLI, background, log `🗑️generated/ts-test-1.log`) got past planning and failed in execution: `Native storage journal /Users/ueli/Documents/semio/.cache/b/n/m/storage-events.jsonl unreadable: line 4 refused: Invalid native storage Event`. Line 4 is a `namespace-created` event written on Dec 8 that the current storage-event schema (which now requires `expectedSequence`) rejects. This is stale local build cache plus a schema change in the build tool, not raster code. I did not delete or rewrite the shared journal because other agents run against it.
4. Running `📜️script.ts test` directly is refused (`Original parent Script process invocation required`); the script only works under the repo runner.
5. Fourth run (`--tool=semio`, log `🗑️generated/ts-test-2.log`) was still queued behind another graph-service generation (pid 96291) when this report was written. Check that log for the final `exit` line.

## Fixes

None made. All blockers are in the build tool's cache or in another agent's work.

## Remaining

- Run `repo run @semio-tech/raster-js:test`, `:test-renderer-contract` and `:canonical-architecture` once the native storage journal is moved aside or regenerated (owner of the build storage code decides) and the iso16757 rename has settled.
- The 2 raster test files and the typecheck of the raster TypeScript sources are green.
