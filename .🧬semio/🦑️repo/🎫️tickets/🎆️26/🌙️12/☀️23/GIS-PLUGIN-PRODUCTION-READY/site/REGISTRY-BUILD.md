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
