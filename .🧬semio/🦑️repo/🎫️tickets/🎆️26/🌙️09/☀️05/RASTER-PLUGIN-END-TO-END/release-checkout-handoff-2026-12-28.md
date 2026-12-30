# Explicit Pages checkout handoff

The ticket release chain now accepts `--pages=<absolute Pages checkout>` and optional `--baseline=<absolute receipt>`. Proof reads CNAME and README from the supplied directory, retains the browser proof under the ticket, and does not invoke checkout publication. The explicit release stage invokes the existing verified stager under repository capacity. It reaches checkout publication only after the clipboard, browser, and retained-evidence gates. The release chain performs no Git operations and no longer removes a fixed home-directory scratch path.

The live and frozen staging tests passed 17 cases each (`20261228T180755576Z-60131-ehv5fd` and `20261228T180755576Z-60132-htzitj`), including path spaces, missing paths, invalid baseline, proof-only flag propagation, required gates and retained-byte integrity. The independent Python argument-parser check and actual CLI rejection for a missing checkout are `20261228T180755592Z-60133-u0ok8x`. No release or browser was invoked.

The official release model run `20261228T175812171Z-48097-o780qm` ended with exit 75 in graph loading because the Vite artifact generation JSON schema was absent. Its graph scan reached 145,108 source observations. The live read immediately after exit (`20261228T180548048Z-58085-2renk3`) still found no Vite schema and the scheduler receipt schema was still the 603-byte version. The completed graph scan did not produce a managed Raster component model. See [the native model handoff](native-model-browser-handoff-2026-12-28.md) for the next supported step after the local source pair is coherent.

## Artifact and license matching

Release staging now compares the native dependency lock fingerprint used for the licenses with the actual Cargo.lock row in the compiled Raster component's source roster. The roster's canonical digest must also match the packed candidate's component receipt, and the inventory must name that candidate's Wasm hash. The full roster is read from the distribution before publication. Packing keeps the private source roster out of the site. Inventory lock keys use forward slashes on every host.

The seven source-license cases passed live (`20261228T181114904Z-63077-yn2qt1`) and in the frozen bundle tree (`20261228T181114907Z-63078-vngzha`). Python independently checked the row digest, receipt-to-roster link, Wasm hash and input lock (`20261228T181114895Z-63079-xr3ssg`). The gate accepted the actual retained 26,817-row distribution roster and packed receipt for the recorded native lock and rejected a different lock (`20261228T181145068Z-63496-kwpfvb`). That same sample still found the Vite schema absent and the scheduler schema at 603 bytes.

The separate browser support refresh now preserves Raster's selected module subtree and its matching browser receipt subtree. It refreshes the other support with the runtime's filesystem API. Both trees passed the nine-path copy fixture (`20261228T181245379Z-64313-omigjm`, `20261228T181245374Z-64314-3t9lol`), and Python pathlib produced the same decisions (`20261228T181245373Z-64315-o5pfr5`).

These checks protect the ticket handoff from accidental mix-ups. The managed repository browser publication check remains the authority for the selected release model, artifact custody and source cut. No candidate was rebuilt or staged.

The inventory generator now validates the selected module's receipt and native roster before starting Cargo metadata, and rechecks that the lock remained the same before atomically replacing its output. The release chain passes the exact module directory used by the bundle. The prior generated inventory names the old component hash but carries lock SHA-256 `4babfd7a9b0a011e168757fb51cdacbe5b0fde06583b6381d303d975cad47845`, while the retained component's roster records `bced718c524290395954a7d242102ad39bbcc2dcec0f3cc8b9e3e3d5f18461c5`. The generated file is not accepted for a successor release. The inventory chain refused that real mismatch before Cargo and retained existing bytes (`20261228T181644366Z-70560-4dzino`). The 26 focused release policy, source, copy, proof retention and mandatory-plan cases passed (`20261228T181644366Z-70561-fihlfq`).

Static staging also rejects the lock before packing and checks the packed component receipt is the same one it admitted. The actual stager refused the old mixed generated inventory in a private target, leaving its metadata intact, with no pack and no browser (`20261228T181847750Z-73728-edda3o`). The real Pages checkout remained byte-identical to its prior retained proof, 210 files and 73,908,102 bytes (`20261228T181330379Z-65516-yv9b26`).

License metadata now uses the repository-managed shared Cargo driver with `--offline` on all hosts. The temporary Mac-specific direct compiler override was removed. The standalone managed offline metadata probe `20261228T184202514Z-18428-vzhht1` is held separately from the native model attempt. It reads the live Hub lock and therefore does not prove which native snapshot the model will select.

## Exact pack and publication gates

The release stage requires the exact engine Wasm digests before and after packing. The release-chain refreshes inventory after Vite with the full component cut and exact engine package locations. The publisher owns the distribution receipt and journal. The separately owned README is preflighted for the configured source link and no longer written after the publisher applies the receipt. The actual checkout already contains that link.

The full component source digest now appears separately from the TypeScript, JSON and CSS source-roster digests in the public build provenance. The stager requires the provenance source cut to match the one used by the locked license inventory and refuses inconsistent interface roster digests. The neutral release fixture recovered from missing-export red 20261228T210549831Z-51774-j9a59y, and the exact fd415 source-parity record names the real cut and finds 9,173 matching files. The packed browser scenario now fails on a refused File → New close, newly recorded actor faults, a stopped actor or any new page error during teardown.

The combined pre-publication suite at 20261228T210805251Z-55023-xjnj7g passed 42 tests across 16 files, with independent Ajv, SQLite, Sharp and gzip oracles. These are source and gate checks; they do not represent a new packed candidate or a Pages write.

The broader support run at 20261228T211022518Z-58679-h52kdn returned 52 passes and exposed stale fixtures, runner isolation issues and an actionable guest-recovery race. Ticket fixtures were corrected for shell tool delivery, rapid Enter/Space drawing, contribution and Store boundary ownership, component receipt optimization, and nine isolated composition closes. The two DOM mocks ran in the actual Vitest jsdom environment scoped to the current ticket, passing at 20261228T211329378Z-64012-rgg73e. The comparative frozen-root case has separate historical inputs and is not part of the current packed gate. The remaining recovery race requires a durable acknowledgement for the exact saved mutations. The packed release is still pending.

The independently generated notice preflight used the live managed Cargo results, 129 distinct third-party crates and 44 compiled-in files (20261228T210228216Z-46695-rbhduv). A separate SQLite recursive graph query confirmed the 129-package union (20261228T210835079Z-56195-uve7vi). This preflight did not inspect emitted Wasm or shipped Vite fonts. The unchanged historical Pages checkout was verified again at 20261228T210955933Z-58090-df8vqj, 210 files and 73,908,102 bytes.

## Next-day offline restart

The prior pinned compile handle no longer existed and no live Raster browser-site lease remained. Its last report had 866 recovered units and no newly published component. At 20261229T110126457Z-40443-rc4dtb, all 210 Pages files still matched the historical proof. The first restart entered general dependency provisioning and UV downloaded Python wheels despite Cargo and npm offline settings. That process was interrupted with exit 130. The browser-site command has its own Rust, browser and Vite dependency staging, so the root registry now classifies that route as staged when JavaScript is present. The existing bilingual dependency gate independently checks this behavior against SQLite. The new browser-site cases failed at 20261229T110427512Z-45079-cpt0g3 and passed at 20261229T110439939Z-45421-tortlj with the route declared. The next invocation added explicit UV_OFFLINE and PIP_NO_INDEX and entered source admission without starting general provisioning.

The selected-lane planner originally held our expired lane because its work directory contained a marker for PID 65355, which was absent from the process table. The scoped operator now ignores a complete process identity only after the existing liveness check reports it dead and keeps malformed, unreadable or still-live evidence held. The selected-lane suite passed seven cases and 54 assertions. The real planner returned eligible at 20261229T110658412Z-49836-9m6x1m, then the collector removed only our retired lane at 20261229T110703010Z-49947-7baar6. Available registered compiler space rose from 5,949 to 8,051 MiB.

The offline retry sealed 206,051 files at 1bd27606976e69ce9b4fa9e02580732ba61bcc8eeab636ddc75fe6b4d863836a. Live and retained Raster serializer, importer, export work, fault notices and const defaults matched byte for byte. Hub lock 8eca1bdb367294d9cc953d72f4625ea8fe5d51c2b6b2fbd2c85d663009448b0c was refreshed inside the cut, while the framework lock matched live. The pre-Vite frontend roster matched all 9,237 observed inputs. The latest link witness checked 2,491 modules with zero unresolved references at 20261229T110910889Z-54507-6dg228. The release gate fixture was updated for the actor’s now-required publication receipt, including acknowledged rejection and unavailable guest-applied publication. The 48-case focused suite passed at 20261229T110808379Z-52105-tgf44f. These checks do not represent a built successor or a Pages write.

The large editable archive is now one of the shared packed-release scenarios. Its required-scenario case failed before wiring at 20261229T111756994Z-72246-6c5ica, and the runner plus independent SQLite registration count passed at 20261229T111818951Z-73024-ksiu2n. It still needs its first packed candidate. The scheduled scenario checks no JSON download on size refusal, a real editable archive download, cold document reopen, exact restored layer roster, and independent top and revealed lower pixel comparisons.

The fleet host query answered and listed idle hosts. A read-only enrolled tools verification selected g1-m10, waited for its worktree cut to catch up, and exited 1 without a successful verification at 20261229T112116540Z-78473-qjpctn. The local release continued. Installed Playwright Chromium and Firefox were confirmed at 20261229T111700015Z-69886-0lu6b3. WebKit was absent. The native tools offline regressions passed 6 cases and 42 assertions with the ordinary optimizer custody preserved at 20261229T111547356Z-67230-rb4p4c.

At 11:44 UTC the same offline integrated run advanced from 620 descriptor compiler artifacts to Cargo source-provenance processing without an emitted compiler error. The exact emitter lane remained held at 11:43:55 UTC before the managed collector ran. The later pre-Vite frontend roster at 11:42:54 UTC records the two recovery owner changes and concurrent renderer changes relative to the sealed component cut. This separate record must be checked after actual Vite execution and is suitable as private-probe evidence only while successor exact archive retirement is incomplete. Live import linking now resolved 2,492 modules without an unresolved import (20261229T114330554Z-15188-0fwknn). Packed browser and current Pages staging are pending.

At 11:52 UTC the descriptor emitter's executable, retained compilation index and .semio-artifact.json receipt were present under the managed browser release tools artifact. The integrated run then entered the actual Raster component Wasm release-00-lean pass, attempt 463a81af3367a987aed368d8bc5d323d538f264902ace826a7f16bc03a5255bc, with 1,186 closure crates described by four workspace members. It reported 24 units processed, 13 reused, one compiler unit running and no staged component yet after the first minute (observation 20261229T115245474Z-57655-277mhr). Compiler child free space increased naturally from 5,080 to 6,965 MiB between samples without a manual collection. No newer distribution was staged into Pages.

The new Wasm stage had processed 185 units, reused 18, and was running three units at its two-minute progress marker. The exact emitter lane plan later returned unavailable (20261229T115404369Z-60466-makj25) while the integrated Rust build continued. The pre-Vite sample at 20261229T115307061Z-58515-ywia0a recorded 9,242 live source files and observed 25 paths different from the 9,237-file sealed interface roster. The planned recovery transport version bump remains deferred at channel 28 while this sealed channel-28 probe builds.

The source-link scan at 20261229T120732744Z-82016-i35udq reached 2,494 modules with no unresolved imports. The integrated channel-28 Wasm attempt exceeded 900 units and passed the nonfatal DWG warning. At 12:12 UTC Cargo's first pass returned 101 after 1,031 units while preparing the component. The exact native report wBejQnE identifies a temporary admission wait limit for semio_s_artifact_stdio_pdf_model_graphics. The report accounted for 1,033 units at pass settlement. The supervised command immediately scheduled its next memory-admission retry on the same sealed source and retained unit cache. No manual restart, collection or checkout update was made.

The retry's first owned progress row reused 1,031 units under attempt 7d0fe98e2c3b209e843eaaf1b688678c3469f96bd69ff8e4e6c8015d869db169. The focused release/source/renderer/archive suite passed 66 checks and 241 assertions (20261229T121345837Z-91573-rinnge). The independent Pages comparison still verified all 210 files and 73,908,102 bytes against the prior retained R12 copy (20261229T121430684Z-92824-jqtg64). This remained a local release attempt with no current packed deliverable at the sampled time.

The fleet verification probe did not dispatch an eight-byte Wasm module. Its enrolled scheduler returned 13 compatible workers, zero with headroom, and zero eligible for the installed optimizer digest (20261229T123013127Z-23616-54r7u6). The original local run continued. It obtained Binaryen admission and reported a published Raster browser product 36c852e68714 with no native pipeline failures (report wAPRhSJ). The local route then entered site discovery. A pinned remote retry was prepared but never started.

The optimized browser module under the managed Raster module area has a 124,644,413-byte largest core. Static-site packing will gzip and split large Wasm files into smaller Pages assets. The module has an exact component receipt, transpile receipt, and 23,076 native source rows, including the sealed Hub lock SHA-256 8eca1bdb367294d9cc953d72f4625ea8fe5d51c2b6b2fbd2c85d663009448b0c. The unpinned site command then refused to apply the component's source proof to the live shared checkout, as the normal receipt gate requires, and exited 1 before Vite. At 12:33 UTC the next offline call started through --component-source with the exact 1bd27606976e managed cut. It keeps the optimized component pinned and allows the separate Vite roster to be checked before interpreting a private distribution. There is still no new packed browser delivery in Pages.

The pinned 1bd27606976e invocation exited 1 before Vite. Its native component product reused six local stages with no cache misses, but the site proof rejected the authored descriptor pair in that immutable source cut. The authored Raster JSON was 789,874 bytes versus 811,258 bytes in the held model. The authored Pack was 231,687 bytes versus 237,423 bytes in the held model. Neither authored descriptor path occurs in the model's native provenance rows. The normal owner route is `repo components describe raster --profile release --facet model`; its describe operation writes the semantic pair through paired publication. After authoring from the intended native source, the site needs a newly sealed cut that contains the resulting authored pair and the matching component provenance. The existing managed cut and Pages checkout were left intact.

At 12:53 UTC the live authored Raster JSON and Pack were byte-identical to the sealed 1bd model. The successful initial native describe had printed `rewrote 40 committed paths` (semantic difference paths within two published files); the pinned older cut correctly retains its stale pair. The graph-based owner command was cancelled before work at 1,457–1,687 MiB headroom against its 2,622 MiB minimum. The graph-free owner entry `repo dev browser-describe raster` started a normal new browser cut and published support, using the existing offline environment. The previous footer-matched Pages release still independently matched 210 files and 73,908,102 bytes at 12:51 UTC (20261229T125143601Z-16216-r95pq5). The linked renderer source resolved 2,494 modules with no missing imports (20261229T125143590Z-16215-fs412c).

The successor cut bb257d33442c exited before Rust compilation. Its descriptor-emitter prerequisite rejected semio-os-store-engine at 270,940 source bytes against 262,144. The named pre-existing close file matched the live checkout and both cuts byte-for-byte; the new parent replay owner was being counted in the Store composer. That owner now lives in the existing derived replay crate, with the composer delegating through borrowed components. The same source boundary parser and independent SQLite totals passed for both owners, including the authored bytes, active lines, file counts and actual module ownership (20261229T130240681Z-47440-43nhkp). The original bounds are still in force. A fresh graph-free owner build started after that check.

The graph-free retry sealed 89e0b4704b94d415e6e96d4dfc8aacedc5aa6e3e940c4a2587314377dffb1bca. The frozen authored JSON and Pack both match the prior held model exactly. The new descriptor emitter passed the pre-compiler source boundary and began building in lane q77f794. A subsequent pinned rustfmt parse accepted the extracted replay owner (20261229T130621443Z-63053-7n8wwd); its formatting was applied only to the live source. The chosen native candidate remains the unmodified sealed cut. The mounted guest-recovery tests passed again, 29 cases in two files (20261229T130439105Z-52444-kii8ow).

### 29 December 13:42 UTC

The descriptor run on cut `30756d3e4744` reached the derived replay crate and reported two uses of a constant the SPR identifiers facade does not export. The source now uses the existing backbone operation payload limit, which is the owner of the bound checked in both places. The replacement managed run has sealed cut `cdd9c523c980c77953da74703e25ac39eff3fc4b0716a2f5ed3dd872497305ff` and admitted native Cargo lane `q130fca` for the descriptor emitter. It is still a channel-28 foundation cut and predates the mounted wire dispatcher. The Pages checkout remains at the retained R12 release.

The registered TypeScript wire envelope passed 13 tests and 202 assertions, including a Worker transfer. Native and TypeScript register request tag 54 and reply tag 36 with the same bounded action body. The reactor and both renderer bridges are being mounted for a later exact cut. The native codec probe reached rustc but the standalone command could not link the managed build's metadata-only artifact stubs. The native Cargo test is queued through the repository's Rust test tool.

### 29 December 14:21 UTC

Cut `9d5fc84b73668c8a808ec318f239a7740f161561f7ef43f7d31a923101bd5550` built the native descriptor emitter. Its Wasm plan refused the Store engine at 263,451 bytes against the unchanged 262,144-byte limit. An independent native source check also caught a 267,864-byte mounted instance. The instance now delegates replay commands to the existing envelope owner. The Store engine retained the same 54 public accessor methods while reducing source size by 5,872 bytes. A standalone Rust expansion and pre/post signature comparison passed. The native and Wasm source tests passed 18 cases and 90 assertions after these changes.

`repo dev browser-describe raster` restarted on immutable cut `1a5a31e7cf08f7673c9ab410719105883fc5977e310fd24faa86afe787962275`. This includes the replay adapter move, the Store source reduction and conservative ordinary replay metadata checks. The Pages checkout remains at retained R12. Once describe emits the new live descriptor pair, a new exact source cut will be required for pinned Vite packaging.

The channel-version census passed with 74 consumers and zero findings. Derived document-open, lease, host descriptor and Hub fixtures were re-encoded with their contract owners. Two untracked, stale Draw and Note pairs outside their declared component owners were moved intact into this ticket's generated area. The actual component outputs remain with the declared owners.

The targeted native replay law did not reach compilation. The repository-managed lock refresh could not resolve the shared Cargo registry offline. The TypeScript channel, runtime, native source-budget and directory lease checks passed. The opt-in follower handoff harness verifies exact worker-reported durable IDs and pixels after takeover. A separate active-writer acknowledgement case is being authored to prove coverage without takeover. Transition comparison and atomic group closure remain outside the qualified browser evidence.

### 29 December 14:28 UTC

The current release foundation suite passed 114 tests and 648 assertions (`20261229T142351587Z-86909-vyeq6u`). The catalog-publication suite passed all 45 cases under the owner Vitest configuration on Node (`20261229T142527583Z-89170-vb18dx`). The earlier direct Bun/Vitest route failed to import the captured inventory blob, while the Node runtime used its supported data URL. No production loader change was needed.

The independent original-writer test now keeps the old writer active, holds and releases the exact follower frames, and compares tracked receipts and real persisted pixels before and after the writer's archive change. Its focused harness passed 8 tests and 35 assertions. It still needs execution on the packed release.

### 29 December 14:38 UTC

Cut `1a5a31e7cf08` completed native descriptor-emitter compilation and passed WebAssembly source admission. Its Raster component compilation has started under the managed memory grant. This is the first successor cut to pass the Wasm admission gate after the Store engine source-size refusal. The startup, browser packaging, release proofs and staging still require the resulting component.

The publication receipt deadline regression was reproduced before the fix and the worker's one-timer deadline owner now passes 21 tests and 115 assertions (`20261229T142848829Z-1351-gt5r6i`). That TypeScript change followed the cut, so include it in the final Vite source record. A separate 28-case test run verified staging contracts, engine inventory, blend pixel oracles and the worker observation harness. The actual packed scenarios still need to run.

### 29 December 14:47 UTC

The Wasm compile for cut `1a5a31e7cf08` found three uses of an ownership helper through the wrong module. The live mounted owner now calls the exported bounded ownership helper. The transition comparison also needs its explicit replication facade export. Atomic-group and PSD drafts are outside the compiled route pending native qualification.

The active-writer test now expects an exact unavailable receipt with zero covered IDs for the unrelated archive, and requires one corresponding applied receipt for the subsequent archive. The positive edit is a visibility change to an already saved hidden layer so the harness can require exactly one ordinary envelope and verify its pixel effect independently. Oversize wire evidence now produces an explicit harness failure. The focused run passed 91 tests and 371 assertions (`20261229T144700430Z-97897-0geyf5`). This does not constitute a packed run.

### 29 December 14:52 UTC

The failed `1a5a31e7cf08` invocation was cancelled through its own managed interrupt at 783 processed units. The driver confirmed that it released its leases. The corrected managed describe entered source capture in session 7826. Its two replay fixes are the ownership helper's public module and the transition row comparator's causal facade.

The production Pages staging path referenced a file append function that it never imported. A TypeScript lexical diagnostic reproduced the error (`20261229T144958921Z-12593-902zlt`). The stage now writes the assembled license and provenance notice in a single call. The lexical preflight found no missing local names afterward. Bun bundled both release entry points across 3,903 modules (`20261229T145200163Z-21731-02ax3n`). The 37 staging and peer contract tests passed with 150 assertions (`20261229T145037978Z-15384-4ikyl8`).

The existing Pages receipt independently matched all 207 owned files and 73,871,626 owned bytes (`20261229T145124560Z-19109-c0qxk1`). Its receipt SHA-256 is `0f2414c33d07274a7bb36d866bc4d5fcb134a016b418fb16f0e22ee56d5d18d9`. The built-in publisher can use that receipt to check expected checkout bytes before applying the next verified release.

The corrected describe cut is `8f93234bb9dea02a123ddb826f479f1a633d1c6e1e38011eb1fdd649c085dba7`. It includes all three corrected bounded ownership calls. The interface parity check found 9,283 files and zero differences between that cut and the live tree (`20261229T145320018Z-24519-0cfba6`). Native descriptor Cargo lane `q9f1647` acquired a five-core lease and began processing its 636-unit plan. The exact browser packaging provenance will be recorded against its final managed source when the authored descriptor pair is admitted.

### 29 December 15:10 UTC

The corrected describe cut emitted 620 native compiler artifacts without compiler errors. Its Wasm plan admitted 1,082 units and 8,207 source files. The Wasm compiler is waiting on its managed component memory grant. The existing Pages receipt still matches the previous release.

The WGPU file drop audit found that a valid platform-labeled PNG could be rejected by the Raster import path before decoding. The shared bounded data-URL encoder now derives the label for recognized PNG, JPEG, GIF and WebP content from the existing signature classifier. Other content keeps its existing declared-type policy. Libvips independently decoded the four picture types from the produced envelopes. Four expected red cases became green, while both non-picture controls passed before and after the change. Final focused run: seven tests and 27 assertions (`20261229T150903467Z-24110-o0ncdt`). This frontend change follows the corrected describe cut and must enter the final Vite source record. A full-release browser case now supplies an actual File carrying `image/x-png` and verifies exact placement pixels, Undo and Redo alongside the existing native OS-style drop test.

The sparse-thumbnail gate is opt-in via `RASTER_SPARSE_THUMBNAIL=1` with scenario name `Sparse layer thumbnails`. Its packed probe shares the draft's neutral vectors and decodes the rendered row icons with Sharp. The isolated Rust and TypeScript draft checks passed 84 assertions each across three work grants. Sharp passed 28 independent occupancy and colour checks. A live per-instance scheduler, refresh on completion, source retirement and palette behavior remain open. PSD and whole-group archive coverage remain unmounted.

### 29 December 15:17 UTC

The picture MIME implementation now applies only to declared picture ports. WGPU passes the already-declared accept list through the guarded picker and direct drop path to the host file reader. A generic attachment containing PNG bytes retains its declared MIME type, and an image of a type outside the port's accepted format list is not relabeled. Both cases reproduced a regression in the initial implementation and pass with the scoped change. The final bounded reader run passed nine tests and 33 assertions. The WGPU host drop-token run passed three cases and 15 assertions (`20261229T151603457Z-37656-mhy0ot`). The broader browser configuration and worker witness run passed 15 tests and 59 assertions (`20261229T151705427Z-39411-uheeyb`). Native WGPU wiring and the packed WGPU canvas route still need their own verification. The new DOM-level alias test is not a WGPU runtime proof.

The Raster component on `8f93234bb9de` obtained its managed Wasm grant and processed 732 units, with 493 reused. The dependency-model crate required an approved grant increase. No new Rust compiler diagnostic was observed at this checkpoint. The free host found on the fleet has an unverified readiness loop, and the all-host readiness call could not read its fleet store. Compilation continues locally.

The combined picture-ingress, file selection and actual WGPU host I/O tests passed 15 cases after restoring the test fixture's explicit accept list in the shared tree. The new accept list is carried by the renderer's internal host I/O request. React's packed browser-site output cannot establish the WGPU renderer's native behavior. Its separate qualified route is `repo dev playground raster wgpu release --source-cut=<full managed digest>`, whose prepared workspace captures the WGPU compiler output hashes and the Raster component under the held source. The targeted formatter request was cancelled while waiting for capacity so it would not compete with the active Wasm build. It produced no native qualification.

### 29 December 15:31 UTC

The first Wasm pass on `8f93234bb9de` processed 1,101 units. Its managed report records zero failed compiler units and identifies Cargo's exit as a temporary memory-admission refusal: the Raster mutation crate waited 126 seconds without getting a slot. The driver has begun its automatic subdivision and retry against the same held source, reusing completed work. Native report: `/Users/ueli/.l/raster/o/3f08/x/p-3e0745ab/m/components/runs/wdrER4x/r/report.md`. This is not a linked component or a bundle.

### 29 December 15:38 UTC

The automatic retry reused all 1,101 completed units and compiled the Raster library. The final component's managed estimate requires a 4,974 MB grant. The coordinator held 2,424 MB when it requested the additional 2,550 MB, and the current host floor and other reservations have kept that request queued. The retry has no new Rust diagnostic. The two free fleet hosts were checked individually: g1-m08 was stage-held at its launcher, and g1-m12 did not have current verified setup readiness. Process inspection found no stale Raster task process that could safely be retired for memory.

The terminal import-notice change in the shared React source passed both targeted guest-fault cases under its explicit Vitest owner policy (45 other cases skipped, `20261229T153510770Z-59099-8oj6e5`). The moved atomic drafts passed three neutral fixture tests and now live only under the ticket. Neither change alters the immutable compiler input currently held. The next site build must record its fresh renderer source against the canonical authored descriptor.

### 29 December 15:48 UTC

Blocker `g1-m18-1304` is accepted at P1 for final component memory admission. Multiple local retries reused 1,135 completed units and timed out before the final component started. The previous managed invocation was cancelled and confirmed release of its leases. A new invocation, session 18027, runs `repo dev browser-describe raster --snapshot-root /Users/ueli/.l/raster/o/3f08/c/8f93234bb9de` with the registered fleet distribution policy and local fallback. Registry and bootstrap downloads remain disabled. The driver confirmed the same full source digest, admitted the source and reused 1,118 units on its first progress line. No eligible remote execution or linked product has been confirmed yet.

The fleet-aware retry reused all 1,135 completed units. Its final link entered the beyond-host placement queue and compiler telemetry briefly listed g1-m21. The scheduler continues to wait for a larger worker with a local fallback deadline. The worker label alone is not evidence that the remote result was accepted. The active compiler log is `/Users/ueli/.l/raster/o/3f08/x/p-3e0745ab/m/components/runs/waAD84S/l/cargo-release-00-lean.log`.

### 29 December 16:00 UTC

The exact held release reached exclusive local fallback after the 600-second fleet wait. The compiler detail recorded `infrastructure Content store answered 507 (memo)`. Worker labels reflected generic background activity, and there is no remote result or local link artifact. The fallback holds all compiler slots under the existing memory warden. It initially had a 1,702 MB grant and 1,592 MB of host headroom for 3,272 MB of required growth. It still waits for capacity. The fleet storage blocker is accepted at P1 as `g1-m18-1306`, distinct from the existing local capacity blocker. An explicit process census found zero zombie processes and established that the largest Raster processes are the live coordinator and its compiler driver.

The production staging path now requires four recent independent scenario witnesses automatically. See [the scenario gate record](raster-release-mandatory-interaction-gates-2026-12-29.md). The installed patched Firefox previously could not open a profile. A [stock Firefox BiDi smoke mode](firefox-bidi-quick-smoke-2026-12-29.md) parses and is ready to exercise a real document action on the packed release once host capacity allows. It has not been run on the successor.

### 29 December 16:12 UTC

The first two exclusive-local growth requests ended after 120 seconds without starting the final component; their reports are `waAD84S` and `wqm1z5k`. The third warm attempt is `wl4wEZt` in the same live managed process (session 18027), again with 1,135 reused units, zero running and zero staged components. Its fleet wait is due to fall back locally around 16:16:40 UTC. The accepted infrastructure blockers remain unresolved. The warm Cargo lane `p31edb5` is reused across attempts and the scheduler's ordinary and authenticated owned-growth branches can both end at 120 seconds. See [the deadline audit](exclusive-growth-deadline-audit-2026-12-29.md) and [the tested ownership design](compiler-private-wait-draft.patch.md). No memory warden, broker or lease check was bypassed.

The latest host report showed only g1-m12 free. Its readiness record was more than seven days old and the owned `tools verify` attempt returned `worker-registration-missing` (`20261229T160753876Z-45654-k5qtf3)). The local leaked-process dry-run did not get a reply and removed nothing. Local host pressure left negative spendable headroom at the latest sample. The external checkout remains on its previously verified installed receipt.

[Keyboard layer rename](raster-keyboard-rename-packed-gate-2026-12-29.md) is prepared as a separate diagnostic with a neutral fixture. The mandatory interaction schedule remained green after simplifying the browser scenario input path (`20261229T160122952Z-14383-ejop3o`, 19 tests and 30 assertions). The sample bounds and terminal-allocation changes in the [PSD draft](psd-restaging-audit-2026-12-29.md) remain ticket-only. Their independent fixture checks passed. Rust qualification is pending.

### 29 December 16:20 UTC

The third link attempt `wl4wEZt` returned Cargo 101 after the same 120-second local growth cancellation. It did not start or stage the final Raster Wasm component. The fourth warm retry is `wqT8qjk` in the same live managed process.

The registered cache host accepted dry-run request `66aacf671146` for routine content-store collection. Its latest verified state is still running with no class result, so no cleanup has been performed. [The safety audit](cas-collector-safety-audit-2026-12-29.md) describes the routine protections and the terminal result necessary to evaluate potential reclaim.

A fresh combined release test revealed a missing module during an in-flight browser-bundle extraction. The authored current-byte-file implementation was recovered from tracked source and placed under the existing browser-bundle public owner with its relative byte-reference dependency. The combined gate passed 39 tests and 122 assertions after the restoration (`20261229T161919194Z-83796-c1fx0d`). Both live ShellHost imports now use the same public owner and 21 focused ShellHost cases passed. The held Wasm cut and Pages checkout were untouched.

### 29 December 16:24 UTC

The fourth warm attempt `wqT8qjk` has reused all 1,135 completed compiler units and is waiting for fleet placement with the exclusive-local fallback expected near 16:30:52 UTC. Worker activity labels are not link assignments.

The g1-server sample showed 38 GB of disk available, 100% CPU, and 12.6 GB of swap in use. The routine content-store dry-run expired without a class result. The separate bounded unreferenced-only dry-run `91d562389fbe` received a signed terminal result, but its class failed with “CAS collector is busy” and produced no valid reclaim estimate. No cleanup was requested. These receipts provide no authority to count remote storage relief yet.

After the current-byte repair, the preflight relative-import scan parsed all 20 added or modified TypeScript files and resolved all 275 of their relative runtime imports (`20261229T162149416Z-90735-5qgly1`). The live interface now has 26 differences from the old frozen Wasm cut, so this is not fresh-site provenance. A post-descriptor cut and an exact pre/post bundle parity receipt are still required.

### 29 December 16:34 UTC

The fourth warm attempt `wqT8qjk` completed its report with zero staged components after the final 3,217 MB growth request hit the same 120-second client limit. The owned fleet-aware process was cancelled in its retry backoff. It exited 130 and explicitly confirmed lease release. The exact managed cut remains available with full digest `8f93234bb9dea02a123ddb826f479f1a633d1c6e1e38011eb1fdd649c085dba7`.

A distinct native fallback is active in session 75819: `repo capacity run --memory=6144 --cpu=1 --queued-since=1798562043000 -- repo dev browser-describe raster --snapshot-root /Users/ueli/.l/raster/o/3f08/c/8f93234bb9de` with local-only placement and registry/bootstrap downloads disabled. The scheduler reports one compile job at position 1 asking for exactly 6,144 MB. The 512 MB in the first log line is the queue controller. Cargo has not started. The enclosing grant can be borrowed by the child and was reviewed against the native source in [the capacity preflight](capacity-run-descriptor-preflight-2026-12-29.md). The quote is an estimate based on previous reports. Actual child and final-link allowances must still be observed.

Native build logs are under `🗑️generated/native-raster-link-whole-capacity.log`. The external Pages checkout remains on the installed R12 receipt. No new distribution has been built or staged.

### 29 December 16:46 UTC

The 6,144 MB whole-build request remained first in the scheduler at the 10-minute check. Cargo had not started. The headroom sample was 1,024 MB, with the 2,457 MB floor unchanged. A small WGPU syntax-only formatter also waited for its reservation and was cancelled without running, to leave capacity for the release. The native WGPU path still needs its separate compiler and browser proof. The partial WGPU observation adapter and independent tests are recorded in [the witness report](wgpu-raster-drop-witness-route-2026-12-29.md). The [atomic group boundary report](atomic-store-issuance-boundary-2026-12-29.md) records why the existing ordinary read key cannot authorize a whole atomic group.

The fresh renderer claim audit recorded [two real focused test failures](fresh-react-drift-preflight-2026-12-29.md) for missing producer and Vite-capture functions in an unmounted synchronized change. Neither new owner is consumed by the ordinary Raster site route. No bypass or skipped test was added.

### 29 December 16:50 UTC

The exact whole-build request remained first at 15 minutes. Cargo had still not started, so the prior shared-unit-lock deadline did not apply to this wait. The native session and previously compiled unit cache remain available.

I independently rechecked the installed Pages receipt in `20261229T164938957Z-84272-iyx85c` and streamed every owned file through SHA-256 in `20261229T164946165Z-84737-moykxe`. The current checkout contains 207 receipted files and 73,871,626 owned bytes, with zero differences. Its receipt remains `0f2414c33d07274a7bb36d866bc4d5fcb134a016b418fb16f0e22ee56d5d18d9`. This is the prior R12 checkout. The new cut has produced no publishable site.

### 29 December 17:06 UTC

The native 6,144 MB request was still first after 31 minutes. The latest inspected local sample showed 4,986 MB physically available and 617 MB of broker headroom. It has not acquired Cargo locks.

The mesh can reach g1-m12 for diagnostics. Its replica service is alive, but the machine reports synchronization disabled with deliberate intent. The readiness-role record remains stale and the earlier owned tools check found no worker registration. The documented `restart-ready` operation terminates the whole recorded build-agent tree, including live roles. I left that service and the deliberate sync setting in place. The other temporarily free worker g1-m01 advertised only 5.1 GB of available physical memory and no registered execution slot. Neither supplied a qualified placement. No fleet process or data was changed.

### 29 December 17:25 UTC

The exact held native request is still first in the scheduler. A refreshed live-versus-held Rust census found two Raster edits in the format-bridges owner. The live crate declares and reexports `🥞️psd/🦀️.rs` and adds the existing PSD codec dependency. Parsed Cargo.lock reachability from the Raster component changed from 1,303 to 1,304 packages, with two affected reachable rows (`20261229T172429511Z-7269-2qq4dy`). The canonical descriptor JSON and Pack remain byte-identical to the held cut. The new bridge file was absent at the first observation. The source addition is being checked independently as an in-flight shared change.

The manifest and lock drift mean the previously held cut alone cannot establish provenance for the newest release. It remains a valid native checkpoint. A fresh site cut must include the final live source, the authentic authored descriptor pair and exact interface evidence. The Pages checkout has received no new build.

### 29 December 17:35 UTC

The exact native queue request is still in position 1 after more than one hour. Session 75819 has not started the child compiler. The stable held cut and old R12 checkout remain available.

The live PSD module is still absent while the declaration remains (`20261229T173350266Z-95184-91k7r7`). Repo recorded the fresh-cut blocker as `g1-m18-1309` and accepted it at P1. [The missing bridge audit](psd-bridge-missing-module-2026-12-29.md) explains the incompatible old patch and the still-missing funded decode, editable model, publication and import/export registration. [The sample prerequisite patch](psd-sample-prerequisite.patch) is applicable to the source tree according to the dry check. It remains unapplied and cannot satisfy the bridge declaration by itself.

The combined offline release and fixture suite subsequently passed 43 tests and 133 assertions in `20261229T173601831Z-68224-beri3i`, after adding the selectable reduced-motion case and the WGPU observation checks. This covers the test runner and neutral laws. Packed browser acceptance, both real renderer builds, and release staging are still pending.

### 29 December 17:43 UTC

The exact native queue request was still first after 69 minutes (`20261229T174303574Z-6337-blrg8u` records the simultaneous live-file observation). The live PSD declaration remained present and its bridge file remained absent. None of the following ticket-only work was mounted.

- [Bounded PSD/PSB row-table validation](psd-row-count-ingress-2026-12-29.md) passed 44 budgeted Rust harness runs using the actual codec's schema and error types. An independent Python `struct` oracle matched 11 vectors.
- [Bounded PSD sample projection](psd-restaging-audit-2026-12-29.md) passed its governed standalone sample and allocation-latch checks. The harness stubs the value owner and retirement; real paid-retirement certification and whole-model integration remain open.
- [Bounded atomic-group search](atomic-group-search-contract-2026-12-29.md) passed two tests and 36 assertions against independent SQLite. Its result is provisional pending the Store's exact whole-group key, reborrow and sealed-source authority.

### 29 December 18:15 UTC

The exact whole-build request has remained first for more than 100 minutes. The latest host sample showed 4,313 MB physically available and −28 MB of broker headroom. There is no child Cargo run or new staged component. The host still needs other live work to finish before it can grant the requested 6,144 MB. The scheduler source permits bounded small-job backfill around the waiting head when physical and per-class policy allow it; the current request does not hold Cargo's unit locks.

The mesh's supported read diagnostic identifies remote sidecar records as protected, so it did not establish that restarting g1-m12's whole build-agent tree would be safe. A later fleet sample still showed only the two previously unqualified free hosts. Neither a remote restart nor any destructive cache action was taken.

[The PSD topology prerequisite](psd-topology-prerequisite-2026-12-29.md) passed 36 budgeted Rust harness runs. [The metadata prerequisite](psd-layer-metadata-prerequisite-2026-12-29.md) passed 117 budgeted Rust harness runs using the live PSD schema with Raster-field stubs, plus independent checks of 23 cases and 16 blend tags. The live bridge file remained missing at the latest source check (`20261229T181127865Z-81241-k4w08b`). No draft was mounted and the external checkout still contains the prior installed R12.

### 29 December 18:34 UTC

The exact local 6,144 MB request was still first after nearly two hours, with no child compiler. The latest sample recorded 5,201 MB available and negative effective admission headroom. The scheduler supports bounded backfill for qualifying smaller jobs; the wait holds no Cargo unit locks.

I checked the exact missing PSD bridge path through the authorized mesh on the 16 reachable peers identified by the current fleet inventory. Fifteen returned “missing” and one refused the path. No replacement source was recovered and no refusal was bypassed. The local stable cut still has the expected sealed receipt, and the fresh live build remains independently blocked by the missing authored module. The [live bridge audit](psd-bridge-missing-module-2026-12-29.md) describes the gap. This check made no remote or live source changes.

### 29 December 18:44 UTC

The 6,144 MB local whole-build request remains queued with no component output. The live Raster PSD bridge declaration still resolves to a missing file (`20261229T184417104Z-64197-ea1772`).

The live PSD codec now reports conflicting layer section-divider records in English and German while preserving its prior section and blend precedence. Matching repeats do not create the conflict notice. [The codec repair report](psd-conflicting-section-dividers-2026-12-29.md) records 13 passing independent PSD/PSB fixture cases and the new real decoder law. Its small governed Rust attempts were cancelled while still waiting for memory, so the real decoder law has not run. The codec change does not add a Raster import/export bridge or qualify a Pages release.

A later 128 MiB governed reservation admitted the standalone real-decoder harness. Its native compile succeeded in `20261229T184716467Z-77929-r7ems5`; the actual divider law passed all 13 raw PSD/PSB cases in `20261229T184724252Z-79002-ucmh4q`. This uses the real codec schema, notice catalog and decoder, with compression stubs. It does not qualify compressed data or any missing Raster bridge.

### 29 December 18:53 UTC

The scheduler moved the 6,144 MB reserved-build request from its queue to its running table. The physical memory broker is still waiting before launching the child. At dispatch it reported a 2,117 MB spendable estimate and a 3,760 MB maximum even if all its current managed runs ended, below the requested envelope and below the final unit's own 4,974 MB prediction. The next log line continued waiting at 61 seconds. Cargo, descriptor emission and browser publication have not begun. Session 75819 remains active at the physical broker. No reduction of the memory requirement or floor was used.

### 29 December 18:59 UTC

The local whole-build fallback finished with exit 2 before starting Cargo. After its 180-second physical reservation wait, run `20261229T163403353Z-21359-4pf20k` reported a maximum allocatable 2,156 MB above the protected floor against the 6,144 MB reservation request. The final Rust unit alone was estimated at 4,974 MB. The retained cut still has no final linked Raster component or packed browser release.

The fresh fleet survey in `20261229T185846416Z-20608-7l38h3` found one free host, g1-m12, with no registered execution slots. Every currently reporting registered host was marked no-headroom, including g1-m14 and g1-server. The server had 14.4 GB of swap in use. The CAS status endpoint still returns a native policy mismatch, and neither of the previous collector dry runs established a safe reclaim estimate. No new build reservation or cleanup was submitted against those results. Build admission remains tracked by `g1-m18-1304` and fleet CAS failures by `g1-m18-1306`.

The live Raster PSD bridge module declared in the format bridge root was still missing at 18:58 UTC, independently of the link capacity issue. That source gap remains tracked by `g1-m18-1309`. The current checkout could not be sealed into a fresh releasable cut. The scoped checks above passed 43 focused cases across 11 files plus 13 raw PSD/PSB cases through the real decoder with compression stubbed. All packed browser and native integration claims remain pending.

An independent streamed verification of `/Users/ueli/Documents/image.semio-tech.com` in run `20261229T185822460Z-19761-wb4wqv` matched all 207 owned files and 73,871,626 owned bytes to the installed R12 receipt, SHA-256 `0f2414c33d07274a7bb36d866bc4d5fcb134a016b418fb16f0e22ee56d5d18d9`. A new build has not been staged. The ticket stays open.

### 29 December 19:06 UTC

The continuation found the live Raster PSD bridge still absent and no usable registered fleet candidate. It fixed a separate real decoder fault: a non-group CMYK layer containing only some of its four colour plates previously reached RGB conversion and could silently mislabel the surviving channels. The decoder now stops before channel jobs are registered for that record, with a specific English/German refusal. The codec law includes complete, unordered, incomplete, spot, alpha-only, metadata-only and group records across PSD and PSB, and explicit composite-only access for partially specified layers. All ten neutral vectors passed the SQLite oracle in `20261229T190547353Z-34490-yb17ga`. See `psd-cmyk-layer-plates-2026-12-29.md` for focused verification. A fresh signed fleet cache-host dry-run `d4468f33c700` picked up on g1-server and was still updating its content-store progress at 19:06 UTC. No cleanup was requested.

The governed post-change test executable compiled and the real raw decoder passed all ten CMYK vectors in `20261229T190629983Z-36414-23kpiv`. Compression is stubbed only in the standalone harness.

### 29 December 19:12 UTC

The exact managed PSD package test refused standalone lock preparation because its shared sparse registry could not resolve `serde = "^1.0.219"`. The ordinary graph-planned dependency recovery was withdrawn before it started syncing in run `20261229T190709653Z-37558-d80kxy`. The documented direct native recovery route `repo run workspace:deps-cargo --exclude-dependencies` was admitted in `20261229T190823740Z-39886-m04yy3`. It completed root lock update without selecting any new versions and reached the root Cargo fetch. It is still preparing the `s` workspace with the normal generated-input recipes. No full codec result yet.

Fleet cache-host preview `d4468f33c700` reached the terminal observer status `expired` in `20261229T191147482Z-45125-rci75h`, after pickup and a nonterminal worker report with no completed class. No reclaim estimate, release evidence or cleanup followed. The 19:12 free-host survey listed g1-m01 and g1-m12, both with zero registered execution slots. A fresh source audit confirmed the declared PSD bridge file missing. The sparse thumbnail review confirmed there is still no paid, per-instance operation owner feeding the Raster editor's default empty pending-effects queue.

### 29 December 19:16 UTC

The direct workspace dependency sync seeded Cargo downloads and then exited 101 on the stale Writer mutation bridge lock. Both offline and online repetitions of the normal PSD test still stopped before rustc because its standalone lock was absent. The explicitly scoped networked Cargo update against the live PSD workspace succeeded in `20261229T191509799Z-51153-8r2vi2`: it installed an 82-package lock for that workspace. A managed locked fetch of that exact manifest is live at `20261229T191515570Z-51283-2x2jnh`; it is still waiting for a 2,112 MB reservation. No real-dependency PSD test result yet.

The separate scoped offline Cargo update of the Writer bridge succeeded in `20261229T191325744Z-48200-b6dz58` and added the existing local `semio-s-artifact-stdio-xlsx-base-worksheet-cells` package. A locked offline verification is pending in `20261229T191531875Z-51701-1j3mcg`. The two scoped commands did not require a repository-wide lock refresh.

The Writer bridge's locked offline verification then passed in `20261229T191531875Z-51701-1j3mcg`, selecting zero further changes. The PSD prefetch was withdrawn before Cargo launch after more than three minutes of physical reservation waits. With the new standalone lock, the next exact networked test passed the prior immediate lock-resolution refusal and reached its own managed 2,112 MB Cargo admission in `20261229T191901704Z-65666-6hetct`. The test is still live and compilation has not started.

### 29 December 19:28 UTC

The combined baseline raw decoder executable compiled in `20261229T191939262Z-66509-9qsj04` and passed all five selected laws in `20261229T192347730Z-98538-sdbqzr`, including strict balanced order, malformed stream and cancellation, composite-only refusal, CMYK plate identity, and divider notices. This baseline predates the 14-case neutral topology fixture now present in the live test owner. The independent SQLite oracle passed all 14 neutral cases. A fresh combined compile of the final fixture is live in `20261229T192439152Z-253-wvk2x8`. Neither raw harness qualifies compressed PSD or a mounted Raster bridge.

After more than four minutes of unadmitted Cargo waits, the exact full PSD test was withdrawn. The second direct dependency synchronization passed the repaired Writer bridge and went on to fetch more crate archives. It then exited 101 at a stale independent Mathematical bridge lock in `20261229T192322168Z-97771-acz9jq`. A scoped offline lock repair is underway. No compiler protection was changed.

The layers-only refresh prerequisite is now wired through the editor, app and instance outbox. The actual admission helper passed seven neutral cases with test doubles in `20261229T192810296Z-12018-pxrpbz`, also checked by a separate lodash oracle. The mounted/normal queue Rust suite timed out before compilation. The funded Raster thumbnail owner and mounted host delivery remain open.

The final combined raw decoder compiled in `20261229T192439152Z-253-wvk2x8` and passed all three selected codec laws in `20261229T192843013Z-13237-tcembw`, including all 14 neutral topology cases, 10 CMYK vectors and 13 divider vectors. The expired fleet preview and unstaged release status remain as above. Mathematical bridge lock repair in `20261229T192744479Z-8930-h1lfa0` added only the same required local worksheet-cells package as Writer. A preparation path for a single locked Cargo workspace and a shared single-pass PSD RLE row-count validator are in progress. A new ticket harness imports the actual PackBits implementation without copying sources and refuses any ZIP call. Its compile is queued in `20261229T193043162Z-16399-qiwuxf`.

### 29 December 19:37 UTC

The Mathematical bridge's locked offline verification passed in `20261229T192843031Z-13238-hm3zx6` with zero further dependency changes. The single-pass PackBits count-table code preserves extent-before-row precedence for composite data and row-before-extent precedence for layer data. Its seven neutral cases passed the Python struct oracle; a genuine decoder harness imported the real PackBits source and passed six Rust laws in `20261229T193631915Z-26499-fgihpc`, including distinct PSD and PSB composite plane offsets.

The ZIP decoder now budgets each advance of the actual inflater, including input-heavy turns with no emitted pixels. It computes Adler-32 over only the output added in the bounded current turn. The installed zlib oracle passed three streams, including a long valid empty-block prefix and bad checksum. A standalone adapter compiled the actual first-party inflater and checksum sources in `20261229T193507189Z-23672-0qh0rn`. The combined codec harness passed all 11 laws against real raw, PackBits and ZIP implementations in `20261229T193645899Z-26952-r816ci`, including ZIP prediction and cancellation while splitting a composite. Its stand-ins apply only to funded allocation and unused encoding. Full native Cargo, the funded Raster PSD bridge, and the packed Pages release remain unverified.

The new single-workspace Cargo dependency path is undergoing verification of its live repository script entry and workspace owner validation. The Raster thumbnail work now has a candidate paid handoff through existing typed-job snapshot ownership plus the reviewed panel-only refresh hook. It has not mounted the raster scan or established mounted completion.

At 19:39 UTC, the scoped dependency script was invoked through the ordinary repo path for the exact PSD manifest. It refused before launching any Cargo child with `Original parent Script process invocation required`. The PSD lock before that attempt matched SHA-256 `047d53da7ad96ff36639efb26c4eb13de455cad2549ac895193d943b4a88c7b2`. This is a genuine routing boundary. The operation must enter through an authenticated native dependency or repo run ingress that issues its parent process invocation; neither a hand-built envelope nor a bypass was used.

The ordinary PSD decoder now obtains exact borrowed spans through a fixed-header and counted-section admission stage, preserving validation order between palette, resources and layers. Ten independently checked PSD/PSB vectors exercise section widths, truncation, and borrowed spans. The real-compression decoder harness accepted the updated compilation in `20261229T193957317Z-31675-wy1zsi`. Variable-size metadata decoding and funded ownership remain open.

The first live header/section admission build passed all 13 real-compression decoder laws in `20261229T194013279Z-32260-ixtwav`, including exact borrowed section spans and original error precedence when resources are malformed before a later truncated layer. A subsequent hardening change hides the validated header behind a read-only accessor. Its next compile will include the upcoming resource-record cursor. No production Raster importer invokes these codec stages yet.

### 29 December 19:46 UTC

The authenticated scoped Cargo recovery was selected by the live resolver's focused tests and recognized the exact PSD workspace in the real manifest roster. The first public run attempt used the earlier sealed build implementation, received an ordinary run grant and entered graph planning. It was withdrawn before the dependency child started, exit 130 in `20261229T194116024Z-33624-slfeyw`. The official explicit live build implementation promotion is now running in `20261229T194625045Z-41532-5lwrlt`. The public `repo dependencies` schema proposal was moved back out of the live tree because the installed native binary requires exact schema parity. Existing public sync and ensure entries therefore keep their declared contract.

The zero-copy resource-record cursor is wired into the live decoder. Sixteen neutral PSD/PSB cases passed an independent Python struct oracle; the actual current codec compile is waiting in `20261229T194608843Z-40962-7yq0lh`. The optional rustfmt operation was cancelled while waiting for capacity so it does not gate runtime verification. The Raster row now borrows its local image owner without cloning an Arc. Its own native crate test timed out before compilation, and the standalone source-importing proof is pending. The separate funded thumbnail result recipient remains in progress.

### 29 December 19:52 UTC

The official promotion succeeded in `20261229T194625045Z-41532-5lwrlt`. The outer door digest stayed `5e03d1ef62fd`; independently verified task kernel `c857ecdc247f5bd4cde30cf308308313538626803b3976d38492fa59b2eb2cee` and runtime kernel `5ff17c5e68b7` contain the current scoped recovery parser, ports, native dependency owner, strict fetch owner, roster selector and their schemas. The actual content objects were checked against live digests in `20261229T195209297Z-52890-hs80m5`.

The fresh scoped run `20261229T195205129Z-52719-jzrvn1` was admitted as dependencies and reached `cargo:select-workspace` through the authenticated repository command without graph planning. It is still live. The selection, fetch result and matching PSD lock digest remain to verify after the child returns. A separate local graph service remains active with a real progressing slice and attached clients; the service was left under its existing owner.

The PSD decoder now retains exact borrowed layer channel tables rather than a separate allocation per layer. Its 18 PSD/PSB neutral record cases passed an independent Python struct oracle. The latest standalone real decoder compile remains live while waiting for capacity, so this layer change and the resource cursor still need a native Rust result.

### 29 December 19:54 UTC

The authenticated selected-scope fetch completed successfully in `20261229T195205129Z-52719-jzrvn1`, downloading seven crate archives including serde, serde_core and serde_derive 1.0.230. The SHA-256 of the applicable PSD lock after the run was identical to its pre-run digest, verified in `20261229T195412184Z-56926-1uzyn8`. The unmodified lock contains 83 package records. This proves the selected repository invocation, bounded normal dependency admission, lock preservation and actual network fetch.

The subsequent ordinary `repo cargo test --locked --offline` route still refused eight required archives, beginning with itoa 1.0.19, before compilation. It reported the native case-sensitive compiler partition unavailable and used its plain machine-state backing. Whether the exact selected fetch and Cargo compiler read different physical registries is being traced. The visible data do not yet establish native test success, nor justify manual registry copying.

Read-only physical archive comparison `20261229T195707961Z-63219-vwys08` found all 12 registry archives named by the PSD lock in the scoped Raster compiler image, and exactly eight missing from the installed native fallback's separate plain machine-state registry. Both normal `repo test-rust` and `repo stage cargo` re-enter the native compiler owner, so neither changes that backing selection. See `psd-compiler-registry-audit-2026-12-29.md`. A single ordinary locked online native test is now queued in `20261229T195658886Z-62900-ujkjo3`, allowing Cargo to populate that exact backing if admitted. The measured native minimum remains 2,112 MB. The standalone current real decoder compiled in `20261229T194608843Z-40962-7yq0lh` and its run `20261229T195658529Z-62899-o5jwdi` is live at admission. No compiler artifacts or archive files were copied between registries.

### 29 December 20:02 UTC

The current combined real decoder suite passed all 15 Rust laws in `20261229T195658529Z-62899-o5jwdi`. It includes the borrowed fixed-header/section stage with its read-only header accessor, exact resource-span laws, borrowed layer-record channel tables and diagnostic precedence, CMYK, divider and strict topology, both PSD/PSB PackBits table widths, bounded ZIP and prediction, and cancellation. The harness directly references real PSD code, real PackBits and first-party Inflater/Adler sources; it stands in only for unexercised funded allocation and encoding. The full actual Cargo codec crate is still waiting for its own admission.

The generic mounted panel-refresh hook had no product consumer and was withdrawn after verifying that the registered typed-operation publisher already delivers a funded targeted `Emit.ui_scope`. The withdrawn patch is preserved in `scoped-refresh-only.patch`; normal full refresh and the actual borrowed Raster image-owner row path remain live. See `scoped-refresh-cleanup-2026-12-29.md`. A standalone compile of the real borrowed-owner helper is now queued in `20261229T200208381Z-73827-arapxk`; no actual recipient or thumbnail scan is mounted.

At 20:04 UTC the existing GitHub Pages checkout was independently streamed again in `20261229T200423771Z-77491-e2vz8r`. Its R12 receipt SHA-256 `0f2414c33d07274a7bb36d866bc4d5fcb134a016b418fb16f0e22ee56d5d18d9` matched all 207 owned files and 73,871,626 owned bytes, with zero differences. No new build was staged. The last fresh fleet survey still showed the only free hosts without registered execution slots and the live Raster PSD bridge path absent.

### 29 December 20:09 UTC

The active Raster image registry contains all archives from its scoped PSD lock. The ordinary native compiler uses a different, plain backing on this host. Managed stage Cargo also re-enters that native owner, so no alternate verified native store path emerged. The locked online full PSD package test remains live before compiler admission in `20261229T195658886Z-62900-ujkjo3`. The real borrowed-owner helper compile is also live in `20261229T200208381Z-73827-arapxk`. Neither is a failed test result merely because its observation has been quiet. At the latest snapshots a separate shared graph plan still held active memory or had only just released it.

The Store's verified atomic retry comparison no longer accepts a matching requested-transaction ID as proof of equality. It uses the same canonical reconstructed fields on that path as on other retries, so a changed payload or actor stays a conflict within this witness. The independent SQLite oracle passed all three neutral cases in `20261229T200827042Z-84098-vvcba7`. The Rust law and same-source complete archive/group witness are separate pending verification. The adjustment does not claim that fields currently absent from reconstructed history were recovered.

At 20:09 UTC the fleet survey found the live Raster PSD bridge still absent. A newly free registered worker, g1-m17, showed 5.4/16.0 GB physical available. The remote Cargo-check contract has a nominal request of 6,144 MiB and a workspace-measured override of 3,072 MiB for an unmeasured owner, plus 1,024 MiB headroom. The free label is therefore insufficient to prove admission. Its smaller tools verification exercised source preflight. Run `20261229T200954807Z-86556-pakjyj` ended with exit 2 locally after the 30-second source-cut wait: the g1-m18 replica position had not been refreshed for 318 seconds. No remote action was submitted. `repo replica status --local` separately verified the existing daemon alive and ready with a subsecond heartbeat. A daemon heartbeat alone does not establish a fresh authenticated cut. No replica restart, stale-cut substitution or remote package build followed. The generic Cargo-check operation would additionally need exact live-source confirmation for this release.

At 20:20 UTC, direct process verification in `20261229T202059602Z-72472-8tmopn` showed the full native PSD test and borrowed-owner compiler both live before admission (PIDs 62900 and 73827). A refreshed source-side cut was already 147 seconds old. g1-m17 was again reporting no headroom in the 20:19 survey. The live Raster PSD bridge remained absent. The known source-cut issue was confirmed against existing accepted blocker `g1-m18-645`, without filing a duplicate. The retained release link and actual app suite remain pending. The Pages checkout still has only the independently verified R12 release. No active shared workers or replica daemon were restarted.

### 29 December 20:38 UTC

The declared Raster PSD module now exists. Real batch APIs project decoded layered PSD into editable Raster layers, groups, materialized image assets and linked masks, and export a bounded editable subset back through the Stdio PSD model. The export supports identity groups and same-sized linked image masks, preserves alpha locks, and reports other round-trip losses or typed refusals. The batch import recognizes the writer’s canonical mask padding. The independent Sharp import oracle and Ajv/Sharp export and mask laws passed (`20261229T202600936Z-92904-dqwur1`, `20261229T203503472Z-9692-lyeg6h`). Cross-owner native tests cover real writer → reader → reimport in source. No native compile proof or interactive PSD picker/export action exists yet. The funded resource boundary report identifies the existing native copy witness and the remaining surrounding ownership work.

The actual Raster layer panel now builds the admitted root and nested windows by index and carries the ancestor lock through the existing traversal, avoiding full reversed row buffers and a root lookup for each visible row. SQLite independently reproduced seven protection cases and four closed-window root rows (`20261229T203218631Z-5816-nea1ce`). See `raster-layer-panel-indexed-window-2026-12-29.md` and the adjacent Rust window and lock laws. The same candidate still needs the actual panel suite and packed browser. The previous borrowed-image helper source compile finished successfully as `20261229T200208381Z-73827-arapxk`; its separate governed executable run `20261229T203151331Z-5214-a50r20` is queued before admission.

Exact locked native test of the Raster formats and editor panels packages reached the native fallback preflight and exited 2 with 169 locked archive misses, first `adler2-2.0.1`. The online fetch-only run `20261229T203622772Z-12188-jlohp1` selected that same native fallback and queued for 2,112 MiB. The already-running full PSD native test remains queued as well. The normal live `repo dev browser-describe raster` is waiting for its initial 768 MiB. The diagnostic `Reduced motion during image import` against the installed R12 is waiting for 1,024 MiB in `20261229T202633518Z-94668-kl4sgz`; Chromium has not started. At 20:35 UTC, the authenticated source cut was 456.8 seconds old even though the replica daemon had a subsecond status heartbeat. The observed free workers had either no execution record or execution state absent.

The direct Raster PDF package edge alone removes zero packages from the Hub component lock graph, because two Semio conversion leaves also reach the wide PDF package. The three-edge what-if removes 33 lock-graph nodes and adds zero, with unmeasured target-specific compile impact and separate dependent lockfiles. The source and dependency records were left intact. See `raster-pdf-component-closure-2026-12-29.md`.

No candidate has been staged in the Pages checkout. The latest proven installed release remains R12.

### 29 December 20:42 UTC

The exact standalone borrowed-image helper law passed at runtime in `20261229T203151331Z-5214-a50r20`, after the managed 128 MiB grant. It exercises the live helper with shared pointer-identity, unchanged reference-count, wrong-type and absent-owner cases. The native panel suite still has no result.

I cancelled the earlier full stand-alone PSD Cargo request after verifying its PID, original command and absence of live children. It exited 130 in `20261229T195658886Z-62900-ujkjo3` after roughly 43 minutes before Cargo. It was occupying queue priority ahead of the smaller checks. The exact Raster workspace fetch-only command remains queued under the same native fallback store. A focused decoder harness now includes the real PSD pixel and mask view sources and their authored laws in `20261229T204245219Z-26249-0wzdgl`; it is a separate lower-memory command with the real PackBits and Inflater dependencies, not full Cargo or Raster integration.

The Stdio PSD pixel view implementation and Raster batch importer now check within a large layer or mask at spans of up to 32,768 pixels. The mask writes its RGBA result in one pass. Batch asset content hashing remains a separate synchronous step. The individual native laws and evidence limits are in `psd-checkpointed-views-2026-12-29.md`.

The installed Pages R12 was streamed again in `20261229T203940696Z-19651-re8m17`: 207 files and 73,871,626 owned bytes, zero differences from receipt `0f2414c33d07274a7bb36d866bc4d5fcb134a016b418fb16f0e22ee56d5d18d9`. No successor is staged. The browser SVG picker/drop host route and a separate packed acceptance scenario are being authored. Neither is a verified release feature.

### 29 December 20:52 UTC

The checkout source audit showed the older retained digest lacks both new Raster PSD modules and differs on four other selected production inputs. See `raster-release-source-membership-2026-12-29.md`. A focused release-tool suite passed 28 tests and 71 assertions covering publication ordering, default scenario registration, Sharp blend and scaled PNG/JPEG oracles, and SQLite-backed exact peer witnesses (`20261229T204535814Z-32415-cb3hv5`).

PSD batch import now drives the existing canonical image content hash cursor in bounded 32,768-byte turns with cancellation. The independent Node digest agreed with the neutral source transcript. See `psd-checkpointed-image-identity-2026-12-29.md`. The browser host now has a restricted SVG picker/file-drop route and a separate packed gate. The latest focused Vitest run passed 11 tests (`20261229T205109730Z-45228-780exu`), and Sharp validated the accepted vectors. The packed route and project-level typecheck remain pending.

The managed Raster dependency preflight located a stale lock. I reconciled the one missing local original-typing → plugin tool-machine edge against its exact manifest and the Hub lock, preserving every package coordinate. The real locked recheck is underway. See `raster-cargo-lock-reconciliation-2026-12-29.md`.

At 20:53 UTC the real locked Raster dependency recheck succeeded and filled the last archive in the managed compiler image. The lock remained at SHA-256 `b44758b6144d50c8c9fcf391b41bea7bdbd61557157e073aebe030fad418bb72`. The independent edge audit now reports zero missing required edges. The managed fetch and the native test authority are distinct; the native and packed release checks are still queued.

At 20:54 UTC the source-importing PSD suite passed all 18 tests in `20261229T204245219Z-26249-0wzdgl`, including all three native checkpointed view laws. The installed-R12 reduced-motion diagnostic and redundant native fetch-only queue entry were cancelled before their child processes started after the managed lock fetch completed. This allowed the current-source release descriptor to clear its initial admission and start dependency preparation. The native fallback archive backing and the packed browser still need their own successful runs.

At 20:55 UTC the live release descriptor reached the repository’s dependency bootstrap and exited 1 before component compilation. The first refusal was a missing locked Python wheel for `ifcopenshell 0.8.4.post1`: the normal dev route provisions the monorepo test dependency environment and the previous offline invocation could not fetch that exact macOS CPython 3.14 arm64 wheel. The retry leaves Cargo, npm and fleet retrieval offline and enables the normal Python download step. Its log is `🗑️generated/native-raster-browser-describe-uv-online-2026-12-29.log`. No component or Pages candidate resulted from the failed run.

### 29 December 21:00 UTC

The online-Python retry cleared normal dependency preparation, published the standard browser support shims and sealed fresh source `68daa04787cb505079314d2e236fb0e108208e3fd6fa2761048744350965e8db` (208,566 files). The native descriptor emitter is rebuilding. All eight selected production Rust inputs matched the sealed receipt. Cargo settled six records outside the Raster component in the snapshot Hub lock; the complete 1,304-node reachable Raster lock graph is identical to live. The 9,308 frontend inputs matched the sealed snapshot exactly before Vite. See `raster-release-source-membership-2026-12-29.md`.

The browser SVG subset now includes purely local linear/radial gradient paint. The expanded source-first suite passed 24 cases (`20261229T205537852Z-54689-37rbpc`), and independent Sharp sampling matched six accepted SVGs (`20261229T205500257Z-53733-99suju`). The packed chooser/drop external-reference witness remains pending. The renderer project typecheck is queued in `20261229T205725123Z-57818-qj9wa0`. The external Pages checkout remains at verified R12 while the successor build is in progress.

### 29 December 21:30 UTC

The exact native descriptor process is still active against sealed source `68daa04787cb505079314d2e236fb0e108208e3fd6fa2761048744350965e8db`. It has produced 424 unique Cargo artifact receipts with no emitted compiler errors, while individual units periodically await memory grants. The authentic follow-on browser-site command accepts `--component-source=<full digest>`. The React renderer project typecheck remains in its managed queue. Playwright’s Chromium headless shell and Firefox binaries are present; the packed proof and production staging remain pending.

The WGPU source trace identified a real gap: both its chooser and frame-worker drop dispatch the original bytes through the WGPU page’s `import-held-file` door, bypassing React ShellHost’s constrained SVG conversion. The official Pages distribution is React-only. A parallel WGPU fix is underway to carry only Raster’s explicit `vectorPicture` capability to a safe conversion or a precise admission refusal. Its live source changes will need a fresh parity capture for the final successor. The React SVG packed gate now checks a local red-to-blue gradient through the native chooser and a solid image through native drop, with independent Sharp output and an external-reference refusal witness.

### 29 December 21:42 UTC

The native descriptor emitter was linked from 439 unique Cargo artifact receipts with no emitted compiler errors. Its 5,178,608-byte executable, completed artifact receipt and compilation roster were published under the official Darwin browser tool directory around 21:37 UTC. The older source-bound run was then cancelled before its Wasm compilation produced an artifact, after confirming the reusable emitter publication. The full official live `repo dev browser-site raster release` is active in session `20340`, logging under `🗑️generated/native-raster-browser-site-final-live-2026-12-29.log`. It retains local-only execution, locked Cargo/npm dependencies, normal Python dependency preparation and an explicit Cargo pool cap of two jobs. Its source capture must include the newly quiescent WGPU host capability and PSD resource framing changes. No Pages files have been staged.

The current real decoder/PackBits/Inflater/pixel-view harness passed **19/19** tests (`20261229T213902281Z-95754-phclg0`). This includes resource validation retaining precedence over the missing layer section, now with actual copying deferred until after layer/composite planning. The interactive paid resource allocation/return phase remains a separate unresolved boundary.

WGPU chooser and drop now carry the exact action-derived SVG pixel bound to the browser page door. The host reuses the bounded SVG conversion only for that explicit capacity. It receives the existing browser-frame request signal, which aborts on worker close or retirement. Focused page-host tests passed 9 cases (`20261229T213939542Z-99966-dr7m2a`), including unsolicited boolean refusal, bitmap parity, external-reference refusal and SVG cancellation cleanup. The guest-specific per-pick cancellation path, affected WGPU Rust compilation and packed WGPU behavior remain unverified. The ticket-only held checkout/renderer roster verifier passed seven neutral assertions. It still needs the actual served Raster roster, active document and PNG witness before the WGPU browser runner can qualify output.

### 29 December 21:46 UTC

The official full site build sealed final live cut `79634c3e3802ffb614e5eeae3edbba9e8438902666949eb07879a9f5f0dc8777` with 208,554 files. Ten selected production Rust paths match their live bytes and the sealed receipt, including the deferred PSD resource owner. The Hub lock was settled inside the snapshot; all 1,304 reachable Raster lock records are identical to the workspace (`20261229T214547762Z-20274-ma16u8). The two checked WGPU capability transport/input owners match their live bytes (`20261229T214609840Z-21626-633xvo`). The 9,308 frontend inputs match exactly before bundling (SHA-256 `abad4b43df5107449d0618c510c957f20ca3e40abe1934001cb4ce6b6c81cec0`, run `20261229T214524954Z-18844-aqriv6`). The final cut is rebuilding the native descriptor emitter because two of its inputs changed, including the common action-argument definition. The build log confirms the two-job Cargo cap and locked offline solver. Browser proof and Pages staging remain pending.

### 29 December 22:11 UTC

The final source-bound native descriptor emitter linked after 439 unique Cargo artifact receipts with no compiler errors (monitor run `20261229T221102784Z-58360-v4fxmy`). Its provenance check remains active ahead of Wasm compilation. The standalone renderer typecheck still awaits a 1,536 MiB reservation (run `20261229T205725123Z-57818-qj9wa0`). No packed candidate or Pages staging exists for this cut yet.

### 29 December 22:20 UTC

The exact final-cut descriptor emitter was published in `.cache/b/p/m/browser/release/tools/descriptor-emitter/darwin` at 22:17:56 UTC, followed by its artifact receipt at 22:18:16 UTC (monitor `20261229T222010976Z-80188-1ffrgm`). The 5,178,560-byte executable has the matching receipt. Session `20340` continues to read the emitter's build records. The actual component compilation has not yet been observed. The renderer typecheck has no report and remains queued. The lease-aware retired-cache dry run found zero eligible entries. The fresh fleet sample found one free host and no registered remote execution on it, with 53 requests queued across the fleet. Native execution remains the productive route.

A separate successor PSD codec change validates and measures original resource records using the borrowed plan, then makes the real batch decoder copy their names and payloads across bounded, cancellable steps. This is post-capture Rust source work and does not change the pinned React release. The native focused suite `49367` is queued for memory. See `psd-bounded-resource-copy-2026-12-29.md` and `raster-psd-mounted-transfer-boundary-2026-12-29.md` for the precise remaining mounted and funded work. No packed candidate or Pages staging exists for the final cut yet.

### 29 December 22:29 UTC

The selected component passed admission for 1,083 Wasm compilation units. Its native scheduler processed 298 units with 24 reuses after seven minutes on sealed cut `79634c3e3802ffb614e5eeae3edbba9e8438902666949eb07879a9f5f0dc8777` (`20261229T222856203Z-91071-doprib`). No component or distribution has been staged yet. The already-running full command remains the deployment critical path. The successor PSD native unit harness is in the capacity queue with the renderer typecheck and is independent of this release build.

### 29 December 22:41 UTC

The Wasm scheduler has processed 542 units with 26 cache reuses after 18.5 minutes (`20261229T224038724Z-47409-plkqlp`). No component has been staged yet. The official command and its held source remain active.

A fresh parity check identified 17 frontend paths edited concurrently (`20261229T223339836Z-49041-pyq8y9`). The 22:34 live roster, 9,310 files, and its separately recorded provenance are diagnostic only. This WIP has a concrete DocumentLibrary contract gap. `copyVersion` is missing from its Store owner, and `protect` / `subscribePresence` are missing from the tab owner and consumer props. The official component pin does not pin the Vite frontend. Release validation therefore needs the same sealed source for the frontend or a subsequently coherent, separately witnessed frontend. The active component build remains valid. See `raster-frontend-source-drift-2026-12-29.md`, `react-recovery-close-parity-2026-12-29.md`, and `frozen-react-bundle-route-2026-12-29.md`. A ticket-only portable preparation/verification script is in progress. The old raster-bundle tree has 1,149 interface differences from current live and is not an authoritative source.

Separate successor PSD boundary tests now include durable neutral mounted acceptance fixtures and independent pixel/structure oracles. The small editable input passed Sharp/Ajv and Python decoders; a 2048×2048 cancellable RLE test file is 557,192 bytes and passed an independent streaming check of all 16,384 encoded rows. The mounted PSD job, actual import/edit/export and cancel browser flows remain pending. See `psd-mounted-acceptance-2026-12-29.md` and `psd-cancellable-extent-2026-12-29.md`.

### 29 December 22:49 UTC

The exact `79634` Wasm component attempt emitted two E0599 errors in `semio-plugin-instance-render` at 22:47. The mounted panel refresh caller refers to `A::mounted_ui_refresh_panel` and `A::take_mounted_ui_refresh_panel`. The current sealed traits omit both while the mounted surface fixture implements them. The native scheduler continues to process independent units and reached 718 units with 41 direct reuses after 27 minutes (`20261229T224913461Z-82134-bw6nhd`). Preserve the completed compiler cache; this source cut cannot publish a valid component.

The live Rust repair declares the owner-scoped hooks on the app and editor traits and forwards them through the editor app wrapper. Non-participating owners retain the default no-panel behavior. A fresh live source cut is required after verification. The existing scoped surface law and its fixture should run when valid Cargo custody is available. The final-release attempt has not been restarted.

On the frontend, the previously missing exact proven-version copy, document mutation protection and advisory presence paths now have source implementations. The combined library/shell/protection suite passed 26 tests (`20261229T224805058Z-64058-0nui9q`), and the independent SQLite protection witness matched 4 neutral cases (`20261229T224805062Z-64060-wthwgk`). This does not substitute for the packed browser release gates. See `browser-document-protection-2026-12-29.md` and `browser-copy-version-2026-12-29.md`. The latter records an injected duplicate document ID race to resolve. The earlier portable frozen frontend preparation script passed its focused mutation, path and link test and verified all 9,308 inputs of `79634`. It remains useful for a subsequent exact cut, but cannot rescue a component with compilation errors. No release files have been staged.

### 29 December 22:55 UTC

The failed `79634` site process was cancelled after it had continued to 718 independent compiled units, freeing its reservations for the repair (session `20340`, exit 130). The repaired full live route started in session `75676` and is in `🗑️generated/native-raster-browser-site-panel-repair-2026-12-29.log`. It retained local execution, the normal locked environment and the same two-job compiler cap. It acquired its 768 MiB root grant at 22:53, passed ordinary dependency preparation, and reached source capture. This will be a new source digest. Do not retry the failed `79634` cut.

The real focused successor PSD harness passed all 21 laws after its wait (`20261229T221506120Z-5218-g3wxc6`), including exact incremental image-resource publication and cancellation. The unrestricted renderer project check used 9,843 MB as reported by the warden, and the memory warden ended it with exit 143 before it wrote a diagnostics report (`20261229T205725123Z-57818-qj9wa0`). A smaller supported named-file typecheck of the four changed browser library/renderer owners was submitted through the repository tool in session `81301`.

The generic frozen artifact helper independently tests exact component candidate custody and atomic materialization. It does not attach real production component/session/engine/Canvas assets without those artifact owners' actual receipts. See `frozen-component-attachment-2026-12-29.md`. The repaired official route remains the primary path.

### 29 December 23:02 UTC

The repaired official site command sealed `79d7b2a3d027b2e479635463bd2794e22c6161b9547d21f04caf414329114e63` (208,565 files) at `/Users/ueli/.l/raster/o/3f08/c/79d7b2a3d027`. All 15 selected inputs, including the three repaired panel-refresh trait/forwarding owners, the standalone Raster lock and the Hub lock, match the sealed rows and live bytes (`20261229T230006118Z-48979-9h48zz`, checked before any later solver settling). The descriptor emitter was accepted fresh. The coordinator reused the warm native generation and entered its two-job Wasm compiler lane (`20261229T230046279Z-50890-zimpwl`, `20261229T230156415Z-53562-342x1d`). Old cuts `68daa` and `79634` were collected by the managed snapshot command.

The held frontend has 9,310 files, digest `a90236ccdcb86275fa26299dc94466ed37b223c8ecc0e86debb72c95f9240c12`. The current prebundle live roster has 9,311 files, digest `890f53da14bca38b70e5b3fb9bc3ce40f2aafcc3bb130a86f8b2cc493b8bafbe`, and shows only a shared-row wrap implementation and its fixture changed (`20261229T225936481Z-47631-x8fr5g`). The implementation diff concerns size observation, hidden rows and borders, with no component wire change. The focused run accepted 35 tests in three files (`20261229T230034542Z-50414-7klmse`). Recheck the live roster before and after the actual Vite phase. Use the paired-source provenance only after proving that it names the actual bundle inputs.

The named-file repository typecheck is active on its retained source instead of retrying the memory-expensive full renderer program. No candidate payload or Pages staging exists. The new native forwarding integration law was authored after the production repair and remains unrun.

### 29 December 23:18 UTC

The panel-render crate that failed on the old capture has an actual non-fresh Wasm compiler artifact on `79d7` (`20261229T230825135Z-69972-18yee4`). The component build has now processed 810 units with 643 reuses, with no emitted compiler errors through 618 distinct Rust artifact targets (`20261229T231803511Z-91288-kiw3s0`, `20261229T231803506Z-91289-rbhx4q)). The full component, distribution and Pages checkout have not yet been staged.

The document-family follow-up added a source-bound logical PSD resource-turn quote to the live successor decoder. Its independent neutral oracle passed, and the real Rust codec harness passed 23/23 (`20261229T231541436Z-85866-7wzucd`). This is still a batch codec with logical demand and fallible reservations. No mounted allocator/retirement authority was claimed. A separate bounded PSD encoder improvement is in progress outside the current sealed site source.

### 29 December 23:25 UTC

The official 79d7 site build is still active in session `75676` (root process 3428). Its selected Wasm lane has processed 897 units, including 643 reuses, after 24 minutes. The actual Cargo JSON stream contains 716 distinct artifact targets and no emitted compiler errors (`20261229T232459481Z-8152-idpgn5`, `20261229T232459506Z-8153-c4za4z`). No packed component or Pages staging exists yet.

The live frontend moved to 18 changed paths against 79d7 at 23:19. The named prebundle comparison is `🗑️generated/raster-interface-79d7b2a3d027-live-2318.json` with its paired provenance in `raster-provenance-79d7b2a3d027-live-2318.json`. This is a timed source reading, not a finished bundle receipt. The actual coalesced-pointer ledger and captured shortcut owner tests passed 5, and document-load/landing/lifecycle tests passed 23. The test-only shortcut correction retains the existing issuing-program ownership semantics. See `raster-repaired-frontend-parity-2026-12-29.md` for the scoped review. Record the roster nearest the real Vite action and verify the same input IDs and bytes afterward.

A successor PSD ZIP change removes the full plane concatenation while keeping the ordinary row transform, compressed bytes and cancellation. Python zlib agreed on the neutral 8/16-bit fixtures and the real Rust codec harness passed 24/24 using actual first-party DEFLATE, Inflater and PackBits (`20261229T232331297Z-5419-g93spb`). Its ticket test adapter still intentionally excludes actual funded allocation/retirement upstream authority. The ZIP change is outside the 79d7 release cut. See `psd-encode-composite-copy-2026-12-29.md`.

### 29 December 23:39 UTC

The official 79d7 site build continues in session `75676`, root PID 3428. Its Wasm lane has processed 1,014 compiler units, with 643 reuses and no emitted Rust errors through 827 distinct artifact targets (`20261229T233850172Z-34606-z0p6h9`, `20261229T233850172Z-34605-bygvo8)). Raster's main I/O, stroke, recent command and view crates are appearing in the Cargo receipts. The top-level component and site are still pending.

Host disk free space fell to about 12.35 GiB. The lease-aware broad dry run predicted only 184 MiB, and the separate unreferenced-CAS dry run found no eligible objects. To restore headroom, root removed three exact classes of regenerable data: the inactive historical Raster tree's package cache after a process and live-pin check (`20261229T233416844Z-26758-pz1nw3`); the expired `pc1c418` compiler target of the failed `79634` cut, after verifying the current compiler reports only `pa35bde` and the old path was unopened (`20261229T233557796Z-29935-dx64c2`); and the old prototype tool compilation's unreferenced static intermediates, preserving executable entries (`20261229T233841471Z-34351-epf84r`). Physical free space rose to about 15.95 GiB. The controller still reported the previous hard pressure classification in its last sampled status, so monitor it through component staging. The current native lane, emitter publication, source custody, live dependencies and Pages files were outside these removals.

The overly large scoped typecheck wrapper was separately cancelled after its nested 4,164 MB request waited over half an hour without starting the compiler. This left the active Wasm command running and released its queue position. The actual Store, ShellHost, pointer and layout tests remain separate passing evidence. No Pages files have been staged.

### 29 December 23:44 UTC

The official 79d7 browser-site command has processed 1,128 Wasm units. Its actual Cargo stream has non-fresh artifacts for the Raster editor, the Raster format bridge and the repaired panel-render crate, with no error-severity compiler messages across 936 distinct artifact targets (`20261229T234429646Z-42450-xj4eal`). The Raster viewer was granted additional memory and remained in compilation. The standalone admission diagnostic about a truncated JSON string did not stop the next scheduled units.

Live renderer work since the prior comparison included recovery and model-conversion changes. The ShellHost supplied a stale `storedBackup` prop after the guest recovery hook started carrying its owned download action in `GuestRecoveryViewV1`. The current ShellHost call uses the typed two-prop signature. The independent browser recovery download bindings for the opening gate and document recovery remain in use. The focused recovery test is preparing its source and the competing typecheck was cancelled before it started a compiler. The prebundle record `raster-interface-79d7b2a3d027-live-2342.json` contains 22 known differences against the held source and digest `22391024498ab09138cdd8203d247fbcf16c6585ad3195f7423476037340c906` (`20261229T234327370Z-41100-nkvpgw`). Refresh the record at the Vite boundary.

The current Pages receipt is still SHA-256 `0f2414c33d07274a7bb36d866bc4d5fcb134a016b418fb16f0e22ee56d5d18d9`, covering 207 files. Its exact bytes are retained as the successor publication baseline at `🗑️generated/raster-pages-baseline-0f2414c3.json` (`20261229T234318670Z-40884-dyf6tj`). No Pages files have been staged.

### 29 December 23:49 UTC

The official component had compiled the Raster viewer and editor application dependencies and reached the final `semio_hub_raster_component` unit after 1,136 processed units. Host admission granted 5,807 MB through successive owned growth requests, and the final compiler unit was still waiting for its broker turn (`20261229T234850796Z-48041-zfy1nm`). The earlier editor-app and hub library budget warnings did not stop admission of later units. No top-level component file or Vite evidence is claimed.

The current guest-recovery tests passed 15/15 across 48 assertions and were bound to a source snapshot whose 419 inputs still matched the live tree (`20261229T234300184Z-40456-5gof2a`). The independent focused compiler run was cancelled before compilation because its competing reservation requested 4,164 MB. The existing Pages receipt already supplies the publishing baseline. Its preserved copy witnesses previous state and will not be passed to the command's adoption-only baseline flag.

In the live successor source, a zero decoder budget preserves both the resource and channel frontier and still observes cancellation. The encoder now has an allocation-free, caller-budgeted merged-image section plan with exact raw bytes and conservative compressed bounds. The actual first-party DEFLATE, Inflater and PackBits harness passed 27/27 across both changes (`20261229T234750366Z-46447-0ajtw0)). The independent extent oracle passed six cases (`20261229T234814717Z-46943-nkjr3i)). The paid native decoder entry and whole-document export allocation remain future work. See `psd-funded-decoder-boundary-2026-12-29.md` and `psd-composite-extent-plan-2026-12-29.md`.

### 29 December 23:59 UTC

The official 79d7 build successfully linked `semio_hub_raster_component.wasm` and emitted Cargo `build-finished` with success (`20261229T235117621Z-50812-rqkm50`). Its 1,137 Wasm units included 643 reuses. The post-link pipeline emitted new code and binding files with JCO, generated the descriptor, and started Binaryen 130 as PID 56053 under the original build process. Binaryen had accumulated over seven CPU minutes and showed active processing at the last sample (`20261229T235931022Z-60517-p6234o`). The managed scheduler let each stage run after its ordinary calm-host delay. No final browser distribution exists yet.

Two adjacent prebundle rosters at 23:50 and 23:51 agreed on 9,312 live files, 26 differences from the held interface and digest `f567db35c3aaa5968908d0c9d453fcf52767fa9a602151f266adbb183daa8552`. The additional paths concern framework messages, app replay coverage, document rebind and a neutral crash fixture. The current separate rebind and recovery run passed 23 tests and 89 assertions (`20261229T235209191Z-51799-gdoae9`). Refresh the exact live record before Vite and verify immediately afterward.

Physical disk available fell to 14.06 GiB during linking. An ownership check found an unopened, generated Rust target inside the inactive Raster check probe tree. It contained only Cargo build products older than 27 hours and no live binding. Retiring that exact target freed 2,414 MiB, from 14,395 to 16,809 MiB (`20261229T235416937Z-54005-8j1gv0`). The active compiler, published tool and Pages inputs were outside that target.

The cross-library generated-document collision now has a traced reservation and purge design in `browser-copy-identity-reservation-2026-12-29.md`. A Store-issued generation must identify each holder across the image store and direct Shell hold paths. A schema and independent race oracle are being prepared in the ticket before touching product callers.

### 30 December 00:05 UTC

The original browser-site process `75676` ended with status 1 before Vite. Its final link, JCO, Binaryen and release module publication succeeded. The subsequent unpinned local-site session required the live checkout to match the component's Rust provenance and correctly refused after live source moved (`20261230T000410215Z-67019-fg7d16`). The released component module itself has raw Wasm SHA-256 `4fd7402ced6e45ab023ad88f0f636b3cd424b5033810ec9ada782abe2fb9e759`, raw size 182,243,561 bytes, optimized core size 125,075,903 bytes and source roster digest `355ee56b1f7f3a94ee2ea35a244753149b7170cf1c9d4795f35e115f206895fd`. All 23,126 published Rust provenance observations match the sealed 79d7 ledger, and the actual linked file was independently hashed to match the receipt (`20261230T000447145Z-67998-sjk0ca`). Five live Rust paths differ, covering successor PSD inspection and export work plus a framework store change.

The official pinned browser-site retry was launched in session `93086` with `--component-source=79d7b2a3d027b2e479635463bd2794e22c6161b9547d21f04caf414329114e63`. Observe `🗑️generated/native-raster-browser-site-pinned-2026-12-30.log`. It was waiting for the ordinary 768 MB startup admission behind another cargo request at the latest sample. The retry uses the supported selected-source route, which keeps the frozen component model during the local-site session. Component reuse and frontend packaging remain to be verified. No Pages files have been staged.

The isolated successor PSD codec harness passed 27/27 again after factoring the merged section shape quote (`20261230T000504575Z-68445-axo6vd`). The helper avoids claiming any native memory grant. The Raster bridge consumes that shape quote before projection in the latest working tree, outside 79d7, and was outside this harness. The collision plan's seven ticket barrier schedules passed Ajv and independent SQLite (`20261230T000124220Z-62754-ciih5m`, `20261230T000124230Z-62755-u7a77i`), without IndexedDB implementation or browser concurrency proof.

### 30 December 00:12 UTC

The official pinned run `93086` reused all six component stages in 32 seconds without compiling any Rust unit, then exited 1 before Vite. Its local-site session rejects the old sealed authored descriptor outright (`20261230T001025259Z-79958-p01oio`). Its source proof correctly checks exact JSON and Pack bytes. The descriptor authored on 79d7 lacked the new SVG MIME and vector-picture capability and carried app channel 28, while the component descriptor uses channel 29.

Direct comparison confirmed that the officially regenerated live authored JSON and Pack now match the optimized component model byte for byte (`20261230T001140260Z-82195-ux86h7`). The canonical live-model JSON SHA-256 is `410de9ead3b4d3b3eab10e72cd769a3c671ea76cd894495e497a360bb3333d1f`, and the corresponding Pack SHA-256 is `1219d86d1321f4e28eb7ba4ee89af51218551858047b61dcfaf2c569d518b462`. The browser module JSON differs from the canonical model JSON, while the Pack matches both. The strict check stays in place. The authored pair was generated only through the official component describe stage.

A fresh official `repo dev browser-site raster release` run `36357` is active, launched after the regenerated descriptor was already present. The log is `🗑️generated/native-raster-browser-site-refreshed-descriptor-2026-12-30.log`. It admitted and entered source preparation. Capture the real fresh managed digest from its logs and verify that both sealed authored files equal the live model. If the live native sources move again, the pinned route can use that fresh cut once the module and authored pair agree. The previous 79d7 directory is no longer present in the managed source base after its finished hold and pruning. Its published Wasm receipt and verified source witness remain documented. No distribution or Pages mutation exists.

### 30 December 00:15 UTC

The active fresh official site run `36357` sealed source `c07dbd7325ae8ec49319d06cb545f0bd071ee99922c2ac7c118de89ffd4f7147`, 208,623 files and 1,950 MiB. Its authoritative root is `/Users/ueli/.l/raster/o/3f08/c/c07dbd7325ae` (`20261230T001513849Z-90935-lsu4sv`). Both authored descriptor files in the new cut match the regenerated live bytes, including the canonical JSON and Pack hashes above (`20261230T001434861Z-88947-tr3sw1`). The 00:14 frontend capture has zero differences from the fresh cut. Both rosters have digest `f567db35c3aaa5968908d0c9d453fcf52767fa9a602151f266adbb183daa8552`. This is a prebundle observation. Check again immediately around Vite.

The descriptor-emitter prerequisite started and the official build reserved native Cargo lane `qa5c868`. The current build has not yet published a c07 component, frontend or Pages checkout. The previously optimized component came from 79d7 and its stored receipt must not be used as if it were the c07 result. A new component build may need to incorporate five known live Rust changes, including the successor PSD work. The previous old snapshot cannot be selected again. See `raster-frozen-descriptor-recovery-2026-12-30.md` for the supported pin, model and exact descriptor sequence.

The current PSD shape-only helper is explicitly exported by the shared PSD crate and consumed by the Raster batch bridge inside c07. The independent neutral shape oracle passed (`20261230T000521062Z-68906-sindx7`). The real codec harness accepted 27 tests, but the Raster bridge wrapper will receive its production confirmation during the new native component pass. See `raster-psd-composite-preflight-2026-12-30.md`.

### 30 December 00:28 UTC

The official c07 browser-site run remains alive in session `36357`. Native emitter lane `qa5c868` has produced 253 Cargo artifact records across 160 distinct targets with no compiler error (`20261230T002820239Z-24762-yzp30h`). No c07 Wasm or Vite distribution exists yet. The c07 compiler source is sealed. Subsequent first-party PSD changes are deliberately outside that source, so the unpinned route may again refuse live native drift after it finishes publishing the component. At that point confirm the exact c07 authored pair against the fresh model before reusing the completed artifact with the pinned route. Do not recapture live native source merely because it changed.

The exact sealed c07 browser library baseline independently reproduces all six live suite failures, with 16 passed (`20261230T002559242Z-18481-y3g07m`). The live failures include a legacy copy fixture without a proved checkpoint, purge of a restored document, a stale writer recreating a purged document, reference growth during duplicate, duplicate retry count and partial-hold cleanup. The browser custodian is actively integrating a dedicated short Web Lock and transactional per-document generations across library, image holds, Shell and worker writes. The capability and activation unit tests passed 5/5 (`20261230T002706435Z-21536-li8jli`), but these entries were not invoked by normal library flows at that point. The real-owner injected same-ID red fixture shows one copy succeeds and the losing holder causes the winner's image to disappear when the source is purged (`20261230T001801388Z-98295-qrx35t`). A candidate that incorporates the repaired frontend needs a new, exact paired source reading during Vite and ordinary release browser proof.

The live post-c07 PSD codec gained Raw layer-channel framing and metered layer-extra sizing shared with the actual writer. All 30 focused laws passed with actual first-party compression (`20261230T002559116Z-18480-bpgii8)). Independent struct oracles passed the Raw framing and extra-data vectors (`20261230T002214057Z-8731-zkvrhg`, `20261230T002546430Z-18077-vozow6`). These are batch owner prerequisites; the mounted PSD export still requires a funded retained layer/plane cursor, ordered output and cleanup. The packed guest recovery crash adapter also remains absent. Its missing exact-instance fault port and durable backup witness are documented in `packed-recovery-seam-2026-12-29.md`.

### 30 December 00:45 UTC

The official c07 browser-site process `36357` is still building the native descriptor emitter. It has produced 423 Cargo artifact records for 248 distinct targets with no compiler errors (`20261230T004446722Z-73154-lodj8d`). No c07 Wasm component, browser distribution or Pages mutation exists yet. The obsolete q9517ac compiler intermediates belonged to the expired 79634 source and had no current process or c07 log references. Retiring their generated Rust object/dependency files while keeping binaries and receipts freed 881 MiB on the host and 1,322 MiB in the private compile image (`20261230T003502488Z-43899-yfncci`).

The current browser library normal suite is 22/22 after adding exact Web Lock and transaction-owned document generations (`20261230T004436073Z-72595-i8gyuc`). The earlier exact c07 baseline was 16/22. The real two-instance same-ID collision and failed holder acknowledgement/recovery cases pass with the deterministic lock test adapter (`20261230T004511972Z-74433-qabg0d`). The worker now acquires the exact epoch-and-generation scope before pinning any image and carries it through archive write and response consumption. The neutral worker cases independently checked with SQLite and the real worker entry against its test ports pass 4/4 (`20261230T004507483Z-74168-iyndry`), including stale epoch, pin failure and cancellation before pinning. Existing folder response acknowledgement passed 2/2 (`20261230T004337805Z-69788-m73vwp`). The actual DocumentLibrary Shell paths are still being switched and a real-browser IndexedDB/Web Locks preflight is being constructed. Do not start release acceptance with this ownership change only partially wired.

Post-c07 PSD codec work added direct borrowed Raw rows in the batch writer, exact layer-and-mask framing and a typed overflow refusal for its global mask. The current codec harness passed 35/35 using real first-party compression (`20261230T004222192Z-65908-ava68c)), including exact PSD/PSB outer framing. The separate direct-row harness also passed 34/34 with exact bytes and progress, including the cancelled callback sequence (`20261230T003724372Z-51202-l4ijb8)). These changes are outside the current sealed native cut and do not provide mounted interactive PSD.

### 30 December 01:00 UTC

The c07 pipeline remains active in session `36357` with native emitter lane `qa5c868`. It now has 535 Cargo artifact records and 347 distinct compiler targets with no compiler errors (`20261230T005947818Z-16358-nspjrv`). The earlier complete emitter pass printed around 620 artifact records. The c07 Wasm component has not yet started its tracked component pass. The host still has roughly 15 GiB of physical disk space and its capacity controller is governing simultaneous build jobs.

The worker now rejects a cancellation immediately after custody authorization, before pin or announce. Its four neutral tests with independent SQLite ordering pass (`20261230T004507483Z-74168-iyndry`). The worker dependency closure passed isolated strict TypeScript after fixing the existing retained byte-range runtime path. That five-case worker suite passes (`20261230T005159219Z-94908-h5f7na`, `20261230T005217004Z-95832-b0cmgu)). See `worker-retained-byte-range-2026-12-30.md`.

The document-library and cross-instance custody suite reached 25/25, including cleanup retry and vanished-source refusal (`20261230T004731480Z-81513-6nf7k7)). The scoped Shell writes and real image tree tests passed 9/9 (`20261230T005114717Z-92399-e8d0f5`), its opening owner passed 5/5, and the temporary unstored export holder plus Shell suites passed 11/11. Missing Web Locks now selects the existing unsaved-browser UI before persistent Store opens. Normal document-image pins required custody at the latest test (15/15). The remaining raw Store methods and their test fixtures are being converted to mandatory custody; do not capture an incomplete live frontend.

The real two-tab proof is implemented in `site/custody-browser-entry.ts` and `site/custody-browser-preflight.ts`. Root added a fresh verification tab and closes the listening socket if Chromium launch fails. The frozen entry chunk compiled to 109.33 KB across 17 modules (`20261230T004802966Z-83126-jjqeeu`). Its Chromium run `49226`, repo receipt `20261230T004805267Z-83219-qfogyr`, is still queued for ordinary host memory. No real-browser custody result exists yet. The already-built JS bundle is pre-mandatory-Store changes, so even a pass needs to be repeated from the final strict frontend inputs.

The live post-c07 Raw PSD layout passed all 36 focused codec laws (`20261230T005701300Z-10093-qexgm2`). The resource writer's borrowed bounded emission is the next layer and is being verified separately. It does not own mounted PSD publication.

### 01:10 UTC

Document Library component and twin suites passed all 40 tests (20261230T010956745Z-48119-nibz7o) after preview, presence and list refresh changes. The independent list-burst oracle and red/green evidence are in [document-library-bounded-preview-refresh-2026-12-30.md](./document-library-bounded-preview-refresh-2026-12-30.md). The latest completed isolated PSD run passed 36/36 with borrowed layer-channel emission (20261230T010758374Z-41704-jwfaqz). The c07 active descriptor-emitter prerequisite was still compiling with 568 compiler artifact records and no compiler errors. The fresh browser preflight remained queued, and the Pages checkout has not entered staging.

The live release evidence suite passed 39 tests and 123 assertions across the mandatory browser scenario contract, staging, license source, fonts, optimization, minification, privacy and two-cut provenance (20261230T011116508Z-52456-yu6ivw). The real PSD harness reached 38/38 with bounded merged-plane output and its batch callback cadence (20261230T011026012Z-49644-aa5u8w).

The pixel and input oracles passed 24 additional cases, including Sharp blend/move/crop/visibility/selection, scaled PNG/JPEG and SQLite ownership and rename checks (20261230T011416586Z-62046-du2e3f). That mixed-run command also revealed that Bun lacks the clipboard test's Vitest stubbing API; the clipboard test passed under Vitest and jsdom (20261230T011437417Z-63055-3r5bj6). Host-only WGPU SVG evidence is in [wgpu-packed-readiness-2026-12-30.md](./wgpu-packed-readiness-2026-12-30.md).

The active Chromium preflight now points to the exact 19-module lifecycle and retirement bundle, SHA-256 `daa7c3caddda7561a87aeb79dd4cb248df15bc248809562cf7192d8840ab09f4` (20261230T011651794Z-70576-xxc8s5). Capacity still held it before reading bundle bytes. It retains the strict duplicate witness and adds two-page IndexedDB continuation and live Web Lock abandonment/recovery. The separate retirement barrier test passed in the full 27-case custody suite (20261230T011638304Z-70007-bbgk6r).

### 01:18 UTC

The c07 native prerequisite reached the descriptor emitter and began cargo provenance verification (619 compiler artifact rows, 426 distinct targets at 01:18, 20261230T011825811Z-75813-fvm78d). The current frontend diagnostic compares 9,316 live files with 9,312 from c07 and records 18 differing paths (20261230T011744293Z-72974-he8s5t). It is not the later pre-/post-Vite receipt. Current boot source creates a module-preload link before fetching the core; its suite passed 26 tests with the new execution-order law (20261230T011633734Z-69821-nvtyvw). The queued 116,265-byte browser envelope had not been read when the closed-Store bundle SHA-256 `51343c260e48216b675ae4646c2275ff88ec2d25d8cee8e98f8135a0363962e7` was installed (20261230T011738526Z-72716-b5mkz3).

### 01:27 UTC

Reconciled the shared Library's new stored-backup and cancel-aware file interfaces with mandatory generation custody. Library, Store, custody and image tests passed 84/84 (20261230T012639016Z-23995-it2ihk). The exact quota receipt retains the journal if a holder release transaction fails, and only releases the requested holder on retry. Actual file opening preserves identical cancellation reasons and separate quota failures; signal forwarding passed the opening suite (20261230T012412830Z-8531-pqnl06). The full component/twin/stored-backup suites passed 44/44 (20261230T012615587Z-21559-k23ts9). The newly compiled 19-module independent Chromium entry is still pending its own browser grant, now at SHA-256 `862eb17fee0eac0c955e1cbb4fabafe91da4a22a4195f4ae3bcba9fd16451e3c` (20261230T012700179Z-25108-75j0bi). The native descriptor and model route continues, and has not produced a Pages candidate.

### 01:30 UTC

The c07 descriptor-emitter prerequisite completed with result built (20261230T012728189Z-26680-no6zn1). The actual component compiler admitted all 1,083 first-party source units and entered component build generation `wchCpiS`. It is waiting for its next 1,160 MB memory grant, separately from the narrowly scoped Chromium preflight's 512 MB grant. The queued 118,702-byte browser proof now has exact SHA-256 `780314015246ad975459e7634b8232b4e1924d9930af4b965e746eb4c0e1a8ce` (20261230T012931061Z-32095-sy3tpo); it had not read the previous bundle. Document Library suites passed 45/45, including the shared backup deadline under stalled reads (20261230T012959893Z-33382-6fkikb). A callable but denied Web Locks implementation now reaches the existing temporary editor on the new-document path (20261230T012902057Z-30764-wiplnp), and an analogous existing-document path is under focused verification.

The read-only fleet status showed one nominally free machine, g1-m12, without a ready service, with 11 GB free and no registered remote slots for that host. Other workers were busy, stale, offline or missing a sample (20261230T013120-era fleet status). The local fallback remains the active c07 path. The current native component is in a 1,160 MB growth wait and the separate Chromium job remains in its 512 MB wait (20261230T013227061Z-40381-pmm4ml). The Shell's existing-document refusal law passed with a fresh temporary editor, the saved [8,6] bytes preserved and a genuinely busy lock still opening viewer mode (20261230T013223771Z-40204-4zi111).

The read-only [component-cut verifier](./site/verify-raster-component-cut.py) now checks the current canonical model and published module receipts, both authored descriptor formats, the streamed component Wasm digest, optimization and every native source row against the held snapshot ledger. Its negative control rejected the old optimized 79d7 publication as c07 on exactly five source rows (20261230T014118755Z-67318-1i4co8), after confirming descriptor equality and artifact byte integrity. Run the same verifier on the actual c07 publication before any pinned retry.

The live archive importer now validates exact canonical decimal framing, bounds header-length scanning, and refuses null and malformed headers through the Store's typed error. The Library suite passed 25/25, including a real valid-document framing counterexample and ownership across caller mutation (20261230T014714887Z-85738-3zsxgb). The latest queued real browser entry contains those production sources and hashes to `596161dd9b21aa880ce11d9e8fb354b9bd377f2ebb59f3164efef58ebac97344` (20261230T014744547Z-87277-zmsiu7). It had not read older bytes.

### 02:02 UTC

The active c07 Wasm component pass `wchCpiS` reached 869 units and released Cargo locks when `semio_plugin_actor_input_decoder` timed out in compiler admission. The report records zero failed compiler units and classifies Cargo exit 101 as a temporary capacity result (20261230T020217209Z-29931-d6knhq). The same official session 36357 automatically opened warm generation `wnXoZh3`, retained 867 finished units and dropped none (20261230T020211575Z-29705-ahx0pe). The component verifier, pinned continuation and browser admission are still pending. The 45/45 frontend checks were rerun successfully after the archive framing merge (20261230T015453565Z-8242-mmz9kj). Current fleet access remains unavailable for this build: the only nominally free recent machine had its readiness roles explicitly switched off (g1-m01).

### 02:39 UTC

Warm generation `wnXoZh3` reached 269 newly processed and 867 reused units. It is holding the finished dependencies and waiting for 3,130 MB of additional capacity for the final `semio_hub_raster_component` unit (20261230T023910135Z-39561-dhd4p6). The two-tab preflight is still in its independent request. The pre-link c07 frontend observation recorded 9,323 live and 9,312 held files, 43 differences, at `raster-interface-c07dbd7325ae-live-0234-prelink.json` (20261230T023509352Z-30027-khkt7b). Use it only if it brackets the actual Vite execution and subsequently verifies. The prepared `rasterC07VerifyCmd` must succeed after the exact c07 model and optimized module publish. The previous Pages manifest was confirmed at SHA-256 `0f2414c33d07274a7bb36d866bc4d5fcb134a016b418fb16f0e22ee56d5d18d9` (20261230T015347424Z-5242-84o3h8).

### 02:41 UTC

The scheduler released its Cargo locks at the final component timeout, after retaining 1,136 compiled or reused units, and opened warm generation `wzS6LkP` without changing the source cut (20261230T024028686Z-43624-q1pctu, 20261230T024107729Z-45811-wkilx9). The official Wasm final already uses one frontend, backend and linker thread, including `-C link-arg=--threads=1` in the native admission owner. No alternative supported per-package link switch preserves the issued action and receipts. Other identified memory holders are live separate work. The native fallback and queued two-tab check continue.

### 02:52 UTC

Fixed the Browser Store path that waited indefinitely for a blocked IndexedDB open. It now returns typed unavailable, aborts a later upgrade before schema mutation, and closes any connection that arrives after refusal. The controlled request suite passed 2/2 (20261230T025158964Z-81553-257dzw). The real queued Chromium entry was rebuilt to SHA-256 `15a19bf41ff537756760edfa46987567bb6f5bf89acd00ed550fb61700d28299` and 120,445 bytes (20261230T025232031Z-83360-caub6s), and had not read earlier bytes. The third native pass retained 1,136 units and is waiting for its final Wasm unit grant (20261230T025236011Z-83583-mcypsl). No published c07 artifact or staged Pages candidate was present.

### 03:16 UTC

Warm generation `wdYKxSS` still holds the exact c07 source and its completed units. Its scheduler renewed the initial memory-growth request after 15 minutes and is still in admission (20261230T031006163Z-36649-ftd4x9, 20261230T031634105Z-57066-ke9yi2). The separate Chromium process still has not read its bundle. Fresh fleet evidence showed its only nominally free worker with no ready build service. Further native-readiness diagnostics for g1-m14/g1-m21 did not expose a safe source repair or an eligible offload. The independent single-layer Raw PSD contract passed the Python byte oracle and Apple ImageIO decoded the 180-byte fixture to the expected pixels. Its [ticket report](./psd-raw-document-transition-2026-12-30.md) records the remaining credited-page fill and retained settlement owner boundary. This contract does not change the c07 component or register PSD in the editor.

### 03:24 UTC

The active native command continues admission retries while preserving the 1,136 completed c07 units. Its current warm pass has spent 30 minutes at the initial 1,442 MB growth request, which the scheduler renews periodically (20261230T032428485Z-82813-filv98). No compiler error or new component receipt has appeared, and Chromium still has not read its bundle. No supported fleet alternative was established. The later [funded download audit](./funded-download-fill-audit-2026-12-30.md) now reflects the concurrent paid-prefix callback implementation and the open recoverable effect-loan/producer-cursor boundary. Production custody and archive checks from earlier in the turn stand separately from these pending real-browser and native gates.

The canonical Raster React entry linker resolved 2,524 live modules with an empty problem list (20261230T032601734Z-87681-ahf37o). This is a live frontend dependency preflight after the blocked-open and archive framing fixes. The official Vite build and packed release still require the native candidate.

The previous successful 79d7 final grew its actual reservation to 5,807 MB before linking, after requesting 4,974 MB initially (20261230T032955710Z-99915-6ll99g). This supports retaining the enforced allocation boundary for the current 4,918 MB final estimate. At 03:30 the c07 retry was still waiting for its initial 1,442 MB growth and Chromium had no grant. No foreign service or running compiler was stopped.


### 04:21 UTC

The official Wasm route retains 1,136 c07 units and is still waiting for the final component's memory grant. It has reported no compilation failure. At 04:19, the active attempt held 1,605 MB and requested 3,313 MB more (20261230T041958603Z-50029-w6f2aj). The separate Chromium IndexedDB and Web Locks preflight still has not read its bundle. Fleet checks found no ready alternative and the Pages checkout has no staged successor.

Full publication now schedules SVG chooser and native drop, keyboard layer rename, and reduced-motion import without any environment flags. The flags still select those workflows for focused checks. The neutral scenario fixture and independent SQLite count reproduced all three omissions (20261230T042053933Z-52889-8udexg). The corrected release and reference suites passed 32 tests and 77 assertions (20261230T042117443Z-54084-2jnvrh). These tests verify scenario selection, staging contracts and fixture oracles. The packed scenarios still need to run against the successor. See [scenario selection audit](./release-scenario-selection-audit-2026-12-30.md).


### 04:25 UTC

The Deleted documents panel now clears a pending delete-forever confirmation when closed and maintains keyboard focus on its toggle (focused mounted tests: 20261230T042314796Z-59660-ylf69p). Broader testing exposed a stale twin-document fixture that claimed two nonexistent Store entries without reservations. The fixture now creates two real entries through the Library, keeps the program-binding refusal, and checks that a received permit with the other document's writer epoch cannot write while the correct epoch succeeds. The latest full mounted component run passed 69/69 (20261230T042523415Z-66994-veiu8b). The live frontend linker resolved 2,528 modules with zero problems (20261230T042528117Z-67195-lozp2t). See [Browser Store custody note](./browser-copy-identity-reservation-2026-12-29.md) for the actual mounted cases. The Pages checkout rehash still verified the prior receipt and all 207 owned files, 73,871,626 bytes (20261230T042349733Z-62520-piins8).


The 04:25 pre-link observation is available as `raster-interface-c07dbd7325ae-live-0425-prelink.json` with its paired provenance record (20261230T042538286Z-67706-4yyox1). This snapshot does not bracket actual Vite execution yet. The live publisher and installation boundary were rechecked with 24/24 main tests using an absolute ticket artifact directory (20261230T042659663Z-71858-xe9jlj), and 9/9 installation boundary plus bounded-body tests (20261230T042612995Z-69400-0m8wgu). The first invocation with a relative artifact directory exposed a length-fixture assumption and was replaced by the absolute path. No product installer changes were made for that invocation.


The live release compressor and startup packager passed 19 tests (20261230T042743165Z-74303-xlctkk). The suite covered hashed gzip cores, attested decoded sizes, modified compressed outputs, candidate reservation conflicts, and accessible startup recovery. The 04:25 pre-link record contained 9,348 live and 9,312 held paths, 171 differences, with live digest `acfd02468374a49ea05393ecabd1be523526523fc2d95f9dbf5fe3a381106a7f`. Changes include shared actor, startup, and distribution work, so run the actual mixed-cut interop gates before publication.


### 04:32 UTC

Fleet again reported one nominally free machine, g1-m12, with readiness over 11,000 minutes stale. Its mesh status independently reports `sync-paused` with deliberate intent and a live replica process (20261230T043057598Z-83355-3dh5y3). It cannot be used for the current cut, and its operator configuration was left as found. A fleet notice from the previous day concerns broader worktree replication and requests separate publication choices. Nothing in that notice authorizes distributing additional files or offers usable build capacity.


### 04:35 UTC

Concurrent source reconciliation restored the Document Library takeover control's single-flight pending state through actual editor reopen, German and English feedback, retry after refusal, and release of the unused claim if reopen fails. Two neutral identity fixtures already referenced by the live suite were restored. The save-state and takeover identity suite passed 30/30 (20261230T043443936Z-93686-545pgr); the main, twin-document and stored-file suite passed 69/69 (20261230T043456049Z-94228-zekso7). The live Raster React module linker resolved 2,529 modules with zero failures (20261230T043524542Z-95826-98jrib). The native final and isolated Chromium preflight still have no grant, and their packed results remain pending.


### 04:42 UTC

Fixed the live shard worker's missing deferred-load command export. The source failure reproduced before the change, and the 37-test gate now covers the schema, emitted functions, real BroadcastChannel retry and cancel delivery with an injected loader, worker-source freshness and mounted focus behavior. See [shard interop and command repair](./c07-shard-interop-audit-2026-12-30.md). The TypeScript check, Wasm final and Chromium preflight are still waiting for machine grants.


### 04:59 UTC

New deferred-loader tests cover cancellation before opening a transfer and refusal to publish a successful result that arrives after cancellation. Both cases reproduced the defect before the change and passed with the full packed-loader and notice suite (57/57, 20261230T045625929Z-55559-g4rq9u). The exact continuation commands are in the [held Raster Pages procedure](./c07-pages-release-procedure-2026-12-30.md). The latest warm c07 attempt is back in the initial growth wait, having previously retained all 1,136 dependencies after another final-unit timeout. The browser has yet to read its bundle and the TypeScript check is also queued (20261230T045914733Z-62706-pa8ga0).


### 05:13 UTC

Connected the previously missing on-demand Wasm route in the live Pages installer. It retries the same verified part and only reports ready after compilation. The static suite passed 67/67 and the packed protocol and loader suite passed 60/60, including both actual installer cases with plain and opaque gzip core bytes. Details and the red/green receipts are in the [shard interop report](./c07-shard-interop-audit-2026-12-30.md). These are local transport and source tests. No successor distribution or Pages mutation has occurred.


### 05:20 UTC

A fresh link preflight exposed two concurrent source gaps. The file port again has its cancellable picker, byte reads, and exported wait helper. Two missing shared geometry modules were restored verbatim from matching authored copies on g1-server and g1-m14. No existing geometry source was replaced. The frontend linked 2,531 modules with zero problems (20261230T051804251Z-16928-3b6h73) and all 74 mounted Document Library cases passed (20261230T051804232Z-16959-5rx1l1). See [source restoration details](./c07-live-source-missing-imports-2026-12-30.md).

Isolated strict TypeScript passed for the static installer, worker source generator, deferred protocol, adapter, and their new fixture-based tests (20261230T051935604Z-21732-f8z0ji). The earlier redundant typecheck was cancelled before it received an allocation to keep the separate release and browser jobs prioritized. The checkout baseline rehash still verified all 207 owned files and 73,871,626 bytes against the previous R12 receipt (20261230T051856259Z-19735-ic46r1). PSD import is still missing an allocation-safe mounted owner, detailed in [PSD import funding](./psd-import-funded-boundary-2026-12-30.md).

A fresh diagnostic pre-link observation captured 9,356 live frontend sources and 215 differences from c07, digest `a2fd83946e621348d14f12db94cb603d50e5b77f93e67a38d91d39a026cf8d48` (see `raster-interface-c07dbd7325ae-live-0520-prelink.log`). Neither Vite nor Chromium had begun at the 05:20 observation (20261230T052017890Z-23820-90kaf6).


### 05:30 UTC build handoff

The unpinned official session 36357 was cancelled at an idle initial growth wait, with no compiler or build stage running, solely to test whether freeing its coordinator would admit the queued isolated Chromium check. It released its leases and exited 130 (20261230T052855356Z-48828-x2yu6q). The retained c07 source still exists and previously compiled unit outputs were not removed. Over the next 80 seconds Chromium still did not read its bundle and the host did not gain adequate headroom (20261230T053004133Z-52061-tv8da7).

At 05:30 the same official release route was resubmitted with explicit `--component-source=c07dbd7325ae8ec49319d06cb545f0bd071ee99922c2ac7c118de89ffd4f7147`, terminal session 57440, log `native-raster-browser-site-c07-pinned-2026-12-30.log`. It is waiting for its initial 768 MB command grant. Chromium retains its earlier queue request. There is still no new artifact or browser result. The 05:30 diagnostic frontend capture has 9,357 live files, 222 differing paths, and digest `cf5a93569942a61cd9644668efb9d13d9d1faf4d56cf2aa26067a06d424a0aed` (20261230T053010550Z-52359-raszea). Recapture around the actual linked build. Run the independent component-cut verifier after actual optimized c07 publication and before any inventory/staging. The [release procedure](./c07-pages-release-procedure-2026-12-30.md) records the artifact checks and full browser gate.

After the coordinator handoff, the c07 Wasm lane's retained-unit ledger still names the exact c07 source and 1,136 units. All 4,545 listed artifact paths existed and matched their recorded sizes (20261230T053342807Z-62936-tatw1v). This is reuse-readiness evidence, pending confirmation by the official pinned build.


### 05:47 UTC

The latest live frontend module check resolved 2,534 modules with no errors (20261230T053707278Z-73353-lf3s7w). Live authored canonical JSON and Pack remain byte-identical to their retained c07 counterparts (20261230T054226274Z-89035-pd91z3). Terminal session 57440 is still waiting for its initial command grant. The separate Chromium runner has not read its bundle (20261230T054656494Z-2588-x2k14q). There is no new compiled component, official Vite output, or staged Pages change.

### 06:00 UTC

The pinned official release was admitted after 1,780 seconds, with a 768 MB command grant. It has started source admission for the exact retained cut (20261230T060045068Z-41925-yqyyjc). This is its initial grant only. The Wasm final, Vite, and separate Chromium still have no observed result.

The pinned build reused the fresh native descriptor prerequisite and found 3,457 MiB of earlier dependency outputs in its lane. It has reached the initial Wasm build allocation request for another 809 MB. No compiler error or final link has occurred in this pinned attempt (20261230T060247475Z-48582-i4r3kn).

The pinned path is now at the same final component boundary as the earlier unpinned route. All 1,136 c07 units were reused. The single remaining Raster unit requests 3,341 MB of growth over its 1,577 MB grant. This is still admission without a linked output (20261230T060812076Z-64845-0b28cx). The hourly fleet check found only g1-m01, whose readiness roles are switched off by the operator, and g1-m12, whose readiness loop is stale. No secondary build was started.


### 06:31 UTC

The local replica again missed two modules needed by the shared icon render port. Matching hub and peer copies supplied their original implementation, neutral cache fixture, schema, and tests. The six cache laws passed and the live Raster entry resolved 2,538 modules with zero failures. See [local source restoration](./c07-live-source-missing-imports-2026-12-30.md). The latest Pages integrity check matched the previous receipt across all 207 owned files (20261230T063143925Z-32260-v00vef). The pinned official build and isolated Chromium preflight continue and no successor has been staged.


### 07:04 UTC

The current live frontend still resolves all 2,541 modules (20261230T070341516Z-21250-27x7kc). The new Solid Exchange import was normalized to the CommonJS module object after a static preflight report, with the actual Vite consumer independently decoding the twelve shared unit-cube edges. The fleet again has no eligible alternative: the only nominally free machine remains g1-m12, with stale readiness. The official pinned release is retrying its memory admission with the 1,136 c07 units retained. Chromium has not started. The real artifact and current Pages checkout mutation remain unobserved (20261230T070336340Z-20969-8hkwwd).

### 07:14 UTC, December 30

The first Chromium custody preflight received a 512 MiB command grant and exited before launch. The runner had a missing parenthesis in its concurrent copy assertion. The corrected async callback parsed and reached its expected usage check, and the unchanged browser bundle still matched SHA-256 `15a19bf41ff537756760edfa46987567bb6f5bf89acd00ed550fb61700d28299`. The real browser command was resubmitted as `20261230T071352407Z-45178-sc8cgw`. No browser assertions have run yet. The official c07 release continues with its retained units.

### 07:21 UTC, December 30

The pinned run reached 4,918 MiB on its sixth automatic attempt and then requested another 677 MiB before admitting the link. That growth timed out. The original process continues retrying and still reuses all 1,136 upstream units. The exact trace and the limits of its accounting observations are in [the capacity audit](c07-link-capacity-audit-2026-12-30.md).

The frontend capture now includes executable JavaScript formats, browser entry templates, web assets, workspace dependency selectors, and consumed OS, catalog and schema roots. [The frontend provenance note](source-provenance-frontend-input-coverage-2026-12-30.md) records red/green tests, the 31-assertion pass, and independent SHA-256 and module roster verification. The 07:20 capture is still a diagnostic.

Chromium’s corrected command received an initial 512 MiB grant and is still in the queue for its full 1,024 MiB request. The PSD cancellation law is running under a separate 256 MiB admission using a real-codec harness. No change has been installed in the Pages checkout.

### 07:24 UTC, December 30

The governed Chromium custody preflight passed in `20261230T071352407Z-45178-sc8cgw`, bundle SHA-256 `15a19bf41ff537756760edfa46987567bb6f5bf89acd00ed550fb61700d28299`. Two independent pages raced a real IndexedDB/Web Locks copy. One succeeded and the other returned `browser-custody.busy`. Explicit pagination yielded four two-record pages and no duplicate keys. Recovery cleared five abandoned generations, skipped one generation with a live writer lock, and cleared it after the writer tab closed. After a fresh verifier purged the source, only the winner still held the blob, with archive bytes `[9,8,7]` and image bytes `[1,3,5,7]`. This exercises the production store in Chromium, separately from the packed release.

The original official site coordinator completed an idle capacity retry without a newly linked unit and was cancelled during the 30-second retry gap at 07:24. It exited 130 and released its grants. The already-compiled units were retained. The official standalone `dev browser-describe raster --snapshot-root /Users/ueli/.l/raster/o/3f08/c/c07dbd7325ae` now owns the native attempt in session 80085, with logs at `🗑️generated/native-raster-browser-describe-c07-2026-12-30.log`. It enters the same release/browser component driver without loading the local-site build and support generation pipeline in advance. Compare its actual source, Cargo lane, retained-unit and final receipt before drawing any reuse conclusion. The ordinary pinned site build must subsequently verify the component and run its own held proof before the release can stage.

The real PSD decoder with first-party inflate passed 28/28 after an inference fix in its resource planner (`20261230T072301113Z-80645-bkb9qu`). A larger encode/decode harness also detected a missing Raw composite cursor on the shared replica. The encoder reconciliation is in progress.

### 07:32 UTC, December 30

The official standalone browser component run matched the pinned source’s original Wasm lane `p45c9f1`, target directory `t-ce555540`, and all 1,136 reused units in `20261230T072735322Z-94074-zerpel`. Its first idle final-link admission retry ended without compiling. The second remains active. The 07:29 fleet snapshot again showed only `g1-m12` as nominally free, while its readiness loop record was 11,556 minutes old. The current native route remains local.

The reconstructed Raw composite cursor and PSD resource planning passed all 41 real Rust codec laws with first-party inflate and deflate in `20261230T072804809Z-94991-nawmrw`. This remains standalone codec coverage. The mounted PSD import still lacks an owned source and funded allocation path.

The [custody review](custody-preflight-review-2026-12-30.md) identified an uncovered recovery rule. The proven checkpoint must match the copy byte-for-byte, even if a newer unproven head exists. Atomic guard, stale-checkpoint recovery, marker races and simulated row corruption passed 75 focused laws in `20261230T072835626Z-95833-3pxfji`. A follow-up real Chromium proof adds a newer unproven head and separately tests rejecting it, as well as a post-race conflict, exact pagination and blob cleanup. It is queued in session 1481 with a 21-module, 119,378-byte bundle, SHA-256 `382e451aa06ab8b6af51a7557ea6d8918b351f7fc2f3dc1f11f27cc4c20fcbbe`. The earlier passing Chromium receipt remains scoped to its earlier bundle and laws.

### 07:38 UTC, December 30

The [Shell browser recovery creation](shell-browser-recovery-creation-2026-12-30.md) fixed the live blank replacement route by using the existing custody-owning browser library. The mounted 24-test suite and 19 related laws passed. The previously missing shared World3d skin-influence input was restored from two identical authorized peer reads, with no overwrite.

The live previous-version recovery actions were found to select an exact older checkpoint even when it is different from the last proven checkpoint. The universal proven-only guard had been too strict. The new implementation gives proven and previous selections explicit revision, timestamp and byte binding and applies the proper atomic condition for each. The focused initial pass was 83 checks. Wait for the settled source and updated browser runner before certifying those paths in Chromium.

The real combined PSD suite passed 43/43 including CMYK cancellation and success checkpoints, receipt `20261230T073524288Z-25299-krvoks`. The conversion remains synchronous in one owner and checks cancellation before at most 4,096 samples. It does not yet have a mounted funded input path.

### 07:45 UTC, December 30

The final typed recovery selection passed 83 Store/Library/custody laws, 77 broader mounted Library laws, three mounted recovery-choice checks, and an isolated strict Store/Library TypeScript check. See [the custody preflight review](custody-preflight-review-2026-12-30.md). The incomplete intermediate Chromium command (session 1481) was cancelled while waiting for memory; it never launched a browser. Its successor (session 85746) rebuilds the exact settled source as 21 modules and 121,738 bytes, independently matching SHA-256 `1d9a79a4a51ed34499c8804c6a1973b6a1cb5b438bafde51dabaa50dfff7d3af`. It adds a distinctly older unmarked checkpoint alongside a proven checkpoint and the newest unproven head. The browser runner verifies correct successes, exact conflict refusals, bounded paging, both lifetime cases and final retained image bytes.

The official standalone build is still retrying before the last compiler unit. Accepted capacity blocker `g1-m18-1304` was confirmed. A repeatedly charged old process is an intentional recovery guard and was left active. The Pages checkout’s prior manifest and all 207 owned files (73,871,626 bytes) independently verified unchanged in `20261230T074006399Z-50390-2rvc57`.

### 07:57 UTC, December 30

The ordinary c07 standalone component attempts repeatedly retained all 1,136 compiled units, recomputed the admission description, and timed out before the Wasm link. It was cancelled after Cargo ended without linking and while no compiler unit was running. The command exited 130 and released its grants. All native source and retained units remain available.

The same standalone native operation is now queued under `repo capacity run --memory=5807 --cpu=1 -- repo dev browser-describe raster --snapshot-root /Users/ueli/.l/raster/o/3f08/c/c07dbd7325ae` in session 54557, receipt `20261230T075748184Z-224-dfn9js` and log `🗑️generated/native-raster-browser-describe-c07-full-reservation-2026-12-30.log`. The amount is the observed final-link grant from the earlier successful historical cut. The managed gate is designed to let eligible nested commands inherit the live grant, with separate reservations still possible for exclusive keys. This approach waits before creating the native driver and avoids a competing series of idle partial grants. Its exact c07 source, toolchain, lane, action and retained-unit receipts still need verification on actual admission. The queued real Chromium selected-checkpoint proof remains active.

### 08:08 UTC, December 30

The final selected-checkpoint Chromium preflight passed in `20261230T074253258Z-63908-9gny6h`. This was a real isolated Chromium run after full 1,024 MiB admission. The retained bundle SHA-256 independently matches `1d9a79a4a51ed34499c8804c6a1973b6a1cb5b438bafde51dabaa50dfff7d3af`. The source head `[9,8,5]`, previous save `[9,8,6]`, and proven save `[9,8,7]` remained distinguishable. The previous checkpoint copied exactly, the proven recovery race had one winner and one typed busy result, and subsequent conflicts rejected both a duplicate publication and attempts to pass the unproven head as a valid selection. Pagination visited eight entries exactly once. Recovery cleared five abandoned generations, skipped the live writer, and cleared it after its tab closed. After purging the temporary previous copy and the source, only the winner still held the blob and it loaded the exact proven archive and image bytes.

The initial 512 MiB command grant for the upfront c07 route is active. Its scheduler reports position one while it waits for the full request. The compiler and release pack have yet to run for this attempt.

The repository scheduler confirms the upfront native request as this Raster session’s queued compile job `b42e9c76-72ee-4e30-9435-d56352e2e474`, position one, reservation 5,807 MiB. The scheduler has charged only the separate existing 128 MiB recovery-directory holder while the Raster request waits. This confirms the native driver has no running compile reservation yet.

### 08:44 UTC, December 30

The scheduler changed the full-reservation c07 job to running after a 2,212-second queue wait. This opens a separate protected host-memory gate. The host gate then reported only 1,222 MiB spare against the requested 5,807 MiB, with normal managed floor and compressed-memory charges intact. The actual component compiler is waiting on this second admission. No Wasm link or new model publication is evidenced yet.

### 08:47 UTC, December 30

The scheduler-selected 5,807 MiB request reached protected host admission and stayed there for its allotted three minutes. The command exited 2 in `20261230T075748184Z-224-dfn9js` before starting native compilation. At refusal, its estimate of memory available even after managed jobs ended was 1,873 MiB above the protected floor. The full reserve path has no witness of compiler grant inheritance. Its disk and input artifacts are still retained.

The ordinary exact standalone build was immediately restarted with `repo dev browser-describe raster --snapshot-root /Users/ueli/.l/raster/o/3f08/c/c07dbd7325ae`, preserving the existing environment and cache. Its new terminal session is 15954 and the log is `🗑️generated/native-raster-browser-describe-c07-resumed-0847.log`. Monitor the actual compiler lane and output. The Pages generation is pending.

### 08:59 UTC, December 30

The restarted standalone operation validated the full c07 source identity and matched the original Wasm lane `p45c9f1`, target `t-ce555540`, and 1,136 reused units in `20261230T085746810Z-35668-6vj35q`. It published the actual release browser support, including the shard worker. [The published worker inspection](published-release-worker-prelink-2026-12-30.md) locates the fixed command predicate, scoped retry and cancellation, and recovery envelope in the generated 85,901-byte file. Independent Bun syntax and SHA-256 verification matched `436fdd707c3749a8caacd09fed7e13455b61a516d84d8ac70200c69e84a4f41e` in `20261230T085942325Z-39670-qr7gao`. The adjacent ownership marker names the owner and file but does not supply a content digest. This support inspection is separate from the packed-site browser gate. The final Wasm link still waits for memory.

### 09:28 UTC, December 30

The [prelink site-input audit](prelink-site-inputs-2026-12-30.md) confirmed three declared engines (surface, editor, graph), fonts, seven Canvas artifact trees, and browser support outputs in the release products. The Raster variant omits Flow under its ordinary declaration. The current environment has no engine or build-mode override (`20261230T092739698Z-88405-buas2k)). The official site stage still needs to issue and check its live publication proofs.

The standalone c07 operation remains active in session 15954. It retains all 1,136 dependencies and retries the protected final link after its transient memory wait. A higher reservation can be reconsidered only on evidenced available physical memory. The release work still requires the actual c07 Wasm component, the pinned Vite/site attempt, and the complete packed Pages stage.

### 09:38 UTC, December 30

The [release guard refresh](release-guard-refresh-2026-12-30.md) passed 50/50 after correcting the source boundary expectation to the actually registered causal comparison module and keeping the inventory oracle independent through the existing Bun SQLite binding. This covers the preliminary publication rules while the c07 final native link continues to wait on managed memory.
