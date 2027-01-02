# ✅️ What is to be checked before play is published (kept since 1 January 2027)

| Check | Why | Who waits for it | State |
|---|---|---|---|
| The shard worker starts on localhost with TWO origins (app page and modules page), and a plug-in really opens | `shard-worker-stays-on-its-page-stage`: that a browser refuses the worker of another host, and that the repair cures it, is known by reading only. No split release has been built since 22 November | `fast-landings`, for the page of the release | open |
| Sum of all compressed plug-ins below 1 GB | measured files point to 1.6 to 2.1 GB, before `wasm-opt`; `size-of-the-components-2027-01-01.md` | the user's decision, if it stays above | open, `wasm-opt` cannot be measured until large files reach a Mac |
| stdio-text and mathematical pass `wasm-opt` | both are above `maximumOptimizedCoreBytes` (268,435,456) | | open |
| Components built with other XLSX texts than live's are built anew | none was finished with them so far | coordinating session | nothing to do yet |
| `play-plugins-lie-in-a-release-folder-stage` is live, joined with g1-m02's standalone site | the address of the plug-ins | `fast-landings` holds it | open: types, the shared `release-job-graph` test, texts of g1-m02 |
| `CNAME`, `.nojekyll`, base path, references, digests, no file above 100 MB, loads from localhost | work order | | at the release |

## For a release from live (added 2 January, 07:12)

- `joined-again-startup-release` has to be live first. Without it a release that renames raw core files can stop with "Published startup differs: …js" (`live-is-whole`, by reading). The small site from the source of 31 December does not have this check.
- The three browser engines of the small site are built without link-time optimisation, against the repo's profile. Before a release: "thin" again, or a decision that they may stay so.
- `play.patience` in remote-exec's pool folder is deleted when the small site is through.
