# Raster release verification

The Pages checkout is `/Users/ueli/Documents/image.semio-tech.com`. It began with a domain file, a README, and Git metadata. The previous release plan depended on transient macOS build directories and compiler stores absent here.

The live release producer is `@semio-tech/framework-os-dev:build-raster-react` with the release configuration and static-site mode. The Pages publisher is the framework OS Dev package's `static-site raster <distribution> <checkout>` command. It adds the boot entry and IndexedDB routes to the bundle, validates file sizes and paths, generates the publication receipt, and preserves files outside that receipt. The Raster registry entry declares English and German metadata, the expected domain, the engine set, and the notice package inventory. Its contract and the publisher's transactional tests passed, with 11 tests in run `20261226T134538712Z-29074-48fvuo`.

The regular distribution and the static distribution now have separate browser input hashes. The static switch changes output names and component compression, so it belongs in the shared build-input schema. The operation-progress suite's missing percentage schema was also restored after its absent import stopped project graph planning.

Raster's filter and adjustment layer controls now display signed percentages for brightness, contrast, and the standalone saturation filter. The command adapter converts those values into the existing normalized parameters. The shared regression fixture includes the reported inputs 40 and 60, both boundaries, a fractional percentage, a refusal, and the normalized command path.

Run `20261226T135034863Z-36770-ccn33p` passed two browser input cache tests, 45 operation-progress tests, and six Raster control tests. The standalone release-browser runner at `site/raster-release-browser.ts` serves the packed folder over loopback, uses fresh browser contexts and a generated 4 MP JPEG, waits for committed IndexedDB revisions, and compares decoded PNG pixels before the edit, after the edit, and after reopening. It still needs a built release folder.

Run `20261226T140350533Z-55979-24qfxo` passed all six static-site browser and packaging tests, including reload persistence, conflicting edits in two tabs, and recovery after a failed program download. These tests use a small stand-in application. The Raster control suite passed again with the final percentage fixture in `20261226T140357020Z-56271-2ee2z4`.

The handoff runner at `site/stage-raster-pages.ts` takes the finished distribution folder and the Pages checkout. It packs once, publishes a temporary candidate using the production host rules, verifies the candidate in Chromium, and then uses the same packed files to stage the checkout. The two publication receipts must match. The temporary candidate and packed copy are cleaned when the runner exits.

The fleet graph call timed out after 300 seconds. The local release run `20261226T134215271Z-22844-v9vr6j` reached 201 durable graph owner checkpoints without reaching compilation. I cancelled that run to make memory available for the direct managed release preparation and native verification.

The direct preparation rejected the stale Raster descriptor from app channel 25 against host channel 27, then started the normal descriptor rebuild. Cargo stopped in the shared image exporter because the existing PDF and SVG features lacked their matching dependency declarations. The capability generator removed the first repair because it was in its generated section. The optional dependencies now sit beside the other authored declarations to match their authored feature switches. Local native verification remains under the memory admission gate.

The managed release retry passed the repaired manifest, reserved a release compiler lane, and began compiling the descriptor dependencies. The parallel fleet WebAssembly component build request `20261226T142451689Z-4754-2nz4sh` reached the upload but no worker compiled it because content checking timed out. The local release remains the build path.

The worker selected for that action lacked space for its dependency image and was withholding Cargo. The supported remote cleanup dry run found no reclaimable unit cache or idle images. The queued native regression reruns were cancelled before compilation to prioritize the release on this machine.

## Editing and persistence changes

- The Paint2d host gates keyboard editing while a requested tool transition is pending or its displayed tool differs from the accepted tool. The navigator-camera mounted test covers activation during that transition. See [keyboard tool transition](keyboard-tool-transition-2026-12-26.md).
- Natural-media cancellation settles the source even when the cancellation handler returns the terminal receipt directly. Typed-operation progress and cancellation carry the same immutable admission generation through pending and mounted states, including after rebase. See [import cancellation](import-cancel-review-2026-12-26.md).
- Flatten and Merge Down native tests now archive, reopen, undo, and redo the edited document through the normal owner and archive helpers. The prior 4 MP report remains a release gate. See [flatten and merge custody](flatten-merge-history-audit-2026-12-26.md).
- The live archive path already writes the binary state pair without the allocation-heavy text mirror described by the 6194 Merge Down crash report. The live state-read API now likewise generates only the requested binary pair or text history. The checkpoint replay law checks both wire results against the complete pack.

## December 26 release build and publication gates

The native descriptor emitter linked and was published with a checked provenance record. The first Raster WASI source admission then stopped at `semio-plugin-document-media` (264,392 bytes against 262,144). Its lifted media artifact and intrinsic codec were identical to the existing media artifact crate. Document ingress and its Rust callers now use that single implementation. Three public store and archive laws also moved to an integration target. The following WASI attempt admitted document media at 246,511 bytes. The local host test count is 261,456 bytes with zero hard limit breaches in the scoped source check.

That next WASI attempt stopped at `semio-plugin-instance-typed-ops` (262,450 bytes). The tool-machine and bounded ownership libraries now own the helpers the typed-operation crate used to carry. The host test measure is 261,794 bytes. The next local release run is queued behind the shared machine memory grant. See [typed operations source limit](typed-ops-boundary-2026-12-26.md).

Run `20261226T150805913Z-96209-x2o74b` resolved 162 Rust crates and 44 embedded data files from locked browser-target metadata. The notice generator smoke check passed against the installed Rust notices and Typst license bundle in `20261226T151652507Z-14331-f2gjs9`. The real packed site still needs its inventory validated against the shipped files.

The static publisher now excludes the build's source inventory and decodes managed gzip cores before scanning them for private paths. The Raster Help menu includes the bilingual source-code link. The release handoff checks license notices and exact Wasm receipts against the packed candidate using the repository's managed component receipt verifier. The publication, compressed delivery and notice group passed 23 tests in `20261226T151611735Z-12710-3wv1np`. The receipt tests then passed again with plain, split, precompressed, mismatched and named factory cases in `20261226T152351887Z-28649-rhrsoq`.

The browser gate checks a held transfer in Tasks, cancellation, and a pixel-exact second import in the same context. It waits for the renderer to adopt the image before exporting the large-image regressions. The final candidate folder and its Chromium verdict are still pending. The Pages checkout remains at its original contents.

## Current managed release attempt

The previous local retry acquired its catalogue slots and captured source digest `6f7ec37c662b`. The host warden terminated the orchestrator at 1,394 MB against an 896 MB reservation before it could rerun Wasm source admission. The Raster React release now reserves 1,536 MB through the existing resident command policy. The Python and TypeScript admission contracts passed in `20261226T153728644Z-58753-m698ep`. The retry uses the updated reservation and is waiting for its catalogue child grant.

The broad Raster fixture sweep covered 83 Bun files and found two issues. Three JSON import refusals now carry English and German notices, and file-format losses keep their existing diagnostic text in both languages. The tile test now uses the existing local missing-fetch seam, and verifies that an interrupted graph write leaves a missing descendant. See [bilingual import notices](fault-notices-2026-12-26.md) and [tile interruption coverage](image-tiles-timeout-2026-12-26.md).

The rerun of the 83-file Raster fixture sweep passed 597 cases with four generated-export cases skipped and zero failures in `20261226T153940381Z-64568-9kfbjg`. The real Chromium static-host stand-in and renderer selection suites passed ten cases in `20261226T152615450Z-33162-n6zg62`.

The repository canvas stage published all seven release asset trees through its managed stage script. The staged canvas fonts matched their notices in `20261226T154305340Z-72669-p2pevc`. The current release retry received its 1,536 MB orchestrator reservation, refreshed the catalog and returned to descriptor and component preparation.

The Wasm source-admission retry passed both repaired owners at 245,578 bytes for document media and 260,530 bytes for typed operations. All 1,199 units passed source admission and the real release build started in its closed Cargo workspace.

The first lean Cargo attempt was stopped under shared host memory pressure after 167 units. The repository driver automatically started its second attempt and reused those 167 outputs. The component has not linked yet.

The second compiler attempt completed enough additional work for the third attempt to reuse 676 units after another host pressure interruption. A DWG dependency reached 1,693 MB while compiling. The repository enforcement mode reports that peak and still accepts the completed unit. See [DWG compile peak](dwg-compile-peak-2026-12-26.md).

The separate font-packer producer exposed a broken Framework workspace member. Both the workspace and the surface paint host referenced the new model owner, and its entire package directory was missing. The completed model package uses the existing document and compositor sources and retains the original error and checkerboard semantics. The scoped limit check passed, and all 597 literal Framework workspace member manifests are present. The font packer is now waiting for compiler admission.

The final browser gate separates each scenario so all failures are reported. It covers the 12 MP PNG on the documented import path, a large JPEG and two-layer merge, repeat import after cancellation, live contrast with pixel comparison and undo, radius-five blur with history and reload, a clean refusal of a 24 MP photograph, and German Help. The current bounded file reader and valid input sizes are recorded in [import route review](import-route-review-2026-12-26.md). The gate imports successfully through the repository launcher, most recently in `20261226T153911976Z-63521-w7npn6`. These browser scenarios still require the real release candidate.

## Release acceptance

- Build a fresh production component and browser distribution from current source.
- Pack a candidate using the Raster site registry and check its receipts and bundled assets.
- Boot the exact package over a local static origin. Confirm that saves survive reload and repeat import after cancellation.
- Repeat the 4 MP import, Flatten Image, PNG export and reload scenario from the preceding acceptance. Repeat Merge Down separately. Compare the reopened export to an independently decoded reference.
- Exercise keyboard tool switches followed immediately by strokes, percentage previews and commits, export, and undo/redo.
- Copy only the verified package into the Pages checkout. The user owns the commit and push.
## Compiler volume recovery

The 1,021-unit production attempt stopped at 2,042 MiB free on a managed volume that requires 2,048 MiB. The report lists 345 fresh units and no recorded source failures. It records severe host memory pressure at the same time. Neither of the two truncated Cargo wrapper messages identifies a Rust source error.

The Darwin compiler child has a fixed 11.5 GiB capacity. Its free space dropped to about 1.25 GiB while the host itself had about 36 GiB available. The owned cache collection dry run found no eligible units and two held lanes. The next local attempt requests a 4 GiB lane reservation and limits local compiler concurrency to two. The independent fleet Cargo path is being retried on a worker with available disk. The browser package and the Pages checkout still require verification.

See [the native attempt audit](raster-release-wu0ceem-failure-2026-12-26.md) and blocker `g1-m18-1005`.
The local retry is run `20261226T164414063Z-4195-7wk1kx` using the existing direct component launcher and a retained 2 GiB outer grant. Browser vendor and shard support have staged. The component action requests 4 GiB of lane free space and has not produced a browser module. The fleet did not accept the whole Cargo build on the sampled workers because a registered, ready checkout and adequate memory did not coincide.

The acceptance suite now includes separate Enter and Space gates. It observes the actual editor state at keydown, checks that a blocked transition cannot erase pixels, then checks the settled keyboard mark, pointer stroke, Undo and Redo against independently decoded exported PNGs.
The independent release-evidence suite passed seven cases and 42 assertions in `20261226T164722302Z-19903-gchx3n`. The current component child is in package-scoped Cargo dependency synchronization. Its process sample spent the full interval waiting for events with no Cargo subprocess. A separate prototype compiler holds the other visible lane, so the owner-managed collector refuses to evict it. The renderer and packaging changes have no verified production checkout handoff yet.
## Warm dependency preparation

After the other compiler released its lane, the managed volume recovered to 3,712 MiB. The next Raster attempt still waited under `repo:compiler-writer:headroom` in the package-scoped Cargo synchronizer. Online synchronization reserved a full 4 GiB workspace plus the admission margin. The synchronizer now uses the existing metadata storage envelope when the original build explicitly authorizes offline Cargo. Online fetching and compiler passes retain their existing admission. The regression fixture checks both modes against SQLite. The earlier red run is `20261226T165842566Z-66444-stceyl` and the full green preparation suite is `20261226T165901702Z-67018-4klibm` with 7 tests and 51 assertions.

The integrated release browser gate imported successfully in `20261226T165531135Z-60011-6wfjgg`. The real browser scenarios are pending fresh release output.
The managed Raster retry with offline Cargo completed the blocked package-scoped synchronization and locked fetch on the existing compiler volume. The live browser release stage is still pending.
## Workspace paths found during release preparation

Snapshot `d2f80d165b5b` could not refresh the Hub lock offline because a declared GIS terrain importer crate had no manifest. The same missing path exists in live source. A bounded audit over 3,478 Cargo manifests found five missing paths across the live dependency graph. It reported the GIS format importer and editor presentation, plus the DWG viewer, export, and interaction-support packages. The existing GIS editor presentation workspace entry now resolves to an owning package that mounts its original panels and the three currently declared examples. The package uses the same direct dependencies recorded in the existing Cargo locks. The source-closure audit removed that entry from failures in `20261226T170545744Z-81044-x59eqy`.

The managed command also compiled a new native scheduler and admitted a release compiler lane after its storage recovery brought the volume to 6.5 GiB free. No Wasm or static site package has been staged at this checkpoint.
The path audit now follows declared nested workspace owners. It passed across 5,559 manifests in `20261226T172036512Z-17156-blma1x` after the missing GIS importer, DWG viewer/export/interaction and edit foundation, and XLSX rectangle-overlap package were reattached to their existing workspace entries. Cargo parsed the live GIS, DWG, XLSX and Hub workspaces in offline locked no-dependency metadata checks. These checks verify workspace and path resolution. Native Rust integration compilation remains pending for the affected packages.

The descriptor worker temporarily missed its native kernel memory-growth request. The managed retry subsequently obtained 2,762 MiB for that unit and continued compiling.
