# BIM release readiness

The release target is `@semio-tech/framework-os-dev:build-bim-react-release`. The GitHub Pages checkout is the sibling `bim.semio-tech.com` repository. Its CNAME is `bim.semio-tech.com`. It already holds hashed asset trees and a packed BIM component. Publication is local and preserves the checkout metadata for the archivist.

## Release checks

- The release target completes and emits a static distribution containing the BIM component and browser entry.
- The publication plan validates all required assets before applying. The resulting tree serves from a Pages-like host without special response headers.
- A fresh browser opens the Demo model in Editor and Viewer. World draws the selected model geometry in both roles. Plan, Section and Schedule mount where offered. Capture elapsed time for these first-use points.
- Browser acceptance covers editing and persistence, distinct House and Office fixtures, exporter downloads and external format readers. Existing prototype checks live alongside this report. Release results require a run against the release bytes.
- Run keyboard and pointer checks in English and German. Check mobile layout and release smoke on the supported browser and operating-system combinations.
- Where the BIM editor connects to a shared hub, exercise two local-first clients, a brief connection loss, and rejected writes through the viewer role. Verify archive reopening separately from live collaboration.
- The build is staged in the Pages checkout after verification. GitHub Pages deployment follows the archivist’s commit and push.

## Current runs

- Release build `20261226T131407011Z-76638-hgsvi9` reached project graph capture after a host-memory wait. The fleet reported zero idle workers.
- Existing-site baseline browser probe `20261226T131701049Z-90532-1btb9b` is queued for memory. The [smoke runner](pages-smoke.ts) reads the [scenario fixture](pages-smoke.json) and uses the repository browser launcher and Pages-like server.
- The prior Pages manifest lists 132 large entries. All 132 matched their 16-character SHA-256 prefixes, covering 134,117,942 bytes. This establishes integrity of that baseline checkout.

## Source changes and remaining coverage

- Section picking limits unfilled-opening hit targets to the visible horizontal span, including rejection of zero-width boundary touches. The eight neutral cases agree with the polygon-clipping library oracle.
- Editor deletion includes a regression for repeated explicit library IDs. Registering an entity kind with no deletion cannot currently be reached through the model registry.
- The BIM development contribution provides bilingual Pages metadata and imagery to the existing site publisher.
- The BIM README covers the three published examples, editor and viewer roles, model review, supported interchange tasks and document archives in English and German.
- IFC import has known gaps for third-party parametric ramps, curtain walls and pitched roofs. Existing importer diagnostics report the elements it cannot recover. Full IFC compatibility needs its own conformance evidence.
- Check release smoke results against the new artifact. Source inspection, previous prototype acceptance and baseline asset checks cannot establish release behavior.

## Verification so far

- Both site contract tests passed through the repository’s Bun tool route. Ajv validated the declaration, and JSDOM checked loading markup and explicit example and viewer parameters. See [publication](BIM-SITE-PUBLICATION.md).
- The cold-start audit found 29 assets named for prefetch in the existing deployment and a 37,785,615-byte embedded wire estimate. The compressed BIM core contributes 35,313,342 bytes. See [startup](BIM-PAGES-STARTUP.md) for what the inventory can establish and what needs browser timings.
- The focused Rust section test hit the MCP timeout. Its CLI retry is `20261226T132322001Z-24423-uhe2uy`. See [section opening picking](section-opening-picking.md).
- The Pages checkout had no local Git changes at the start of this work. The new publisher requires its own ownership manifest, so the first publication must be built and verified in a fresh ticket output directory before replacing the deployable files.

## Reproduce the checks

Run the release build from the workspace root with `repo run @semio-tech/framework-os-dev:build-bim-react-release --language=en`. The workspace routes release-mode dependencies by the target name. The expected output is `.cache/b/p/m/vite/release/e7b5bcd7dcfad6ef/out`.

Use the [site publication command](BIM-SITE-PUBLICATION.md) with an empty directory under this ticket’s `🗑️generated` folder. Run the browser check on that published folder, which contains the actual Pages HTML and assets.

```sh
repo tools exec bun -- '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END/pages-smoke.ts' '<published-site-folder>'
```

Capture the initial Demo Editor and Viewer open time, the three largest resource transfers in each role, and whether the committed project name edit succeeds. Use the same host and browser mode when comparing builds.

## Additional run evidence

- The bilingual loading check, explicit House viewer route, and publication declaration tests passed in `20261226T133540821Z-95391-u48s8l`.
- The independent SQLite delete oracle passed in `20261226T133511694Z-93229-1fv0ht`. The two managed Rust routes reached their test-runner timeouts while waiting for capacity. See [editor delete](editor-delete-research.md).
- Fleet graph request `20261226T133044624Z-61235-gel4qa` found no eligible worker and expired at the infrastructure deadline. Native local graph planning continued. The retired-cache dry run found no eligible entries, and the leaked-process dry run received no worker observation.
- The [publication rehearsal](pages-rehearsal.ts) passed in `20261226T133737660Z-4531-003xzd`. A minimal shell rendered with the BIM declaration produced six files, the applied publication matched its dry-run file inventory, and repeating the plan found zero writes. It exercises the publisher independently of the release compile.

## Release infrastructure

- The selected graph continued discovering owners after its durable checkpoint count stopped at 153. The graph volume had 437 MiB available of 6,143 MiB. The checkpoint writer reserves one tenth of a volume of this size, plus the space needed for the checkpoint; the status is consistent with that disk headroom guard.
- Targeted graph collection, including a 2 GiB reclaim request, proposed zero removals. A general cache dry run saw ongoing collection by the same live graph process. The host volume reported 7% free. See blocker `g1-m15-501`.
- Leave the Pages checkout in its prior deployable state until a newly built release passes the publication and browser checks. The new browser smoke runner remained queued while the graph worker held the largest memory grant.

## First release attempt

- The release run exited 1 during graph planning. Its service log reports `ENOSPC` while writing project facts, and the graph image subsequently showed 32 MiB available. The final closure-worker handshake also failed because the captured source content directory was absent from the child. Both issues occur before BIM compilation.
- The [browser baseline](pages-smoke.ts) reached the existing Demo House editor with Plan, 3D, Section and Schedule labels and no page or HTTP faults. It timed out waiting for the expected 3D canvas selector. This run does not verify indexed geometry, editor changes or the viewer. A diagnostic retry records the surface IDs and canvas count.
- The Pages checkout has the existing deployable tree. The release and both Rust regressions still need verification on a successful build/test run.
- Graph-inference collection `20261226T135550975Z-81488-fki40r` repeatedly hit the same missing captured-source directory as the release worker. It was cancelled with exit 130 after reproducing that failure. Reclamation of persisted owner facts has a separate ownership gap, tracked in [graph cache recovery](graph-cache-recovery-research.md).
- The browser probe now locates each surface by its declared renderer ID and checks that the current 3D geometry revision submitted a nonempty frame. The first probe omitted the closing bracket of the renderer window address.

## Latest validation

- The cohort-controller test passed with 522 assertions in `20261226T140722870Z-35144-y62rmo`. With the captured-source worker fix, real graph-inference GC finished in `20261226T140737330Z-35974-x163jx` without the worker startup failure, and reported zero entries reclaimed. About 74 MiB remained on the graph image.
- Both baseline roles reached the rendered fixture. The editor activated after 2,658 ms and the viewer after 3,142 ms in the same local diagnostic run. Both received the four Demo House wall instance IDs and recorded a draw of the west wall at revision 1. No browser page or HTTP faults were reported. The diagnostic runner had required a specific inline index encoding, while the staged app uses a compact mesh descriptor. The revised check tests fixture identity and actual draw evidence.
- The two BIM Rust regressions now share CLI run `20261226T141124982Z-47295-obwy08`. Its dependencies were installed and Cargo compilation started. The previous section-only run was abandoned while waiting for capacity.
- The full existing-Pages smoke passed in `20261226T141745699Z-66796-3lv35v`. The Editor drew the Demo model and mounted Plan, 3D, Section and Schedule in 6.40 s, then committed the project-name edit. The Viewer drew the Demo model and mounted Plan in 3.03 s. Each run recorded 74 resource entries with 54,670,391 total encoded-body bytes. This sum can include repeated cached reads. The probe now also reports actual transfer size separately. These timings describe the current Pages baseline on the local stand-in host.

## Release retry

- The captured-source worker fix is documented in [closure worker contents](CLOSURE-WORKER-CONTENTS.md). Mock cohort validation passed and the real collector exercised the worker successfully.
- The old graph host was drained and stopped through `repo service host stop` after confirming no queued or in-flight requests. The following graph-inference GC recovered zero bytes and reported 77.68 MiB free in the graph volume.
- The new official release run is `20261226T142725785Z-94919-l8elch`. Persisted-fact eviction remains outside the accepted collector. The [recovery design](graph-cache-recovery-research.md) records the detached publisher custody that must be established before eviction can be enabled.
- An updated fleet status reported seven free hosts. Graph and section-test dispatch still stopped at the local tool freshness reservation before sending work to a worker. I cancelled those queued attempts after the admission limit so the local release and Rust regression runs could continue. Receipts: `20261226T144239884Z-87785-fsmn2o`, `20261226T144239884Z-87784-wc67xa`.
- The second release run exited 1 in planning. Its final minimum slice measured 1,645 MB and the broker could grant 891 MB. A preceding slice needed 1,223 MB and received 777 MB. The captured-source readiness failure did not recur in the final error.
- I cancelled the combined BIM Rust run after dependency compilation to free its reservation for a release-only retry. It had not executed either Rust regression. The independent polygon and SQLite fixture checks remain passing.
- With the local Rust regression reservation released, the release-only retry `20261226T145936101Z-22840-f9qusj` promoted a fresh task implementation snapshot, captured the live sources, and entered graph planning. It is still waiting for the graph slice’s memory grant.

## Third release attempt

- The storage manager recreated the managed graph image at 14:56 UTC. The replacement initially had about 6 GiB free, and the release-only planner wrote 146 durable owner checkpoints within 800 seconds. Its live host reported zero lost or failed writes and began resolving command source packages.
- The Pages working tree remained clean in `20261226T151453962Z-7093-9r479o`. Both checkouts are on the same filesystem and the custom-domain file reads `bim.semio-tech.com`. The new build output is still absent.

- The release task invokes the owned distribution command `build bim react release`. The command bundles already staged prerequisites and requires the supplied plugin catalog. The graph target selects the BIM components, renderer and runtime engines, web support, fonts, canvas assets and shared site assets. The direct bundle command alone cannot establish that these prerequisites came from the release source. No exact alternative with all prerequisite receipts was found.

- At 35 minutes, the third planner had persisted 240 checkpoints with no queued checkpoint writes. The managed graph image still had 1039 MiB free. The earlier attempts failed before executing the release task.

- The checkpoint writer began postponing writes at 252 durable records. The planner continued discovering owners. Its host log reports a 644,140,236-byte reserve, while the managed volume slipped below 400 MB free. Read-only inventory found about 2.63 GiB in selected persisted owner facts, 2.35 GiB in inference progress, and 612 MiB in selected partial snapshots. The selected and optional stores share the fixed 6 GiB image.
- Standard streaming gzip at level 1 reduced a 13,014,407-byte selected record to 1,145,514 bytes in 129 ms and a 12,666,276-byte inference progress record to 556,735 bytes in 85 ms. This was a two-record feasibility sample with no writes to the managed cache. The existing allocation receipt and exclusive kernel custody rules rule out a supported in-place enlargement.
- The [loading panel regression](EDITOR-LOADING-PAGE.md) and 21 site tests passed after the host’s hidden-body issue was reproduced. The [publication rehearsal](pages-rehearsal.ts) passed again in `20261226T154257367Z-82404-net9x2`. The [Pages cache audit](pages-cache-audit.md) records the current worker and the upgrade checks for a finished artifact.

- The third host reported an `ENOSPC` while publishing optional inference progress for 297 projects. The planner remained live, passed 230 completed owner checks, and discovered 349 candidates. Managed cleanup released partial workspace data and returned roughly 776 MiB of free space. This is a partial memo failure with the release still active.

- The checkpoint owner now writes version-2 gzip packs with independently compressed owner records, compressed and plain lengths, and hashes over the original bytes. Tests covered schema and an independent `fflate` codec, reuse and rotation, torn-tail handling, durability and writer custody, and rejected over-expansion by the actual reader. The final focused run was `20261226T155632516Z-64932-z8uca5`. Existing slots remain governed by their writer custody and idle retirement. The background owner retains the synchronous durability contract, so individual large records can pause its worker while compressing. The running release keeps its captured implementation. See [graph cache recovery](graph-cache-recovery-research.md).

## Graph admission refusal

- The third release attempt `20261226T145936101Z-22840-f9qusj` ended with exit 75 after 3,506.659 seconds. It reached 1,845 projects against the 1,000-project admission limit, with 1 selection edge, 1,838 file edges and 6 task edges. The heaviest first admitters were Puzzle (834), the BIM component (281), the OS node graph (276), OS dev (161) and the editor (158). The dependency scope must be corrected before repeating the release. The emitted source drift report counted 229 of 207,863 files with live changes, starting with Cargo.lock.
- The Pages working tree still holds the existing verified release. The canonical output was absent. The native regression command restarted after graph admission released its reservation.

## Scoped release retry

- The refused third cut used every distribution engine. A concurrent change now derives engine prerequisites from each site’s authored browser session factories. BIM declares an empty factories list, so its release selects the renderer engines without Puzzle. The focused BIM catalog regression uses Ajv and an independent projection. All five facet tests passed in `20261226T160129354Z-91832-0l1z30`. The new distribution script and Vite now apply the same factory-derived facet to artifact inputs. A real admitted result remains necessary to measure the full closure.
- Fourth release `20261226T160226114Z-95881-2uubwc` requests `--source=snapshot` so the target and its graph use one immutable snapshot and publish only declared outputs to the live tree. It is first waiting for the host’s 2,304 MB run grant. Native regression retry `20261226T155831681Z-76953-dymv4l` is waiting for its Cargo reservation and selected the managed plain-store fallback because the case-sensitive compiler image is absent.

- Dry-run graph collection `20261226T160418809Z-6166-whpqgk` completed and found zero eligible entries for reclamation. The native regression retry was cancelled with exit 130 while awaiting its 1,810 MB reservation so the immutable release could move up in line. Neither Rust test executed on this retry. Its independent geometry and deletion-oracle checks remain passing. The scoped release was still short by 882 MB at 301 seconds. Other live component and staging builds were progressing and retained their grants.
- The full engine prerequisite, artifact-input and Vite coherence check is in [BIM engine admission](BIM-ENGINE-ADMISSION.md). The repo’s closure receipt is tracked as `g1-m15-540`.

## Managed graph image recovery

- Fourth release `20261226T160226114Z-95881-2uubwc` obtained its run grant, captured 207,908 files and bound the result to source snapshot `sha256:1d0bcec36505…`. The graph saw 562,405,376 bytes free against the 1,073,741,824-byte original-publication floor. Its optional headroom scan reported zero retired files and exited 1 before evaluating the scoped admission.
- The bounded full cleanup dry run `20261226T160821615Z-25652-62dn4l` proposed about 87 MiB in unrelated stores. Graph-specific cleanup found no eligible records. The native graph reset is the authored `repo run repo-cache-reset:cache-reset-graph` step. A generic dry run with extra flags entered ordinary graph planning and was cancelled before it ran anything. Immediately before the reset, the repo host reported zero queued/in-flight requests and no slice worker, and the lease report showed no registered graph holders or grants.
- The native owner reset succeeded in `20261226T161558597Z-64550-arfmzp`. Its exclusive maintenance step quarantined and retired one 6,441,402,368-byte logical graph image containing derived facts. No source or published site files were involved. Fifth release `20261226T161632824Z-67542-34wv39` uses `--source=snapshot --snapshot=last` to retain the exact narrowed source rather than capturing unrelated newer changes.

- The [Pages smoke probe](pages-smoke.ts) now optionally opens the old release first and swaps the local server to the new files at the same origin. It checks worker takeover when the worker bytes change, verifies the new page identity and the Viewer’s drawn model, and checks unknown-route fallback. The probe transpiled successfully in `20261226T162150029Z-97705-y8wn46`; the upgrade check still requires a genuine release folder. The optional second argument is the old checkout.

- Fifth release `20261226T161632824Z-67542-34wv39` received 2,346 MB after 405 seconds. The repository reported that lane `repo-4` no longer held source `sha256:1d0bcec36505…` and returned exit 2 before starting the target. Sixth release `20261226T162324221Z-5597-8zte4i` follows the owner’s recovery instruction and requests a fresh immutable snapshot. The graph-only reset was unrelated to source storage custody.

- Sixth release opened the recreated 6,143 MiB graph image with 6,122 MiB free. After 120 durable owner checkpoints within five minutes, it still had 5,594 MiB free. A production progress pack had a version-2 header and was 3,491,010 bytes. This confirms the live scoped retry is using the compressed codec; it does not yet verify the full graph, compiler, or publication.

- The checkpoint owner now calls the existing progress-pack retirement scanner when original graph headroom remains short. The new path carries actual exclusive image custody and the scope’s writer lease, skips uncertain holders or unsafe ancestry, and counts retired bytes before re-reading physical headroom. The nine focused cases and independent Python and SQLite checks passed in `20261226T164100161Z-14246-98ou91`. The actual mounted-image path has not been exercised. The running release keeps its prior source snapshot and its existing managed memory limits.

- During the sixth run’s memory retries, an on-disk sample of 152 live inference progress files used 72 MiB. The selected owner facts used 756 MiB across 149 files and the graph image retained 4,685 MiB of free space. The storage fix is working in the real planner. Large-owner processing is still contingent on host capacity.

- The current [acceptance runner suite](bim-acceptance-runner.test.mjs) passed 25 tests in `20261226T164949742Z-79819-va27ap`. This checks source and WASM provenance, scenario selection, publication binding, cancellation and format orchestration. It has not yet been run against the new BIM application.

- The current worker passed 215 durable checkpoints and 144 completed owner checks in its narrowed pass. The graph image had 1,730 MiB free, with 324 MiB across 245 compressed progress files, 3,035 MiB in selected owner facts, and 1,033 MiB in selected partial snapshots. The selected stores now account for most of the pressure. The release output folder is still absent.
