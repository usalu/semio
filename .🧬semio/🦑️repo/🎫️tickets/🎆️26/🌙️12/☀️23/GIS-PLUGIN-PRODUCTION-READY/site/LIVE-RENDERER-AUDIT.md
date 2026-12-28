# Live renderer and release staging audit

Read-only inspection, 2026-12-26. These observations refer to the live checkout and its default `.cache/b/p/m` product store, not the frozen `~/.g/ui` / `~/.g/state` release. Existence alone does not establish freshness or provenance.

- `browser/release/modules` contains shard and preview2-shim; GIS and Stdio modules and independent receipts are absent. `browser/release` has no `wasm-packages` or sessions directory. `infinite/release` and `canvas/release` are absent. The generated catalog directory and `node_modules/vite/dist/node/index.js` exist, but existence does not establish a current admissible catalog. The catalog preflight previously found channel 25 descriptors against the live channel 27 host.
- The current renderer delivery catalog selects **surface, editor and graph**; puzzle is excluded for renderer. Each requires its `.semio-artifact.json` and four generated JS, declaration and Wasm files in the release products store. No default live release wasm-package exists. The older `site/engines.ts` explicitly handles only surface and graph, so it cannot produce the complete current set, and manually copying older products would not establish their provenance.
- The current browser-support stage requires shard, preview2-shim and Infinite fonts. Canvas needs compiler fonts, MapLabelSans, icon pack, and optional emoji outline at the runtime routes, plus guest package asset routes. `registry-bundle.mjs` directly copies the declared source files into the bundle via `runtimeAssetStageTrees`, rather than proving the separate managed canvas stage is published. Source availability and resulting files must be validated during the current build.

## Producer launch and registered asset targets

The previously suggested direct owner command was actually attempted for surface and failed immediately with `Original parent Script process invocation required`. The owners receive invocation authority from a parent; `repo ./<owner>/📜️script.ts wasm` is not a standalone launcher. The canonical registered producers are `@semio-tech/framework-surface-rs:wasm`, `@semio-tech/framework-editor-rs:wasm`, and `@semio-tech/framework-os-node-graph-rs:wasm`; the coordinator has started a managed `run_many` for them. The root playground orchestration also creates an Original and calls the owner classes through `ensureRendererEngine`, but is a full playground workflow rather than a verified standalone staging command. No supported graph-independent standalone engine launcher was established; this does not prove that none exists. Do not retry the direct commands above.

The registered Infinite font target is `semio-os-infinite:fonts`, with dependency `semio-framework-canvas-font-assets:build`. The Canvas target is `semio-framework-canvas:stage-runtime-assets`, with dependency `@semio-tech/assets:build`. Invoke them via the managed `repo run <project:target>:release` route, subject to the backend and available graph; these targets were not run in this audit. The playground browser-support stage calls `ensureInfiniteFontPublicationV1`, which builds the packer if absent and publishes the selected mode.

After GIS and Stdio are successfully described and published for release and the descriptor pairs admit to channel 27, preflight then publish the catalog and GIS sessions through the ticket input, from the live checkout:

```sh
SEMIO_BUILD_MODE=release SEMIO_LANGUAGE=en repo tools exec --light bun -- --bun <absolute-ticket>/site/catalog.ts --check
SEMIO_BUILD_MODE=release SEMIO_LANGUAGE=en repo tools exec bun -- --bun <absolute-ticket>/site/catalog.ts
SEMIO_BUILD_MODE=release SEMIO_LANGUAGE=en repo tools exec bun -- --bun <absolute-ticket>/site/registry-bundle.mjs <absolute-live-workspace> <absolute-machine-state> gis2d <absolute-ticket>/site/🗑️generated/map
SEMIO_BUILD_MODE=release SEMIO_LANGUAGE=en repo tools exec bun -- --bun <absolute-ticket>/site/registry-bundle.mjs <absolute-live-workspace> <absolute-machine-state> gis3d <absolute-ticket>/site/🗑️generated/terrain
```

Set `SEMIO_MACHINE_STATE_DIRECTORY` to the same absolute machine-state path for catalog/session publication and all producer invocations; the default live state is `<workspace>/.cache`. Confirm this resolves to the same products root used by Vite. `registry-bundle.mjs` restricts outputs to the ticket generated folder and sets the Vite environment, selects the release map or terrain config, and requires the managed Canvas publications that Vite packages. It is a ticket-local input, not a registered production target; unlike the frozen-host runs, this current-source sequence has not been validated end to end. Validate both component receipts, all three engine publications, sessions, staged routes, and both bundle outputs before assembly. Do not mix the frozen release with current-source components.


The CLI graph slice completed enough owner discovery to identify a missing authored input in the UI contract. The input-constraints test imported the numeric text transport schema, but that JSON file was absent. Reproduced the exact error with the isolated test runner and added the schema alongside the retained input schema. The three contract tests passed, including Ajv’s acceptance of the explicit numeric-text commit and its rejection when the commit marker is absent. Restarted the graph plan with all three renderer and both runtime-asset producer targets in one request.


The next graph attempt progressed through 526 project checks before rejecting the missing desktop file-drop stylesheet. Added the authored highlight using the renderer’s focus token and a system-color fallback. Verified 21 file-drop tests, including a new DOM regression for moving the marker between windows and canvases and clearing it on a drop or leave. Completing the stylesheet allowed a wider relative-import audit to identify two other renderer inputs. The drawing-bounds consumer now has a tested union and reports transformed world bounds from its measured layer. The structured media refusal fixture now passes through the real wire adapter. The static-site suite also had an absent required-publication case. Added explicit component receipt, core and stable asset paths and shortened the test workspace path. All 20 distribution tests passed with the ticket-local output directory.


The latest renderer graph got past the earlier missing inputs and was hashing file membership when the host moved its progress to a smaller graph worker. The command eventually returned `plan-grant-unfundable` after the next memory admission expired. No renderer or static asset publication was produced by that request. The supported graph-independent fallback for the renderer and Infinite fonts is the full `dev playground gis2d react release` workflow. It requires the current GIS catalog and boot components first. The ordinary combined component producer remains queued, so the existing verified Pages checkout is available while the current-source artifacts are pending.


The current-source wrapper now requires the Canvas publisher's receipt markers and relies on the Vite artifact reader for the actual copying and verification. The live preflight returns the missing compiler-fonts publication before Vite starts. This keeps the release gate aligned with the normal production source path. [Current bundle entry audit](LIVE-BUNDLE-ENTRY.md).


The full OS Vite build input contract exposes one additional managed dependency, the Flow browser package. The static flag otherwise selects Flow's development delivery behavior when a publication is absent. The release wrapper now derives the input set from the same normal build contract. The 20:27 UTC preflight found all 12 expected browser input receipts absent on this host. They cover surface, editor, node graph, Infinite fonts, Flow and seven Canvas trees. The normal single-target Canvas and Flow producers are queued. The wrapper leaves receipt custody and content verification with the normal Vite readers.


## Repository-managed variant builds

The normal inferred targets are `@semio-tech/framework-os-dev:build-gis2d-react:release` and `@semio-tech/framework-os-dev:build-gis3d-react:release`. Their distribution owner checks component inputs, takes native storage and Vite input custody, and packages each variant. With the static site environment selected, the declared output paths in the repository products partition are `vite/release/06e6c8faa05eda93/out` for map and `vite/release/edb8fff139377e1d/out` for terrain. Use these authoritative builds when their project graph is available. The ticket wrapper can inspect preflight prerequisites without a sealed graph and its Vite plugin checks receipt owner and enumerated paths; that direct path does not by itself issue native input custody.

The Pages assembler now excludes each bundle's private top-level product marker and retains nested component receipts. The new fixture reproduces the conflicting markers of two independent native products. All ten assembly tests pass.

## Current release input custody

At 05:27 UTC the live release distribution selector produced 10 shared artifact requests for GIS map and 10 for terrain. Every requested publication marker was present, and the repository artifact group reader verified both actual request sets. They include the surface and node graph engines, seven Canvas publications and Infinite fonts. The independent Stdio browser receipt is present under `.cache/b/p/m/browser/release/modules/.r/🗄️stdio/receipt.json`. This checks the selected renderer and asset inputs separately from the pending GIS plugin build. See run `20261228T052704279Z-48069-fy9mlg`.

At 09:04 UTC the same owner selector and artifact-group reader reverified all 10 asset groups per GIS variant after the managed cache reclaimed older source captures. Both release Stdio receipts were still present. Run `20261228T090419005Z-6860-m8il1v`.

At 13:27 UTC the live owner selector and artifact-group reader again accepted all 10 required publication groups for each GIS variant after the current native compiler started. The release Stdio component receipt and independent browser receipt were present. Run `20261228T132741126Z-40085-sxv5yo` recorded the check.
