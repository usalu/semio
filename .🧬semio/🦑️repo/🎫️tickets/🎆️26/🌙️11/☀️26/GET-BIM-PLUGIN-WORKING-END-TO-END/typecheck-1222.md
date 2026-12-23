# TypeScript type check, 2026-12-22

## How
Files: TypeScript changed since `d9a463a0f42c` (2026-12-21 00:17, the baseline), tracked and untracked, under the os, ui, bim, hub, app-channel, io, browser-bundle, packages and manifest areas: 320 files. TypeScript 5.9.3 compiler API with the react package's compiler options, `skipLibCheck`, `--max-old-space-size=1600`, through `repo tools exec node` (waits for capacity), in chunks of at most eight that halve on out-of-memory. Each chunk loads the files and their imports and reports diagnostics for the chunk's files. Baseline: the same compiler with the baseline blobs in memory, only for the files that had errors (nothing in the checkout is modified).

## Not covered
- 701 unchanged files that import a changed file were not checked.
- 838 changed TypeScript files of repo tooling, the process module and other plugins were not checked.
- Gitignored generated bindings are read as they are on disk, in both runs.
- `incremental` was not used (compiler API, one program per chunk).
- 12 files run out of memory even alone:
  - `os/🧑‍💻dev/♻️activation/🌐️serve/🟦️.ts`
  - `os/🧑‍💻dev/♻️activation/🌐️serve/🧪️tests/🟦️.ts`
  - `os/🧑‍💻dev/🏗️builder/🌐️vite/🟦️.ts`
  - `os/🧑‍💻dev/🧪️tests/👥️two-human/🟦️.ts`
  - `🌎️hub/🏗️bootstrap/🧾️provenance/🚚️bootstrap-publication/🟦️.ts`
  - `🌎️hub/🏗️bootstrap/🧾️provenance/🚚️bootstrap-publication/🧱️materialized-bundle/🟦️.ts`
  - `🌎️hub/🏗️bootstrap/🧾️provenance/🚚️bootstrap-publication/🧱️materialized-bundle/🧪️tests/retained-body.test.ts`
  - `🌎️hub/🚀️local-bootstrap/👷️dev-owner/session.test.ts`
  - `🌎️hub/🚀️local-bootstrap/👷️dev-owner/source-cut.test.ts`
  - `🌎️hub/🚀️local-bootstrap/👷️dev-owner/🟦️.ts`
  - `🌎️hub/🚀️local-bootstrap/👷️dev-owner/🪪️ready/🟦️.ts`
  - `🌎️hub/🧪️tests/🤝️two-client-document/🖼️layout-signed-original/🏃️fixture-child.ts`

## Result
88 new errors, 22 already in the baseline. No new error in the files of refresh-scope (ui-refresh, contributions-refresh, panel hosting, hidden-panel test) or in the host-surfaces files (surface views, receive, paging, geometry), so nothing was edited.

### Stale generated UI contract (`completion` missing from the gitignored `🤖️generated/📜️ui-contract`, Dec 18; the Rust record has it): 5

- `os/renderer/🧱️elements/🏛️ShellHost/📋️panel-hosting/🟠️mode-windows/draft-query.ts` lines 32 (TS2339 x1): Property 'completion' does not exist on type '{ type: "input"; } & InputProps'.
- `os/renderer/🧱️elements/🗣️Interpreter/✍️input-views/🟦️.tsx` lines 289, 297, 362, 467 (TS2339 x4): Property 'completion' does not exist on type '{ type: "input"; } & InputProps'.

### Agent shell state (new, untracked files) and shell schema; the gitignored `🐚️shell/🤖️generated` binding dates from Nov 29 and lacks `DockSkeleton`, `DockTab`, `CapabilityText`: 47

- `🧰️framework/📦️packages/🟦️typescript/🐚️shell/🟦️.ts` lines 3 (TS2305 x1): Module '"../../../\uD83D\uDD28\uFE0Fmodules/\uD83D\uDC1A\uFE0Fshell/\uD83D\uDFE6\uFE0F.ts"' has no exported member 'CapabilityText'.
- `os/renderer/🧱️elements/🏛️ShellHost/🪞️agent-shell-state/🟦️.ts` lines 2, 4, 8, 9, 62, 74, 75, 76, 77, 91, 92, 124, 125, 126, 155, 157, 193, 194, 249, 253, 276, 277, 354, 355, 356, 357, 358, 359, 376, 410, 423 (TS2305 x5, TS2322 x6, TS2367 x1, TS2339 x9, TS7006 x4, TS7053 x5, TS2740 x1, TS2678 x4): Module '"@semio-tech/framework/shell"' has no exported member 'DockSkeleton'.
- `os/renderer/🧱️elements/🏛️ShellHost/🪞️agent-shell-state/🧪️tests/🎯️chrome.test.ts` lines 21, 22, 24, 38 (TS2345 x4): Argument of type '"top-left"' is not assignable to parameter of type 'Anchor'.
- `os/renderer/🧱️elements/🏛️ShellHost/🪞️agent-shell-state/🧪️tests/🟦️.test.ts` lines 42, 58 (TS2322 x2): Type 'Anchor' is not assignable to type '"top-left" | "top-middle" | "top-right" | "right-middle" | "bottom-right" | "bottom-middle" | "bottom-left" | "left-mid
- `os/renderer/🧱️elements/🏛️ShellHost/🪞️agent-shell-state/🪝️port/🟦️.ts` lines 87, 144 (TS2339 x1, TS2345 x1): Property 'dispatchResolveConflict' does not exist on type 'ShellCoreAfterPanelHosting'.
- `os/🖥️shell/🧬️schema/🟦️.ts` lines 16 (TS2305 x3): Module '"@semio-tech/framework/shell/generated"' has no exported member 'CapabilityText'.

### OS MCP (schema exports and `ui-command` tests; not a BIM area): 12

- `os/🌉️mcp/📡️stdio/📦️component-models/🚀️child/📜️contract/🧪️contract.test.ts` lines 18 (TS2769 x1): No overload matches this call.   Overload 1 of 2, '(expected: Readonly<{ version: 1; catalogPath: string; request: Readonly<{ version: 1; sourceDigest: string; 
- `os/🌉️mcp/📦️packages/🟦️typescript/🧬️schema/🟦️.ts` lines 2, 3 (TS2305 x8): Module '"../../../\uD83E\uDDEC\uFE0Fschema/\uD83D\uDFE6\uFE0F.ts"' has no exported member 'parseUiStateInput'.
- `os/🌉️mcp/🟦️.ts` lines 947 (TS18048 x1): 'submit.maximumElapsedMilliseconds' is possibly 'undefined'.
- `os/🌉️mcp/🧪️tests/🎮️ui-command/🟦️.ts` lines 15, 34 (TS2339 x2): Property 'UiCommandInput' does not exist on type '{ ActionInvokeInput: { additionalProperties: boolean; properties: { approvalHandle: { type: string; }; capabil

### `agent-artifact-route` (narrowed handle type): 4

- `os/renderer/🧱️elements/🏛️ShellHost/🌉️agent-artifact-route/🟦️.ts` lines 126, 128, 129, 256 (TS2339 x2, TS2322 x1, TS2345 x1): Property 'semantics' does not exist on type 'Readonly<{ id: string; }>'.

### Document transfer and autosave tests: 1

- `os/renderer/🧱️elements/🏛️ShellHost/📎️local-folders/🧪️tests/💾️autosave/autosave.test.ts` lines 15 (TS2769 x1): No overload matches this call.   Overload 1 of 2, '(expected: Readonly<{ kind: "attach"; path: string; }> | { kind: "reconnect"; documentId: string; } | null): 

### Other test and tooling files, not from today's BIM work: 19

- `🌎️hub/🚀️local-bootstrap/👷️dev-owner/🪪️ready/🧪️.test.ts` lines 1 (TS2307 x1): Cannot find module './🔣️publication-cases.json' or its corresponding type declarations.
- `🧰️framework/🔨️modules/🌐️browser-bundle/🔍️document-query/🟦️.test.ts` lines 15 (TS2769 x1): No overload matches this call.   Overload 1 of 2, '(expected: "browser-actor-document-query" | "browser-actor-document-query-result" | "browser-actor-document-q
- `os/🏪️store/👷️worker/🧷️actor-reservation/🎯️action-dispatch/🧪️tests/draft-query.test.ts` lines 42 (TS2345 x1): Argument of type '(effect: never) => boolean' is not assignable to parameter of type '(effect: BrowserActorChildValue) => boolean'.   Types of parameters 'effec
- `os/renderer/🎯️targets/🧊️wgpu/🎞️frame-worker/📦️assets-and-host-io/🧪️tests/🟦️.test.ts` lines 18 (TS2769 x1): No overload matches this call.   Overload 1 of 2, '(expected: string): void', gave the following error.     Argument of type 'string | null' is not assignable t
- `os/renderer/🎯️targets/🧊️wgpu/🧊️renderer/🦴️glb-decode/🧪️tests/🟦️.test.ts` lines 74 (TS2769 x1): No overload matches this call.   Overload 1 of 2, '(expected: (readonly [number, number])[]): void', gave the following error.     Argument of type 'any[][]' is
- `os/renderer/🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/🖼️icon-render/🖼️svg-pane/residency.test.ts` lines 28 (TS2345 x1): Argument of type '({ state }: { state: any; }) => any' is not assignable to parameter of type '(value: unknown, index: number, array: unknown[]) => any'.   Type
- `os/renderer/🧱️elements/🖼️IconRenderHost/📐️projection/🧊️brep/🧪️tests/🟦️.test.ts` lines 26, 58, 68 (TS2352 x3): Conversion of type '{ kind: string; origin: number[]; direction: number[]; range: number[]; parameter: number; expected: number[]; center?: undefined; majorAxis
- `os/renderer/🧱️elements/🖼️IconRenderHost/🧪️tests/🕶️line-visibility/🟦️.ts` lines 352, 356 (TS2345 x2): Argument of type '{ readonly assetUrl: "brep.glb"; readonly format: "svg"; readonly width: number; readonly height: number; readonly camera: { projection: "orth
- `os/🔌️plugin/🌐️browser-bundle/🏗️materialization/🦀️native-transpile/🧪️tests/held-scheduler.test.ts` lines 11, 12, 16 (TS2339 x2, TS7006 x1, TS2769 x1): Property 'body' does not exist on type 'Statement'.
- `os/🔌️plugin/📇️registry/📽️projection/🧪️tests/receipt-shape.test.ts` lines 17, 18, 19, 20 (TS2345 x4): Argument of type '{ kind: () => undefined; entries: () => never[]; readText: () => string; readBytes: () => Uint8Array<ArrayBuffer>; }' is not assignable to par
- `os/🧑‍💻dev/🏗️builder/🌐️vite/📥️artifacts/🧪️tests/prepared-flow.test.ts` lines 50 (TS2684 x1): The 'this' context of type 'Pick<OwnedBuildPlugin, "name" | "enforce" | "resolveId" | "load">' is not assignable to method's 'this' of type 'OwnedBuildResolver'

## Already in the baseline

- `🌎️hub/🚀️local-bootstrap/👷️dev-owner/🪪️ready/🧪️.test.ts`: 1
- `os/🌉️mcp/📡️stdio/🎟️capacity/🧪️tests/flight.test.ts`: 1
- `os/🌉️mcp/📡️stdio/🎟️capacity/🧪️tests/staging-turn.test.ts`: 2
- `os/🌉️mcp/📡️stdio/🏗️staging/🧪️tests/🟦️.ts`: 1
- `os/renderer/🎯️targets/🧊️wgpu/🏗️compiler/🌐️wasm/🧪️tests/🟦️.ts`: 2
- `os/renderer/🧪️tests/💾️media-export-and-natural-files/🟦️.ts`: 3
- `os/renderer/🧪️tests/🖥️view-model-surfaces/🟦️.tsx`: 5
- `os/renderer/🧱️elements/🏛️ShellHost/🪟️panel-exclusivity/🧪️tests/🧩️component/🟦️.tsx`: 1
- `os/🔌️plugin/🏗️build/🧩️driver-stages/🟦️.ts`: 1
- `os/🔌️plugin/🖨️describe/🛠️emitter/🥾️prerequisite/🧪️tests/🟦️.ts`: 3

Correction: `media-export-and-natural-files` line 184 and the `component-models` contract test are baseline errors whose message text changed (the printed types grew); they are not new. The autosave test error (line 15) is new; its owner is not identified.

## Second pass, 2026-12-22 morning

Fixed (rechecked with the same harness):
- resolveConflict: `useArtifactOpening` now returns `dispatchResolveConflict`; test for accept, discard and an unknown id in `ShellHost/🪞️agent-shell-state/🧪️tests/🪝️port.test.ts`.
- agent-artifact-route (4): type only. The route's local `AppV1` and session shape were narrower than the real objects; they are now `AppDefinition` and `ActiveSession`. `semantics` and `viewState` exist at run time.
- A `success` notice from an agent command reached a toast that has no such severity; the port now shows it as `info`.
- ui-contract (5): `completion` was missing from the hand-maintained projection table `🖱️ui/🧬️contract/🧬️schema/🟦️projection/🧬️schema/🔣️.json` (InputProps is now version 6). Mirror regenerated in process, no cargo.
- MCP client `maximumElapsedMilliseconds`, and type errors in the test files under browser-bundle, frame-worker, glb-decode, autosave, component-models, draft-query, svg-pane, receipt-shape, media-export, prepared-flow and hub ready.
- Added the missing fixture `🌎️hub/🚀️local-bootstrap/👷️dev-owner/🪪️ready/🔣️publication-cases.json` that its test imports.
- host-input's canvas and world files: 0 diagnostics.

Needs cargo (not run):
- `repo run @semio-tech/framework-os-shell-rs:typegen` regenerates `🐚️shell/🤖️generated/🟦️.ts`. Accounts for the shell schema and most agent-shell-state errors (Anchor, DockSkeleton, DockTab, CapabilityText, resolveConflict, setUiLocale and others).
- `repo run @semio-tech/framework-os-mcp-rs:schema-mirror` regenerates the OS MCP `🧬️schema/🔣️.json` and `🟦️.ts`, which lack `UiStateInput/Output` and `UiCommandInput/Output` (10 errors).
- Only the React `typecheck` target depends on the two typegen targets; no reference from the playground start was found.
- `repo run` currently refuses: root `Cargo.toml` line 152 names `🌊️flow/🔗️artifact-nodes/📦️packages/🦀️rust`, which does not exist.

Left (edited within the last hour by others): `held-scheduler.test.ts:16`, brep projection test.

## Test runs after the second pass

- bun: autosave 16, receipt-shape 2, prepared-flow 5, component-models contract 4, hub ready 3; all pass.
- vitest: the three `🪞️agent-shell-state` files, 76 pass (run from 🧱️elements with jsdom). agent-artifact-route passed earlier.
- media-export test NOT run: `🕸️NodeGraph/🧰️graph-core/🟦️.ts` line 31 (edited 07:09) imports `../⌨️keymap/🟦️.ts`, which does not exist anywhere. Its owner needs to add the module.
- `repo test-file` also refuses while the Cargo workspace member is missing.

## Suites after keymap and artifact-nodes arrived (08:26)

`repo test-file`, 27 files: 14 pass (picked-file-opening 16 and 49, nine World3dHost component files, NodeGraph hover and suite), 13 fail.

- 8 fail on files still not synced: `🕸️NodeGraph/⌨️flow-keys` (media-export, World3dHost `🧩️component/🟦️.tsx`, keyboard-connection, pinch-wheel, scroll-gesture, interaction-publication), `🧲️placement` (async-pointer), `🎥️camera` (eval-sync).
- 5 fail otherwise, all World3dHost component tests: authored-edge (assertion, `solid.edge.0` instead of `edge-outline`), authored-edge-marquee, authored-vertex-marquee, authored-face, marquee-activation (`🎯️marquee-and-bridges` lacks `resolveReferencedMarqueeComponents`, `mergeReferencedMarqueeComponents`, `world3dMarqueePathActive`).
- Not run by any config: hover-publication-order, NodeGraph keymap and outline tests.

Replica at 08:32: 1822 incoming queued. The g1-m15 versions of the react vitest config, document-transfer scope and ref that lost to g1-m18 at 07:53 are older states of the live files; nothing is missing from them.

## Missing files placed, box selection implemented (second round)

Supersedes "Suites after keymap and artifact-nodes arrived": the `repo run` refusal and the 13 failures no longer apply. `🖼️media-clipboard` was still missing and was placed with `scratchpad/main/fetch.py` (3 files).

Suites, one at a time, all pass: media-export 20, eval-sync 4, interaction-publication 20, keyboard-connection 4, pinch-wheel 4, scroll-gesture 8, async-pointer 9, keymap 26, outline 2, hover-publication-order 8, engagement-pointer 13, multi-touch 4, marquee-abort 5, marquee-frame 3, gesture-bar 6, World3dHost component 25, and every World3dHost `*.test.ts` (bun).

Three of these runs first ended without running a test (tooling: stale pinned partition, promotion in flight, no memory for publication; blocker `g1-m15-342`) and passed on rerun. The World3dHost component suite was also stopped once by the memory guard at 4.2 GB.

Registered in the React vitest config: hover-publication-order, NodeGraph keymap, NodeGraph outline.

Box selection of vertices, edges and faces:

- No published version of the three functions exists (head of both `🎯️marquee-and-bridges` files equals the live content; no stored blob defines them), so they were written from the tests.
- `authored-edge`: the test was right. A mesh that declares `componentReferences` and has no `componentSource` names its components by those labels; `solid.edge.0` is the positional form for meshes without them.
- A marquee over such meshes now selects across all objects, without an active object, and highlights every hit in the preview and after commit. Analytic (`componentSource`) and positional meshes keep the active-object behaviour.
- Also fixed: the component marquee ignored scale and rotation; a window (full) selection took a face or edge when only one of its triangles or segments was inside; a lasso closed back at its start was treated as a click.
- One test fix: `authored-face` passed `"subtract"`, which is not a `MergeMode`.
- Type check of the 16 touched files: 0 diagnostics.

Browser check still to do: in a 3D window whose meshes carry authored component references, select faces, drag a rectangle over two solids; both highlight and stay highlighted. I did not find which editor window currently publishes such a scene (CAD geometry builds the references; no CAD window that sends them to the host was located).

Typegen (needs cargo, not run): `repo run @semio-tech/framework-os-shell-rs:typegen`, `repo run @semio-tech/framework-os-mcp-rs:schema-mirror`.

Broader 3D engine suites: `🌍️world3d-picking-and-previews` 19 pass. `🖱️world3d-interaction` 37 pass, 1 fails: "debounces a completed orbit gesture" expects `setCamera` within 360 ms (`cameraDebounceMs` 120 in `🌐️World3dHost/🧪️tests/🧫️fixtures/🖱️pointer-gestures.json`), but the host waits `CAMERA_SYNC_DEBOUNCE_MS` = 800 from `📐️Canvas2dHost/🟢️shared/🟦️.tsx`. Both files equal their published head of 2026-12-19/20; not caused by this work and not changed. To decide: give the 3D host its own 120 ms, or move the fixture to 800.

## Camera commit: 120 ms, on release, ahead of the next action

Supersedes the failing `world3d-interaction` test above.

History: the delay was 120 ms (shared fixture and native wgpu schedule) until commit `2dab52f85178` of 2026-12-09 raised it to 800 ms (`GET-FEM-PLUGIN-WORKING-END-TO-END/fem-camera-latency-2026-12-09.md`): one `setCamera` cost the FEM guest 26 (3D) to 97 (2D) turns, and with slow moves (over 100 ms apart) the commit landed inside a drag. It did not protect storage. The fixtures were never changed. The journals start later and add nothing.

What depends on the committed camera in the BIM guest: pointer hit tests and snapping (`🧵️gestures` turns pixels into model points with `viewport`/`camera` in plan, section, sheet and world), pick and preview tolerance (`1/zoom`, marker tolerance `8/zoom`), and saved issue viewpoints (`🤝️coordinate`). No level of detail or section box is derived from it in the guest.

Now, one schedule for 2D and 3D (`createCameraCommitV1` in `📐️Canvas2dHost/🟢️shared`):
- while a pointer presses the surface nothing is sent; release sends at once;
- wheel and keys: 120 ms after the last input;
- a pending camera is sent before the next action of that surface, the next pointer press anywhere and the next non-repeating key.

Law: `📐️Canvas2dHost/🧪️tests/🧫️fixtures/🎥️camera-commit.json` with `🧪️tests/🎥️camera-commit` (registered); the 500 ms assertion in `camera-paint-count` is gone. One `input-contract` expectation now includes the `setCamera` that precedes a click after a pan.

Not split: `setCamera` is one command that writes window config and presence, so a slow storage lane needs a guest change. A wheel turned in pauses over 120 ms now commits (and persists) per pause; the FEM guest cost per commit has not been re-measured.

`awaitCameraPublication` (`📷️camera-owner`) has no caller outside tests; only the 2D host registers with it.

### Camera commit: suite results (2026-12-22, one suite per run)

| Suite | Result |
| --- | --- |
| Canvas2dHost camera-commit | 9 pass |
| camera-paint-count | 3 pass |
| input-contract | 41 pass |
| world3d-interaction | 38 pass |
| World3dHost component | 25 pass |
| camera-dispatch-idempotence | 5 pass |
| canvas-board-hosts | 26 pass |

`canvas-board-hosts` first failed two server-render tests that had nothing to do with the camera: `GestureBarV1` passed no server snapshot to `useSyncExternalStore` (fixed in `🎛️gesture-bar/🟦️.tsx`). The next run could not import `🧰️framework/🔨️modules/🛂️manifest/🍔️menu-bar/🟦️.ts`: the module was missing from the live tree and was placed from the replica store (5 files, `scratchpad/main/fetch.py`).

The camera type check (7 files, 0 diagnostics) ran before the last edits to the camera-commit and input-contract tests and before the gesture-bar fix.

### Camera suites after the 11:54-12:21 overwrite was restored (about 15:00)

camera-commit 9, camera-paint-count 3, canvas-board-hosts 26, World3dHost component 25, hover-publication-order 8, camera-dispatch-idempotence 5, world3d-interaction 38: all pass. input-contract: 41 pass, 1 fail (`right-button-gesture`: `🗂️layers-session` holds a right press back unless the surface declares `secondaryPresses`, while `🧭️canvas2d-camera-gestures` still expects down, move and up; host-input's area, not the camera change). The overwrite had also removed the camera-commit and hover-publication-order entries from the React vitest config; both are registered again. No type check since.
