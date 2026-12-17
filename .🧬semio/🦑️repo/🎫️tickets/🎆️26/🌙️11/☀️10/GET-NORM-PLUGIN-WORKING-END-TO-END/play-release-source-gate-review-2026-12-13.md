# Play release source gate review

Read-only source review and local receipt inspection, 2026-12-13. `playScopeTargets("standards")` resolves five distinct owners, all role plugin: `norm` → `📕️norm`, `norm-energy` → `📒️norm-energy`, `norm-eurocode` → `📗️norm-eurocode`, `norm-eurocode-structural` → `📓️norm-eurocode-structural`, and `norm-eurocode-materials` → `📙️norm-eurocode-materials`. All use `/🔌️plugin-modules`, as the review run `20261213T060905727Z-70594-ku2v3i` confirms. The gate's path `pages/modules/🔌️plugin-modules/<directory>` matches `playRuntimeAssetSources`, which assigns each owner to that route. `copyBrowserArtifacts` copies every file in the exact owner marker; `publishPlayPages` moves that route directory into the modules page.

The five currently resident release module artifacts, all dated 2026-12-10, have owner markers listing both `🧾️receipt.json` and `🧾️sources.json` (41 files each); the receipt plugin IDs and release profile match, and each source-tree digest equals the source-list digest field. The `withPublishedPlayPagesV1` reader checks the complete cohort/page roster and file digests while holding the group and individual family readers through the callback. These are existing module artifacts, not proof of an actual current published page: the pages cohort is absent.

Each resident source list names the Norm Cargo manifest with digest prefix `be4135def2d6`; current live bytes hash to `045e0595a472`. All five also name incremental-evaluation source with `15c093fcfce8`, currently `2f07e0c70cc1` (run `20261213T060934602Z-71280-qtphuz`). Therefore the existing artifacts cannot meet the new live check.

The pre- and post-browser checks compare each listed file sequentially against the mutable `authority.originalRoot` in live mode; `this.repoRoot` may be a separate captured test source. They establish equality only at observation points and do not hold original-root source custody through the browser test. A source could change and revert between scans, or a changing multi-file tree could produce a mixed observation; source-test snapshot parity is not independently established by comparing only the live original. Before claiming one exact source cut across the test, compare the actual immutable captured source root or acquire an equivalent source-custody token and recheck its capture. The code checks every Standards owner even if the `NORM_ROUTE_IDS` filter selects one route: useful for full-cohort integrity but it cannot validate an otherwise complete single-owner release.

The five lists currently contain 14,434, 12,746, 23,256, 22,592 and 18,339 rows, 91,367 per pass; two checks may perform 182,734 sequential file reads and repeat shared dependencies, without per-source progress. This may materially delay a browser gate under the observed disk load. Share a content-identified immutable source verification across owners or deduplicate identical (path,digest) rows under the same coherent captured cut, preserving abort and reporting progress; do not memoize mutable live file checks across the browser run. The guard verifies content-bound provenance, not a cryptographic signature of the release by itself; that claim needs separate authoritative signing evidence. No source, cache, jobs or artifacts were changed during the review.


## Snapshot intersection and deduplication

The five retained release source lists contain 91,367 rows across 45,250 distinct paths. All shared paths have the same digest, so there are 45,250 distinct path/digest pairs and 46,117 duplicate rows per verification pass (run `20261213T061010616Z-72112-k5e6cx`). This agreement among the old lists does not establish freshness: all five disagree with the live Norm Cargo manifest and incremental evaluation file, as recorded above.

The supported snapshot proof is `checkoutSnapshotProvesV1` in `🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts`: it compares supplied path/digest pairs with the sealed snapshot file rows and returns proved, missing and differing paths. `readCheckoutSnapshotRowsV1` exposes the same file map for an intersection census. `requireCheckoutSnapshotRootV1` verifies the receipt origin, ledger digest and snapshot directory identity; these checks must be made against the actual held invocation snapshot. A missing row is unproved, particularly where a snapshot is partial. Ledger identity alone is not a new physical rehash of all snapshot files.

The release Norm test invokes its suite and child process from `this.repoRoot`. The routing owner constructs that root using `invocationWorkspaceRootV1` and tracks the separately loaded implementation root; native authority exposes the caller workspace and original root separately. Therefore the exact test invocation must establish whether its caller workspace is a held snapshot and compare the release rows against that snapshot. Checking only mutable `originalRoot` cannot prove the test suite cut. No current release-gate snapshot or signed published cohort was established in this audit.


## Captured-workspace gate implementation

The held release cut is checked against the actual caller workspace identity used by the browser suite. When that workspace differs from its original root, the gate requires the snapshot receipt origin, ledger digest and snapshot directory identity, then compares every common file row. Different shared rows and an empty intersection fail; paths missing from a partial snapshot remain unproved. The live origin and captured intersection are rechecked after the browser suite while the release pages remain held.

Four neutral cases cover a matching partial overlap, a different shared file, an absent release source present in the snapshot, and disjoint cuts. Focused Bun run `20261213T061331381Z-75912-s0h7vg` passed 4/4; independent SQLite join witness `20261213T061331377Z-75913-d4f0ti` agreed for all four. E2E module import passed `20261213T061340431Z-76238-q6skp7`. A current signed release/browser execution remains unverified.


## Release build admission, 06:16 UTC

Managed Play release run `20261213T061531915Z-79265-ugyy9l` was running and admitted one job (2048 MB reservation), while the concurrent DIN Cargo held 2329 MB. It began cloning 188,753 captured source entries into `source-bf30dda1`. Capture reported 199 changing files and retained bounded latest complete observations. No publisher completion or new signed receipt was established at this point. At 06:15:45 the host reported 18.62 GiB free with the hard disk reclaimer running.

The Play page publisher stages content-bound family manifests and commits a cohort marker while holding the exclusive cohort lease; the supported reader holds the shared cohort and verifies the family roster and file digests. After a successful publisher, the supported `repo run @semio-tech/semio-tech-play:test-release-norm-routes --configuration=release` gate must resolve that held generation, verify its component source cuts against both the actual live origin and common captured caller rows, and run browser tests. Neither a committed page cohort nor a digital signature was observed in this read-only audit; a digest-bound cohort must not be described as signed without separate signing evidence.


## Component release integrity and signatures

The normal shipped component is the `release` profile. The closed `ComponentReceiptV1` schema at `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🏷️component-receipt/🧬️schema/🔣️.json` admits exactly identity, profile, target, wasm length, toolchain and four SHA-256 values; it has no signature or signing-key field. Its canonical reader in the adjacent `🟦️.ts` rejects extra members. `componentReceiptFindingsV1` in the parent owner binds component identity, release profile, WASM and semantic descriptor to their recorded digests; source and provenance use a source-row digest and Merkle root. Play publication subsequently binds family manifests and content by SHA-256 under artifact custody. These inspected normal producer/consumer contracts do not require or verify a digital signature on component release artifacts. Fleet `fleetSignedFetchV1` in the remote Cargo-cache client is a separate optional signed transport identity, not a component release receipt signature.

At 06:17 UTC the managed Play build remained running and had advanced to `graph.host.plan`, observing 50,822 graph source paths. Capacity still showed the concurrent 2329 MB native Cargo lease. No new published cohort was established in this audit.


## Release cut and warm reuse, 06:24 UTC

Play run `20261213T061531915Z-79265-ugyy9l` remained in graph planning with 280 durable owner checkpoints, 166 completed owner checks and zero restored checkpoints at the latest observation. DIN retry `20261213T061847198Z-83500-vsr3vc` remained queued after its 300-second Cargo admission wait limit (last observed 303 seconds, 1784 MB short); the wrapper still reported running.

`captureComponentRunSourceV1` holds an existing managed caller snapshot, while `runRepositoryComponentDriverV1` binds release Cargo, configuration, lockfiles and provenance to that held source. Live edits after capture do not change that compilation. The release Norm gate verifies all held component source rows against the live origin both before and after the browser test; edits to any observed source or disagreement between component source cuts can therefore refuse an otherwise valid published generation. A coherent later cut and stable corresponding live inputs are required for acceptance.

Warm reuse is conditional: graph owner checkpoints are durable progress subject to identity, availability and validation; this run showed zero restored at the observation above. Component receipts bind actual consumed source rows and provenance; a changed shared input may invalidate several products. The inspected evidence does not prove that a new cut automatically reuses the whole old graph or every unaffected product.


## Release execution tail and narrow consumers

At 07:02 the actual Play tree was running Nx → native dependency sync `sync trunk` → `cargo install trunk --version 0.21.14 --locked` → live `rustc` for tungstenite. This explains the lack of new Nx target lines and is active dependency compilation, not a Play page publisher result.

The declared Play `build` target runs `📦️site/🟦️.ts::runBuildScript`: the canonical release pipeline is followed by `publishPlayPageCohortV1`. Project metadata has no separately declared narrow page publisher. Internal publication alone would bypass the declared producer. Once an exact cohort has been committed, `repo run @semio-tech/semio-tech-play:release-verify --configuration=release` is the supported held-cohort/catalog integrity reader, and `repo run @semio-tech/semio-tech-play:test-release-norm-routes --configuration=release` is the supported browser acceptance consumer with source-cut verification. Neither can manufacture a cohort from incomplete outputs. `release-export` consumes the published cohort. No duplicate build was started.


## Release failure and Trunk readiness

Play run `20261213T061531915Z-79265-ugyy9l` failed exit 1 after the graph plan answered and verified. Its cancellation incident `~/Library/Caches/semio/host-capacity/warden/cancelled/49619.73b19791.json` records PID 49619 under Nx PID 12183, itself under Play grant PID 79311. The incident has relevant grants 768 MB on PID 12183 and 2048 MB on PID 79311; it reports 2249 MB for the cancelled 49619 tree, kernel pressure critical and compressed-memory danger. Warden logs also record cancellation of PID 12183 in the same danger episode. `grantedWardenSubjectsV1` in `🛡️warden/🟦️.ts:514,533-536` attributes the nearest ancestor reservation to a subject without its own grant, explaining the reported 768 MB. The incident does not establish how or when PID 12183 acquired its separate booking. The current unadmitted-root classifier excludes descendants of an already visible grant, so an older implementation, timing or missing roster cannot be asserted without further evidence.

The managed Cargo home contains `.cache/b/r/m/cargo/home/bin/trunk`; its `--version` probe in `20261213T072123414Z-99479-fcoxnr` returned `trunk 0.21.14`, and its Cargo `.crates.toml` records that version. The native sync checks the executable version before installation, so it can reuse this binary if the next invocation resolves the same executable/home; this is not a separate signature proof.

`repo capacity run --memory=<MB> -- ...` is the documented normal queued way to request a specific reservation. A larger outer request does not, by itself, prove that a separately booked nearer Nx ancestor will receive a larger reservation; observe its actual grant and normal pressure decisions. At 07:20 the host had 10.58 GiB free against a 13.5 GiB hard disk floor, and another 5120 MB run was already queued. No retry or cache mutation was made in this audit.


## Semio Play retry source and admission, 07:33 UTC

`20261213T072017825Z-97466-43goh9` (`--tool=semio --workers=off`, parallel 1) is running in graph inventory / admission-memo seeding; graph-plan PID 6328 was live in the process table. The log reports a worker growth request after observing 3434 MB against a 2868 MB reservation; this is not a terminal result. The host had 11.09 GiB free against the 13.5 GiB hard mark, and the last warden reclaim reported only 6.54 MiB.

Captured source digest `sha256:e6135d147512244a42e7cdb643b9f4c444bd63a1c12e8acb9a17cb4c8df4e601` matched `main.state.json` generation 615 at inspection. The same generation's manifest records the DIN18599 text-mutation owner at `2af2dcd2...`, identical to live, and EN1998 field metadata at `7fde235e...`, identical to live. EN1998 trace JSON differed (`eab659c5...` in cut, `6369b35d...` live), as did generated trace Rust (`cb749681...` cut, `60993a03...` live); the shared matcher was equal. These selected comparisons establish the named differences, not whole-cut freshness. The held release source-cut gate after publication is the supported actual provenance test; a browser acceptance run must not treat a mere successful build as current-release proof.


## Semio retry graph progress, 07:41 UTC

Run `20261213T072017825Z-97466-43goh9` moved from a temporary 18/564 pause to 21/564 in its own log; `repo fleet status --detail --section=runs` then reported graph-plan PID 6328 as inference 181/564, with an estimated five minutes remaining. PID 6328's live child 18620 had `--semio-role=slice-worker`, was running at the sample and held about 2.65 GiB RSS; its child 23888 was a live `--semio-role=walk-farm-child`. Thus the prior “no process data” observation is not evidence that the worker died. The supported status did not identify an individual project currently being scanned. The unrelated live-checkout graph host PID 51278 reports no workspaces/plans and is not evidence for this relocated plan.

The run log records the supported `--snapshot=last` or `--snapshot=sha256:e6135d147512244a42e7cdb643b9f4c444bd63a1c12e8acb9a17cb4c8df4e601` route for a later retry of this exact cut; normal task/graph caching is conditional on validation and availability. That snapshot predates the EN1998 trace change documented above. No supported operation to attach another caller to the in-flight relocated graph plan was established; starting a second build or excluding task dependencies would not prove reuse of its exact prerequisites. No retry or mutation was performed.


## Products image lease queue, 07:49 UTC

`repo leases status` and its JSON view show two long-lived MCP servers, PIDs 57860 and 61347, holding shared `native-fixed-image:/Users/ueli/Documents/semio/.cache/b/p` and five prototype component-model artifact read leases each. PID 88656, another `dev mcp stdio os` process, is an older exclusive waiter for that image (position 3 of 4), blocked by both holders. The Play retry's PID 34868 is a later shared waiter (position 4 of 4), blocked by the earlier exclusive waiter. PID 88656 also holds shared tools/rust image and toolchain leases; its recorded phase is the products image, but the queue record does not state why it requested exclusive custody. No cycle was reported.

The documented `repo leases` surface only exposes `status`; no targeted handover or cancellation of another process's waiting lease was identified. `repo session close` refuses a live session unless forced and is not evidence that these live servers' artifact readers may be drained safely. Cooperative cancellation by the actual owner of its pending exclusive request could release the FIFO blocker, but no exposed owner operation was established. No lease, server or process was modified.


## Products image custody investigation, 07:51 UTC

The fixed-image opener in `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧱️fixed/🟦️.ts:125` tries a shared guard and calls `fixedPersistentState`; that function returns `absent` when the directory is absent (:181). The opener then releases shared and takes exclusive custody in `openPreparedNativeFixedPlatformV1` (:190-192) to create or activate backing. Its on-wait peer-activation retry only switches to the shared path once a valid mounted image is observable (:121-123).

Both `lstat` and `repo cache status` report `.cache/b/p` absent, even while the two MCP processes retain shared image and prototype artifact lease records. This explains why a new opener cannot simply share a valid current image, and why the writer waits behind those readers. The record does not establish who removed the backing or whether those processes retain usable physical descriptors. Recreating it under their shared custody or forcibly releasing their leases is not safe on this evidence.

The internal `leaseYieldAcceptV1` protocol is restricted to addressed stale/stuck *exclusive holders* after independent identity/evidence checks. It is not a handover mechanism for the two shared readers or the exclusive waiter, which does not hold the image. No exposed safe active-reader drain was established.

A separate concrete diagnostic bug misidentifies the queue obstruction: Play's progress reports shared PID 57860 as the request ahead, while `repo leases status` reports actual immediate wait-for edge 34868 → exclusive waiter 88656 → shared holders 57860/61347. `🔒️leases/🟦️.ts:630-634` emits the queue's first ticket rather than the nearest earlier incompatible ticket. A neutral queue test with two retained shared readers, an exclusive waiter and a later shared waiter should assert the barrier and holder distinctions; fix the progress explanation without changing FIFO or custody. No code, process or lease was changed.
