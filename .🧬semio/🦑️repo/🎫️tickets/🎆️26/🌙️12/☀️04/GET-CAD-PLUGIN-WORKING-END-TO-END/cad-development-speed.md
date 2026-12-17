# Faster CAD and framework development

## Validate stages before running the graph

Make stage creation a transaction with an inventory of declared dependency scopes, package manifests, lockfiles, runtime inputs, and the launcher seal bound to the physical stage root. Validate that inventory before handing the stage to a worker. This would have caught the live launcher cache alias and ten missing package manifests in one pass. Exercise the same inventory contract in devcontainer, Windows, macOS, and Linux fixtures.

## Reuse dependency and source verification across owners

Have pregraph and owned release check the same receipt when they consume the same source digest, dependency generations, tool version, and execution conditions. Verify the receipt at each ownership boundary. Both owners in the authenticated run performed a full dependency walk with over one million ownership reads each. The native source pass then admitted 1,604 packages and 14,029 files. Key reusable source facts by admitted source provenance and compiler input identity. Changing an input should invalidate the affected records; an unchanged source acquisition should not trigger another full scan.

## Reduce cold native compilation on the CAD path

Measure the selected Hub and trusted-catalog target closures and make the CAD release depend on the precise artifact adapters and runtime registries it executes. Keep shared protocol crates independently cacheable. Publish native outputs and reusable compiler units with receipts that bind compiler, target, features, source and dependencies. Read those receipts from the same API on fleet and native fallback. During this run the cold Hub build emitted more than 800 fresh artifacts and some compiler units required over 5 GiB. Additional concurrency can help during wide portions of the graph; exact unit reuse and a smaller dependency closure also help during exclusive work.

## Catch ownership and deadline errors before cold builds

Run the real issued-control projection fixtures in the fast process test target. Cover finite preparation bounds inherited across a followed control, child wire schema limits, cancellation, and renewable idle checks. Run a small native preparation canary across supported hosts, then require the separate full authenticated two-client SQLite result for release evidence. Surface dependency proof, native build, trusted catalog, client startup, and completion as separate durable phase records. Design the scratch lease and compile acquisition order together. Verify independent ownership and cycle behavior before any narrowly scoped exception to the lock graph.

## Make fleet recovery safe and fast

Expose incoming replica freshness, publication authority and candidate adoption as separate status fields. Include the coordinator retirement epoch and a link to the relevant checks. Give an upgraded worker a supervised preflight, a ready generation, and a compare-and-swap rejoin token from the coordinator after it proves its baseline. If the fleet is unavailable, the same request schema should use a local stage and emit the same evidence. Track time spent waiting on remote discovery, graph checks, repeated dependency verification, and the critical native build path.

[Release and convergence evidence](coordinator-return-convergence.md) · [Native scratch lock-order audit](hub-scratch-lock-order.md)

The cold compile audit traced the full catalog to the production `os-hub` binary. The native openable package consumes a full stdio catalog, and the text adapter reexports production APIs from a package whose name ends in `-tests`. A narrower CAD target requires explicit catalog composition and production definitions separated from test support. Cargo already builds the intended binary, so changing the Cargo target selector alone would leave this dependency chain in place. [Production closure audit](hub-release-closure.md)

## Keep proven outputs and release memory before the next phase

After planning, return idle graph workers and their heaps to the host before CPU-intensive native work. In the staged run, a verified idle graph service was taking enough memory to delay the final 6,036 MiB Hub compiler unit. Stopping that service allowed the scheduler to admit the compiler. Make idle workers release their memory automatically while retaining lightweight readiness and verified graph receipts. Track predicted and measured physical footprint for each compiler unit separately from the whole command, and record which exact processes contributed to every cancellation. The native fallback should keep settled units across cancellation and across TypeScript-only source changes when their exact compiler inputs match. The recovered warm run took minutes to reach the prior cancellation depth, after the cold run had spent hours getting there.

## Pass the current control through nested artifact borrows

A compile phase can succeed and still hand its result to a caller that discarded its deadline or cancellation restrictions. Make scoped APIs that lend a live artifact also lend its issued control in the same continuation. Exercise a complete retained-asset chain with distinct original, font, Preview2, transpiler and catalog controls. Place the check before rebuilding the Hub so a change that reintroduces an older control fails locally in seconds.

## Reuse native outputs across equivalent source cuts

Key native builds on a verified dependency closure, pinned compiler and recipe, target and features, and declared generated inputs. Full retained source-cut identity belongs in the run receipt. Today the absolute captured manifest path makes two cuts select different native publication owners even when only TypeScript changes. The previous cut built and verified the Hub, and the next cut reached another final link with the same Rust sources from this repair. The current pipeline correctly requires an actual producer observation for the run, so reuse needs a first-class verified path. [Native artifact custody audit](hub-native-cross-cut-reuse.md)

Resolve the native closure from the current retained cut. Verify its exact fingerprint against a signed output and successful prior compiler observation. Under the current snapshot and artifact leases, have the producer issue a fresh current-cut receipt that records both the reused result and the newly verified closure. Regression cases should cover a TypeScript-only change reusing the executable, a declared Rust or build-script input change invalidating it, and rejection of changed native bytes or an unattested prior result. Verify the graph with third-party Cargo metadata in the fixture.

## Bind the graph client to the launcher’s final implementation receipt

During a stage implementation change the graph bootstrap followed the newly selected source, came up under its new implementation tag, and had zero active plans. Its original client kept polling the old tag. Resolve and carry the final implementation receipt through spawn and connect. If the bootstrap emits a different implementation receipt, compare the stage root, machine state, authenticated identity and source digest before adopting it or restarting that request. Surface both identities in wait output and fail promptly if a handoff cannot be verified. An integration fixture should change implementation source between graph client resolution and child startup and show either a verified handoff or a typed refusal.

The graph startup race spans the plan client’s initial implementation lookup, the resident composition’s live door spawn callback, and the startup successor lookup. The live spawn callback receives a requested implementation but resolves the child independently. In the observed abort the old client waited on `b3bcddbad5c7` while the staged graph had already bound `12df4a584d78`. A fresh client reached the latter. The launcher can remove this race by starting the child from the exact selected sealed implementation or by returning an authenticated child receipt that the client verifies and acknowledges. Reproduce the promotion between selection and spawn, alongside verified identical-service-revision and changed-revision cases.

A read-only streaming comparison of the two staged Hub publications found equal size (881,721,072 bytes) and different SHA-256 digests (`20261213T035052763Z-21632-e2a7sx`). Determine which inputs cause the byte differences before removing source locator facts from the cache key. Normalize legitimate path-dependent tool output or include its logical input in the recipe fingerprint, and verify reproducibility under two different retained roots before enabling cross-cut reuse.

## Release planning memory before native final-link admission

The strict Hub link repeatedly waited with no competing compiler unit, while the parent orchestration and the waiting Rust wrapper still held substantial resident memory. Stopping an idle isolated graph service helped in earlier runs, and the final link still queued when that service was already gone. Give preparation, planning and artifact custody explicit owner lifetimes. Persist closed, content-checked receipts and let each high-memory owner settle before the next phase. Measure retained heap and resident memory at stage transitions, track charged grants separately from process memory, and keep the reserve and cancellation policy in the broker. A representative 16 GiB laptop regression should run the production CAD flow after cold and warm source cuts and check queue time as well as payload correctness.

## Make admin assets a managed runtime publication

Both measured production Hub binaries embed their different retained checkout paths in the Mach-O `__TEXT,__const` section. The bytes come from the Rust bootstrap default for the admin SPA distribution, and the Hub uses that directory for readiness and serving `/admin`. Give the trusted launcher an explicit runtime asset publication with exact custody and a lifetime tied to the Hub. Report an absent publication through readiness and preserve the isolated SQLite policy that discards inherited admin overrides. This is necessary before a verified native output can safely move between equivalent cuts with different physical paths. [Measured executable and source trace](hub-native-cross-cut-reuse.md)

## Distinguish production codec closures from test fixtures

The observed CAD component graph has one production root and 1,119 Cargo units. Its genuine runtime dependency chain reaches the TXT crate named as tests through CAD IO, OBJ and TXT. That crate supplies production codecs, app code and declarations. Put those production implementations with their domain owners, then put test fixtures in dev-only crates. Measure the narrower graph rather than using crate names as evidence of test-only cost, and verify the same CAD descriptor, codec and actor behavior before tightening dependency boundaries. [Selected component graph audit](cad-component-test-crate-closure.md)

The actual `wasm32-wasip2` release component build also measured `semio-hub-cad-editor-app` at 2,337 MiB peak against the 16 GiB worker class’s 1,536 MiB library budget. Use that measured unit as the first target for splitting by the existing CAD domain boundaries. Compare the same unit-graph closure, maximum resident memory and warm build time after the split.
## Protect the exact retry lane before storage admission

An authenticated retry of the same retained cut reached disk admission with its previous compiler lane already collected. The 30 GiB Rust image also held historical generated publications. The capped resize could not supply the required room, and a connected uploader held the mount during a smaller resize. Recovering 5.9 GiB required relocating verified historical outputs by hand. Issue a bounded lease for the exact reusable lane before idle collection and compute the growth requirement from missing bytes. Let the native storage owner retire historical publications under an explicit reader lease and a measured policy. Exercise an idle exact-cut retry beside unrelated expirable output and a busy uploader. Assert reuse, safe retirement, cancellation and a typed refusal when the active outputs exhaust the envelope.

## Open diagnostics scratch only for its consumer

The owned authenticated CAD branch holds the Hub runner’s exclusive diagnostics scratch lease while Cargo requests lower-ranked source custody and compiler capacity. The native run proceeds with lock order warnings. Move the owned branch ahead of diagnostics scratch acquisition in the Hub test runner, keeping the real dependency reader and an issued bounded phase for the scenario, recheck and completion receipt. The Node Vitest branch uses the scratch destination for diagnostic output and can retain that lifetime. Add an integration fixture that observes the order of actual acquired leases, verifies the Node diagnostics destination, and checks cancellation and failure without a completion receipt.

## Make native-only fallback cover compiler transport

A run configured to bypass fleet graph and fetch still opened the independent unit-cache and build offload transports at the final CAD component. The Rust progress line stopped showing an active compiler while the cache wrapper exchanged traffic. Carry one explicit remote execution policy through graph acquisition, unit cache, offload and nested compiler custody. Keep local cache reuse available when remote access is disabled. Publish the exact phase and deadline for final-unit cache lookup, claim, transfer and local fallback. Test a stalled remote holder and a stalled blob stream with a real local compile as the bounded outcome.

## Measure and combine repeated retained-packet checks where custody permits

The genuine CAD packet wrote a 10,487,379-byte index covering 24,345 entries and 10,630 unique blobs. More than 14 minutes later the Hub had yet to launch. Native compiler completion, packet finalization, publication, and consumer verification report the same stale copy phase even though their obligations differ. Emit a bounded progress counter and phase duration for each of those operations. Then compare repeated hash, mount-check and lineage-check work across one exact packet. Share only checks backed by the same live exclusive custody and immutable identity. Keep a fresh boundary verification wherever authority or physical custody changes. Verify changed bytes, changed ancestry, cancellation and release of the original source in an integration fixture with a realistic roster.

## Test successful compiler-to-consumer handoffs with live owners

The CAD pass could finish successfully and still hold its compiler writer and CPU lease until the watchdog intervened. An input owner waited on the consumer while the compiler writer drained that same input operation. The corrected pass retains the logical Cargo input view and limits the physical writer to admitted compiler work. Add the same successful handoff fixture at other boundaries returning a deferred consumer. Assert that the compiler write permit and capacity are released before consumption starts, that the reader’s data and cancellation authority survive through consumption, and that failures drain every accepted operation. Report named state transitions at the actual release boundary so a stall can be separated from verification that is still doing work.


## Use one typed model locator through publication and readback

The native CAD run reported zero failures after 3,494 seconds, then the consumer looked in the unscoped product directory even though the exact retained cut had its published model. A local byte counter had hidden the claim needed by the reader. Bind the verified source-cut identity in a single typed model locator when production is admitted. Issue an optional cut only at the two distinct entry points and use the same required locator to resolve, publish, and read the model thereafter. Require a real round trip with distinct unscoped and retained heads as a fast integration contract. Test both a successful matching read and rejection of the wrong source, owner, or generation. Running scoped type checks over the actual orchestration import closure at preflight would also have rejected a property read on a number before the release build.

## Reacquire verified publications for an exact retry

The existing full-digest selector preserves the same product inputs but requests a newly produced model and real current compiler continuations. A matching model file or an earlier completion packet cannot establish current reader authority. Add a normal admission path that reacquires immutable receipts under a fresh bounded owner and revalidates the target compiler, source and dependency digests, descriptor, feature profile, and exact referenced files. Plan cold work only for missing or invalid units. Keep full real browser and two-client mutations in every end-to-end rerun. Measure graph verification, compiler work, provenance, asset open, and socket acceptance separately. Maintain both cold and warm runs in the release pipeline to keep the two paths exercised.


## Run the committed descriptor through the real native CLI early

The retained model and its exact bytes passed the CAD build and consumer, then the native catalog rejected the descriptor on open-target projection. Replaying the same 78,165 bytes through the previous native binary reproduced that refusal without a component build. Add that cheap CLI contract to smoke checks for the exact freshly compiled host binary and its committed descriptors, before scheduling heavyweight component production. Share the canonical descriptor projection between emitter and reader and test the full producer-to-reader round trip in each implementation. Keep explicit fixtures for duplicate fields, unsorted fields and structurally valid but semantically different descriptors.


## Account for compiler growth under its owning build

A 1,280 MiB entry grant let the release compile the Hub dependencies, then the final link queued for growth it could never obtain from the idle state it was holding. The gate counted the waiting Cargo descendant as an independent unadmitted run and counted growth helpers without a parent as unrelated live roots. The waiting request estimated it would start after its own Cargo descendant stopped. Carry a verified owner identity from the admitted root into native children and their supplementary reservations. Reconcile overlapping observations using authenticated live process ancestry, and keep independently funded growth reservations additive. Count a waiter’s own idle descendants as part of the wait-for component. Exercise a small entry grant that grows for a final link, checking that the gate either safely elevates it or promptly reports a deterministic capacity refusal before recompilation. An authenticated release can then start small without depending on a manual restart with a larger grant.


## Measure browser actor delivery at each byte boundary

The CAD release sample contains a 308.2 MB core payload, including 289.4 MB of actual code. The same raw cores occupied 61.5 MB once compressed and base64-encoded. Publish these separate sizes and peak resident memory for component input, JCO core and JavaScript output, compression, and final actor delivery. Keep versioned limits at their owners and use the exact large release fixture in a gated integration lane. Release private byte copies before entering the next compiler or bundler. Narrow the browser CAD closure to the reactor, codec, jobs, and document interfaces it actually calls. Measure which Rust crates contribute directly to the shipped core before changing profiles or adding alternate linking.


## Wake Cargo waiters only on a scheduling transition

During the standalone build, the native Cargo broker used roughly one core while multiple compiler wrappers were sleeping. A one-second process sample of the actual broker (`20261213T204209761Z-77645-ouhibx`) identified the admission wait loop and repeated warden state reads and JSON decoding. The scheduler woke every waiter even when no compiler was admitted. Each awakened waiter called the scheduler under the same lock, triggering more wakeups. The small isolated source repair notifies on an admission transition. Disconnect and shutdown retain their explicit wakeups, and heartbeat still retries external capacity. The isolated two-file guarded patch is `🗑️generated/native-cargo-waiter-notifications.patch`, SHA-256 `81a8a4f9302d30b685cf64c0e11988da44f9c08a3a1e8e3fdbfc2f373c4dfc0d`. Its deterministic native regression covers empty, blocked, released, admitted, and already-running states. The test waited for capacity and was withdrawn to let the active release proceed, so its native verdict is pending. The standalone build used the existing broker and was cancelled when the real aggregate link could not gain capacity. It had completed 2,213 of 2,230 units; those outputs were verified and archived.

## Expose the light-lane reserve in capacity decisions

The authenticated retry once reported 354 MiB of spare memory from 6,906 MiB available, a 1,228 MiB pressure charge, a 3,276 MiB floor and no unrealized reservations. The explanation omitted a further 2,048 MiB held for the light lane. Cargo growth cannot use that lane. Show the withheld amount explicitly in the human and structured explanation, and make the quantities add up in a language-neutral fixture. Preserve the light lane’s admission guarantee while measuring how often independent compiler growth must wait behind it.

## Align optional Cargo growth with the requested compiler limit

During a one-compiler authenticated release, the native build continued attempting to reserve another 2,048 MiB for four extra jobserver slots every 19 seconds. Smaller necessary compiler admissions continued in parallel. On a constrained single-job development run, the supported CARGO_BUILD_JOBS=1 input disables optional slot growth while preserving per-unit capacity checks. Propagate the effective user-selected compiler limit into the jobserver policy so a release configured for one job needs no secondary environment variable. Report optional jobserver probes separately from required unit waiters.

The later live authenticated build confirmed overlapping accounting again. Its admitted command tree showed 7,031 MiB observed at the same time that its Cargo descendant was assigned a separate unadmitted-run claim with 5,104 MiB observed. Three smaller growth grants belonged to the same owner, only one of them marked as nested. The aggregate policy headroom calculated to minus 4,147 MiB even as the measured host had 6,933 MiB available and normal pressure. The compiler still produced artifacts. This sample provides a reproducible ownership case for a real ancestry test and does not establish how much memory a later native link will consume.
