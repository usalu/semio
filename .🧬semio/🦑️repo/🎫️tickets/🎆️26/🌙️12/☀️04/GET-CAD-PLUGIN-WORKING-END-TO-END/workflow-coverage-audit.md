# CAD workflow and product coverage audit

## Scope

Initial phase: read-only review of the CAD app manifest, engine fixtures, and production/browser records on 2026-12-26. Follow-on scope: at the parent coordinator’s direction, this agent later implemented annotation and construction-plane layer-lock enforcement in the command handlers and selected inspector, added a fixture-backed regression case, and corrected the browser harness’s current action-line and overlay assumptions. Those implementation and harness edits followed the audit and are documented separately below; they were not part of the initial read-only review.

## Findings

1. **Production evidence is stronger than the initial audit.** `production/status.md` records a shipped v19 candidate with `accept-v19` passing 10/10 on the preceding build and live browser smoke/restart/band checks on v19u, plus a long 1,001-step undo/redo session and real geometry import/reopen observations. This establishes meaningful real-browser coverage. Keep the verdict tied to the exact candidate and reported test session: the log also records intermittent high-scale command traps, full-copy import failing at 500 objects, slow reopen, silent storage failure in earlier probes, and known responsiveness limits. Re-run the acceptance matrix on the exact build being staged and make the expected high-scale limits and failure messaging explicit.

2. **Preview checks need stronger identity and visibility assertions.** `📓️demo-acceptance.md` documents that the preview count included prompt text and cursor points, pick acknowledgement could be observed before the click dispatch, and instance/mesh counts did not identify what changed. Use post-dispatch engagement state, rendered geometric preview roles, visible nonzero viewport bounds, stable object identity, and undo of that identity. The browser acceptance should fail when a pane is mounted but hidden or the intended preview is absent.

3. **Interchange and persistence claims need a format matrix.** The app manifest exposes `loadRawRequest`, `saveCurrent`, `saveSelected`, and `saveInPlay` (`✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧭️app-manifest/🦀️.rs`, around lines 210–275). `📓️spatial-export-audit.md` reports addressed-model export refusal and child data loss for non-bundled imported children. Resolve those observations against the current source and candidate. Verify import, save, reopen, selection export, and cancellation/error recovery for each format the chooser advertises.

4. **Accessibility remains unproven at the browser boundary.** Engine fixtures exercise pointer and selection semantics, but the reviewed production acceptance records do not establish keyboard-only creation/selection/transform, screen-reader names, focus restoration, or reduced-motion behavior. Add those checks to the candidate’s browser matrix, including localized English/German shell actions and visible progress, cancellation, and refusal states for long import jobs.

## Release decision input

The CAD plugin has substantial implementation, interaction-fixture, and real-browser evidence. Final readiness depends on a current exact-candidate run, clarity about the recorded scale limits and data-preservation edges, and browser-level accessibility coverage.


## Annotation and construction plane locking validation

The regression filter `semio-s-artifact-cad-cad-editor::cad_editor_commands_engagement::visibility_and_clipboard::layer_locks_make_annotations_and_construction_planes_read_only` was submitted through `repo test-rust`. The owning `commands-engagement` integration suite was also submitted through `repo test-file`. Both calls timed out at the MCP 300-second tool-call limit without returning a test result; this is inconclusive, not a pass or test failure. The worker snapshot attempt using the unit-file-only route was discarded because it omitted the editor root and reported the path missing. No browser preview changes were made.

## Independent layer-lock fixture oracle

Ran the fixture’s `layerLocks` payload through an in-memory SQLite oracle independent of the Rust command test. The oracle checks the five annotation and plane edit requests against their locked source layer and confirms both reassignment targets are unlocked.

Command: `python3 .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️04/GET-CAD-PLUGIN-WORKING-END-TO-END/layer-lock-sqlite-oracle.py`

Result: `SQLite oracle: blocked 5/5 edits on locked source layers; both reassignment targets are unlocked.`

## Browser release and remaining workflow coverage

### Evidence for release `3c5f0a81d422`

`production-readiness-dec26.md` identifies the packed release at `/Users/ueli/.sbc/site-v192r`. The exact packed candidate passed a large edit stress run (415 objects, then 830 and 1,660; reload retained all 1,660 unique IDs) and strict acceptance (9/9 cases). The installed Pages checkout matched the tested package by SHA-256. Fresh installed-checkout runs opened a 15-object document, verified transient preview cancellation, commit/undo/redo/reload IDs, imported JSON and STEP, and checked a cancelled file choice. The report also records bilingual search, archive recovery controls, import progress, and 500/1,000-object JSON copies. These are strong release-specific workflow results.

### Numeric parameter entry while modeling

The current CAD tools acceptance document is dated 2026-12-22 and explicitly says no browser code was run. Its dry-run checks catalog and simulator plans only. Other authored numeric fields without user-facing keys require typing the internal event name. The exact release’s nine-case strict acceptance and installed-checkout import run do not establish the 63-tool authoring flow or these numeric transitions.

Reproducible check on the exact packaged release: serve `/Users/ueli/.sbc/site-v192r` locally, then run `repo tools exec bun -- <ticket>/production/numeric-line-sphere-run.mjs 'http://127.0.0.1:18743/?plugin=cad&role=editor&example=default'`. This targeted run used a fresh editor per shape, the existing `anchorDrawing` path, actual viewport pointer picks, and real keyboard input. On `3c5f0a81d422`, line advanced after its first pick; `n`, `37`, Enter produced a `37.0°` locked-angle annotation and the line committed with nonempty geometry. Sphere advanced after its first pick; `d`, `2.75`, Enter left it at the radius step with the text still in the active input, and only the later pointer pick committed the sphere. The run is recorded as `20261226T154655391Z-31458-hg9tpf`; it had no console/page errors. `newDocument()` left the 15-object house example as the baseline, so the script verified newly added identities relative to that baseline. This confirms a release-level sphere diameter workflow failure while the line numeric path works.

Current shared-source inspection finds the guard-safe path already present: `keyed_transitions` includes payload-bearing `set.*` keys without evaluating their payload-dependent guards; selecting one marks the offered numeric value; the subsequent numeric event is dispatched with a value and still passes the authored guard. The neutral `typed-values` fixture includes `solid.sphere` / `radius` / `set.diameter` / `d`, and its unit case checks that `d 2` resolves, that the value is markable, and that bare numeric entry routes to the marked event. This supports discovery and arming in source, but does not explain the exact-release browser discrepancy; no source regression or source fix is claimed from the old packaged release alone. Do not loosen `typedDiameterValid`.

The fixture-backed test was strengthened so every key declared in `typed-values` must be discovered by `keyed_transitions`; the former test silently skipped an authored key when discovery missed it. A focused Rust unit case now asserts sphere `d` discovery, marking, bare numeric routing, refusal of diameter `0.02` while the state remains open, and successful transition with diameter `2.75` to radius `1.375`. No Rust build was started.

Independent oracle command: `repo tools exec python3 -- <ticket>/sphere-diameter-fixture-oracle.py`.

Result: `Sphere fixture oracle: d discovers set.diameter; typedDiameterValid remains >= 0.04; 0.02 is refused and 2.75 is accepted.` Run ID: `20261226T155639867Z-52967-6bhjgw`.

The packed release’s authored sphere JSON compares byte-for-byte equal to the current source asset; it contains the same `set.diameter`, `key: d`, and `typedDiameterValid` guard. The exact runtime keyboard path is compiled into the release WASM, so this read-only comparison cannot establish whether the packed engine uses the current shared-source `keyed_transitions` behavior. The current source route is: `keyed_transitions` → window possible-select action → `apply_engagement_transition(set.*)` value mark → `parse_repl_line_for` numeric event → guarded `apply_event`. The release reproduction remains the direct evidence that this path fails in that build.

## Current Pages input-route isolation

Served the disposable Pages candidate `/Users/ueli/.sbc/nver2-dec26` (`r/9147b8944918`) read-only on port `18744`; stopped it after the run. Fresh editor and first sphere center pick succeeded.

- Inline action text `d 2.75` followed by Enter submitted successfully and created one new sphere object.
- A separate physical `d` key, then `2.75`, then Enter left the interaction at radius with `2.75` still in the input and created no object.
- A pointer click on the visible `Diameter: —` row timed out because the pane-host `<div tabindex="0">` intercepted pointer hits. A separate Window fix for that pointer access is owned by the parallel worker.

The actual hosted descriptor route is the OS host’s `windowEngagementToSearchSpec`: it maps `WindowEngagement.possibleEngagements[].shortcut` directly to `SearchSpec.possibles[].shortcut`, then `Window` calls `routeEngagementKey` in document capture and dispatches the row action. This route is separate from CAD renderer `buildInteractionReplSearch`; the current packed asset scan found no `engagement-possible-transition-` renderer mapper string, so the one-line renderer mapper experiment was removed. Source inspection alone does not explain the browser mismatch. A focused browser trace that records value-row `aria-pressed`/`data-state` plus window/document keydown phases is staged in `production/sphere-input-route-isolation.mjs`; it was queued behind machine memory admission and cancelled to make room for the parallel release-browser request. No source runtime fix is claimed pending that event/mark/submit trace.

### Additional distinct workflow gap: material and datum lifecycle

The current browser-witness audit in `📓️demo-acceptance.md` says the journey does not exercise material or datum creation/editing, and does not verify a specific history transaction for property edits. The release report’s nine-case suite covers edits, undo/redo, imports, recovery, and scale, but reports no material or datum workflow. This is a coverage gap, not evidence that these features fail.

Reproducible check on the exact packaged release: create a material, assign it to a scene object, edit its properties, create a datum/construction plane and rename or reassign it; verify each change in the inspector and scene, undo and redo each committed change, then reload and compare the saved object, material and datum identities and properties. Record the browser result and exact packaged directory. This exercises an important document-authoring path absent from the reported release matrix.

## Exact-release Chrome follow-up

Served the preserved `/Users/ueli/.sbc/site-v192r` candidate from temporary `127.0.0.1:18743`; the loaded assets identify release `3c5f0a81d422`. The temporary server was stopped after the run. No installed checkout files were changed. The registered Bun/Playwright harness launched headless Chrome 158.0.8127.89.

The first attempt exposed stale harness assumptions before exercising CAD: it required action-line placeholders `Action`/`Aktion` while the loaded release rendered `Key, value or command …` / `Taste, Wert oder Befehl …`, and its overlay fold used stale locator indices. Both harness issues were corrected. A third harness assumption required a `canvas` hit even though the projected point hit `div[data-slot="window-dead-line-scroll"]` inside the correct building surface. The reachability check now verifies the owning surface; the snap-marker page-control assertion remains in place and passed in English and German.

Targeted command: `repo tools exec bun -- <ticket>/cad-tools-acceptance.mjs --origin 'http://127.0.0.1:18743/?plugin=cad&role=editor&example=default' --phases tools,runs --only line --only sphere --locales en,de --channel chrome`.

Observed: both locales loaded and passed focus/camera/projection control. `curve.line` and `solid.sphere` started by key and passed the tool prompt/key checks in both locales. The full line and sphere runs failed in both locales before numeric entry: line stayed at “Click or drag from the start point” instead of advancing to end-of-line; sphere stayed at “Click or drag from the center of the sphere” instead of advancing to radius. Both produced invalid/null geometry bounds; undo restored the mutation. The browser reported zero console, page, or failed-request errors. The test did not reach line-angle `n` or sphere-diameter `d`, so numeric-key arming remains untested. The failure is an observed authoring workflow problem, with root cause still ambiguous between event routing and harness point delivery: the tested target belongs to the building surface but is the `window-dead-line-scroll` wrapper. No product fix was made.

Material creation/assignment/editing and datum creation/editing were not exercised in this bounded run. They remain unverified on this exact release; no failure is claimed for those workflows.
## Submitted REPL value ownership and regression

The host `windowEngagementToSearchSpec` already includes the exact action-line string in `engagementSubmit`. CAD owns that action's typed contract in `commands/engagement::EngagementSubmit`; its DSL record now carries `value: Option<String>`. `command-from-action` maps `value` without defaulting, so omitted and explicit empty inputs remain distinct. The handler copies `Some(value)` into the window transient immediately before the existing submit parser runs. Omitted values keep the transient draft for programmatic confirmation.

The regression starts `solid.sphere`, places its center, seeds stale draft `n`, and submits `d 2.75` through `engagementSubmit`. It checks omitted versus explicit empty payload decoding, sphere finalization, and emitted artifact geometry. The shared language-neutral fixture records sphere typology, radius 1.375, and extent `[2.75, 2.75, 2.75]`; the independent Python oracle recomputes these dimensions and retains the authored minimum-diameter guard check.

Validation: `repo tools exec --light python3 -- .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️04/GET-CAD-PLUGIN-WORKING-END-TO-END/sphere-diameter-fixture-oracle.py` passed. A `repo test-file --dry-run --level=quick` on `✏️editor/🧪️tests/🧩️suites/🪢️commands-engagement/🦀️.rs` resolves to the owning `cad_editor_commands_engagement` integration suite, which includes this unit source. The Rust suite has not been run; no guest build was started.


## Declarative CAD extensions and production activation gate (2026-12-28)

The four components named in the prior native pack omission are real extension components, not only model assets. Their descriptors are under `cad/🧩️extensions/*/🧩️component/🔣️.json`, identify `role: extension`, declare `execution: declarative`, depend on core plugin `cad`, and contribute `cad.computer` metadata for module IDs `spatial-shape`, `aec-building`, `aec-building-energy`, and `aec-building-structure`. Each has a separate Rust cdylib entry via `extension_exports!(..., bundle)` and package targets, so omitting those package artifacts removes independently installable extension components from that packed output.

The corresponding TS modules are executable registrations, not just declarative metadata. Their `register()` functions register shape geometry stats/volume property, AEC building STEP import profile, energy demand and heated-volume computers/import profile, and structure stability plus the `from_building` transformation/import profiles. Their focused TS unit suites cover those computations and the structure transformation. CAD’s authored runtime also statically imports all four modules, maps their IDs to those registrations, declares all four in `shippedCadComputerContributionsJson()`, and `bootstrapCadModules()` loads model-definition globs and syncs those contributions. Runtime unit tests assert shape/energy catalog scoping and registration.

I found no non-test call site for `bootstrapCadModules()` or `syncCadComputerContributions()` in current CAD or framework TypeScript. The only callers found are the runtime test and its engine test dependencies. This leaves an activation boundary unresolved: current source contains both the extension implementation and an explicit fallback activation plan, but this audit does not prove that the shipped CAD browser calls the bootstrap or that the separately packaged component store installs the omitted extension modules. The omission in the native pack log alone therefore does not prove the user-facing module is unavailable, but the absence of a production bootstrap call means the embedded fallback path needs an exact caller or browser witness.

Small exact-candidate browser gate: open a fresh CAD editor and, for each module, select or load a fixture that targets its model-definition ID. Verify a visible extension-specific output and inspect the action result: shape geometry/volume property on a solid-backed shape; AEC building layer-to-typology mapping on STEP import; energy demand and heated-volume result on a building-energy model; structure stability result and the `from_building` transformation on building geometry. Save and reload at least the transformed structure case. Record which module contribution came from the packaged host and whether the model-definition selector/activation is user-reachable. No existing ticket production browser driver names these extension module IDs, so none of the earlier generic CAD round trips is an activation proof.


## Exact Pages extension activation gate

Current Pages is release `9069a1f237f0` at `/Users/ueli/Documents/cad.semio-tech.com`. It serves the core CAD component at `/r/9069a1f237f0/🔌️plugin-modules/📐️cad`, but has no `🧩️extension-modules` tree for the four declared CAD extensions. The exact candidate-local Playwright driver `production/cad-extension-runtime-gate.mjs` requests each expected extension descriptor and JS entry from the release URL, records automatic browser requests, then makes a trusted click in the Shape viewport and checks selection. On Pages it returned 404 for all four descriptors and entries and recorded no extension module requests. The ordinary app still loaded with zero errors before the expected missing-route fetches; it showed Shape 15, Building 15, Energy 0, Structure Classic 6 objects and the click selected `object-house-shape-15`.

The four implementation suites already declare observable outputs:
- Spatial Shape: `spatial-shape/🧪️tests/🧪️semio-tech-cad-js-module-spatial-shape/🟦️.ts` checks `spatial.shape.geometry` and the solid-backed `spatial.shape.volume` property.
- AEC Building: `aec-building/🧪️tests/🧪️semio-tech-cad-js-module-aec-building/🟦️.ts` checks STEP layer names map to building typologies.
- Building Energy: `aec-building-energy/🧪️tests/🧪️semio-tech-cad-js-module-aec-building-energy/🟦️.ts` checks finite `energy.demand` stats; the suite’s property path computes `energy.heatedvolume`.
- Building Structure: `aec-building-structure/🧪️tests/🧪️semio-tech-cad-js-module-aec-building-structure/🟦️.ts` checks finite `structure.stability` stats and applies the `from_building` transformation.

For the private live-candidate harness, `production/boot-live.sh cargo <component...>` picks components from `ALL` (when no IDs are passed, `COMPONENTS` defaults to just `cad`). Each extension maps to its component crate in `boot-live.ts::COMPONENTS`; `cargoArguments(id)` supplies the profile selectors with target `wasm32-wasip2`, producer `artifact`, operation `build`, and composition equal to that crate. Component Rust package names are:
`semio-s-plugin-cad-aec-building-component`,
`semio-s-plugin-cad-aec-energy-component`,
`semio-s-plugin-cad-aec-structure-component`, and
`semio-s-plugin-cad-spatial-shape-component`.
The corresponding wasm output is `$ROOT_DIR/t/wasm32-wasip2/prototype/<crate-with-underscores>.wasm`. The `modules` step materializes each wasm under `$BOOT_INSTANCE/modules/<directory>`; `catalog` then runs activation. Activation copies extension rows (`extends: cad`) to `$BOOT_INSTANCE/extensions/<directory>`, adds install metadata whose module URL is `/🧩️extension-modules/<directory>/<component-entry>.js`, and publishes `$BOOT_INSTANCE/activation` from only modules that contain `🌉️bridge.js`. Those are the exact inputs the final packed-candidate gate must include.

Strict final command (pass the URL served from the newly packed candidate):

```sh
CAD_REQUIRE_EXTENSIONS=1 CAD_REQUIRE_EXTENSION_AUTOLOAD=1 repo tools exec --light bun -- .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️04/GET-CAD-PLUGIN-WORKING-END-TO-END/production/cad-extension-runtime-gate.mjs 'http://127.0.0.1:PORT/?plugin=cad&role=editor&example=default'
```

The strict mode requires all four descriptors with matching `cad.computer` module IDs, all four browser module entries, automatic module requests on editor startup, and a real selected object. Follow that route gate with the named extension-specific UI checks above; the baseline does not provide those computations or their browser trigger evidence.
