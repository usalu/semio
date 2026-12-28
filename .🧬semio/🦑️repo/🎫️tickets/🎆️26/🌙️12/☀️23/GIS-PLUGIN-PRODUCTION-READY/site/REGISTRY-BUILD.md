# GIS registry bundle verification

The managed component command is `repo components describe gis --profile release --facet browser`; its driver builds fresh component bytes and publishes browser materialization. It does not accept a prebuilt managed artifact.

`registry-bundle.mjs` invokes the installed Vite API through registered Bun and stages runtime assets. It accepts a workspace, machine state, variant and absolute output path. Example from the live checkout:

`repo tools exec bun -- --bun <ticket>/site/registry-bundle.mjs <workspace> <state> gis2d <absolute-output>`

On 2026-12-26 both variants built successfully using the frozen workspace `~/.g/ui`, state `~/.g/state`, existing GIS component and renderer materializations. GIS entry sources were synchronized from the live tree before the builds. The outputs were `site/🗑️generated/site-gis2d-live` and `site/🗑️generated/site-gis3d-live`; Vite reported success and staged 56 browser runtime files for each. The 2D and 3D builds took 10.30 and 13.59 seconds respectively, excluding capacity queue time. Vite reported unresolved runtime URLs and large chunks; the asset staging step completed successfully. These builds do not prove that the existing materialized component matches current Rust sources.

The driver is a ticket-local build input, not a registered repository production target. A clean full rebuild still requires managed component materialization and the repository's catalog/session prerequisites; this verification used the already materialized frozen artifacts.

The bundle driver checks the output before invoking Vite: it must be a strict descendant of the ticket's generated root, and existing ancestors are resolved to reject symlink escapes. A Bun test covers a valid path and root, parent and symlink escapes.

For a local, single-job managed Cargo attempt, the candidate `repo capacity run --memory=6144 --cpu=1 -- repo cargo --store=shared --configuration=release --parallelism=1 --capture=<ticket>/🗑️generated/gis-cargo.json -- build --manifest-path '🌎️hub/Cargo.toml' --target wasm32-wasip2 --package semio-hub-gis-component --locked` reserves compiler capacity before starting. The documented inherited grant and broker parent allowance support this approach, but it has not been run or proven sufficient for the component link.

The GIS worker Vitest suite now passes all 29 tests. The cold-pair fixture expected a view sequence absent from the authoritative surface-visible WIT, Rust kernel event and producer; exact surface and view-state checks remain. The fake command's backbone envelope also encoded a null inverse, whereas the production projection requires an empty inverse because replay derives it. The shared fake accepts explicit inverse bytes and the command fixture supplies an empty array. Independent surface-view receipt tests cover sequence matching and stale receipts, but the current surface-visible event does not transport a sequence. These are test-only changes, so no additional production bundle is required.

## Direct component-to-bundle route

The direct graph-independent entry point is `repo ./📜️script.ts components describe gis --profile release --facet browser`. The driver requires the actual invocation build mode to agree with the release profile, runs browser support, owner preparations, one warm component build, descriptor emission, transpilation, optimization, module probe, and publication. `describe` can update the semantic pair `🌎️hub/🧩️compositions/🌍️gis/🧩️component/{🔣️.json,🛂️.descriptor.semio}`. Its final log includes the run report path. It builds from source; this is not an ingestion command for an already-built Cargo .wasm.

For the ordinary (non-source-cut) publication, the destination is `<machine-state>/b/p/m/browser/release/modules/🌍️gis`; without `SEMIO_MACHINE_STATE_DIRECTORY` it is `<checkout>/.cache/b/p/m/browser/release/modules/🌍️gis`. The module contains `🧾️receipt.json`, `🧾️sources.json`, `🧾️transpile.json`, descriptor pair, bridge and transpiled modules/cores. An independently inspected browser receipt is published at `modules/.r/🌍️gis/receipt.json`. Publication verifies that raw Wasm hash and length match the component receipt, source tree digest matches the sources record, and the module probe matches the semantic descriptor before the browser receipt is written. The old `~/.g/state` artifact lacks the separate browser receipt and is not evidence of this newer publication.

For the combined live release, capture GIS and its required Stdio component together from the checkout. The long-form entry point avoids project-graph preparation.

```sh
SEMIO_OFFLOAD=never SEMIO_COMPILER_PARALLELISM=1 SEMIO_BUILD_MODE=release SEMIO_LANGUAGE=en repo ./📜️script.ts components describe gis stdio --profile release --facet browser --snapshot-sources
```

Once both browser receipts are present, run `catalog.ts --check` through registered Bun from the live checkout, followed by `catalog.ts` to publish the catalog and staged sessions. Run `registry-bundle.mjs` for `gis2d` and `gis3d` with that checkout and its machine state directory. Both variants must use the same release products. The same source receipts and browser channel must prove the live outputs. The frozen checkout can reproduce earlier bundle inputs and should remain isolated.

Assemble the two outputs into a staging directory and run `tests/release-smoke.py <staged-site> --require-stdio --channel 27` through registered Python. This checks both static plugin descriptors and bridges, the shared browser channel, compressed Wasm entries, and all three routes before publication.

### Local release run

The graph-independent driver captured a workspace snapshot and began compiling the native descriptor emitter. The release store validates an existing emitter against its build inputs and compilation witness before reuse. An arbitrary frozen tool cannot supply that witness. The `--published-emitter` pin is available only in prototype mode.

The local machine can lower compiler concurrency with `SEMIO_COMPILER_PARALLELISM=1` and use an authenticated reservation from `repo capacity run` before invoking the driver. This run has active compiler progress and intermittent memory growth waits. The initial prototype check found a shared ownership import missing in its source view. The live helper is present, and a warm check started against the updated view. The older source snapshot lacks this fix and cannot stand in for the current component sources.

### GIS format dependencies

The GIS component depends on the GIS composition, which uses the Stdio catalog-definition package for its native artifact catalog and contribution. Terrain explicitly uses glTF, LAS, OBJ, PLY, PNG, STL and mesh export. The map editor explicitly uses drawing PDF export, and the map schema references the Stdio semio format. These dependency paths explain why a GIS type check visits format families even when the static site omits the standalone Stdio component. A smaller package replacement was not identified. The type-check closure gives no measurement of linked Wasm size because release linking can eliminate unused code.

### Browser catalog preflight

`repo tools exec --light bun -- --bun <ticket>/site/catalog.ts --check` renders the catalog and both GIS sessions in memory. It accepts a missing baseline catalog so a first render can proceed. It reports both components’ admission diagnostics and uses the registry's dependency expansion without filtering out Stdio. The frozen checkout passed with both plugins present in both session plans. The live checkout currently rejects both source descriptors at channel 25 because the browser host expects channel 27.

The previously packaged Pages release uses the frozen, matching channel 27 host and GIS artifact. Its GIS manifest declares the Stdio dependency at version 0.1.0, but its staged application session excludes that dependency and the release has no standalone Stdio product. The HTTP smoke test verified its three routes, 19 assets and GIS channel 27. The stricter Stdio release check correctly rejected the missing product. The new site requires both live descriptor pairs and browser products.


### Renderer and runtime assets

The current React GIS host selects surface, editor and node-graph Wasm packages. Run their declared `wasm` targets through repository orchestration. Launching the surface owner script without its parent invocation failed before compilation. The repository MCP renderer request timed out after five minutes, and the equivalent CLI request captured its source snapshot and entered the host capacity queue. The asset prerequisites are `semio-os-infinite:fonts` and `semio-framework-canvas:stage-runtime-assets`. See [renderer audit](LIVE-RENDERER-AUDIT.md).

The strict HTTP smoke gate accepted a two-component fixture and rejected the same fixture after changing the Stdio version. The browser offline harness can require a cached descriptor and main compressed core for both GIS and Stdio with `SEMIO_VERIFY_STDIO=1` before it disables networking. Its syntax passed Node’s check. Its fresh browser run stayed in the capacity queue and was cancelled to make room for the release targets. Earlier offline results apply to the existing Pages checkout.


### Scoped catalog publication

`site/catalog.ts` accepts `--output=<absolute-directory>` confined below the ticket root's `🗑️generated`, refusing the root itself, parent escapes, duplicate or bare options and symlinks in the destination path or existing tree. Default output remains the live application catalog. `--check` renders and validates both complete GIS sessions without writing; additions/removals are relative to the selected destination, so use the default check first to review live-catalog differences. The full registry projection is retained; no synthetic filtering is applied.

`repo tools exec --light bun -- --bun '<ticket>/site/catalog.ts' --check --output='<absolute-ticket>/🗑️generated/catalog'` checks the scoped target. Omit `--check` to publish its complete projection and canonical receipt, verify both output inventory and receipt, then write both matching release sessions to the normal managed products sessions root. Set `SEMIO_PLUGIN_CATALOG='<absolute-ticket>/🗑️generated/catalog'` when invoking `repo ./📜️script.ts dev browser-build gis2d release` or `gis3d release`. The standard non-local-site Vite alias reads the managed release session, not a session under this catalog; both must derive from the same rendering. The ticket-local selector is not a general override for the canonical publisher.

The confinement test passed under `repo tools exec --light bun -- test './<ticket>/site/catalog-output.test.mjs'`. No catalog publication or Vite build was run during this change.

For a live-root Original, `components describe gis stdio --profile release --facet browser --snapshot-root <held-root>` compiles from the held snapshot but writes semantic descriptor pairs to the live owners, including `🌎️hub/🧩️compositions/🌍️gis/🧩️component`; normal browser modules and receipts publish under the live products partition at `browser/release/modules`, rather than the held checkout's .cache.


### App channel 27/28 source cut

The held `f369ffcdebdd` checkout pins TypeScript `APP_CHANNEL_VERSION`, Rust `semio_os_channel::CHANNEL_VERSION` and the shared channel pin to 27; the live versions all read 28. Live TypeScript adds `CopyDocumentArchive` command tag 52, archive copy dispatch and host behavior, and the live Rust reactor includes the corresponding command handler. The guest admission requires equality and refuses a v27 guest under the v28 host before frames with `plugin.channel-mismatch`. Live catalog projection also withholds mismatched descriptors. The production component-source selector independently verifies plugin identity and release profile; that check alone is not a channel compatibility proof.

The ticket static route `repo tools exec --light bun -- --bun '<ticket>/site/registry-bundle.mjs' '<held-root>' '<live-machine-state>' gis2d '<ticket>/site/🗑️generated/<output>'` (and gis3d) reads frozen workspace source and ordinary live-state products; it is a direct Vite path, not the canonical managed distribution command. Its frozen catalog and staged sessions must be rendered from the same 27 cut and checked against the actual 27 component receipts. It must not be mixed with a live 28 host. The Vite owned-source plugin does not establish a frozen production build: it applies only to serve and excludes several inputs. No canonical managed browser-build option was verified that pins every frontend build input to the held source while using a live-root Original and live products.

For the live 28 release, the supported source refresh is a fresh held capture via `repo ./📜️script.ts components describe gis stdio --profile release --facet browser --snapshot-sources`, under the normal capacity and environment settings. The selected components are built in one pass and normal warm unit cache may reuse unchanged compiler keys; changed protocol, source, flags or dependency inputs require new keys, and no reuse or timing is guaranteed. Then regenerate a channel-28 catalog and matching sessions, and run both canonical browser-build variants against those channel-28 products. Do not substitute prototype products or patch the version. No build was started by this audit.

At 06:07 UTC all five live release-driver modules loaded and a fresh static browser closure scan found no missing relative input across 2,979 source files. A new combined GIS and Stdio release request with `--snapshot-sources` and a 3,072 MiB outer capacity request was submitted as run `20261227T060733822Z-48605-5rqxkc`. It waits in the managed queue while the protocol 27 build continues. The new snapshot must confirm matching protocol 28 before browser publication.


### Aborted protocol-27 linked GIS artifact

Run `wP243yl` Cargo pass `release-00-lean` exited 0 and logged the GIS component at `/Users/ueli/.l/3f08/x/p-16c1dec9/m/u/l/p332986/t-ce555540/wasm32-wasip2/release/semio_hub_gis_component.wasm` (210,183,715 bytes when checked). Its run-local staged component is `/Users/ueli/.l/3f08/x/p-16c1dec9/m/components/runs/wP243yl/w/5c72e26f700c9df4c5e9deae/component.wasm`; the sibling `.semio-artifact.json` identifies the GIS component Cargo manifest as owner. Both paths existed after the stage failure. The run provenance was not closed: `r/provenance/leaves.json` was empty, `reads.json` had `closed:false`, and the report said final recheck was not reached. A surviving locator or marker is not a completed compiler provenance receipt or an active lease.

The approved emission path `describeComponentModelV1` requires a live `withComponentModelPublicationV1` token, the Original invocation, compiler-store writer custody and the declared linked target; it calls `describeComponentStageV1` with `prepareActor:true` and a verified descriptor emitter. The registered `@semio-tech/os-plugin-describe-rs:describe` route forwards arguments to an owned emitter, but its project target has a `build` dependency and its `DescribeScript` does not reconstitute the ended run's publication/provenance scope. It is not evidence that the old artifact is a completed owned model, and may trigger Cargo. No established managed standalone path was found that re-admits this specific raw artifact under fresh custody without a Cargo pass. Do not publish protocol-27 bytes into a channel-28 release on the basis of this locator. A normal managed component retry remains the supported path; cache reuse is subject to its own receipts and keys. No emitter or build was run in this audit.


The emitter binary's diagnostic CLI takes the component as a positional argument, not an `--input` switch: `describe <absolute-component.wasm> --out <ticket-generated-directory> --prepare-actor`. Rust `run` parses those arguments and reads the explicit path without requiring an Original-control environment itself. On success it emits the semantic pair and, with the flag, a prepared actor image; that is diagnostic execution, not authenticated model publication. The registered `@semio-tech/os-plugin-describe-rs:describe` target forwards these arguments via `DescribeScript` and obtains the emitter through `withDescriptorEmitterV1` and `withDescriptorEmitterTaskV1`, but the target declares a `build` prerequisite. The GIS sibling marker is exactly version 1, owner `🌎️hub/🧩️compositions/🌍️gis/🧩️component/📦️packages/🦀️rust/Cargo.toml`, files `["component.wasm"]`; it contains no hash or closed provenance. No binary execution was performed.

The earlier queued request was withdrawn after an actual guest descriptor failure in protocol 27. The corrected protocol 28 release request was submitted at 06:37 UTC with the same managed combined command. The new source includes the real externally hosted TXT definition needed by Markdown and EPW. It retains the TXT runtime owner and rejects falsely external declarations with local codec factories. [Stdio assembly closure](STDIO-ASSEMBLY-CLOSURE.md).

At 06:48 UTC the isolated diagnostic `probe-component.py` verified identical SHA-256 digests for the retained GIS linked bytes and Cargo output, then ran the actual native descriptor emitter with actor preparation under a 1,536 MiB reservation. It exited 0. The emitted GIS descriptor is protocol 27, declares Stdio 0.1.0, and activates the map and terrain artifact kinds. Its semantic descriptor digest is `987e315df9547f6fcd498b853e76f5fa20bd7f1a277a88031102b1d29a345933`; prepared actor payload size is 32,427,004 bytes. Outputs are confined to the ticket. This diagnostic establishes successful GIS assembly from the old frozen build and creates no browser publication receipt. The protocol 28 release remains independent.

Current build and test outputs are under the ticket root’s `🗑️generated/site`. The last verified Pages comparison source is `🗑️generated/site/p-lang`. Authored one-off diagnostic inputs were moved to `site/diagnostic-inputs` for retention after cleanup. The Vite-only fallback now honors an explicitly selected `SEMIO_PLUGIN_CATALOG` directory.

At 08:49 UTC the updated scoped catalog command loaded the live registry and rejected both stored protocol 25 descriptors against the protocol 28 host, as expected before managed publication. It issued no writes. At 08:51 UTC all 10 assembly regressions and all 3 Bun output-confinement checks passed after relocating generated outputs. A full digest comparison then found zero mismatches across all 1,231 managed files in the local Pages checkout.

On December 28 the ticket catalog helper was restored to render both required plugins and preserve the canonical catalog receipt. Read-only checks passed in both the live checkout and the frozen Pages build workspace, with GIS and Stdio in both sessions. The Vite fallback declares the same local `S_DATA_DIR=/@browser` used by the staged editor. These checks do not materialize the missing Stdio Wasm.

The ordinary distribution command derives `SEMIO_STATIC_SITE` from the dev contribution and replaces the caller's value. The current GIS map and terrain contributions each omit `site`, so merely exporting `SEMIO_STATIC_SITE=1` for `dev browser-build` does not prove a static artifact. The dedicated local-site distribution owns its own catalog/session custody and compression admission. Its applicability to the two Pages variants is under review before publishing.

The two GIS contributions now declare separate schema-valid static sites with one editor each. A new read-only catalog check against both declarations passed and rendered GIS and Stdio in both sessions. The live canonical entry point remains `S_DATA_DIR=/@browser repo ./📜️script.ts dev browser-build gis2d release` and the matching `gis3d` command, with the verified catalog selected for managed release. See [static distribution](MANAGED-STATIC-GIS.md) for custody and test details.

## Current managed release handoff

The production catalog helper writes the catalog and its validated receipt to the scoped output. It renders both GIS sessions in memory. The normal `dev browser-build` command owns session publication, including the artifact manifest. A direct session-file write can invalidate an existing manifest before the browser-build reader can refresh it. The two current session folders were inspected and contain three files each without manifests. The normal publisher stages them as managed artifacts and can replace these existing directories through the owned publication path.

Run `20261228T131621010Z-1047-0srav3` published the scoped GIS and Stdio catalog and independently checked that all six existing session files retained their SHA-256, inode and modification time. The scoped destination guard still passed its eight assertions in `20261228T131638894Z-2056-tx4ymd`. Earlier direct Vite experiments in this report depended on ad hoc session staging. The managed route below owns that stage.

```sh
SEMIO_LANGUAGE=en SEMIO_BUILD_MODE=release SEMIO_PLUGIN_CATALOG=<absolute-scoped-catalog> S_DATA_DIR=/@browser SEMIO_ASSET_SERVE_MODE=bundle repo ./📜️script.ts dev browser-build gis2d release
SEMIO_LANGUAGE=en SEMIO_BUILD_MODE=release SEMIO_PLUGIN_CATALOG=<absolute-scoped-catalog> S_DATA_DIR=/@browser SEMIO_ASSET_SERVE_MODE=bundle repo ./📜️script.ts dev browser-build gis3d release
```

This route uses normal live release module and session roots. The corresponding Vite output owners remain `06e6c8faa05eda93` and `edb8fff139377e1d`. Both release component receipts and the site bundle receipts remain required before Pages assembly.
