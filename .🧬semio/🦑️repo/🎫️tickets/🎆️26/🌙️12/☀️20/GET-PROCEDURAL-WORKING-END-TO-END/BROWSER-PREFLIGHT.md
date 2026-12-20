# Procedural browser preflight

Read-only staging inspection on 2026-12-20. The staged application and its live journeys remain pending.

- The application-owned generated catalog exists at ✏️s/🧑‍💻dev/🧩️catalog/🤖️generated, including its native catalog and receipt. Its playground projection contains generation2d and generation3d entries for the Procedural component. Presence is not proof of freshness: no content/receipt verification was run, and the ongoing descriptor build must complete before treating it as current.
- The default prototype React activation roots for generation2d and generation3d, resolved using developmentRuntimeRoot, do not exist under .cache/b/p/m/browser/prototype/runtime/react. No activation receipt is available there. This does not rule out an independently keyed source-cut publication. repo serve list --json returned an empty serve list; no supervisor-recorded serving instance is running.
- The journey entry point reads staged inputs, refreshes the activation receipt, provisions an owned serve instance and runs selected cases. After the staging steps below, the two focused 3D cases can run with

    repo journeys "✏️s/🧑‍💻dev/🎭️variants/🌀️procedural/🧭️journeys/🧊️generation3d/🔣️.json" --all --cases examples,evaluate-box-fillet --fresh

The 2D suite is at ✏️s/🧑‍💻dev/🎭️variants/🌀️procedural/🧭️journeys/🌀️generation2d/🔣️.json. The runner adopts SEMIO_PLUGIN_CATALOG if supplied, otherwise the application owner publication root; it does not itself establish that an existing catalog is current.
- Playwright imports successfully and its Chromium executable exists at /Users/ueli/Library/Caches/ms-playwright/chromium-1248/chrome-mac-arm64/Google Chrome for Testing.app/Contents/MacOS/Google Chrome for Testing. The synthetic canvas probe launched the Chromium channel and passed 12 observations at two device pixel ratios in light and dark environments (`20261220T034522873Z-94659-0ei7md`). Live application activation remains pending.
- The journey test wrapper iterates JOURNEY_POLICY_V1.languages, whose schema values are en and de, creating a separate locale-specific case for each by default.


## Current activation and staging route

The current journey executor invokes `ActivationScript` directly (`🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️testing/🧭️journeys/🏃️execution/🟦️.ts:62`). It reads already-staged files and publishes the activation receipt (`♻️activation/🏃️execution/🟦️.ts:79–121`). The graph prepare target builds the component closure. The default prototype browser root currently contains only tools, without modules, sessions or runtime. A source-cut publication may have a separate key and is not proven usable by the default route.

After the canonical descriptor and component publish, regenerate `repo run @semio-tech/s-dev-composition:generate`; the catalog publication reads component contribution inputs and its checked-in generated playground projection is stale: the Procedural component Cargo manifest declares the Generation2D `viewer_path`, while `✏️s/🧑‍💻dev/🧩️catalog/🤖️generated/🎠️playgrounds.json` does not contain it. The canonical descriptor currently lists both editor/viewer roles; freshness of the descriptor is established by its pending producer, not this review.

Stage both lanes with `repo run @semio-tech/framework-os-dev:activate-generation2d-react-prototype` and `repo run @semio-tech/framework-os-dev:activate-generation3d-react-prototype`. The source recipe in `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/🎮️playground-targets/🟨️.mjs` makes each activation depend on its corresponding prepare target, which in turn names the plugin-registry session, `@semio-tech/framework-plugin-web:support`, `semio-os-infinite:fonts`, the renderer WASM producers (`@semio-tech/framework-surface-rs:wasm`, `@semio-tech/framework-editor-rs:wasm`, `@semio-tech/framework-os-node-graph-rs:wasm`), and the app-scoped boot component closure. The support, font and renderer WASM targets are independent of the pending Procedural descriptor and can be requested while it compiles, subject to resource capacity. Sessions and catalog generation should follow canonical publication. The app-scoped closure from the current catalog selects Flow, nine Flow extensions, Playbook, its Procedural module and Procedural: it does not select all unrelated artifact variants.

Once prerequisites and freshness are established, run `repo run @semio-tech/s-dev-composition:journeys-generation2d --exclude-dependencies -- --all --fresh --offload never` and the analogous `journeys-generation3d` command. The project manifest declares argument forwarding and the executor owns activation and serve. `--exclude-dependencies` is only appropriate after prerequisites are staged; using it earlier cannot manufacture missing modules. No activation, server, graph or browser was started during this inspection.

- The installed pinned Node runtime exposed both JavaScript Promise Integration functions under the descriptor-probe flags (`20261220T093634745Z-85512-rn7mp9`). Playwright’s installed Chromium channel also exposed both functions and successfully created a WebGL 2 context in a blank page (`20261220T093634772Z-85513-g0etjq`). These checks establish runtime capability before the staged application journeys.

## Shared activation plan

After current canonical descriptor publication and the composition catalog generate target, a single local plan can schedule both activation targets and reuse their common prerequisites. The project manifest confirms the catalog and both journey command routes (`20261220T105450639Z-66861-7rpbdo`).

    repo --tool=semio run-many --projects=@semio-tech/framework-os-dev --targets=activate-generation2d-react-prototype,activate-generation3d-react-prototype --parallel=1 --output=stream

Both journeys retain their own live serve authority and bilingual receipts. The Generation3D held-cut dev launcher prepares keyed activation, but the current journey executor uses the ordinary unkeyed activation. See [Browser preparation owners](BROWSER-PREPARATION-OWNERS.md) and [Renderer fleet preflight](RENDERER-WASM-FLEET-PREFLIGHT.md).

## Read-only recheck after model cut

The current project still declares `generate`, `journeys-generation2d` and `journeys-generation3d`; each journey forwards all arguments, and the runner accepts `--all --fresh --offload never` (and optional `--cases <comma-separated ids>`). Default policy runs en and de. Activation receipts are `.cache/b/p/m/browser/prototype/runtime/react/generation2d/activation/🔣️receipt.json` and the analogous generation3d path; both are absent. Journey campaign receipts default to each variant runtime root under `journeys/<app>`, not a path proven to be inside its serve instance.

Support owner receipt `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📦️packages/🟦️typescript/.🧾️store/support.json` exists, but both receipt-named shard and Preview2 vendor directories are absent; it is not a usable staged publication. The infinite font receipt at `🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/📦️packages/🦀️rust/.🧾️store/fonts.json` is absent.

Smallest declared normal graph producers are `repo --tool=semio run @semio-tech/framework-plugin-web:support --configuration=prototype` and `repo --tool=semio run semio-os-infinite:fonts --configuration=prototype`. Support declares no task prerequisites and its script has no Cargo build, but still requires issued native caller, storage, and destination authority and a usable graph. Fonts depends on `semio-framework-canvas-font-assets:build`, which admits Cargo for `pack-typst-font-assets`; publication also acquires an exact compiler lease and consumes its published executable. The scripts use original invocation and owned publication authorities; no independent direct invocation was established to produce the graph task receipt and all prerequisite evidence. No graph, producer, service or browser was started by this recheck.

## Live renderer and journey recheck

Read-only recheck after replica churn: current React activation still depends on prepare, which names the registry session, support, fonts, renderer engines, declared additional browser engines and app boot components. The live renderer facet resolves exactly surface, editor and OS NodeGraph source owners to @semio-tech/framework-surface-rs:wasm, @semio-tech/framework-editor-rs:wasm and @semio-tech/framework-os-node-graph-rs:wasm (run 20261220T151648943Z-1233-3cjwgz). No activation or graph was launched.

Both support and font receipt files now exist and their named directories exist; this is a change from the earlier recheck, but existence alone does not verify receipt hashes or freshness. The Generation3D activation receipt remains absent. The generated Generation3D playground has the source-declared viewerPath; Generation2D still lacks its source-declared viewerPath, so regenerate the composition catalog after canonical descriptor publish. The old component descriptor contains both viewer IDs and Generation2D preview body; this observation does not establish freshness against the pending emitter.

Current examples journey verifies Box Fillet geometry in both viewer and editor; evaluate-box-fillet verifies it after evaluated-status and absence-of-error assertions. Their shared verifier reads visible mounted World3dHost meshes and instances, requires the authored preview instance, finite indexed solid triangles, bounds and nondegeneracy. Default journey policy still expands en and de. No live journey was run in this recheck.

## In-memory catalog render

The application’s actual catalog renderer rendered 75 plugin entries and 158 playgrounds with no withheld plugins or diagnostics (`20261220T154939141Z-46928-83bcw5`). Its current source render includes both `/?plugin=generation2d&role=viewer` and `/?plugin=generation3d&role=viewer`. This was a file-free preflight against the existing descriptor products. The final owner publication must run after the descriptor command finishes so that it records the new descriptor identity.


## Latest journey readiness preflight

Both live suites and matrices parsed, every declared journey and affected input path existed, and all static relative imports across 17 Procedural journey TypeScript files resolved (20261220T170002058Z-39113-srkvhs and 20261220T170041418Z-40171-ptvqrc). The 2D examples row still checks the 30×10 canvas outline, viewer/editor role round trip and Width=30. The 3D examples row still checks Box Fillet in both viewer and editor, and the evaluation row retains its scene check. These are source checks, not browser execution.

Raw digest receipt validation reported support shard/vendor and font paths absent at 17:00 UTC (20261220T170020258Z-39676-7f5pj7), while .cache/b/p/m was an empty mountpoint. This is a change from the previous observation but does not establish physical image content is absent: rerun verification under the normal managed products-store custody when mounted. No activation or service was started.

## Shortest staged journey route

Current `🧑‍💻dev/🧪️testing/🧭️journeys/🏃️execution/🟦️.ts:62–69` calls the normal activation owner directly and reads its freshly published receipt before the campaign. Activation consumes the existing registry session, support/font files and built module artifacts (`♻️activation/🏃️execution/🟦️.ts:79–121`); it does not invoke the graph or build Cargo. Therefore, after publishing the current catalog, both fresh per-variant sessions, the needed boot component closure, and the already-published support/font/renderer artifacts, separate grouped activation is not needed merely to launch the first journey. The direct normal commands are:

```text
repo journeys "✏️s/🧑‍💻dev/🎭️variants/🌀️procedural/🧭️journeys/🌀️generation2d/🔣️.json" --all --fresh --offload never
repo journeys "✏️s/🧑‍💻dev/🎭️variants/🌀️procedural/🧭️journeys/🧊️generation3d/🔣️.json" --all --fresh --offload never
```

The runner refreshes the activation receipt on every invocation, reuses staged inputs, and starts or reseeds its owned serve. It may report or exclude unhealthy components, so published renderer/font/support receipts alone do not prove the current boot closure is ready. `--fresh` reruns cases rather than rebuilding component dependencies. The inferred activation graph still declares prepare, which includes registry session, support, fonts, renderer and boot components (`🎮️playground-targets/🟨️.mjs:290–304`). A source-cut dev activation uses a different keyed layout and is not shown to supply the ordinary journey runner. No graph, activation or browser was launched during this check.
