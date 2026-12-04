# Canonical CAD Launcher Smoke

The server-only smoke invoked `repo run @semio-tech/framework-os-dev:dev-cad-react-prototype --exclude-dependencies` on an ephemeral loopback port. Its source receipt recorded live-tree digest `7f940362ec77`; the command reported that later shared-tree edits could affect the run.

The local 309,144,830-byte exported component hashes to `789ca984495d5cd63c217ae18bf53971a71ecbdc97bfeaf04e5aa37676b976f2`, matching the staged cached component receipt. This does not establish a served-byte verdict.

The canonical launcher never reached HTTP readiness within the script’s 360-second limit. After capacity admission it waited on the sole busy project graph slice worker, with one load ahead; at the deadline the graph wait had reached 301 seconds. The script terminated its process group, Repo reported cancellation and released leases, and a process check found no remaining smoke or target process. No browser or heavy build ran. The HTTP route, served receipt and transpiled-core digest checks remain unverified on this invocation.

## Scoped Recovery Inspection

The existing `--exclude-dependencies` already selects the single `@semio-tech/framework-os-dev` owner. Its graph selection nevertheless enters the shared resident slice pool. `--workers=off` changes action worker execution, not this pool; the top-level spelling was rejected by the installed launcher. A read-only `repo show project @semio-tech/framework-os-dev --graph-policy=current --lang=en --json` returned that this machine has no sealed generation for the project and advised a whole fresh graph read. No equivalent documented direct CAD server script was found in the package scripts; they route through Repo.

A subsequent read-only status showed one live resident plan and no computed plan; the graph slice worker held an exclusive graph scope in `repository:graph-cache-inventory`. Capacity reported a 1536 MiB graph-plan reservation with a 7172 MiB growth request waiting for headroom. Two process samples three seconds apart showed that worker CPU time increasing from 1:04.50 to 1:04.87 and RSS from 663,680 to 677,536 KiB. This proves it remained alive and performed some work during that interval, not that a receipt failed to retire or that it would complete. The inventory implementation recursively walks optional graph-cache entries, reporting and yielding every 64 entries (`🏗️build/📥️inputs/💾️storage/🟨️.mjs:57–61`). Further phase and capacity telemetry is needed to distinguish a slow inventory, storage wait, capacity wait or another stall.

A scoped Repo improvement candidate is to bound or decouple optional cache inventory from selected-owner graph admission and test cancellation and lease settlement while an unrelated inventory is busy. This is a proposed direction, not a proven code fix. No second server retry or shared-process intervention was made.


## Exact rebuilt target reached Nx preparation

The later run against component 2216a48900a2 reached Nx initialization after selected-owner graph planning. Nx exited 1 before HTTP readiness while statting project-graph.json in graph namespace 1949e449008aa280d2e1. That namespace contained only its identity and lock. An older namespace had the three expected graph files and publication receipt. Repo reported that 104 of the 176,168 observed source files changed during the invocation.

Source inspection found that the stale manifest keep case can report successful return after recording only three filenames under that manifest, leaving no project graph in the cold Nx namespace that immediately stats its file. A corresponding metadata-only marker appeared around the failure. The captured output does not tie that marker to the exact invocation. Since the shared graph namespace lacks the source manifest key, writing stale graph bytes there would break publication isolation. The supported Semio backend is running the same launcher target and artifact while this Nx failure remains documented.

[Publication custody and fleet audit](remote-checkout-attach-investigation.md)


## Semio backend reached the exact Vite serve task

The alternate supported backend ran the normal CAD serve action. The action verified five of five staged components against their source and activation receipt, then found the managed NodeGraph engine package directory missing from the prototype products store before starting HTTP. The missing digest 0eac234ec2c308c96333b196 is derived from the exact declared NodeGraph producer path. The Surface and Editor managed package directories were also absent. The native fallback can use source-side bindings and did not publish these canonical products. The normal prepare target declares their Wasm producer actions as dependencies. This smoke used the preactivated exclude-dependencies mode, so it had not requested those independent products. Their three declared Wasm targets are now being executed through the Semio backend in one serial owner plan.


## Authentic publication and Semio receipt handling

The three-project Wasm run inspected 520 owners before any producer started. I canceled that owned planning invocation and tried the producer command directly. Its existing authority check correctly refused execution without an Original parent Script process invocation. The selected Surface target then reached the Semio backend with task dependencies excluded and failed during input resolution because the existing 2d-booleans project was absent from its selected source graph. The selected producers are now running with declared prerequisites intact.

The font compiler target compiled and published the actual 9,311,448-byte pack-typst-font-assets executable with its correct managed owner and artifact manifest. The Semio backend marked the action failed because the task receipt file was missing and skipped the font publication dependent. A source comparison found that Semio lacked the existing receipt issue and settlement lifecycle used by the other backends. The executor now issues a per-task receipt and settles it before output capture. One focused law passed 17 assertions, including a real subprocess and subsequent store capture. A fresh standalone fonts invocation can consume the already-published correct executable while the dependency batch proceeds.

[Semio store receipt fix and law](semio-font-store-receipt.md)


## Cold receipt and graph handover

The full Semio executor regression file passed 39 tests and 356 assertions. The selected engine and font publication retries keep normal producer authority and dependency reads. They skip Semio task cache lookup because an exact exclude-dependencies graph omits source-input owners needed only to compute the transitive cache key. The scheduler still captures and checks the declared product receipt. This avoids publishing an incorrect cache key for an incomplete source graph. The installed toolchain and the font executable were already independently present.

An older graph host holds one in-flight slice while the current host waits for handover. The older service carries a live socket from an unrelated Norm run-many invocation. The exact active slice subscriber is unproven, so the shared host remains undisturbed. Repo reported that none of the Surface, font or CAD dev projects has a sealed generation available under current policy. The own Surface and font requests remain queued behind graph handover and capacity.

[Host generation and live subscriber evidence](remote-checkout-attach-investigation.md)


## Check the launched browser after HTTP and artifact verification

The queued standard-launch smoke now continues from HTTP and served core hash verification into the real bilingual CAD surfaces journey on its own loopback URL. It asks for a 3,072 MiB Repo browser grant and requires exactly 14 passing assertions. Those assertions cover both Ready beacons, all four rendered windows, terminal archive load, object selection, stable canvas hover and the actual document language. Each invocation writes its own browser receipt and screenshots beneath its named ticket output. Use `--server-only` for the preceding HTTP and hash gate in isolation.

Six focused wrapper checks passed for a complete receipt, a short receipt, a failing assertion, a missing receipt, a nonzero browser exit and timeout. They also verified the exact URL, output destination, recognized memory grant and process cleanup request. These checks cover receipt handling only. The real browser gate still needs the queued managed inputs and standard launcher.

The superseded host recorded a sealed two-owner exchange for its Infinite slice. A fresh read-only lookup of the exact font owner with `--graph-policy=current` exited 1 because the local checkout still held no usable sealed generation for that owner. This does not publish fonts or allow the pending producer to bypass the current worker. Both original publisher requests remain live.


## Full dependency launch verification

The smoke now exposes `--with-dependencies` for the established canonical target. This invokes its declared preparation and activation dependencies and retains the same served digest and bilingual browser gates. The already-queued smoke continues to check the preactivated route first. A three-case wrapper check verified the exact preactivated, full default and full Semio command vectors, and verified that an early launcher exit propagates. This check did not start an application server. A full command must allow for a possible clean component build and use the exact expected artifact digest for that run.


## Served descriptor parity

After the raw CAD receipt and transpiled core hashes pass, the canonical smoke now reads both committed descriptor formats for the CAD plugin and all four extensions through their authoritative Vite route names. It compares Pack bytes exactly and compares parsed JSON values, then starts Chromium. The same browser gate applies to the preactivated and full dependency routes. Current local staged pairs still match all five source pairs.

The lightweight HTTP fixture exercised ten exact URLs with the committed bytes, verified tolerant JSON formatting, and rejected both a corrupted and a missing extension Pack. The first run exposed an unescaped Unicode route prefix; the verifier now encodes the complete pathname. This tests the verifier and its real source fixture. The managed Vite host has yet to serve the new check. [Reproducible HTTP fixture](test-served-cad-descriptors.py)

## Prepared artifacts and independent full-launch identity

A current filesystem verifier rechecked all five staged CAD Pack and JSON pairs against their committed sources. All matched. The managed full dependency run can republish a different component, so the existing frozen raw hash and its transpiler files cannot automatically attest that run. The current activation receipt shows why reading it as a raw hash would be unsound. Its CAD row artifactSha256 begins 31256fc0, while the staged component receipt's raw wasmSha256 begins 2216a489. Preserve the independent exported component identity and matching transpiler outputs. The existing withComponentModelV1 reader authenticates both the raw receipt and model bytes under issued product custody; a smoke process outside that authority cannot substitute the activation row hash. No server verdict is established by this check.

## Explicit full-build core reference

The normal smoke now accepts an explicit transpiler output directory paired with the independently verified exported component SHA-256. A declared full dependency run can produce a new artifact, so it can verify that export without comparing its cores to the historical fallback directory. The old preactivated run retains its exact default reference. The option never derives its expected artifact identity from the served receipt.

The red case reproduced rejection of the new argument. Two green wrapper cases checked order and exact process arguments for both full dependency and preactivated paths, including the paired digest, transpiler directory and descriptor check. They did not start a dev server. See test-canonical-cad-reference.py and the generated canonical-cad-reference red/green logs.

## Exact bilingual surface receipts

The smoke now checks all 14 named English and German journey outcomes from the neutral surface roster. The red fixture reproduced false success when a duplicate or a French row replaced a required receipt. The corrected wrapper rejects both, accepts the exact roster, and rejects a failed named check. The three roster laws and two existing launch reference laws passed. The managed browser itself still awaits publication.

## Independent managed reference HTTP comparison

The full launcher wrapper can accept a separate managed reference. The CAD HTTP verifier checks the exact published receipt bytes and raw component digest, then streams and checks every named core digest and byte count. The offline fixture exercises the actual Unicode Vite URLs, an exact pair, unchanged raw identity with changed receipt bytes, a same-size modified core, a wrong-size core, and duplicate or foreign reference names. Published identity alone does not establish source freshness, and the fixture does not establish that the normal launcher has started or that the real producer has published.

Use `--with-dependencies --collect-managed-reference` on the ticket smoke to run the real issued `plugin-reference` command after the standard launcher reaches HTTP readiness. The captured CAD published identity then supplies the exact HTTP receipt and core reference. The test verifies command order, exact selection, isolation from a fallback reference and preservation of both existing reference routes. Four wrapper tests, three surface roster tests and four actual local HTTP fixture tests passed. The declared Semio catalog output exists and contains the deployed CAD entry. The issued reference command itself has not completed against the real publication. See [production implementation and limits](component-reference-implementation.md).

The live pinned Vite loader accepted the exact current CAD config, including its authored stdio claims plugin, after the Bun source repair. The check supplied the same explicit bounded compiler cache as the native fallback and stopped after config resolution. This proves config evaluation; actual server readiness remains a separate gate. See `🗑️generated/current-cad-vite-config-native-corrected.log`.

The HTTP verifier shares the production closed published-reference contract. Its expanded fixture reproduced acceptance of a reordered core roster and a spurious freshness field before the correction, and rejects both after it. All six HTTP fixture laws passed, including the native fallback digest-plus-cores mode. The managed publisher still decides source freshness. The cross-process fixture now separately proves a genuine selected-target Original can carry the catalog and plugin arguments to the real reference reader in an owned child. The normal Nx fork has its own pending verdict.

The first managed Surface producer finally returned a verified graph, then exited because the host scheduler physical lock was unavailable for 30 seconds. No Wasm publication was reported. To avoid a per-project graph and scheduler setup, the next guarded run selects all three exact renderer Wasm projects in one Semio prototype batch with task parallelism one. The independent font producer remains live. See `🗑️generated/canonical-cad-renderer-wasm-after-lock-refusal.log`.

## Full standard launch scheduled after the current producers

The full default launcher smoke now waits for exact terminal exit rows from the one renderer batch and the one font producer. A nonzero producer exit returns immediately without starting the launcher. Partial logs never count as publication and the wait is bounded. The launched target still runs its own declared dependencies and retains managed publication custody, descriptor parity and the bilingual browser checks. Six wrapper tests and three surface receipt tests passed, including producer handoff, failure and timeout. The single actual full smoke is live in `🗑️generated/canonical-cad-full-current.log` and is still waiting for the two producer exit verdicts.

## Standard launcher admitted

The dependency-inclusive named target obtained the 512 MiB initial grant under `fNjYa4FE6YTQJtoX8VuInA` and entered planning for graph identity `440cffa5563d`. The launcher log subsequently reported waiting for the preceding graph service generation (PID 71824) to finish its one active slice request. The following capacity sample showed that generation waiting for 6,553 MiB with only 3,359 MiB spare. The managed target and exact renderer/font publication checks still have no verdict. See the generated `canonical-cad-full-resumed.log` and [delivery checkpoint](cad-progress-and-delivery-2026-12-03.md).

The full launcher originally recorded digest `3fa816032267` while declaring that it reads the working tree and later edits can affect it. This keeps it useful for the latest CAD correction. Use the actual named publication and consumed-source evidence to establish whether it built the authored face orientation change. The old fallback component remains the bilingual red evidence.

The previous graph generation PID 71824 obtained a fresh graph-plan grant, `1xeuZBkkOzFIzWp9tQpXCg`, seen running at 2,279 MiB reserved while the standard launcher was still in handover. The direct Cargo build route remains available for a focused replacement component if necessary. Its source snapshot and its successful JSON compiler artifact row must identify the fresh build before staging. The direct build has not been submitted while the live-tree launcher and the graph generation are progressing.

The canonical browser entry now runs the same bilingual OBJ round-trip contract as the private browser runner. The existing surface receipt has 16 required rows and refuses a missing round trip in either language. Four roster tests passed, the canonical entry transpiled, and importing the round-trip entry exposed its runner without executing a journey. This lets the existing standard launcher test the same download, fresh picker, winding, geometry, placement and undo/redo contract once its already-admitted host is ready. The predecessor graph worker processed inventory and was later observed stopped while its reservation sought growth to 7,428 MiB. No target execution or publication is inferred from that progress.
