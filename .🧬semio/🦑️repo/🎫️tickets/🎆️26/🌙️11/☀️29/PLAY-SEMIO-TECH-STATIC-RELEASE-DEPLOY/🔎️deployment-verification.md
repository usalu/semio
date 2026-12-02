# 🔎 Deployment Verification and Synchronization

## Current state

On 2026-11-30 the deployment checkout `/Users/ueli/Documents/play.semio-tech.com` has a clean `git status --short --untracked-files=normal`. A direct inventory found 90 regular files outside `.git`, all tracked, with no tracked files missing. `dist/site`, `dist/pages`, and `dist/cdn` under the Play project are absent. No sibling `*.assets.semio-tech.com` checkout was found under `/Users/ueli/Documents`. No new cohort can be inferred from this checkout.

The existing `.nx-artifact.json` identifies `play:site` and lists 18,481 paths, of which 18,393 are already absent. Its path list does not prove present ownership or pristine content. Preserve `CNAME`, `.nojekyll`, `.git`, and unrelated local data; compare collisions and deletions against the tracked Git baseline immediately before any write, including ignored and untracked paths. Refuse symlinks, path traversal, modified tracked files and untracked collisions. Do not blanket-delete directories.

## Release contract

`📄pages/🟦️.ts` assigns Play, map, media and modules to separate `play.semio-tech.com`, `map.assets.semio-tech.com`, `media.assets.semio-tech.com` and `modules.assets.semio-tech.com` origins. It rewrites CSS asset URLs and installs fetch routing and absolute imports in the shard worker. Copying all families into the Play checkout cannot satisfy those hardcoded origins without changing the app contract. The generated CDN descriptor requires a single generation, correct content types, no SPA fallback and cross-origin headers for asset hosts. Obtain the actual destinations and upload all families before claiming a complete deployment.

`📄pages/📦️publication/📤️export/🟦️.ts` reads a release cohort, validates each page manifest against its cohort, checks each file size and SHA-256 before and after copying, writes `🔣️cohort.json` and `🔣️cdn.json`, and atomically renames a completed export. Page manifests are `🧾️page.json`, with `path`, `bytes` and `sha256` for every file. Do not substitute stale files for a failed export.

## Gate for a future mirror

1. Run `repo run @semio-tech/semio-tech-play:release-export -- <empty-folder>` only after a fresh release is completed. Confirm the export descriptor references a release cohort and that all required families and hosts are present. Verify descriptor cohort SHA-256, each cohort-to-manifest SHA-256 and every manifest file size and SHA-256. Reject missing, extra, duplicate, symlinked and escaping paths.
2. Inventory the destination including ignored files, recheck Git status and compare any overwrite or stale generated file to the tracked baseline. Preserve hosting metadata; ensure exported `CNAME` agrees with the existing Play hostname. Treat the old artifact list as candidate ownership only. Produce an explicit copy/delete list first, then repeat those checks immediately before copying. Remove only pristine, tracked, previously owned generated files absent from the incoming Play family. Preserve unrelated files.
3. Copy the Play family and its page manifest only to the Play host, then verify every deployed file against its manifest. Check HTML local `src` and `href` targets exist, returning real 404 for absent paths, and serve JS, CSS and WASM with correct content types. Verify every satellite host has the same cohort, expected contents, MIME types and CORS. Exercise browser startup and representative plugin, map and media loads against the published HTTPS hosts; check console and request failures.

No synchronization was run: there is no verified source cohort yet, and no satellite host destinations are present locally. A generic copy command would conceal these preconditions and is therefore not a verified dry run.

## Synthetic Synchronizer Check

`sync-play.py` defaults to a dry run and accepts `--apply` after the export and destination paths. Four synthetic tests in `test-sync-play.py` passed: verified dry run and apply with stale removal, preservation of unknown files and hosting metadata, dirty checkout and untracked collision refusals, tampered content and cohort refusals, missing local HTML asset refusal, and changed CNAME refusal. The synthetic Git responses were mocked, so this is not a real Git integration test. The generated fixture was removed. The synchronizer holds one Play family in memory; its per-file replacements are atomic, but the complete multi-file operation is not transactional.

Example dry run from the workspace: `repo tools exec --light python -- <ticket>/sync-play.py <verified-export-directory> /Users/ueli/Documents/play.semio-tech.com`. Add `--apply` only after inspecting the plan and confirming the cohort and satellite deployment route. The synchronizer does not publish satellites.

## Real Git Integration and CNAME

Read-only calls through the synchronizer itself using `repo tools exec --light git -- -C <destination>` returned a clean tracked status and 90 tracked paths. The old artifact witness includes all 88 tracked paths besides `.DS_Store` and `.nx-artifact.json`, which are preserved. The real CNAME is `play.semio-tech.com` followed by a newline. Equivalent CNAME bytes are preserved, including case and newline differences; a differing hostname is refused. When the bytes differ from the exported CNAME the script explicitly reports that the original page witness digest does not match that retained file. Five synthetic tests passed after this change; no real destination write was made.

## Production Preflight, 2026-12-01

The hosting checkout is clean on `⛳️wip`, tracking `origin/⛳️wip`; its remote is `https://github.com/usalu/play.semio-tech.com.git`. The root contains `CNAME` with `play.semio-tech.com` and empty `.nojekyll`; there is no `.github/workflows` directory. The unauthenticated public repository API reports default branch `⛳️wip`, `has_pages: true`, and homepage `https://play.semio-tech.com/`. The public Pages configuration API returned 404 and `gh` is unavailable, so the actual Pages source branch and source folder remain unverified; a default branch is not evidence of the configured Pages source. No claim is made that updating the working tree publishes the site.

The publisher maps map, media and modules to separate `*.assets.semio-tech.com` origins and rewrites URLs accordingly. Those exact hosts must serve their respective same-generation families independently, including CORS and content types. A Play root mirror alone cannot deploy them. The Play page retains a same-origin shard worker, but its imports and fetches target satellite origins.

The helper defaults to dry run and preserves unrelated files and `.git`; it requires a clean tracked checkout, checks ownership/collisions, page witness and HTML local references, and checks file bytes after copying. It verifies only the Play family, not the other family manifests, actual remote hosts, response headers, GitHub Pages configuration, or browser behavior. It retains an equivalent existing CNAME even if its bytes differ from the exported witness and reports that mismatch. The multi-file apply is not transactional, reads one family into memory, and is subject to concurrent filesystem changes. Stale removal is limited to previously witnessed, tracked and clean files; the old `.nx-artifact.json` should remain as an unowned checkout file. No copy was performed.

The copy helper subsequently gained two safeguards covered by red/green fixtures. It removes the recognized previous `play:site` artifact marker when installing the new witness, and writes the canonical exported CNAME bytes for an equivalent hostname, keeping the installed witness valid. The actual checkout already has the canonical CNAME and empty `.nojekyll`. Git probes disable optional locking and fsmonitor. All five helper tests pass.
