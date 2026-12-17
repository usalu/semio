# Build-output collection

## What was added
- Mesh gate disk collector (`collect` verb, `meshCollectV1`): new tier 7 `build-outputs`, after run-logs (1), entry-code (2), rebuildable-caches (3), build-views (4), build-images (5) and ledger trees (6). It runs only below the reclaim trigger (floor + 4 GiB) and stops at the target (floor + 8 GiB). Oldest first. Cancel (`collect.cancel`) and the collect deadline end it between rows; each step is appended bilingually to `collect.jsonl`.
- Census split: `worktree-source` now excludes the build outputs; the new census category `build-outputs` (tier 7) shows them, so blocked-by lines read `build-outputs N GiB (build-output-held)` instead of `worktree-source (census-only)`.
- `repo fleet collect` class `build-outputs` (last routine class, so it is in the default `--what`), dry-run, progress (`advance` per row), cancellation (signal). Items carry bytes and reason; kept rows carry reason (`young`, `granted`, `grants-unknown`, `held`, `holders-unknown`, `link`, `replicated`, `tracked`, `remove-failed`).
- One declaration: `Policy.disk.buildOutputs` of the mesh schema (names `dist`, `cargo-artifacts-*`; `pkg` beside `Cargo.toml`; `.lake/build`; pruned `.git`, `.cache`, `node_modules`; age 12 h; logs > 64 MiB named `*.log`, `*.log.*`, `*.jsonl`, or any file > 64 MiB below `🗑️generated`). The fleet class reads the same JSON.

## Safety rules (all must hold to remove)
1. Not a link. 2. The root `.gitignore` ignores it (fleet class: the boundary matcher `compileIgnoreV1`/`sharedV1`; gate: `git check-ignore -v`, counted only when the deciding pattern is in the root `.gitignore` and not a negation, because the replica reads only that file) or it lies below `🗑️generated`. 3. `git ls-files` shows nothing tracked inside. 4. Nothing inside written within 12 h (log: file mtime). 5. No process holds any file inside it (one `lsof -F pn` run, `/proc` on Linux without lsof). Anything unknown keeps the path.

## Known limits
- Capacity grants are not consulted (coordinator decision): workers always hold grants and a grant carries no path, so the age (12 h) and the open-file check protect a running build.
- Discovery is bounded (`discoverMilliseconds` 20 s in the gate, status uses a quarter of its budget); on a huge worktree a cold walk can end `partial` and find fewer outputs than a later run. Raise the schema value if g1-server needs it.
- Windows cannot list holders, so the gate keeps everything there (`holders-unknown`).
- The gate verb has no dry-run argument; dry-run is the fleet class (`repo fleet collect <origin> --what=build-outputs --dry-run`).
- `build-outputs` is added to the `--what` value list of `⚙️operations/🔣️catalog.json` and the two generated runtime/help JSONs. The help snapshot fixture (`🧪️tests/🧫️fixtures/📖️help/🔣️.json`) was already stale (no `leaked-images`/`cache-images`, no `fleet mesh`) and still fails in `build-command-line`; it needs a regeneration by whoever owns those edits.

## Files
- mesh: `🕸️mesh/🧹️build-outputs/🟨️.mjs`, `🟨️.d.mts`, `🧪️tests/🟦️.ts`, `🧪️tests/🧫️fixtures/🔣️.json` (language-agnostic vector); edited `🟨️.mjs`, `🟨️.d.mts`, `🧬️schema/🔣️.json`.
- fleet-collect: `🏗️build-outputs/🟦️.ts`, `🏗️build-outputs/🧪️tests/🟦️.ts`; edited `🟦️.ts` (type), `🔌️real/🟦️.ts`, `🧬️schema/🔣️.json`.

## Tests (mcp__repo__test_file, after dropping grants)
- build-outputs core + gate integration: 7 pass; fleet-collect build-outputs: 4 pass; mesh suite: 46 pass. The vector has a new scenario: a live grant is no reason to keep an output.
- `build-command-line` suite: 8 failures, from the stale help snapshot and an unrelated `requireRepositoryPartitionFitsHostV1` export missing in the live build tool; not caused by this change.

## Dry run on this machine (23 s, grants ignored)
Would remove 8.56 GiB in 62 items (mostly `🌎️hub/🧩️compositions/*/📦️packages/🦀️rust/dist`, 80-580 MiB each, plus `site-build.log` 359 MiB, root `dist` 132 MiB, one `pkg` 97 MiB), nothing removed.
