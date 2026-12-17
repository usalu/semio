# Staffage site

See [the completion report](completion.md) for the final release and browser results.

## Earlier attempts

- Release build: queued, not yet run. Direct path (log `🗑️generated/site/build.log`):
  `SEMIO_BUILD_MODE=release SEMIO_VITE_CACHE_DIRECTORY=$PWD/.cache/b/p/m/vite/staffage-site repo capacity run --memory=2400 -- timeout 2700 <bun> --smol $PWD/node_modules/vite/bin/vite.js build --config <site>/🏗️builder/🌐️vite/🟦️.ts --mode release` (cwd = site folder).
  Note: the runbook's `<package>/node_modules/vite` does not exist (package node_modules is an empty symlink target); use the root `node_modules/vite`.
- Site tests: `repo test-file` first materializes `@semio-tech/assets:build`, which reads the project graph and starves; replaced by direct vitest under capacity (log `vitest-site.log`):
  `cd <site>/📦️packages/🟦️typescript; repo capacity run --memory=1500 -- timeout 1500 <bun> $PWD/node_modules/vitest/vitest.mjs run --configLoader native --config ../../🧪️tests/🎚️config/🟦️.ts`.
- Blocker: the host capacity scheduler writer queue is saturated by ~50 concurrent agent runs (queue position oscillates 1..50 for 50+ minutes); both runs are still queued and will start on their own.
- `repo test-file` needs explicit file paths (a directory is "Not a regular file").
- Serve: stale dist (2026-12-13) currently served on http://127.0.0.1:6072/ (/ 200); restart with `🗑️generated/site/restart-serve.sh`. It reads files from disk per request, so the new dist is picked up automatically.
- No source fixes were needed so far.

## Follow-up verification
- Browser navigation to `http://127.0.0.1:6072/` returned connection refused while the release server was being prepared. No browser interaction could be verified.
- Direct Node 24 Vitest invocation from the site package with the site config unexpectedly selected `@teaching/staffage` tests; the process ended with exit 143 before producing actionable failure details. This is not a successful site test run. No site source was changed.

## Adapter follow-up
- Site scenario files export adapters and do not register Vitest tests. `site-adapter.test.ts` invokes each subject and oracle and compares projections; `site-adapter.config.mjs` provides a local alias for the missing workspace package. Run from repository root with `SITE_CASE=catalog-release node node_modules/vitest/vitest.mjs run --config '<ticket>/site-adapter.config.mjs'`. Replace `catalog-release` with `flow-worker`, `model-split`, `stale-chunk`, `label-fit`, `idle-overview`, `deferred-payload`, or `browser-externalized` to run a case. This lightweight harness does not implement full repo test evidence and context semantics.
- Catalog release: 3/3 passed. Flow worker: 2/2 passed. Model split was cancelled while building; other adapter cases were not run.
- Standard Vitest cases passed 10/10: from the site root run `node <repo>/node_modules/vitest/vitest.mjs run --config './🧪️tests/🎚️config/🟦️.ts' --maxWorkers 1 --no-file-parallelism host-document watch`.
- A browser in this subagent thread became unavailable; no browser test was completed. No site source files were changed.
