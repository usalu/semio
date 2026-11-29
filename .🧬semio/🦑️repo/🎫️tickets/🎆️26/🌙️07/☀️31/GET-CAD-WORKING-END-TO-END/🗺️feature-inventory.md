# Feature Inventory: cad plugin

Read-only inventory of `✏️s/🔌️plugins/📐️cad` built from source. No code was changed and no tests were run. "Existing test" means a test file exists for the feature; it does not mean the test passes.

## Scope and method

- Plugin root: `P = ✏️s/🔌️plugins/📐️cad` (paths below are relative to `P`).
- Index of all 1041 files: `🗑️generated/cad-files.txt` in this ticket.
- Standards subset abbreviation: `S = 🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/`. Editor is `S/✏️editor/`, viewer `S/👁️viewer/`, io `S/🚪️io/`, schema `S/🧬️schema/`, examples `S/📚️examples/`.
- Method: directory and file listing, targeted grep, four read-only sub-inventories (engine/bridge, editor, viewer/io/schema/examples, localization), then spot checks of cited paths and stub markers.
- Not covered in depth: the external kernel package `@semio-tech/s-spatial-kernel-ts` and the framework `🧰️framework` (both outside `P`), so kernel rows are surface only. Line numbers come from the sub-inventories and were spot-checked, not re-verified line by line.

### Counts

| Area | Files |
|---|---|
| Total files in P | 1041 |
| Standards subset (`S`) | 909 (412 json, 238 rs, 103 ts, 22 tsx, 36 md, rest grammars/protos/graphql) |
| Extensions (`🧩️extensions`) | 92 |
| Engine (`⚙️engine`) | 9 |
| Bridge (`🏭️bridge`) | 4 |
| Commands root (`🎮️commands`) | 1 (`.empty.md`) |
| `.empty.md` placeholder owners in P | 36 |
| `todo!` / `unimplemented!` / `TODO` / `FIXME` in rs/ts/tsx | 0 |

## Feature inventory

Columns: id | where (file:line) | trigger | expected result | existing test.

### A. Core engine (`⚙️engine`, `🗿️artifacts/📐️cad/📦️packages/🟦️typescript`)

| id | where | trigger | expected result | test |
|---|---|---|---|---|
| engine.construction.box-from-points | `⚙️engine/🏗️construction/🟦️.ts:37` | kernel command for box-like commits (see section C) | axis-aligned box from two diagonal points; zero plan dimension replaced by thickness | none |
| engine.construction.linear-prism | `⚙️engine/🏗️construction/🟦️.ts:18` | kernel command for wall-like commits | horizontal footprint extruded by height; throws on zero length or non-horizontal points | none (fixture only) |
| engine.construction.prism-from-curve | `⚙️engine/🏗️construction/🟦️.ts:47` | kernel command for `FromCurveAndHeight` commits; takes `model`, `wireId`, `height` | extrudes wire along +Z | none |
| engine.construction.validation | `⚙️engine/🏗️construction/🟦️.ts:6,11` | internal to the three constructors | rejects non-finite or wrong-length points, non-positive dimensions | none |
| engine.construction.fixture | `⚙️engine/🏗️construction/🧪️tests/🧫️fixtures/🧱️linear-prism/🔣️.json` | data only | 3 positive and 3 refusal cases | none; no runner reads it (orphan) |
| engine.kernel.barrel | `⚙️engine/🫀️kernel/🟦️.ts:1-40` | package import `@semio-tech/cad-engine-ts/kernel` | re-exports geometry hashing, Model, ModelSpace, typology, attribute/property/stat registries, interaction-spec, definition catalog, transformation, selection, paths/expressions, `SemioBrepKernel` from the external kernel package | none in P |
| engine.kernel.registry-extra | `⚙️engine/📦️packages/🟦️typescript/🫀️kernel/🟦️.ts:2-3` | package import | adds `registerSpatialKernelCommand`, `spatialKernelCommandFor`, `EMPTY_MODEL_DIFF`, `isEmptyModelDiff`, `registerImportProfile` | none |
| engine.brep.* | `⚙️engine/🧱️brepjs/🟦️.ts:37-256` | direct TS call | thin wrappers over `brepjs`: init (`:37-47`), primitives box/cone/cylinder/sphere (`:52-232`), curves (`:56-236`), wires/faces/vertices (`:100-256`), boolean cut/intersect/fuseAll (`:84-208`), sweep/extrude/loft/thicken (`:92-116`), heal/offset/sew (`:108-216`), translate/rotate/scale/mirror (`:120-228`), measure area/distance/length/volume/bounds (`:168-200`), validity and topology (`:132-156`), mesh and buffer export (`:192-244`) | none in P |
| engine.registry.import-profile | `⚙️engine/📔️registry/🟦️.ts:17-33` | owners call `registerImportProfile(modelDefinitionId, profile)` | stores STEP layer-to-typology profile; `importProfileFor` returns it or null | none |
| engine.registry.step-layer-typology | `⚙️engine/📔️registry/🟦️.ts:38-65` | STEP import (importer outside P) | maps `domain::layer` or layer name to typology, else `fallbackTypology`; returns `""` when no profile (`:51`) | none |
| engine.registry.import-profile.options | `⚙️engine/📔️registry/🟦️.ts:17-23` | register time | `preferPresentationLayers`, `presentationGeometry`, `namespacedDomain` | none; no reader in file (unclear) |
| engine.package.exports | `⚙️engine/📦️packages/🟦️typescript/package.json:5-9` | import | subpaths `brepjs`, `kernel`, `registry` | none |
| engine.interpreter (Rust) | `S/🕹️interaction` (see section F) | any `spatial.interaction` JSON | generic statechart interpreter, `CommitOutcome` (Objects/Move/Copy/Rotate/Scale/Unsupported) | `S/✏️editor/⚙️engine/🕹️interaction/🧪️tests/🔬️unit/🦀️.rs` |

Note: `⚙️engine/🟦️.ts` root entries (`⚙️engine/🟦️`) are not separate features; engine code for the editor lives under `S/✏️editor/⚙️engine/`.

### B. Bridge, commands root, artifact aggregator

| id | where | trigger | expected result | test |
|---|---|---|---|---|
| bridge.list-mutations.script | `🏭️bridge/📜️script.ts:29-34` | `bun 📜️script.ts list-mutations <artifact> <standard> <subset> [<surface>]` | delegates to `runRepositoryMutationBridgeScriptV1`, prints RuntimeMutationInventory | none in P (consumed by repo `test inventory`) |
| bridge.list-mutations.binary | `🏭️bridge/🦀️.rs:34-79` | Cargo bin `semio-cad-mutation-bridge` (`🏭️bridge/Cargo.toml:13-15`) | JSON inventory: schema `semio.repository-test.runtime-inventory/v2`, `bridgeVersion: 1`, `mutations[]` | none |
| bridge.coordinate-table | `🏭️bridge/🦀️.rs:27-29` | single tuple `s.cad.cad / 1 / any` | answers only this coordinate, document level | none |
| bridge.surface-refusal | `🏭️bridge/🦀️.rs:44-47` | any call with a surface argument | exit 2 (does not answer) | none |
| bridge.usage-refusal | `🏭️bridge/🦀️.rs:39-42` | wrong argument count | usage message, exit 2 | none |
| bridge.dedupe | `🏭️bridge/🦀️.rs:52-56` | aggregate walk | each semantic kind once | none |
| commands.root | `🎮️commands/📌️.empty.md:3` | n/a | declares no commands | n/a |
| artifact.cad.definition | `🗿️artifacts/📐️cad/🦀️.rs:79-109` | plugin assembly | 13 capability rows: standard v1, schema, inference, composers (native, json), grammars (document, op, diff, pack, spr), codec document v1, localization en/de | none |
| artifact.cad.declaration | `🗿️artifacts/📐️cad/🦀️.rs:111-119` | plugin assembly | declaration with schema, inferences, composers, languages, `EditorApp<CadPlayApp>` codec | none |
| artifact.cad.languages | `🗿️artifacts/📐️cad/🦀️.rs:17-75` | via declaration | languages `cad.document` (ext `cad`), `cad.op`, `cad.diff`, `cad.pack`, `cad.spr` | none |
| artifact.cad.schema-descriptor | `🗿️artifacts/📐️cad/🦀️.rs:123-130` | via declaration | schema `s.cad.cad` from facet leaves | none |
| artifact.cad.host.new-store | `🗿️artifacts/📐️cad/🔨️modules/🏠️host/🧰️owned/🦀️.rs:16` | standalone store creation | store with exact owner catalog installed | none |
| artifact.cad.host.close | `…/🧰️owned/🦀️.rs:33,55-61` | drop | bounded close loop unless unwinding | none |
| pkg.cargo-workspace | `🗿️artifacts/📐️cad/Cargo.toml:3-50` | cargo | about 40 members; excludes `bridge`, `guest`, `oracles` | n/a |
| pkg.rust.project-targets | `🗿️artifacts/📐️cad/📦️packages/🦀️rust/📋️project.json` | `repo run` | build, check, test, canonical-architecture, snapshot-sqlite, verify-* targets | n/a |
| artifact.tests.activation | `🗿️artifacts/📐️cad/🧪️tests/🚀️activation/🦀️.rs:6`, `🟦️.ts:5` | `cargo test`, `bun test` | asserts corpus kinds, relay surface parse, editor role | this is the test (both languages) |
| artifact.tests.verify-runner | `🗿️artifacts/📐️cad/🧪️tests/🔬️rust-package-commands/🟦️.ts:15-50` | `repo ./📜️script.ts verify <segment>` | segments: activation-source, reference-owner-syntax, owned-target, snapshot-sqlite-source, cad-document-contract | n/a (runner) |

### C. Extensions (`🧩️extensions`, four packages)

Each extension has `🟦️.ts register()` or `🦀️.rs` registration, a `🧩️component/` (descriptor `🛂️.descriptor.semio`, manifest `🔣️.json`), and `🧪️tests/`.

| id | where | trigger | expected result | test |
|---|---|---|---|---|
| ext.aec-building.commands | `🧩️extensions/🏢️aec-building/🟦️.ts:42-51` | `register()` | 9 kernel command bindings for `building.building.place{Ceiling,Column,Door,Foundation,Roof,Slab,Stair,Window}From2PointsAndHeight` to `constructBoxFromPoints`, and `placeWall...` to `constructLinearPrism` | `🧩️extensions/🏢️aec-building/🧪️tests/🧪️semio-tech-cad-js-module-aec-building/🟦️.ts` (coverage per action not checked) |
| ext.aec-building.import-profile | `…/🏢️aec-building/🟦️.ts:53` | register | STEP layer map: beam, ceiling, column, door, foundation, railing, roof, slab, stair, wall, window (plural forms too); fallback `building.building.slab` | same as above |
| ext.aec-building.create-building-storey | `🧩️extensions/🏢️aec-building/🧬️schema/🧬️mutations/🏢️create-building-storey/🦀️.rs:22-47` | host mutation `create-building-storey` (`storeyId`, `levelIndex`, `storeyName`) | adds a building storey to the document | `…/create-building-storey/🧪️tests/🔬️unit/🦀️.rs` |
| ext.aec-building.structure-summary | `…/🏢️aec-building/🧬️schema/📤️building-structure-summary.json` | inference `s.cad-extension-aec-building.building-structure-summary` | `{buildingModelPresent, storeyCount}` | none in P |
| ext.aec-building-structure.commands | `🧩️extensions/🏛️aec-building-structure/🟦️.ts:107-120` | register | 12 bindings for `structure.{linefem,solidfem,surfacefem,structure}` `From2PointsAndHeight` (box or linear prism) and `FromCurveAndHeight` (`constructPrismFromCurve`) incl. reinforced concrete column, slab, internal and external walls | `…/🏛️aec-building-structure/🧪️tests/🧪️semio-tech-cad-js-module-aec-building-structure/🟦️.ts` |
| ext.aec-building-structure.import-profile | `…/🏛️aec-building-structure/🟦️.ts:96` | register | STEP profile | same |
| ext.aec-building-energy.commands | `🧩️extensions/🔥️aec-building-energy/🟦️.ts:67-74` | register | bindings for `energy.energy.construct{ExternalWall,Hull,Roof,Windows}From{2PointsAndHeight,CurveAndHeight}` | `…/🔥️aec-building-energy/🧪️tests/🧪️semio-tech-cad-js-module-aec-building-energy/🟦️.ts` |
| ext.aec-building-energy.import-profile | `…/🔥️aec-building-energy/🟦️.ts:78` | register | STEP profile | same |
| ext.aec-building-energy.property-and-stat | `…/🔥️aec-building-energy/🟦️.ts:6` | register | registers property computer and stat computer; face/solid ref collection | `…/🧪️tests/🔬️unit/🦀️.rs` (Rust) |
| ext.spatial-shape | `🧩️extensions/📐️spatial-shape/🟦️.ts` and `…/🧪️tests/🧪️semio-tech-cad-js-module-spatial-shape/🟦️.ts` | register | spatial shape model definition; no commands in the TS file read in this pass | `…/🧪️tests/🔬️unit/🦀️.rs` |

Note: the extensions bind only the commit actions listed above. Other interaction commit ids (for example `primitive.*`, `box.*`, `measure.*`) are not bound in any extension; see stub item on unbound action ids in the stubs section.

### D. Editor commands (`S/✏️editor/🎮️commands/`)

Triggered by DSL keyword from the REPL, command palette, or host. Test count = files referencing the keyword (lower bound).

| id | where | trigger | expected result | tests |
|---|---|---|---|---|
| cmd.add-node | `…/🕸️node/🦀️.rs:21` | DSL | create scene node | 3 |
| cmd.rename-node | `…/🕸️node/🦀️.rs:46` | DSL | rename node | 2 |
| cmd.set-node-selection | `…/🕸️node/🦀️.rs:69` | DSL | set node selection | 1 |
| cmd.patch-cad-play-reference | `…/🖼️reference/🦀️.rs:23` | DSL | patch per-pane reference overlay | 1 |
| cmd.set-reference-hidden | `…/🖼️reference/🦀️.rs:77` | DSL | hide reference overlay | none |
| cmd.set-reference-locked | `…/🖼️reference/🦀️.rs:98` | DSL | lock reference overlay | none |
| cmd.reference-selection | `…/🖼️reference/🦀️.rs:119` | DSL | select reference | 1 |
| cmd.reference-hover | `…/🖼️reference/🦀️.rs:151` | DSL | hover reference | 1 |
| cmd.add-object | `…/🧱️object/🦀️.rs:49` | DSL or palette commit | create object | 5 |
| cmd.patch-object | `…/🧱️object/🦀️.rs:72` | DSL | patch one object | 3 |
| cmd.patch-selection | `…/🧱️object/🦀️.rs:97` | DSL | patch multi-selection | 1 |
| cmd.delete-object | `…/🧱️object/🦀️.rs:123` | DSL; Delete or Backspace in engagement keys | delete object(s) | 2 |
| cmd.duplicate-object | `…/🧱️object/🦀️.rs:141` | DSL | duplicate object | 1 |
| cmd.engagement-submit | `…/🤝️engagement/🦀️.rs:35` | Enter in REPL input | submit line to interaction | 2 |
| cmd.engagement-input | `…/🤝️engagement/🦀️.rs:57` | typing in REPL | set interaction input | 1 |
| cmd.engagement-possible-select | `…/🤝️engagement/🦀️.rs:77` | suggestion select | pick candidate | 1 |
| cmd.engagement-repeat-last | `…/🤝️engagement/🦀️.rs:113` | REPL repeat-last | rerun last finalized interaction | 1 |
| cmd.engagement-abort | `…/🤝️engagement/🦀️.rs:138` | Escape | abort active interaction | 1 |
| cmd.world-pointer-down / move | `…/🤝️engagement/🦀️.rs:156,189` | pointer in viewport | interaction pointer event | 1 each |
| cmd.dislocate-option | `…/🧰️utility/🦀️.rs:18` | Dislocate toggle | per-pane Dislocate handle options | 1 |
| cmd.toggle-sun | `…/🌞️sun/🦀️.rs:18` | sun group in window chrome | toggle sun for window | 2 |
| cmd.sun-azimuth / elevation / intensity | `…/🌞️sun/🦀️.rs:36,57,78` | sun group | set sun parameters | 2, 1, 1 |
| cmd.import-cad-file | `…/📥️io/🦀️.rs:21` | file picker (`.dsl .spatial.dsl .spk .ops .stp .step .obj .stl .glb`) | import scene or CAD object | 2 |
| cmd.save-selected | `…/📥️io/🦀️.rs:60` | DSL | export selection as spatial JSON | 1 |
| cmd.save-in-play | `…/📥️io/🦀️.rs:77` | DSL | export modelspace as STEP, fallback spatial JSON | 1 |
| cmd.save-current | `…/📥️io/🦀️.rs:96` | DSL with optional format | export current pane solid | 1 |
| cmd.load-raw-request | `…/📥️io/🦀️.rs:120` | DSL | open file-accept request | 1 |
| cmd.contributions | `…/🧩️contribution/🦀️.rs:15` | host push | set `CadComputer` contributions | 4 |
| cmd.camera | `…/🎥️camera/🦀️.rs:21` | camera gesture or DSL | set window camera | 2 (`pane` arg discarded, see stubs) |
| cmd.projection / projection-param | `…/🎥️camera/🦀️.rs:42,78` | projection option | set projection or parameter | 2 each |
| cmd.set-active-example | `…/🗺️model-definition/🦀️.rs:17` | example picker | load bundled example; unknown id refused | 2 |
| cmd.translate / rotate / scale-selection | `…/🔄️transform/🦀️.rs:22,45,69` | gumball or DSL | rigid translate, rotate, scale | 3, 1, 2 |
| cmd.apply-transformation | `…/🔄️transform/🦀️.rs:92` | DSL | apply declarative model-definition transformation | 1 |
| cmd.set (window config) | `S/✏️editor/🎭️modes/✏️edit/🪟️windows/🎚️config/🦀️.rs:125` | window config DSL | persist window config | `…/🪟️windows/🎚️config/🧪️tests/🔬️window/🦀️.rs` |
| cmd.add-object (retained) | `S/✏️editor/🧵️retained-command-tools/➕️add-object/🦀️.rs` | retained lane | publish leaf to pane Model doc | `…/🧪️tests/🔬️unit/🧰️command-fixtures-and-retained-lanes` |
| cmd.set (app config) | `S/✏️editor/🎚️config/🦀️.rs:` (`Set Configuration`, `Set Contributions`) | app prefs | camera, sun, Dislocate, contributions | `…/🎚️config/🧪️tests/🔬️unit` |
| cmd.set-presence | `S/✏️editor/👥️presence/🦀️.rs:190` | presence update | set presence | `…/👥️presence/🧪️tests/🔬️unit` |

### E. Modes, windows, options, tools

| id | where | trigger | expected result | tests |
|---|---|---|---|---|
| mode.edit | `S/✏️editor/🎭️modes/✏️edit/🦀️.rs:65,74-88` | app mode `"edit"` | quad layout: Shape, Building, Energy, Structure Classic | `…/🧪️tests/🔬️unit/👁️view-model` |
| window.shape | `…/🪟️windows/📐️shape/` | window | `spatial.shape` viewport | rendered-scene tests |
| window.building | `…/🪟️windows/🏢️building/` | window | `aec.building` viewport | rendered-scene tests |
| window.energy | `…/🪟️windows/🔥️energy/` | window | `aec.building.energy` viewport | rendered-scene tests |
| window.structure-classic | `…/🪟️windows/🏛️structure-classic/` | window | `aec.building.structure.classic` viewport | rendered-scene tests |
| window.transient | `…/🪟️windows/🫧️transient/` | engagement state | ephemeral per-window engagement state; default label `"Idle"` | unit tests and schema fixture |
| window.config | `…/🪟️windows/🎚️config/` | persisted prefs | per-window config owner | `…/🔬️window` |
| option.sun | `…/☑️options/🌞️sun/🦀️.rs` | sun group | app-global sun controls | view-model tests |
| option.projection | `…/☑️options/🎥️projection/🦀️.rs` | projection group | orthographic and other projections | rendered-scene tests |
| option.dislocate | `…/☑️options/🕹️dislocate/🦀️.rs:31,39` | Dislocate utility active | Move and Rotate handle toggles | 2 files |
| tool.transform (gumball) | `…/🛠️tools/🧭️transform/🦀️.rs` | gumball drag on object | translate, rotate, scale per gesture, one commit | `…/🛠️tools/🧭️transform/🧪️tests/🔬️unit` |
| app.manifest | `S/✏️editor/🧭️app-manifest/🦀️.rs` | app assembly | Dislocate utility, interaction definitions | none in subset |
| app.catalog-modules | `S/✏️editor/🗂️catalog/{shape,shape-curves,shape-edits,shape-surfaces,shape-solids,building,structure,energy,fem}/🦀️.rs` | app build | embeds model-definition JSON via `include_str!` | via each module |
| panel.catalogue | `S/✏️editor/📌️panels/🛍️catalogue/🦀️.rs` | click catalogue row | one row per creatable typology | `…/🛍️catalogue/🧪️tests/🔬️unit` |
| panel.inspection | `S/✏️editor/📌️panels/🔍️inspection/🦀️.rs` | selection | field groups: ids, origin, primitives, reference width and origin, Dislocate utility | `…/🔍️inspection/🧪️tests/🔬️unit` |
| panel.artifact (document tree) | `S/✏️editor/📌️panels/🗿️artifact/🦀️.rs` | document tree | every pane's objects and primitives, references section collapsed by default | `…/🗿️artifact/🧪️tests/🔬️unit` |
| panel.artifact.references | `…/🗿️artifact/🦀️.rs:154-169` | expand references | list or "(none)" placeholder | same |

### F. Renderer, REPL, picking, interaction runtime (`S/✏️editor/⚙️engine/`)

| id | where | trigger | expected result | tests |
|---|---|---|---|---|
| repl.command-palette | `…/📺️renderer/🎛️repl/🧾️command-palette/🟦️.ts` | typing, ArrowUp/Down, Tab, Enter | suggestions from interactions and commands; Enter dispatches | `…/🧪️repluserfacingsuggestiondetail/🔤️repl-text-and-filters` |
| repl.engagement-keys | `…/🎛️repl/🤝️engagement-keys/🟦️.ts:155-247` | Escape abort, Enter submit, Tab focus numeric field, Space, Backspace/Delete delete selection | global key capture | `…/🔎️repl-engagement-and-search` |
| repl.session-lifecycle | `…/🎛️repl/🎬️session-lifecycle/🟦️.ts` | start, restart, cancel | interaction session lifecycle | none found by name |
| repl.selection-pointer | `…/🎛️repl/🎯️selection-pointer/🟦️.ts` | click, drag select | selection commit, prune, drag | `…/🎚️toggles-and-filters` |
| repl.view-state | `…/🎛️repl/📺️view-state/🟦️.ts` | chrome toggles | projection and gumball preview, toggles | `…/🎚️toggles-and-filters` |
| repl.panes | `…/📋️repl-panes/🟦️.tsx` | REPL pane | attribute, model stats, selection property panes | `…/📊️model-stats-pane` |
| repl.numeric-entry | JSON `lengthEntry` in interactions | typed number or stepper | sets numeric field, commits | `…/📦️box-length` (TS core tests) |
| repl.gumball | `…/🔖️interaction/🟦️.tsx` | gumball handle drag | translate, rotate, scale | `…/〰️nurbs-and-visibility` |
| pick.hover-isolation | `…/🧲️geometry-targets/` and `…/🎯️pick-layer/🟦️.tsx` | hover, click | hover material, isolation, pick targets | `…/🖱️hover-materials-and-isolation`, `…/🎯️ray-projection-and-picking` |
| pick.engine (Rust) | `…/⚙️engine/🧲️picking/` | pick | pick kinds, targets, visibility, reveal and merge, geometry buckets | `…/🧲️picking/🧪️tests/🔬️unit` |
| style.palette | `…/📺️renderer/🎨️style/🟦️.ts` | render | scene colour palette | `…/🎨️pick-render-and-styles` |
| engine.action-registry | `…/⚙️engine/🎬️actions/🏃️action-execution/🟦️.ts` | interaction commit | 22 built-in TS action ids (create box, anchors, transforms, measures, feature) | `…/🎬️actions/🧪️tests/...box-display-committed` |
| engine.interaction-runtime | `…/⚙️engine/🗿️artifact/🏃️interaction-runtime/🟦️.ts` | runtime | state machine | `…/🗿️artifact/🧪️tests/.../🎞️e2e` |
| engine.interaction-catalog | `…/⚙️engine/🗿️artifact/📚️interaction-catalog/🟦️.ts` | catalog load | shipped interaction registry | `…/🗂️registries` |
| engine.stately | `…/⚙️engine/🎰️stately/` | machine spec | machine spec and transitions | `…/🎰️stately/🧪️tests/` |
| engine.typology | `…/⚙️engine/🧬️typology/` | model-definition load | typology and model-definition registry | `…/🧬️typology/🧪️tests/🔬️unit` |
| engine.app-labels | `…/🗣️terminology/🦀️.rs:11,77` | labels | `app_labels!` block; `cad_labels(view_state)` | none in subset |
| engine.wasm | `…/🌉️wasm/🦀️.rs` | n/a | file is comments only; bridge removed | none |
| presence.live | `S/✏️editor/👥️presence/` | live presence | shared ephemeral state, retirement | `…/👥️presence/🧪️tests/🔬️unit` and `…/♻️retirement` |
| media.export-job | `S/✏️editor/📤️media-export-job/🦀️.rs` | import or export custody | reserved import borrows media until funded close | fixture only (`🧪️custody/fixture.json`) |
| store.preparation | `S/✏️editor/🔧️config-store-preparation/`, `🗄️artifact-store-preparation/` | mutation admission | bounded admission | none in subset |
| media.port-check | `S/✏️editor/🪟️editor-and-interaction-scope/🦀️.rs:220,249` | non-listed media port | `MediaError::NotImplemented` | none |

### G. Interaction definitions per model definition (JSON, `S/📚️examples/🖼️assets/🏗️modelDefinitions/`)

Interaction key = keyboard or palette key. Each interaction has a `…From2PointsAndHeight` or `From…` commit action, bound in the extensions in section C. Folder names in `modelDefinitions` do not always match model-definition ids (see section 7).

| model definition (folder) | typologies | interactions (key) | notes |
|---|---|---|---|
| `aec.building.structure.classic` (`🌉️aec.building`) | reinforcedconcrete column, internal wall, external wall; one-way slab | constructReinforcedConcreteColumn (r), InternalWall (r), ExternalWall (r), constructOneWayReinforcedConcreteSlab (o) | 12 actions incl. FromCurveAndHeight and FromSurface variants with no interaction |
| `aec.building.structure` (`🏛️aec.building.structure`) | none | none | attribute and stat definitions only |
| `aec.building` (`🏢️aec.building`) | ceiling, column, roof, railing, door, wall, slab, stair, window, foundation, beam | placeCeiling (c), placeColumn (u), placeRoof (r), placeDoor (d), placeWall (w), placeSlab (s), placeStair (t), placeWindow (i), placeFoundation (f), placeRailing (g), placeBeam (m) | placeRailing and placeBeam use `command.addPoint` and `curve.line` and have no own From action |
| `aec.building.structure.fem.line` (`📏️aec.building`) | lineelement | constructLineElement (l) | |
| `spatial.shape` (`📐️spatial.shape`) | 15 typologies (edit, boolean, curve, surface, solid, primitive, feature, transform, measure) | 37 interactions, e.g. box (b), sphere (h), cylinder (y), line (l), circle (c), arc (r), polyline (p), split (5), trim (t), booleanIntersection (j), booleanUnion (v), booleanDifference (g), sweep1 (w), sweep2 (q), loft (f), fillet (8), chamfer (9), join (6), explode (7), move (m), copy (x), rotate (z), scale1d (1), scale3d (3), mirror (4), distance (d), area (a), createAnchor (cr), offsetSurface (o), extrudeWire (e), extrudeCrv (0), networkSrf (k), controlPointCurve (u), interpolateCurve (i), plane (2), surface.construct (s) | action families `box.*`, `command.*`, `transform.*`, `measure.*`, `feature.*`, `selection.*` |
| `structure.fem.surface` (`🗺️aec.building`) | surfaceelement | constructSurfaceElement (s) | |
| `structure.fem.solid` (`🧊️aec.building`) | solidelement | constructSolidElement (s) | |
| `aec.building.energy` (`🔥️aec.building.energy`) | roof, hull, externalwall, windows, baseplate | constructRoof (r), constructHull (h), constructExternalWall (e), constructBasePlate (b, FromSurface only), constructWindows (w) | |
| `aec.building.concrete` (`🧱️aec.building.concrete`) | none | none | 8 actions only (wall and mushroomcolumn constructors) |

Interaction-to-test coverage (exact name match, from sub-inventory): 37 of about 60 interaction JSONs are referenced by name in a test. No exact-name test for: placeCeiling, placeDoor, placeFoundation, placeRailing, placeRoof, placeSlab, placeStair, placeWindow (aec.building); constructHull, constructRoof, constructWindows (energy); constructLineElement, constructSolidElement, constructSurfaceElement; two reinforced-concrete wall constructors. These may still be exercised by the driver test `every_model_definition_interaction_drives_to_a_commit_outcome` in `S/✏️editor/⚙️engine/🕹️interaction/🧪️tests/🔬️unit/🦀️.rs`, which asserts 57 reach a commit outcome and 5 stay stuck (sum 62 vs 60 files: unexplained).

Commit outcomes that are unsupported (asserted in the driver test around `S/✏️editor/⚙️engine/🕹️interaction/🧪️tests/🔬️unit/🦀️.rs:296-342`): edit.split, edit.trim, solid.booleanIntersection, solid.booleanUnion, solid.booleanDifference, surface.sweep1, surface.sweep2, edit.fillet, surface.loft, edit.explode, measure.distance, edit.join, surface.networkSrf, feature.offsetSurface, feature.extrudeWire, edit.chamfer, entity.createAnchor. Stuck before commit: curve.construct, energy.energy.constructBasePlate, measure.area, surface.construct, surface.extrudeCrv.

### H. Interaction-spec (`S/../🎬️interaction-spec`, outside the standards subset)

| id | where | trigger | expected result | test |
|---|---|---|---|---|
| interaction-spec.types | `🗿️artifacts/📐️cad/🎬️interaction-spec/🦀️.rs:302-552` | deserialise interaction JSON with `JsonMemberPolicy::Reject` | typed spec: id, version, label, guards, machine, display, config, commit | `…/🎬️interaction-spec/🧪️tests/🔬️unit/🦀️.rs` |
| interaction-spec.expr | `…/🦀️.rs:153` | guards, display, effects | Path, Const, Var, Let, Exists, NotEmpty, All, Any, Not, Abs, Distance, Binop, Fold | `…/🧪️tests/🔬️unit/🦀️.rs:81` |
| interaction-spec.guard | `…/🦀️.rs:587` | engine guard check | truthiness of named guard | `…/🧪️tests/🔬️unit/🦀️.rs:111` |
| interaction-spec.localized-labels | `…/🦀️.rs:573` | viewer locale gather | label, transition, prompt texts | none |
| interaction-spec.effects | `…/🦀️.rs:234-291` | parsed transitions | Assign, Clear, Append, Emit, Raise, transactions, RequestPreview, kernel.query, ResolveEditable, SetDiagnostic, Action, interaction.call | parse only (see stubs) |
| interaction-spec.display-items | `…/🦀️.rs:436-507` | parsed display | point, label, segment, linear-handle, box-preview, entity-highlight, curve, mesh, preview | parse only |

### I. Viewer (`S/👁️viewer/`)

| id | where | trigger | expected result | test |
|---|---|---|---|---|
| viewer.manifest | `S/👁️viewer/🦀️.rs:137-139` | host opens a `s.cad.cad` document in viewer role | AppDefinition, role Viewer, icon "box" | `S/👁️viewer/🧪️tests/🔬️unit/🦀️.rs:3-13` |
| viewer.view-mode | `S/👁️viewer/🎭️modes/👁️view/🦀️.rs:16-28` | viewer manifest | mode "view", one full-pane Shape window, no commands or tools | none |
| viewer.shape-window | `…/👁️view/🪟️windows/📐️shape/🦀️.rs:35-77` | view layout | World3d window `cad-view-shape`, renders fallback box mesh | `…/🪟️windows/📐️shape/🧪️tests/🔬️unit/🦀️.rs:3-13` (smoke, asserts no content) |
| viewer.command-handle | `S/👁️viewer/🦀️.rs:116-125` | any command dispatch | returns empty ViewEmit; only `CadViewCommand::Noop` | none |
| viewer.genesis-restore | `S/👁️viewer/🦀️.rs:96-110` | child restore, new reference | delegates to cad-model and cad-play; forest play scene | none |

Viewer config, presence, commands, transient are empty placeholders (see section 6).

### J. IO formats (`S/🚪️io/`)

| format | where | import | export | ext or MIME | test |
|---|---|---|---|---|---|
| DSL text document | `S/🚪️io/📝️text/📸️snapshot/🦀️.rs:18,23,70-85` (`parse_dsl`, `print_dsl`) | yes | yes | ext `cad`, envelope `cad.cad` | `…/📸️snapshot/🧪️tests/🔬️unit/🦀️.rs` (2 tests) |
| text mutation op log | `S/🚪️io/📝️text/🧬️mutations/🦀️.rs:15,26` (`parse_op`, `print_op`) | yes | yes | none | `…/🧬️mutations/🧪️tests/🔬️unit/🦀️.rs` (1) |
| binary pack snapshot | `S/🚪️io/💾️binary/📸️snapshot/🦀️.rs:14,19,35-52,59` | yes | yes | none declared | `…/💾️binary/📸️snapshot/🧪️tests/🔬️unit/🦀️.rs` (3) |
| binary mutation op log | `S/🚪️io/💾️binary/🧬️mutations/🦀️.rs:17,22,52` | yes | yes | none | `…/💾️binary/🧬️mutations/🧪️tests/🔬️unit/🦀️.rs` (3) |
| sqlite snapshot | `S/🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs:270-271` | yes | yes | none | `…/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs` and `🧪️tests/🟦️.ts`; fixtures `media-pricing.json`, `paged-text.json` |
| JSON (rfc8259) | `S/🚪️io/📤️export/🧵️serializers/🗿️artifacts/🔣️json/🔖️rfc8259/✳️any/🦀️.rs:12`, `📥️import/🧩️deserializers/…/🦀️.rs:12` | yes | yes | `stdio.json` (`S/🚪️io/🦀️.rs:52-56`) | none dedicated |
| STEP export | `S/🚪️io/🦀️.rs:332-357` (`export_solids_as`), MIME `model/step` `:222-241` | no | yes | `.step`, `.stp` | `S/🚪️io/🧪️tests/🔬️unit/🦀️.rs:6-44` |
| OBJ export | same, `model/obj` | no | yes | `.obj` | same |
| STL export | same, `model/stl` | no | yes | `.stl` | same |
| host media bridge | `S/🚪️io/🟦️.ts:20,24,29` (`installCadIoHostBridge`, `exportCadMedia(format)`, `importCadMedia`) | yes | yes | n/a | none |
| STEP, OBJ, STL, GLB import | `S/🚪️io/🦀️.rs:463-484` (`import_cad_object_by_extension`) | yes | no | `.stp .step .obj .stl .glb` | STEP round-trip only (`🧪️tests/🔬️unit/🦀️.rs:44-62`) |
| DWG import | `S/🚪️io/🦀️.rs:562,586` (`cad_working_scene_from_dwg`, `cad_document_from_dwg`) | yes | no | no extension routing | `S/🚪️io/🧪️tests/🔬️dwg-import/🦀️.rs:3-20` (2) |
| geometry import and play model | `S/🚪️io/🗺️geometry-import/🦀️.rs:17,45,99,120`, `…/🧾️play-model/🦀️.rs:3` | yes | no | n/a | none |
| document analyzer | `S/🚪️io/🦀️.rs:710-766` (`derived_analysis`) | n/a | n/a | n/a | none |
| IFC, PNG | declared in `S/🚪️io/🟦️.ts:2` (`CAD_IO_FORMATS`) | no | no | n/a | none (declared only) |
| glTF encoder | `S/🚪️io/🦀️.rs:196-197` | no | test-only | n/a | none |

### K. Schema, inferences, references, mutations (`S/🧬️schema/`)

| id | where | trigger | expected result | test |
|---|---|---|---|---|
| schema.inference-root | `S/🧬️schema/💡️inferences/🦀️.rs:71-100` | `CadInference::infer` | objectCount, vertexCount, bounds | `…/💡️inferences/🧪️tests/🔬️unit/🦀️.rs` |
| schema.inference-bounds | `…/💡️inferences/📦bounds/🦀️.rs:27-40` | inference | stub: bounds always None, vertexCount always 0 | `…/📦bounds/🧪️tests/🔬️unit/🦀️.rs` (asserts the stub) |
| schema.construct-query | `…/🔍️construct-query/🦀️.rs:134` | Jack query over one pane | JSON query result | `…/🧪️tests/🔬️construct-query-unit/🦀️.rs` (`#[cfg(test)]` only) |
| schema.derive-transformation | `…/💡️inferences/🔄️derive-transformation/🦀️.rs:38-43,174` | shape to energy transformation | face roles roof, baseplate, slab, externalwall | `…/💡️inferences/🧪️tests/🔬️derive-transformation-unit/🦀️.rs` |
| schema.scene-compute | `…/💡️inferences/🖥️scene-compute/🦀️.rs:243,268,307,419` | host scene load | default and forest scene, camera config | none |
| schema.references | `S/🧬️schema/📎️references/🦀️.rs` | reference index ops | keyed reference lists | `…/📎️references/🧪️tests/⚖️retirement-law/🦀️.rs`, `🧪️tests/🟦️.ts` |
| schema.references.frontiers | `…/📎️references/🚦️frontiers/🦀️.rs:7-52` | decode ordering | sort and collect | none |
| schema.geometry | `S/🧬️schema/📐️geometry/🦀️.rs` | CadGeometry types | geometry model | `…/📐️geometry/🧪️tests/🔬️unit/🦀️.rs` |
| schema.snapshot | `S/🧬️schema/📸️snapshot/🦀️.rs:372-411` | many callers | snapshot helpers (empty, pane model, artifact kind) | none |
| schema.diff | `S/🧬️schema/🔺️diff/🦀️.rs` (`commit_into` at `:141`) | diff apply | keyed deltas | `…/🔺️diff/🧪️tests/🔬️unit/🦀️.rs` (72 lines) |

Mutations: `S/🧬️schema/🧬️mutations/🦀️.rs:104-161` defines `CadMutation` with 21 variants and `KINDS`. Each has a handler, inverse, diff, and unit test in `…/🧬️mutations/<kind>/🧪️tests/`. Test file counts: all 21 handlers have a unit test file except create-brep and delete-brep (inline diff and inverse, test covered only by `🧪️tests/🔬️unit/🦀️.rs:24-25`).

| kind | handler | unit test | fixture case |
|---|---|---|---|
| create-shape-model, delete-shape-model | yes | yes | rehandles, vacates-the-shape-slot |
| create-building-model, delete-building-model | yes | yes | rehandles, vacates |
| create-energy-model, delete-energy-model | yes | yes | rehandles, vacates |
| create-structure-classic-model, delete-structure-classic-model | yes | yes | rehandles, vacates |
| create-drawing, delete-drawing | yes | yes | appends-drawing-2, removes-drawing-1 |
| create-node, delete-node, rename-node | yes | yes | appends-node-3, removes-node-2, relabels-the-root-node |
| change-reference-hidden, change-reference-locked, change-reference-width | yes | yes | hides, unlocks, widens |
| move-reference, replace-reference-media, replace-references | yes | yes | moves, reattaches, swaps |
| create-brep, delete-brep | yes (inline) | no `.rs` | inserts-topology-at-middle, removes-middle-topology (no oracle vector) |

Extension mutation `create-building-storey` lives in `🧩️extensions/🏢️aec-building/`; see section C.

### L. Examples, oracle, cross-language test

| id | where | trigger | expected result | test |
|---|---|---|---|---|
| example.demo | `S/📚️examples/🎬️demo/🦀️.rs:15-23` (primary `🖼️assets/🗣️.dsl.semio`) | example picker | loads default CAD document text | `…/🎬️demo/🧪️tests/🧩️example/🦀️.rs` and `🟦️.ts` |
| example.demo-session | `S/✏️editor/📚️examples/🎬️demo-session/` (`🖼️assets/🎮️.cmd.semio`) | `setActiveExample` | runs a command session | `…/🧪️tests/🧩️example/`, pane-smoke |
| example.play | `S/📚️examples/🖼️assets/🎮️play/🔣️.json`, `…model.json` | geometry import, forest scene | sample geometry model | none |
| example.concrete-forest-reference | `S/📚️examples/🖼️assets/🌲️concrete-forest-reference/🖼️.png` | scene reference image | image | none |
| example.model-definitions | `S/📚️examples/🖼️assets/🏗️modelDefinitions/` (9 folders, 229 files) | model-definition load | see section G | `S/✏️editor/⚙️engine/🎬️actions/...`, `🎬️interaction-spec` tests |
| example.machine | `S/✏️editor/📚️examples/`, `🗿️artifacts/📐️cad/📚️examples/🔣️machine.json`, `…/⚙️machine/🔣️.json` (4317 lines) | data | stately machine view examples | none |
| test.mutate-cad-1 | `S/🧪️tests/📐️mutate-cad-1/🥒️.feature`, `🐍️.py`, `🦀️.rs` | cross-language differential replay | Rust and Python results agree on 19 vectors | itself |
| oracle.cad-python-independent | `S/🔮️oracles/🔣️.json` | test runner | catalog of 21 kinds, 19 vectors, 8 deferred | n/a |

## Stubs, placeholders and gaps

No `todo!`, `unimplemented!`, `TODO`, `FIXME`, `XXX` or `HACK` markers exist in rs, ts or tsx files under P (checked by grep). The gaps are below.

### Code stubs and no-op behaviour

| # | where | what |
|---|---|---|
| 1 | `S/🚪️io/🦀️.rs:609-612` | `cad_document_from_mesh` ignores its mesh argument and returns `default_document()` |
| 2 | `S/🚪️io/🦀️.rs:439-444` | `semio_mesh_snapshot_from_solids_placeholder` is real code under a placeholder name |
| 3 | `S/🚪️io/🦀️.rs:710-766` | analyzer `sniff` always returns Medium |
| 4 | `S/🧬️schema/💡️inferences/📦bounds/🦀️.rs:27-40` | `scene_bounds` always None, `vertex_count` always 0 |
| 5 | `S/🧬️schema/💡️inferences/🔍️construct-query/🦀️.rs:124-133` | `subgraph_snapshot_json` returns None; `run_construct_query` is `#[cfg(test)]` only although its doc calls it the production entry point |
| 6 | `S/👁️viewer/🦀️.rs:116-125` | viewer `handle` is a no-op (intentional, only Noop command) |
| 7 | `S/✏️editor/🌉️wasm/🦀️.rs:1-3` | file is comments only (wasm bridge removed) |
| 8 | `S/✏️editor/🪟️editor-and-interaction-scope/🦀️.rs:220,249` | `MediaError::NotImplemented` for any media port other than geometry/artifact in and brep/artifact out |
| 9 | `S/✏️editor/🎮️commands/🌞️sun/…`, `🎥️camera/🦀️.rs:21,42,78` | `camera`, `projection`, `projection-param` read `payload.pane` and discard it; the change goes to the invoking window |
| 10 | `S/✏️editor/🕹️interaction/🦀️.rs:243` | commented as "no-operation here rather than error" (no-op, not a stub) |
| 11 | `S/🎬️interaction-spec/🦀️.rs:203` | `Expr::KernelCall` always evaluates to Null; doc points to a commit-action runner not in this tree |
| 12 | `S/🎬️interaction-spec/🦀️.rs:159,177,185` | `params` root always yields None or Null |
| 13 | `S/🎬️interaction-spec/🦀️.rs:218,226` | unknown binop or fold operator silently yields Null |
| 14 | `S/🎬️interaction-spec/🦀️.rs:234-291,282-283` | effects `Action`, `KernelQuery`, `ResolveEditable`, `Raise`, `Emit`, `RequestPreview`, `interaction.call` are type-only in this scope; interpreters not found |
| 15 | `⚙️engine/📔️registry/🟦️.ts:51` | `typologyFromStepLayer` returns `""` with no error when no profile exists |
| 16 | `S/✏️editor/🦀️.rs:96-99` | comment "SDK GAP": `ArtifactEditor`, `Editor`, `Dialect` imported and flagged for later migration; same gap noted in `S/👁️viewer/🦀️.rs:51-52` |
| 17 | `S/✏️editor/📖️stories/🎭️renderer/🧪️.story.tsx:75-78` | story-local `SpatialKernel` stub (story, not a test) |
| 18 | `S/✏️editor/⚙️engine/🗿️artifact/🧪️tests/.../📦️box-length/📦️box-interaction/🟦️.ts:67` | recording kernel stub for tests |
| 19 | `S/✏️editor/🕹️interaction/🦀️.rs` commit | unknown commit families map to `CommitOutcome::Unsupported` (17 interactions, see G) |
| 20 | `⚙️engine/🏗️construction` | `constructBoxFromPoints` and `constructPrismFromCurve` have no test; `linear-prism` fixture is orphaned |
| 21 | `🏭️bridge/🦀️.rs:44-47` | any surface argument (config, presence, transient lanes) exits 2 |

### Declared but unhandled

- IFC and PNG: listed in `S/🚪️io/🟦️.ts:2` only, no code.
- glTF: encoder only under `#[cfg(test)]`.
- DWG import: function exists, no extension routing.
- Oracle and manifest declare outcomes `no-op` and `rejected`, but no fixtures exist for them.
- `create-brep` and `delete-brep`: no Python oracle vector, no manifest entry, no Python KINDS row.
- Unmounted owners (file says so): `S/🪶️sqlite/📸️snapshot/🚦️owner/🦀️.rs` and `S/🧬️schema/📎️references/🔌️consumers/🦀️.rs`.
- Interaction JSON actions with no in-P handler: about 60 distinct action ids in the example assets (e.g. `primitive.createBoxFromCorners`, `box.*`, `measure.*`, `feature.extrudeWireToSolid`, `entity.createAnchor`, `structure.surfacefem.*`). Several are implemented in TS (`action-execution/🟦️.ts`); registration for the rest is unclear (the `…FromCurveAndHeight` ones are bound in extensions).
- Gaps in the aec.building action set: `placeRailing` and `placeBeam` have no From action.

### Empty placeholders (`📌️.empty.md`, 36 files)

- `P/🎮️commands/📌️.empty.md`: declares no commands.
- Viewer (14 files): `S/👁️viewer/{🎚️config, 👥️presence, 🎮️commands, 🫧️transient}`, `…/🎭️modes/👁️view/{🎚️config, 🎮️commands, 👥️presence, 🫧️transient}`, `…/🪟️windows/📐️shape/{☑️options, 🎚️config, 🎬️actions, 👥️presence, 🪛️utilities, 🫧️transient}`.
- Editor (21 files): `S/✏️editor/🫧️transient`, `…/🎭️modes/✏️edit/{🎚️config, 👥️presence, 🎮️commands, 🫧️transient}`, and for each of `🪟️windows/{🏛️structure-classic, 📐️shape, 🏢️building, 🔥️energy}`: `{☑️options, 🎬️actions, 👥️presence, 🪛️utilities}`.

Consequence: no window-specific options, actions, presence, or utilities exist. Only app-global sun, projection, and Dislocate options are present.

### Gaps that need a decision (not stubs)

- `measure.distance` is Unsupported at commit, but `measure.vertexDistance` is implemented in TS (`action-execution/🟦️.ts:236`).
- `energy.energy.constructBasePlate` is stuck before commit yet has a typology unit test.
- Feature rows with no test: set-reference-hidden, set-reference-locked, repl.session-lifecycle, media export custody (fixture only), config-store-preparation.

## Localization (en and de)

### Mechanism

- Rust, typed: `app_labels!` in `🧰️framework/🔨️modules/🖱️ui/🌐️locale/🧩️labels/🦀️.rs:3` requires `native_en`, `native_de`, `reuse_en`, `reuse_de` per field. A missing cell does not compile. CAD declaration: `S/✏️editor/🗣️terminology/🦀️.rs:11` (54 CadLabels fields).
- Rust, inline: `LocalizedLabel::native(en, de)` in `🧰️framework/🔨️modules/🖱️ui/🌐️locale/🏷️label/🦀️.rs:148`. CAD uses it 85 times (manifest 81, kit 4). Fallback `LocalizedLabel::data(id)` at `S/⚙️engine/🕹️interaction/🦀️.rs:126,180`.
- JSON matrix: `"label": {"native": {"en","de"}, "reuse": {"en","de"}}` in interaction and typology JSON (416 objects, none blank).
- TypeScript: `registerUiTranslationBundles` at `🧰️framework/🔨️modules/🖱️ui/🌐️i18n/🟦️.ts:77`; CAD bundle `S/✏️editor/⚙️engine/📺️renderer/🗣️labels/🟦️.ts:4-30` (`cad.repl.*`, 20 keys, both languages).
- Inline ternary: `semio_plugin::surface_name(locale, en, de)` at `S/✏️editor/🎭️modes/✏️edit/🦀️.rs:506-509`; `if is_de {"Verschieben"} else {"Move"}` at `S/✏️editor/🎭️modes/✏️edit/☑️options/🕹️dislocate/🦀️.rs:31,39`.

### Gaps

Typed keys: 0 gaps (CadLabels, manifest `native()` calls, `cad.repl.*`, JSON matrices).

Plain JSON strings with no German (en only):

| area | count |
|---|---|
| `📚️examples/⚙️machine/🔣️.json` (statechart example) | 254 `label` values |
| modelDefinitions `🎬️actions/*.json` | 97 files, `label` |
| modelDefinitions typologies `🔣️typology.json` | 38 `label`, 34 `description` |
| modelDefinitions `🏷️attributeDefinitions/*.json` | 10 `label`, 10 `description` |
| modelDefinitions `📊️statDefinitions/*.json` | 18 `label`, 3 `description` |
| modelDefinitions top-level `🔣️modelDefinition.json` | about 21 `label`, 21 `description` |
| standards io JSON | 5 (`title`, `description`) |
| extension `🧩️component/🔣️.json` (4 extensions) | 12 (`label`, `description`) |

Total: 523 values in 181 files, of which 254 are one example file.

Hard-coded English in UI code (no translation):

- TS and TSX, 21 literals in 5 files: `S/✏️editor/⚙️engine/📺️renderer/🎛️repl/🟦️.tsx` (4 aria labels), `…/🎬️actions/🧲️selection-targets/🟦️.ts` (6 gumball group labels), `…/🎰️interaction-state/🟦️.ts` (Height, Distance, Angle, Radius, Value), `…/🧾️repl-model/🟦️.tsx:431-432` ("Interaction input"), `…/🗿️artifact/🏃️interaction-runtime/🟦️.ts` (4 messages).
- Rust, 34 literals in 12 files: `S/✏️editor/🧰️kit/🦀️.rs` (9, typology labels "Box", "Slab", "Column", "Beam", "Wall", "External Wall" as English catalog fallback; `Committed {count} object(s)` at `:638`); window titles `"Shape"`, `"Energy"`, `"Structure Classic"` in `S/✏️editor/🎭️modes/✏️edit/🦀️.rs:86,88` and `"Shape"` in `S/👁️viewer/🎭️modes/👁️view/🦀️.rs:25`; command `display_name` strings in config, window config, transient, presence (`🎚️config`, `🪟️windows/🎚️config`, `🫧️transient`, `👥️presence`); warnings such as "Config is already up to date."; media-export faults (8).
- Not counted as UI: developer throws and invariants (about 14), key-name tokens such as "Escape" and "Tab".

Note: `CadLabels` fields `pane_shape`, `pane_energy`, `pane_structure_classic` already hold translated names, so the hard-coded window titles are an oversight. Where `display_name` is rendered was not confirmed.

## Open items and unverified points

- Kernel and framework behaviour is outside P; kernel rows are surface only.
- Test existence was checked by path; no test was executed.
- Counts of test references are lower bounds from keyword matching.
- Interaction JSON count (60 in the editor sub-inventory) vs driver test (62) is unreconciled.
- Editor file index says 251 entries; disk has 254 under the editor path (not reconciled).
- Model-definition folder names do not match their ids: `🌉️aec.building` holds `aec.building.structure.classic`; the three `aec.building` folders `📏️`, `🗺️`, `🧊️` hold `aec.building.structure.fem.{line,surface,solid}`. Intentional or not is unclear.
- Extension action ids use the `building.building.*` and `structure.*` prefixes, while JSON interaction names use `placeRoof...` without the prefix. The mapping between the two was not traced end to end.
- Mutation list in the test spec ("twenty") vs 21 in code vs 19 Python rows; `🥒️.feature` cites `🦀️component.rs` and `🐍️component.py`, which do not exist (actual `🦀️.rs` and `🐍️.py`).
- Viewer triggers (how a user opens a viewer, menus) are unclear: no menu or CLI entry found in P.
- `media-export-job` and `config-store-preparation` test coverage not visible in the subset.
