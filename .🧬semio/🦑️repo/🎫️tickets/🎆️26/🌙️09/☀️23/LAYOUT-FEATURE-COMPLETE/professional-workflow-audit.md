# Layout professional workflow audit

## Scope

Read-only audit of the actual authoring and preview journeys against professional static-composition expectations. Evidence is from the checked-in browser journeys, not the ticket summary.

## What is actually covered

- `🌎️hub/🧪️tests/🤝️two-client-document/🖼️layout-signed-original/🌐️browser/🖍️pointer/journey.mjs:110-220` proves the `Page Rectangle` tool, `H` pan toggle, pointer-down/move/up painting, one post-release persisted batch, and one additional SVG geometry element.
- `🌎️hub/🧪️tests/🤝️two-client-document/🖼️layout-signed-original/🌐️browser/journey.mjs:80-180` proves an existing page can be added and selected through a combobox, an image can be imported, SVG/PNG/PDF/package can be exported, and a reopened document retains page/frame/image state.
- `🌎️hub/🧪️tests/🤝️two-client-document/🖼️layout-signed-original/🌐️browser/page.mjs:13-35` shows page creation is routed through an engagement action pane and page selection through an unfolded combobox.

## Prioritized gaps

### P0 — No demonstrated professional object-editing loop

The pointer journey creates one rectangle/drawing and checks that one SVG element was added. It does not select an existing object, move it, resize it, rotate it, reorder it, delete it, or undo/redo. Thus the proven workflow is append-only authoring, not a composition editor. Add a browser journey that creates two objects, selects each, transforms them with visible handles or numeric controls, deletes/restores one, and verifies the committed export and reopen state.

### P0 — Preview is not a user-facing navigation workflow in the evidence

The checked-in journey exports media and reopens the editor, but never enters a preview/presentation surface and never tests next/previous page, fit-to-page, zoom, fullscreen, or keyboard navigation. Page combobox selection is authoring navigation, not preview navigation. Add an explicit preview journey with page order, next/previous controls, keyboard equivalents, fit/zoom, and exit back to edit.

### P1 — Blank-document onboarding is indirect and hidden behind shell controls

The page helper must open an engagement toggle/action pane and invoke `action.addPage`; the pointer journey then opens the artifact and inspection panels before `Create Page Drawing`. There is no tested first-run blank canvas affordance, clear empty-state call to action, or one-step “start composing” flow. A new document should expose an empty-state tool palette and make the first page/object path obvious without command IDs or panel spelunking.

### P1 — Discoverability/help is not verified

The evidence uses exact labels (`Page Rectangle`, `Create Page Drawing`, `Clear Page Drawing`) and keyboard `H`, but has no assertions for tooltips, shortcut help, disabled-state explanations, accessible names for canvas tools, or an in-app help/command reference. Add keyboard-focus and tooltip/help checks for every authoring and preview control.

### P1 — Page management is too narrow for production composition

Only add and select are exercised. There is no evidence for rename, duplicate, delete, reorder, page thumbnails, active-page indicators in preview, or handling a page with no content. Add these to the page workflow and verify persistence after reload.

## Bottom line

The installed release demonstrates reliable persistence, image placement, export, and a basic rectangle pointer gesture. It does not yet demonstrate the complete professional loop of blank-document onboarding → discoverable tools → multi-object direct manipulation → preview navigation → saved/reopened composition.

## Follow-up comparison: confirmed product gap

The older product-facing React witness is materially stronger than the Hub-only signed-original journey: `browser-react-journey.mjs:196-224` opens a separate `layout-preview`, verifies independent page selection and (under `windowCoverage`) next/previous keyboard navigation; `:144-173` verifies a real transform-handle drag plus numeric undo; `:396` covers the empty-selection context menu. Therefore those capabilities should not be reported as wholly absent.

The earlier kept-setting refusal is superseded: the first lines of `pages-release.md` record the exact final package restoring saved Preview Page 2 and edited story across reload with a clean console (`20261226T235844004Z-39894-8jb8c3`). Do not file that as a current gap.

The confirmed remaining product gap is blank-new-file onboarding. The actual product journey always boots a seeded example URL (`browser-react-journey.mjs:22`, default `?plugin=layout&example=demo`), and the shipped Layout example manifest contains only `demo`, `demo-session`, `linked-asset`, `brochure`, `poster`, and `performance`; there is no blank/empty example. The release evidence says the static site root opens Brochure. The example resolver tests accept `?example=` only by falling back to `demo`, not an empty document. Consequently there is no verified public route that opens a truly blank Layout document, with a first-run canvas and obvious create-page/create-frame affordance.

Narrow repair: add an explicit blank/new document route (for example `?example=blank` or a New Layout action) that seeds an empty document rather than falling back to Demo, then render the same Blueprint/Preview shell with an empty-state call to action. Verification: cold-boot that route, assert zero pages/frames, create the first page and frame through visible controls, and verify the first export/reload contains only those authored objects. This is distinct from paint bounds or export geometry, which the final journey already checks through baseline geometry, SVG/PNG/PDF, and archive reopen.

### Exact registration and existing action map

- Shipped examples are registered only in `✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/📚️examples/🛂️manifest.json` (`demo`, `demo-session`, `linked-asset`, `brochure`, `poster`, `performance`).
- The site default is read from `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/🟦️.ts:15-16` (`siteEditorAddressV1`/`siteExampleV1`); the installed root consequently opens its declared Brochure example.
- Query resolution in `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🔗️boot-query/🟦️.ts:52-63` explicitly treats absent/empty `?example=` as fallback, and unknown ids are dropped by the open dialect. It cannot represent a blank document today.
- A visible `Add Page` action does exist in `✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧱️create-layout-app/🦀️.rs:195-196,237-238,293`; it appends a page to the currently opened document. It is not a New Layout/document creation action and therefore cannot fix first-run blank onboarding alone.
- Default geometry is already validated for created pages by `.../✏️editor/🎮️commands/🖼️add-frame/🧪️tests/🔬️unit/🦀️.rs:70-79` (created page width/height/spread match the template). Bounds/bleed preflight rejects frames outside page bounds in `.../✏️editor/📌️panels/🚦️preflight/🦀️.rs:204`; this is not the confirmed gap.

Clean-browser acceptance selector: use the existing journey's `data-semio-os-ready="layout"` gate, then assert the active Blueprint tab selector `[data-slot="mode-dock-tab"][data-active="true"][data-window-id*="blueprint" i]` and visible canvas `[data-surface-id="window:<windowId>"] canvas:not([aria-hidden="true"]):visible` (`browser-react-journey.mjs:57-59,178-181`). For blank acceptance, assert the artifact panel has no `[role="treeitem"][id*="frame-"]` and no `layout-document.page.` rows before clicking the visible `Add Page` command, then assert exactly one page row and one frame after creation.
## Prepublish source-cut audit — 2026-12-27

The authoritative cut `c44e416b9086` contains `blank` in the exact Layout example manifest and both real example test files under the subset `📚️examples/🧪️tests/`; those tests enumerate the new entry. The earlier inventory-gap finding was invalid because it referenced the non-existent `✏️editor/📚️examples/🧪️tests` path. Source admission snapshots the live worktree, so tracked/untracked status is not a release prerequisite. The authoritative TS test evidence is 21/21 passed (`20261227T030013209Z-96145-qurucf`). No catalogue blocker is reported here.

## Fleet verification — 2026-12-27 03:31 UTC

Attempted the exact remote test-file operation for `✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🧪️tests/🦀️.rs` via `repo fleet run --on any test-file` (receipt `20261227T033151809Z-26342-iku08o`). The trusted fleet could not start it: no eligible worker had the required 1536 MB headroom (`g1-m11`: 682 MB; `g1-m07`, `g1-m18`, `g1-m21`: 0 MB). This is an infrastructure admission refusal, not a product/test failure. The first attempt also confirmed the live build tool fallback to stored generation `8f0e0f0ae072` because `./🔬️census/🟦️.ts` is unavailable; no local heavy test was started.

## Linker POC check — 2026-12-27 04:20 UTC

The broken live-link experiment `20261227T041852793Z-78960-ukye91` reports a broad host renderer seam failure: missing exports in `🧰️framework/🔨️modules/🖱️ui/🔨️modules/🛟️chrome-safe-area/🟦️.tsx`, `.../ShellHost/🎯️input-ledger/🟦️.ts`, `.../ShellHost/⏳️document-load-gate/🟦️.ts`, and `.../🌍️world/🎨️r3f/📷️camera-view/📏️clip-planes/🟦️.ts`, plus many absent `ShellHost`, `Canvas2dHost`, `DocumentLibrary`, and `World3dHost` modules. These are framework renderer imports, not Layout Preview or the Layout SVG/PNG contract. Keep this failure separate from the authoritative cut: C44 is available at `/Users/ueli/.l/3f08/c/c44e416b9086`, and diagnostic `20261227T042104765Z-91253-njyqnr` rebased workspace-package resolutions away from raw-cut live dependency symlinks and completed with 2,024 modules and zero problems. This witness covers the browser entry. The separate Vite production configuration imports a missing file in C44. The live browser imports are also an independent closure to resolve before capturing a fresh host cut.

## Source-only snapshot handoff

Once the live linker is repaired, capture a new immutable source cut by running the smallest declared repo operation with `--source=snapshot` (this captures the live worktree before execution; it does not require a native compilation specifically). Do not pass `--snapshot=last` or a digest when a new cut is wanted; those options explicitly reuse an existing lane. Verify the resulting run receipt with `repo run-record show <run-id> --json` and retain the full `sha256:...` snapshot digest from its source-snapshot metadata. Reuse/distribute that exact digest only with a later `--source=snapshot --snapshot=sha256:<full-digest>` invocation; a short hash is refused. `repo fleet mesh call <origin> adopt <digest>` is the peer-side adoption API, not the capture API.

## Managed guest compatibility POC — 2026-12-27 04:40 UTC

The approved browser guest manifest `.cache/b/p/m/browser/release/modules/📏️layout/🧾️sources.json` has sourceTreeDigest `0a6ff870629ce11f8587ca6caffe63373e67b18627caee4787d92716be0b2075`. Against C44 at `/Users/ueli/.l/3f08/c/c44e416b9086`, all Layout WIT/protocol/bridge paths resolve, but 13 hashed Layout files differ, including `.../✏️editor/🔀️args-bridge/🦀️.rs`, `.../✏️editor/🧱️create-layout-app/🦀️.rs`, `.../✏️editor/🧵️retained-command-factories/🦀️.rs`, `.../✏️editor/📤️export/📚️pages/🦀️.rs`, and `.../📚️examples/🦀️.rs`. Therefore the previous managed guest is not byte-identical to C44 and must not be used as proof of the fresh guest’s current action/export surface.

The prior Vite output `.cache/b/p/m/vite/release/782893b4e15ce45f/out/🔌️plugin-modules/📏️layout` is self-describing: it contains `🛂️.descriptor.semio`, `🔣️.json`, `🧾️sources.json`, `🧾️receipt.json`, bridge JS, component JS, WASM binaries, and WIT-derived `interfaces/*.d.ts`. Importing `semio_hub_layout_component.js` exposes only `_util`, `instantiate`, and `wasiImports`; fresh guest exports are discoverable only by instantiating the component and inspecting its returned exports, not from a hard-coded guest receipt. Verification should therefore read the fresh descriptor/receipt/sources and dynamically instantiate the fresh component, then assert the expected protocol/bridge calls and action IDs.

## Fresh browser guest materialization preflight — 2026-12-27 04:52 UTC

The first-party materializer is `repo components describe layout --profile release --facet browser`; prior release notes identify this as the sanctioned route, delegating to `workspace:components` and the warm component driver. It supports `--snapshot-sources` or `--snapshot-root <absolute-path>` for source custody and `--minimum-lane-free <bytes>` for explicit admission protection. `repo components iterate layout --snapshot-sources` is the related iterate route, but neither route offers a documented Binaryen “defer optimization” or receipt-bypass switch.

`--profile prototype --facet browser` is the only declared lower-cost profile option, and `repo components profile-independence layout` is the first-party check for whether a static guest is profile-independent. A prototype guest cannot be substituted for the release guest without fresh descriptor/receipt and static-site profile acceptance; it is a POC candidate, not release evidence. Given the previous optimized Layout guest’s 7,467 MiB admission and ~1h55 duration, set `--minimum-lane-free` above the observed requirement and let the scheduler refuse cleanly when headroom is unavailable. Do not bypass Binaryen, synthesize receipts, or reuse a prior guest: genuine/transpiled cores must be verified from the newly emitted descriptor, receipt, source digest, and component instantiation.
## Active native-image capacity preflight — 2026-12-27 05:20 UTC

Run `20261227T024930785Z-93449-ixj27x` is still running `stage-layout-catalog.ts publish-layout-release-component`. Its warm image is held by process `93601` at `/Users/ueli/.l/3f08/x/p-16c1dec9` (compiler unit cache `/Users/ueli/.l/3f08/x/p-16c1dec9/m/u`), with active cargo build/custody leases on unit lanes `.../u/l/p91c8e8` and `.../u/l/p91c8e8/t-ce555540`. There is no settled owner-reclaimable scratch in this exact image: the image, compiler writer, cargo registry, build, and custody resources are all held.

`repo cache status --json` reports only global partition reclaimability, not safe in-image scratch: dependencies 2,333,192,192 bytes; products 638,877,696; graph 74,899,456; tools 28,700,672; diagnostics 11,542,528; nx 7,421,952; leases 3,002,368. Those values must not be reclaimed against the held image while this run is active. The canonical safe path is read-only `repo fleet collect --dry-run --what=worktree-cache,repository-partitions,leaked-images,leaked-processes`; perform collection only after the active leases release. There is no supported command to grow or mutate the active fixed image in place; additional headroom must come from scheduler admission/another worker, not manual deletion or image alteration.
