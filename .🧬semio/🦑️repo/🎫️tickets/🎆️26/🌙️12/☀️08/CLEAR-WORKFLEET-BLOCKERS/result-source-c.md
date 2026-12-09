# Result: source-c (undeclared compiler-captured physical Source read)

## What failed
Fleet worker g1-m11 stage `repo-mcp` (`repo run repo-mcp:install`) failed 28 times with
`Undeclared compiler-captured physical Source read refused: {"scope":"outside","path":null,"sourceCount":3616}`.
Sizing: only g1-m11 (`ready-log-repo-mcp.txt`, `ready-log-repo-mcp-failed.txt`); no other origin log or service-failure file contains it.

## Root cause
`readNativeRepoRecoveryPlanV1(root, args)` (bootstrap/cli) reads the owner `📋️project.json` through `captureBoundedSourceRevisionV1` / `captureWorkspaceProjectRevisionV1`. The process runs from a captured implementation image whose root is a snapshot lane (`~/.lv/o/3f08/s/compile-health`), but the capacity admission (`admitBuildCapacityV1`, `repositoryRoot`) passes the live checkout root. The guard in `🏗️build/📥️inputs/🔏️revision/🟨️.mjs` (`captureOnce`) correctly refuses any read outside the image root (path null = outside root). The guard is right; the caller named the wrong tree. The repo already has the binding for this ("lane-bound": a snapshot run reads its own lane's files), used by format-stamps and the nx implementation plugin, but this reader did not use it.

## Fix
`🏗️build/🚀️bootstrap/⌨️cli/🟦️.ts`: both manifest reads (terminal-hook project manifest, and owner manifest) go through `laneBoundPathV1(...)`. The returned plan `owner` stays on the live root. No guard change. Live runs are unaffected (binding is the identity without a lane receipt).

## Test
New `🏗️build/🚀️bootstrap/⌨️cli/🧪️tests/🛤️lane/🟦️.ts`: (1) with a lane receipt, a live root that has no manifests plans the frontend recovery from the lane's manifest and keeps the live owner; (2) a live run still reads, and without it refuses, the tree it names.

## Verification
`repo test_file` on the new test and `🧭️maintenance/🟦️.ts` (existing plan test): 4 pass, 0 fail.
Not verified end to end on g1-m11 (needs the worker to refresh its stage with this tree); the mapping of live root to compile-health lane on that worker is inferred from the stack, not reproduced.

## Files
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚀️bootstrap/⌨️cli/🟦️.ts (changed)
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚀️bootstrap/⌨️cli/🧪️tests/🛤️lane/🟦️.ts (new)
