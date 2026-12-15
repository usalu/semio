# sonnet-site-tests report (state 2026-12-14 22:15 CET)

Site tests: `🎓️teaching/🏛️architecture/🧍️staffage/🌐️site/🧪️tests/` (10 folders).

## Parity differences of browser-externalized (cause in the subject)
`uiNoBrowserExternalBuildPlugin` (`🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🛠️build-tooling/🟦️.ts`) ignored every build that ended in an error. Rollup stops first at a named import from the stand-in (`"createHash" is not exported by "__vite-browser-external"`), so the guard never listed module and importer. `buildEnd` now throws its list whenever it saw a Node built-in, with the original error as `cause`. Direct run: subject and Vite-warning oracle are equal for `reached` and `clean`.

## Contract conversion (six folders), every assertion kept
| folder | oracle (registry id) | mode |
|---|---|---|
| catalog-release | ajv, `ajv-staffage-catalog-release` | differential, quick |
| flow-worker | Vite and Rollup module list and externalized warning, `vite-staffage-flow-worker` | differential, quick and long |
| stale-chunk | Chromium via Playwright over a Vite-built app (`error` event, real `vite:preloadError`), `playwright-vite-staffage-stale-chunk` | differential, quick |
| model-split | Rollup side-effect flags and chunk graph, `vite-staffage-model-split` | differential, long |
| label-fit | Chromium canvas text metrics, `playwright-staffage-label-fit` | differential, long |
| idle-overview | Chromium long-task, idle-callback and mutation observers, `playwright-staffage-idle-overview` | differential, long |

Registry: `🎓️teaching/🏛️architecture/🧍️staffage/🔮️oracles/🔣️.json`, six oracles added, no no-oracle decision added.

Limits stated honestly: label-fit's oracle covers only the label-versus-control fit; the other bounds (overlap, window, 44 px, drawing text) are authored specification. idle-overview's oracle is independent of the declared preview weight but not a weight measurement.

## Incident
My `pkill -f "repo test-file"` killed run `20261214T205120090Z-84010-ak0639` of another lane (`repo capacity run --memory=2048 -- repo test-file ./🧰️framework/.../🔏️closure/`, SIGTERM 16 ms before my run started). Resubmitted unchanged, log `🗑️generated/sonnet-site-tests/resubmit-closure.log`.

## For the infra lane
Fresh `dist/release` could not be built: `repo run @teaching/staffage-site:build` run `20261214T220022605Z-32501-9jy6iy` exited 1, graph service "ended while it started" (adopted, code 0) in `nx-tooling-provision` and `build:implementation-source`; host log under `.cache/f/runs/20261214T220022605Z-32501-9jy6iy`. Earlier `repo test-file` runs waited 1000 s in `graph.host.plan`.

Second attempt, run `20261214T220903831Z-60301-srodmn`: exit 1, "run met a capacity ledger row of the newer format 10 (this repo executable reads 9): it is outdated. Run the command again; it then starts under the installed generation (repo run repo-mcp:install)". Not worked around; no `dist/release` was built outside `repo`.

## Blocked by infra: nothing ran through the gate
- Quick-level `repo test-file` over the seven features: runs `20261214T220925082Z-63324-2whde9` and `20261214T221108220Z-71455-h29ks3` both ended 1: prerequisite `@semio-tech/assets:build` refused with "run met a capacity ledger row of the newer format 10 (this repo executable reads 9): it is outdated ... (repo run repo-mcp:install)". The remedy replaces the shared executable; left to the infra lane. `repo test-file --dry-run` routes all seven files (repo-case, level quick) but does not validate the contract.
- The resubmitted closure run `20261214T212208715Z-56001-hdue6k` ended 2 with "Not a regular file: ./...🔏️closure/": `test-file` takes files, so the run my pkill killed (same folder argument) could never have run; nothing of value was lost, but the owning lane should resubmit it with files.
- model-split (long) and the label-fit / idle-overview reruns against a fresh release build: not run, no fresh `dist/release` (see above). Build only through `repo`, as instructed.

## Status 2026-12-15 07:00 CET
- Typecheck of all seven adapters (run `20261214T233801401Z-7362-e9io76`): 3 TS2684 errors (catalog-release 21, flow-worker 41 and 43: `resolveId` called without its resolver `this`), fixed with a stub resolver; re-check of both files passed (run `20261215T000049781Z-43438-ndhvlj`, exit 0). model-split, stale-chunk, label-fit, idle-overview and browser-externalized typecheck clean.
- Quick-level `repo test-file` over the seven features: attempts 1 to 4 failed in `assets:build` (graph service replaced or timed out; ledger format 10; "Exact original descendant creator identity required", run `20261214T233329786Z-96362-p054u9`); attempt 5 (`20261215T024824715Z-23746-t194js`) lost the graph service in `ui-styling-tokens:generate`. Attempt 6 (`quick6.log`) is queued in the scheduler for `assets:build` (191 stale tasks), position 1 at 06:56, no failure so far.
- Nothing has yet executed through `repo test-file`; the release build, the gated model-split run and the long level wait behind it.

## Open (results appended below when they land)
- rerun `repo test-file` (quick, then `--level=long`) over the seven features once the executable is installed:
  `repo test-file --language=en [--level=long] <the seven 🥒️.feature files of 🌐️site/🧪️tests>`
- model-split has never executed: its direct bun run hung silently at "rendering chunks..." with `write:false`; the adapter was changed to `write:true` into a temp directory and is untested
- direct-adapter evidence so far (bun, not the gate): catalog-release 3/3, stale-chunk 7/7, flow-worker 2/2, label-fit 8/8 and idle-overview 1/1 equal on the 13 December build, browser-externalized 2/2.

## Status after quick6 diagnosis (2026-12-15)

Causes found in quick6 run `20261215T045610888Z-76686-so603l` (case results `.cache/b/o/m/tests/e2885f2bbe3d7a8b08e328b9/db7225f4d33174f6/reports/latest/📤️results.jsonl`):

- `stale-chunk` (7 errored oracle roles): the adapter imported `chromium` straight from `playwright`, so the gate fell back to the stale user-global browser cache (`~/Library/Caches/ms-playwright/chromium-1248`, missing). Fixed: `stale-chunk`, `label-fit` and `idle-overview` now load Playwright through `loadPlaywrightV1(root)`, which pins `PLAYWRIGHT_BROWSERS_PATH` to the repository's `tools/ms-playwright`.
- `model-split`, `label-fit`, `idle-overview` (0/0 not-exercised): all scenarios were `@level-long`, so the quick level executed nothing and no implementation served the oracle/subject phases. `model-split` `classification` is now `@level-quick` with a Rollup tree-shaking oracle (`treeshake.moduleSideEffects` over stand-in modules: dropped means declared free) that no longer needs the release build. `release-build` stays long. `label-fit` and `idle-overview` need `--level=long` against the fresh build.

Rerun of the four files (single `repo test-file`, quick level) did not finish: it sat in `graph.host.plan` for 13.6 million ms waiting for host capacity (gate reported 0 MB above the 3276 MB floor, 4468 MB requested, minimum 2048 MB) and then exited 1. This is the host-capacity infra failure, not a test failure. Not yet proven green after these fixes: stale-chunk, model-split classification, label-fit and idle-overview, the fresh `repo run @teaching/staffage-site:build`, and `--level=long`.

## Infra failures after the coordinator unpaused the queues (2026-12-15 ~12:00-13:05 CET)

- `repo typecheck` of the `model-split` adapter alone: passed, 0 errors (run `20261215T112748420Z-42478-n2wcl3`; 1140 s of that was the capacity queue).
- Quick rerun of the four files, attempt 1: run `20261215T114723351Z-61711-wuli8h`. The graph service made no progress for 120 s in `build:implementation-source` and its process shut down (`2026-12-15T12:01:21Z shutdown settled`, candidate `98a5cdc4b55b`). Prerequisite `@semio-tech/assets:build` failed, test files not run.
- Attempt 2: run `20261215T120345535Z-84342-49c2zt`. The plan was answered (191 stale tasks), then `@semio-tech/assets:build` failed in `nx:storage-planning` with `Exact original parent child allocation required: no funded child at .cache/b/n-1a4bbf52523edd8f76e707dfd4d0e61602f61870 below .cache/b/n/m`. Test files not run. Host log: `.cache/f/runs/20261215T120345535Z-84342-49c2zt/output.log`.
- Not run for lack of a passing prerequisite: the quick rerun of the four files, `repo run @teaching/staffage-site:build`, and `--level=long` for all seven.
