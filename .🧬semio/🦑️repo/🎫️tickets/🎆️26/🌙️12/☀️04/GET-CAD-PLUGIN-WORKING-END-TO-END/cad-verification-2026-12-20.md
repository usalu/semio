# CAD verification on December 20

The primary target is the s CAD editor on the React prototype playground. The applicable repository goal is Running CAD under Running Plugins. This ticket was already open when work started. See the [runtime audit](📓️runtime-audit.md) and [demo audit](📓️demo-acceptance.md).

## Passed on the live source

| Check | Result | Route |
| --- | --- | --- |
| CAD example catalog | Passed | `repo examples verify cad` |
| CAD playground registration and extension contributions | 3 passed | `repo test-file`, local fallback |
| Production bundle carries the model-definition assets | 1 passed | Installed Bun and the Vite bundler |
| Browser journey contract and both locale bundles | 6 passed | Installed Bun and independent schema oracle |
| Geometry construction and profile registry | 28 passed | Installed Bun and the existing geometry oracles |
| TypeScript CAD engine | 0 diagnostics | Repository tool registry ran TypeScript with the actual declaration named by the spatial session store record. The raw `tsc` invocation alone cannot resolve the managed package. |
| Full configured CAD editor Vitest suite | 367 passed in 11 files | Repository tool registry ran the real suite under Node with the published spatial session JS and Wasm from the store record. This isolates verification of current TypeScript source from fresh Rust compilation. |
| Prepared playground cut and required activation routing | 12 passed | Repository Bun runner, production schema, and SQLite oracle |
| Readiness loop and quiet-window regression | 4 passed | `repo tools exec --light bun -- test`, including neutral JSON vectors and a SQLite timing oracle |

## Readiness repair

The managed test route repeatedly waited for a source capture because the readiness supervisor imported an absent `🧱️stage-quiet/🟦️.ts` module. The existing loop test reproduced the missing import directly. Restored the missing leaf and supplied its bilingual wait text in the schema. It waits only when it observes a change to the selected stage's own input digest, uses the existing bounded settlement calculation, and clears tracking when the stage satisfies the digest. The pre-existing loop test and the added fixture test passed afterward. The managed registration test then completed locally.

The prepared playground suite also used a separate list of source-cut scopes. When the fixture gained XLSX, that list rejected the entire fixture before any CAD case could execute. The test now obtains the scope constraint from the authored playground request schema. All 11 prepared-cut tests passed, including CAD. The required-activation routing test passed separately.

## Remaining gates

- Fresh React playground startup was admitted after 574 seconds waiting for the generated-input phase. The running command is `SEMIO_LANGUAGE=en repo dev playground cad react prototype`. The first generated-input preflight passed admission and execution proceeded to the catalog stage, where a new 1,792 MiB stage request remains queued. The browser verdict is pending.
- The build-free `--serve-existing` launch was admitted, read the session and activation artifacts, and rejected the host and all four extensions because 52 host–guest contract files had changed since publication. A direct Vite launch also refused because it requires the managed compiler cache. These attempts produced no listener.
- The targeted CAD Rust history and convergence build reached generated prerequisites, then found insufficient capacity for a build lane image. A second single-job run with fleet offload disabled encountered the same lane refusal and was cancelled. The Rust suite has no current verdict. The Rust unit-cache dry run found no retireable lanes and only 3.2 GiB of reusable unit hashes available, so it was not applied. The source snapshot collector also listed no reclaimable entries.
- Fleet offload cannot access the macOS network volume. The repo fallback reported an 8-second replica divergence observation failure before running the targeted test locally. See blockers `g1-m16-392`, `g1-m16-395`, `g1-m16-396` and `g1-m16-397`.

The broader prepared-playground directory run reported 27 passes and six failures. The CAD prepared-cut case and exact CAD emitter-pin test passed. The failures were in GIS2D stage ordering, serial-growth fixture validation, Layout lease ordering, two XLSX preparation cases, and the fresh overlay test's missing `playgroundCatalog` binding. The focused result above covers the named tests only.

The Darwin shard policy derives a 39.9 GiB minimum free-space reserve from this 228 GiB host volume before the lane image's own minimum of 4 GiB. Free host space was about 31–32 GiB. The dry-run inventory did not identify enough approved cache reclamation to meet that reserve. The targeted runs were cancelled while waiting for a lane and did not compile the test crate.

The resident graph service reported one status client, no queued or in-flight plans, and no slice worker. `repo service host stop` drained it and reported success. Three MCP instances created alongside finished subagents were idle, had no build subgrant, and held roughly 2.7 GiB of reservations. Those three were stopped by exact process identity. The desktop launcher restarted them with about 299 MiB reservations apiece. The active MCP compiler work was preserved. The fresh browser command remained queued at catalog preparation after the cleanup.

The dependency generation collector and the source snapshot collector had no eligible entries in their dry-run results. The Bun dependency cache contained about 3.4 GiB. Purging it together with the Rust unit-hash cache would still fall short of the Darwin lane reserve and would discard inputs required by subsequent builds. No cache content was removed.

The normal playground obtained its catalog reservation after 595 seconds. It refreshed the registry to 75 plugin crates and 158 playgrounds, validated its retained session, and then queued at the generated-input stage. No TCP listener opened during these checks.

The supported isolated Cargo store avoids the shared lane image birth. A one-job retry reached the Cargo tool reservation. Its dependency preparation downloaded 36 missing registry crates and refreshed the CAD workspace `Cargo.lock` against the current path dependency manifests. The run is `20261220T021647684Z-15776-dzl3l5`. It still needs memory admission before compiling the test.

The locked metadata check `20261220T021722259Z-20909-nm7zo7` resolved all 44 CAD workspace packages and listed the `cad_editor_history_convergence` target. It completed without compiling. The stage-quiet tests were rerun with a regression for a stage that completes between two changed observations. All four passed with 42 assertions after the watch began a fresh quiet window in that case.

At the last check the playground (`12277`) and isolated Rust test (`12649`) were still running and waiting for memory. The playground had waited 246 seconds at generated inputs, and Cargo had waited 160 seconds with a current 3,584 MiB request. The active MCP compiler jobs were still working. The CAD ticket stays open. No Rust test or live preview/commit/undo verdict is recorded.

## Continued validation

The same playground launch finished generated inputs after 331 seconds of admission wait and published browser support. The next stage is boot components, which requires a separate 2,048 MiB memory grant. The existing isolated Rust test also remains live and has not printed a compiler or test verdict.

The ticket's `watch-cad-serve.ts` is running as `20261220T022224427Z-36383-7ao2ze` (command session `45602`). It watches the repository's ready lease for the exact live CAD launch (`51370`, command session `12277`) and invokes the full authored time-travel scenario against that listener in English and German. Reports go to this ticket's generated directory. The watcher will fail if the launch exits before publishing a ready listener. It has reported that it is waiting for the listener.

## CAD extension suites

All four boot extensions passed their declared TypeScript suites against the published spatial session package using the local repository tool registry. Spatial Shape, AEC Building, and AEC Building Structure passed two tests each. AEC Building Energy passed one. The four run records are `20261220T022751021Z-50557-sw5xm5`, `20261220T022753183Z-50681-x471bp`, `20261220T022754476Z-50751-kioogb`, and `20261220T022756184Z-50860-yp6nvv`. These results verify the extension-side contracts exercised by Vitest. The fresh browser still must load these components together.

The prepared-playground directory rerun `20261220T022700938Z-48412-5xtemj` had 28 passes and five failures. The fresh overlay test now passes on the replicated worktree. The preceding five non-CAD suite failures are still present. The CAD prepared-cut case and exact emitter-pin case passed again.

The background `repo-mcp:install` holder exited and its reservation disappeared from the capacity ledger. The remaining MCP build and queued work still left less than 2,048 MiB available to the CAD boot stage. The Rust test, fresh launch, and browser watcher were all observed live after the extension runs. No new Rust or browser verdict was published.

The repository's Playwright executable probe passed in run `20261220T023236585Z-63363-vlmnu0`. It verified that both the locked Chromium binary and its headless shell are executable in the managed browser cache and satisfy the host requirements. The probe did not start the CAD app. I used the light probe after cancelling my queued generic tool verification to avoid adding another reservation ahead of browser acceptance. The macOS Worker Status service remained below the warden's guarded restart threshold, and the remaining OS MCP compilation had an active Cargo growth request. Neither process was stopped.

## Compiler admission and fresh boot retry

The isolated CAD Rust test entered compilation. The original fresh React playground obtained the 2,048 MiB boot reservation after 926 seconds, then exited while refreshing the DWG dependency lock. Its pre-snapshot Cargo probe inherited the checkout's deliberately refusing default `rustc` ingress. No listener opened and the original watcher failed as designed. A managed isolated Cargo metadata run without `--no-deps` (`20261220T023857302Z-78781-tmzc50`) successfully resolved the DWG workspace and downloaded missing registry crates. I then started a fresh CAD playground (session `31345`, PID `80698`) and armed the bilingual acceptance watcher again (session `92976`). The isolated CAD Rust test continues as session `12649`.

Fleet host status showed seven free workers, but the launcher rejected `g1-m22` in its ready loop. I cancelled my pending probe for that worker before dispatch. `g1-m13` reported ready and registered, but the exact signed `test-file` request was declined for insufficient scheduler headroom (`20261220T023546527Z-72121-3eh6k8`). No remote test ran. This attempt also exposed a stage-quiet schema mismatch after a live replica update. I reconciled the concurrently added Python and loop vectors with the existing source-settlement policy and SQLite fixture, and resolved a duplicate type name in the readiness entry. All seven tests passed with 62 assertions (`20261220T023840022Z-78242-tq6an1`).

The run-source route now opens the existing issued Cargo preparation scope for the selected component owners and any extra native manifests. It passes the bounded compiler environment and its lease control into the lock refresh and releases the scope before starting snapshot capture. The targeted regression failed when the route received the unissued environment and passed after the change. All three targeted tests passed with 50 assertions (`20261220T024153080Z-84630-w51fbp`). The unfiltered run-source check had separate failures in the pending snapshot fallback diagnostics and WGPU selection export. The fresh browser retry was still waiting at generated inputs, and the isolated Rust test was still compiling framework dependencies.

The repository declares an exact browser acceptance target, `@semio-tech/cad-cad-rs:test-browser-acceptance`, with CAD React activation as its dependency. I tried that target through fleet dispatch. The first request (`20261220T024349923Z-90229-xf8vmo`) had no worker with its requested 3,072 MiB. A retry requested 2,048 MiB, the known local boot minimum, and received HTTP 503 from the fleet cache health endpoint (`20261220T024532910Z-95372-tploae`). Neither attempt ran browser acceptance. The local Rust compile and React watcher remained live.

A managed 22 GiB reclamation dry run could not complete its inventory because products had a stored charge quote of 15,029,239,808 bytes and the policy quoted 16,105,078,784 bytes. Read-only storage diagnostics also reported missing products and Rust backing files, even though the cache ledger identified both as mounted and the corresponding `fixed.dmg` files and mounted data roots were present under `.cache/b`. The shared machine freed about 5 GiB during observation. I did not reset either partition. The signed, non-destructive local worker inspection `00f933ad44a6` has been requested and is awaiting the worker's result.

The shared component-owner preparation now borrows the same issued Cargo scope for guest and native manifests across component entry points. The normal renderer-only source capture supplies its declared WGPU Cargo package and skips component planning when the selection contains only Cargo work. Snapshot lock settlement reports why it falls back to the full workspace scan. These changes reconciled the concurrently added route tests and preserved the CAD component selection. The unfiltered component driver and run-source check passed all 25 tests with 307 assertions (`20261220T025121142Z-12596-1c91pf`). The new CAD React launch advanced through generated inputs, catalog, and browser support and is live at boot-component source admission. The Rust suite is still compiling. Neither has a terminal CAD acceptance verdict.

The live React retry continued beyond the lock refresh that stopped the first browser boot. Its bounded Cargo preparation advanced through the selected CAD component owners and synchronized the AEC Building Energy extension. Source snapshot and browser readiness remain pending. The separate native Rust job is compiling required CAD dependencies. The ticket's `watch-cad-rust.ts` (session `52489`, run `20261220T025325709Z-17762-0uvon8`) watches the exact native test run record and, on success, starts `repo cargo --store=isolated --configuration=prototype --parallelism=1 -- test --workspace --locked --manifest-path` for the CAD artifact workspace. The full family suite follows the focused diagnostic rather than competing for the same memory while it compiles.

The fresh CAD browser boot captured and published the immutable source snapshot `7fa67bde99bf` after two observations. It contains 188,512 files and measured 1,821 MiB. The snapshot collector could not refresh the unrelated hub lock offline because `geo` was absent from the shared registry. It retained that lock as captured and the CAD boot stage stayed live. The focused Rust job continued compiling and the watchers still had no terminal result.

Boot-components adopted the snapshot as its build root with full digest `7fa67bde99bfc0c713e51296b1ddcbf6f589771a3bcb7c5232053d95d8b90fdb` and started the native descriptor emitter prerequisite for the prototype. The repository retired a previous snapshot and host free space recovered from about 21 GiB to 24 GiB. The focused Rust job continued compiling and the four managed local handles remained live.

The CAD component driver rejected the cached native descriptor emitter because its executable lacked the required compiler observation and took the normal rebuild path. It restored the managed scheduler helper and produced a native Cargo compilation plan with 616 units in the bounded machine-local prototype lane. That process and the separate CAD Rust test were both live on the latest check. No browser listener or final test result has been emitted.

The native history/convergence build reached the first-party CAD packages, including the interaction specification, geometry import model, and the building, shape, solids, surfaces, energy, structure, and FEM catalogs. The fresh browser boot continued emitting compiler-artifact records against the retained source snapshot. Neither run had exited, and the bilingual browser watcher had no ready listener.
