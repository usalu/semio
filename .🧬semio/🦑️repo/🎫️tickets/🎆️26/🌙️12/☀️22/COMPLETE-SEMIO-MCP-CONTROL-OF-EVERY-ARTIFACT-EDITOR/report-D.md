# Owner D: declared inferences become runnable services

## State

The mechanism, the 109 declaration entries, the tests and the follow-up items are written. **None of my plugin changes is compiled or run.** I started one build before my first edit and cancelled it. Shared round 1 failed on resource errors before reaching my crates. Round `2-framework` (started 04:26:18) was still running at 04:38 with no error in `semio-plugin-decl-registry` visible so far; I have no plugin result. The follow-up edits below were made after that round started.

**Latest pass (computed results the editor shows): nothing of it is compiled or run.** It adds the whole-flow evaluation, 15 norm reports, fem 2d/3d statics, the architect program analyses and the generation2d evaluation (sections below).

## Mechanism

- `snapshot_inference_service::<I, S>(artifact_kind, descriptor)`: pack in, value out; admission, allocation and work budgets, cancellation between work units, zeroed refused output. Owner = plugin segment of the kind; versions = `I::schema_version()`; output schema = descriptor JSON schema; payload contract = `pack_bound`.
- Builder route: `.snapshot_inference::<I, _>(descriptor)`. Tree route: `SchemaDeclaration::snapshot_inference::<I, _>(kind, descriptor, inferences)`.
- Artifact schema on the builder route: the inference id without `.inference`. The semio base inference id was renamed at its source to `s.stdio.semio.inference` (the grammar name `grammar stdio.semio.inference` stays); the workaround and the `artifact_schema` parameter of the builder route are gone.
- `infer_field_checkpointed` (new, `💡️inference/🏁️driver`): a field inference with a checkpoint before each planned entity.

## Cancellation and budget inside loops

A checkpoint counts as one work unit in the service.

Converted (checkpoint inside the loop):

| Inference | Granularity | Why |
|---|---|---|
| gltf (all leaf services) | per accessor, part and part pair | quadratic in parts; the service had no check at all |
| bim model | per graph node | heaviest graph |
| semio brep | per validation entity and per solid | tessellation, mass properties |
| semio drawing, semio mesh, remodeling (camera poses) | per field entity | geometry; mesh lookup is quadratic |
| puzzle 2d, 3d, 5d | per placed node | geometry traversal |
| dxf, ifc, ifc2x3, obj, ply, stl, step, fem 2d/3d, block 2d/3d/5d, semio cad, semio model bounds | every 4096 records | geometry, linear |
| gis terrain | every 4096 positions | geometry, linear |
| cad, equation | between phases | equation as before; a cad snapshot only holds child handles, so there is nothing to loop over |

Quadratic scans removed instead of checkpointed: semio flow and semio graph topology (`depth.retain`), sequence topology (cycle branch).

Linear, one check before the fold: everything else (outlines, topologies, extents, durations, dimensions, digests, counts, las header bounds, lowpoly object bounds, semio table/value/kit, the 15 norm outlines, program, dag, flow, forms, layout, jack, rewriting, remodeling mesh bounds, which is one library call). The cad aec-building summary is a linear node count without any check. Program topology recurses along the parent chain, so a very deep chain can overflow the stack.

## Extension contributions and own services

Can each run with only an artifact and an inference id?

| Service | Runs from artifact + id | Note |
|---|---|---|
| gltf leaf services | yes | pack bound |
| gismap | yes | pack bound |
| cad aec-building `building-structure-summary` | yes | pack bound |
| generation3d geometry | yes, read from code | gateway binds `payload.document`; `generation` optional; needs the instance's geometry host |
| wfc bitmap, grid2d, grid3d, wfc2d, wfc3d | yes, read from code | gateway binds `payload.document` (`required: true`); `snapshot`, `checkpoint` optional |
| flow brep `s.flow-extension-brep.geometry` | **no** | requires `neuronId`, `operatorId`, `inputJson` |

The row above describes the old per-operator service, which stays for the flow engine. The whole flow now has its own service (next section), so the MCP needs no `inputJson` from a caller.

## Whole-flow evaluation `s.flow.flow.evaluation` (flow brep)

- Code: `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep/💡️inferences/🧮️evaluation/`. Owner `flow-extension-brep`, artifact kind `s.flow.flow`.
- Input (`📥️request.json`): `document{pack,spr}` (bound by the gateway), optional `neuronId` (that neuron and what it depends on). The content child is read from dependency `child:content/<id>`.
- Evaluation: the neural `Evaluator` over the tree and seeds that `FlowHost` projects, with the operator registries of the flow extensions. No second evaluator. Each neuron runs in its own sub-tree with its upstream outputs seeded, so one failure does not abort the others.
- Output (`📤️result.json`): per neuron `status` (pending, ok, failed, blocked), `outputs`, `geometry[{port,handle,kind}]`, typed `error{code,message,upstream}`; `progress{completed,total}`, `complete`. A cycle gives `flow.evaluation.cycle`.
- Progress and cancellation: one neuron per step with a checkpoint between neurons.
- Partials follow the coordinator contract: a complete value of the output schema that replaces the previous one, only when something changed and at least 100 ms apart, outputs over 512 bytes left out of partials. **Needs owner E's gateway change**: non-terminal execution was refused before.
- `budgets.work_units` counts neurons. When it is spent the step ends with `complete:false`.
- Fixture `🧫️fixtures/🔣️.json`; tests check volume with parry3d and the result schema with ajv (`🧪️tests/🔮️ajv/🟦️.ts`).
- The generic snapshot service offers **no partials**: it is one synchronous call, so long geometry inferences keep progress and cancellation only.

## Audit: results the editor shows and no inference returned

Paths are under `✏️s/🔌️plugins/`; `…` stands for `🏅️standards/<standard>/🪆️subsets/<subset>`.

| Editor shows | Source | State |
|---|---|---|
| flow widget values and geometry | flow editor `FlowHost::evaluate_step` | built: `s.flow.flow.evaluation` |
| norm compliance report (15 families) | e.g. `📕️norm/🗿️artifacts/🌬️din16798/…/✏️editor/🦀️.rs:338`, `⚡️din18599/…/✏️editor/🦀️.rs:389` (`evaluate_incrementally`); declared inference returned `outline` only | built: `<artifact>.report`, same fold of check units, checkpoint per unit |
| fem 2d/3d static results | `🏗️fem/🗿️artifacts/◻️2d/…/✏️editor/🎭️modes/✏️edit/🪟️windows/📊️results/🦀️.rs:237`, `🧊️3d/…:158`; inference returned `bounds` only | built: `s.fem.fem2d.statics`, `s.fem.fem3d.statics` |
| fem 2d/3d mode shapes | same windows | built: `s.fem.fem2d.modes`, `s.fem.fem3d.modes` (all modal modes, buckling modes per load case, a failing case carries `error`) |
| architect program analyses (20 kinds) | `🏛️architect/🗿️artifacts/🏛️program/…/✏️editor/🎮️commands/🔬️analysis/🦀️.rs:45` | built: `s.architect.program.analysis` |
| generation2d drawing | `🌀️procedural/🗿️artifacts/🌀️generation2d/…/✏️editor/🕹️play-app-editor/🦀️.rs:458` | built: `s.procedural.generation2d.evaluation` |
| imperative procedure run output | `📜️imperative` run command | built: `s.imperative.procedure.run` |
| energy simulation | `🔋️energy/…/✏️editor/🖥️editor-impl/🦀️.rs:151` (`EnergySimulationRunJob`) | written, not compiled (see "Energy simulation") |
| process3d placement preview | preview panel | built: `s.process.process3d.preview` (input `machineId`, `capabilityId`, optional `position`, published request and result schema). Generic rules only: the per-machine placement planners of the workpiece window, which also read the selection, are **not** included |
| bim diagnostics, wfc, generation3d, gltf, jack topology, media durations | - | already returned by an inference |
| sequence, dag, equation | no further computed result found by search of the editor code | topology only; see the child finding |

## Latest round (NOT COMPILED, NOT RUN; static checks only)

**Custom child handles.** `infer_composed` of raster and remodeling refuses content that is neither inline / locally owned nor carried (`child-missing`). Remodeling takes its bounds from a carried mesh child. Raster's value (layer topology) does not depend on image content, so only the refusal and success can be told apart there. Fixture `✏️s/🧪️tests/💡️declared-inference/🧫️fixtures/🪝️custom-children/`, test `custom_child_handles_are_never_read_as_empty`.

**Snapshot retirement.** The generic snapshot service now holds the decoded snapshot in `guard_decoded`; `S: FromValue` is a new bound on `snapshot_inference_service` and the two builders. `RasterOwnedMap` got `retire_decoded`.

**FEM 3d.** `cases3d` in `🧫️fixtures/📐️closed-form/`: cantilever (tip deflection, root moment and shear, first four frequencies) and axial bar; test `fem3d_results_match_the_closed_forms`.

**Norm reports.** 14 families get one filled example document with expected `computed`/`limit` values per named check (`🧫️fixtures/📑️norm-reports/`, `norm_case`); en1990 had its filled row already. Values were derived from the example DSL with `python3 -I` from the formulas (oracle numbers where one covers the clause); check ids were read from the evaluators, never from a run, so first-run mismatches may be fixture errors.

Findings from that derivation, not acted on, to be confirmed by someone with the standards at hand:
- en1997 oracle: DE partial factors for UPL (0.9/1.0) and EQU (0.95/1.05) look swapped against DIN 1054.
- en1992: under `annex=de` the code uses the EN recommended As,min / As,max and takes the document's Δc_dev = 10 mm for XC3.
- din4108: Table 3 check reports R including surface resistances; the summer check applies orientation/inclination factors not found in §8.
- en1999 ULS uses 6.10a/b where DIN EN 1990/NA prescribes 6.10.
- en1993 example: HEB 240 shear area 2400 mm², below the 3324 mm² of 6.2.6(3).
- Unit kinds: iso16757 clearance volume is typed `Length`, vdi3805 kvs flow is typed `Volume`.

**process3d preview.** The request takes `measure` (with authored fixtures), `inputs` and `resolvedUpTo`; at a position it runs the machine's planner or validator (`👁️preview/📐️placement/`), its rule context and removed-volume duration. The folder was then handed to owner E (artifact-pack-member encoding).
Not covered: plunge groove and routed pass (two-point gestures); the countersink proof that removes `countersinkBoreProof`; the palletizer's authored-fixture equality check. The editor window still has its own dispatch, so rule ids and messages exist twice; the editor should be moved onto the preview.

## Composed children (fixed generically, NOT COMPILED, NOT RUN)

- `snapshot_inference_service::<I, S>` now needs `S: ArtifactCompositionFields`. It refuses a request that lacks any owned `#[child]` the parent names (`artifact-inference.child-missing`, naming slot and child id), then calls the new `InferenceSpec::infer_composed(snapshot, children, checkpoint)`. A child a composer asks for and the request does not carry (nested ones) gets the same refusal.
- One path, agreed with owner E: each child is a `dependencies` entry `child:<slot>/<childId>` with the child's HEAD pack. `protocol::InferenceChildren` and `protocol::inference_child` read it; the flow evaluation uses the same. The old `semio_plugin::inference_child` is gone.
- The content digest is computed on owner E's side over parent and every child key and bytes. The guest result carries no digest.
- Open: the generic check covers the refs of the parent; deeper levels are only enforced for what a composer reads. A `slot/childId` used twice under different owners would share one key (the channel's key).

### Artifacts with `#[child]`

| Artifact | Child enters the value | Fixture with filled child |
|---|---|---|
| flow, dag, sequence, wires, playbook, imperative procedure (inference and run), jack | yes (composer) | `✏️s/🧪️tests/💡️declared-inference/🧫️fixtures/🧩️composed/🔣️.json` |
| process3d | yes (step count from the `steps` child) | same |
| cad | yes (breps of the model children) | same |
| writer, equation, gisterrain, gismap, animate presentation, shooting, forms, layout, din18599, energy model, architect program, puzzle 5d, block 3d, sourcing curation, rewriting | **no**: their declared inference reads only parent fields. The child is still required | none possible: a filled child cannot change the value |
| wfc 3d, stdio semio object/kit | no declared snapshot inference reads them | none |
| raster, remodeling | custom child handles, not visited by the derived walk: **not covered** | none |

## Energy simulation `s.energy.model.simulation` (written, NOT COMPILED, NOT RUN)

Retained inference in `🧵️simulation-session/💡️inference/🦀️.rs`, registered by the energy model declaration (new capability row `s.energy.model.inference.simulation` and `.inference_services`).

- Stages: decode the artifact pack → census and bounded capture (the editor run's `CaptureCensus`/`ModelCapture`) → `model.validate()` → `EnergyJob::new` → `EnergyJob::step_owned` per turn with checkpoint acknowledgement → paid close. `EnergyBatchRun` is not used: it binds the deadline of its first call, and the host gives every turn a new one.
- Request (`🧬️schema/📥️request.json`): `environment`, `weatherEpw`, `zoneTimestepMinutes` (default 60), `warmupDays` (default 7), `startMonth`, `endMonth`. There is no seed: the simulation is deterministic. A linked weather artifact is not resolved; the run is refused with that reason unless `weatherEpw` is passed or a design day is chosen.
- Result (`🧬️schema/📤️result.json`): heating, cooling, zone peaks, facility electricity, `completedTimesteps` of `totalTimesteps`. Partial results have the same shape.
- Progress: the timestep counters of the partial result. Cancellation: checked every turn; the capture loops stop on the step budget (`should_yield`) and charge fuel, and the simulation loop is bounded the same way. No type named `ComputeControl` exists in the Rust sources, so the step budget of `StepContext` is what these loops use.
- No checkpoint: a cancelled run starts again.
- Reference: EnergyPlus 25.2.0 on ANSI/ASHRAE 140 case 600 over the Denver TMY year (`🏛️bestest-600/🔮️energyplus.json`, January = hours 1–744), tolerance 20 % on heating and cooling (`💡️inference/🧪️tests/`). The tolerance for January is an assumption that has not been checked against a run.
- Risks for the first compile: `EnergyJob` must be `Send`; `step_owned` became `pub`; `acknowledge_checkpoint` and `checkpoint_demands` became `pub(super)`; the session crate gained `semio-plugin`, `pack`, `semio-framework-pack-json`, `semio-framework-value-derive`, and the model artifact crate depends on the session crate.

## Oracles added (NOT RUN)

- FEM 2d closed forms through the inferences: `✏️s/🧪️tests/💡️declared-inference/🧫️fixtures/📐️closed-form/🔣️.json` (cantilever: tip deflection, root moment and shear, first three frequencies; simply supported beam: midspan deflection, moment, end shear; axial bar: elongation and normal force), test `fem2d_results_match_the_closed_forms`. FEM 3d has no closed-form case.
- Filled documents to ajv: en1990 norm report (road bridge example) and generation2d evaluation (demo). The other 14 norm families are still checked on the empty document only.
- process3d preview: `…/💡️inferences/👁️preview/🧫️fixtures/🔣️.json` and unit test (no ajv run over its result schema).

## Regenerating the component descriptors (not run)

`repo run workspace:components -- describe <plugin-id…> --profile release` (or `describe --all --profile release`).

It builds each component, runs the descriptor emitter over it and, when the result differs, replaces `🔣️.json` and `🛂️.descriptor.semio` in the component's owner directory: `🌎️hub/🧩️compositions/<plugin>/🧩️component/`, `🌎️hub/🧩️compositions/<plugin>/🧩️extensions/<ext>/🧩️component/` (stdio, norm) and `✏️s/🔌️plugins/<plugin>/🧩️extensions/<ext>/🧩️component/` (flow, cad, process, imperative, sourcing, playbook). Source: `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🧩️component-stage/🟦️.ts` (`publishSemanticPair`). No generated file was edited.

## Declaration files mounted by `*-tests` crates

All 12 reach their plugin. Those crates are misnamed production crates: each is in `[dependencies]` of the artifact's main crate, which re-exports from it.

| Artifact | Compiling crate |
|---|---|
| vcs | `semio-s-artifact-vcs-vcs-tests` |
| las, mp4, md, png, avi, txt, deflate | `semio-s-artifact-stdio-<name>-tests` (las: `-tests-2`) |
| home | `semio-s-artifact-space-home-kinds-conformance` |
| curation | `semio-s-artifact-sourcing-curation-tests` |
| equation | `semio-s-artifact-mathematical-equation-leaf-tests` |
| puzzle 5d | `semio-s-artifact-puzzle-5d-v1` |

Checking the main artifact crates therefore covers them.

## Plugins

| Plugin | Wired to the snapshot service | Own service (unchanged) | State |
|---|---|---|---|
| ✒️writer | 1: ✒️writer | - | wired, not compiled, not tested |
| ➗️mathematical | 1: ➗️equation | - | wired, not compiled, not tested |
| 🀄️wfc | 0 | all five (own solve routes) | unchanged, examined |
| 🌀️procedural | 1: 🌀️generation2d | generation3d (geometry); + generation2d evaluation | wired, not compiled, not tested |
| 🌊️flow | 1: 🌊️flow | brep: whole-flow evaluation | wired, not compiled, not tested |
| 🌍️gis | 1: 🏔️gisterrain | gismap | wired, not compiled, not tested |
| 🌿️vcs | 1: 🌿️vcs | - | wired, not compiled, not tested |
| 🎞️animate | 1: 🎬️presentation | - | wired, not compiled, not tested |
| 🎥️shooting | 1: 🎥️shooting | - | wired, not compiled, not tested |
| 🎪️demonstrator | 1: 🎪️playground | - | wired, not compiled, not tested |
| 🎬️sequence | 1: 🎬️sequence | - | wired, not compiled, not tested |
| 🏗️fem | 2: ◻️2d, 🧊️3d | + 2 `.statics` | wired, not compiled, not tested |
| 🏙️bim | 1: 🏢️model | - | wired, not compiled, not tested |
| 🏛️architect | 1: 🏛️program | + 1 `.analysis` | wired, not compiled, not tested |
| 🏭️process | 1: 🧊️process3d | - | wired, not compiled, not tested |
| 💠️lowpoly | 1: 💠️lowpoly | - | wired, not compiled, not tested |
| 💡️reasoning | 1: 🔌️wires | - | wired, not compiled, not tested |
| 📋️forms | 1: 📋️forms | - | wired, not compiled, not tested |
| 📏️layout | 1: 📏️layout | - | wired, not compiled, not tested |
| 📐️cad | 1: 📐️cad | - | wired, not compiled, not tested |
| 📕️norm | 15: ⚖️en1990, ⚡️din18599, 🌍️en1997, 🌬️din16798, 🏋️en1991, 🏛️en1992, 🏭️vdi3805, 📇️iso16757, 🔩️en1993, 🧩️en1994, 🧱️din4108, 🪨️en1996, 🪵️en1995, 🪶️en1999, 🫨️en1998 | + 15 `.report` | wired, not compiled, not tested |
| 📖️playbook | 1: 📖️playbook | - | wired, not compiled, not tested |
| 📜️imperative | 1: 📜️procedure | - | wired, not compiled, not tested |
| 📸️remodel | 1: 📸️remodeling | - | wired, not compiled, not tested |
| 🔋️energy | 1: 🔋️model | - | wired, not compiled, not tested |
| 🔱️trinity | 2: ♻️rewriting, 🔌️jack | - | wired, not compiled, not tested |
| 🕸️dag | 1: 🕸️dag | - | wired, not compiled, not tested |
| 🖍️draw | 1: 🖍️drawing | - | wired, not compiled, not tested |
| 🖨️raster | 1: 🖨️raster | - | wired, not compiled, not tested |
| 🗄️stdio | 56: ☁️las, 🌐️html, 🌦️epw, 🎒️zip, 🎞️gif, 🎞️gif, 🎥️mp4, 🎨️svg, 🎵️mp3, 🏗️ifc, 🏗️ifc, 💬️bcf, 💾️binary, 📊️csv, 📐️step, 📑️tsv, 📕️xlsx, 📖️pdf, 📖️pdf, 📜️docx, 📝️md, 📰️xml, 📷️png, 📸️jpg, 📼️avi, 📽️pptx, 🔊️wav, 🔤️txt, 🔺️stl, 🖊️dwg, 🖋️dxf, 🖼️tiff, 🗜️deflate, 🗽️obj, 🧱️ply, 🧾️json, 🧿️semio, 🧿️semio, 🧿️semio, 🧿️semio, 🧿️semio, 🧿️semio, 🧿️semio, 🧿️semio, 🧿️semio, 🧿️semio, 🧿️semio, 🧿️semio, 🧿️semio, 🧿️semio, 🧿️semio, 🧿️semio, 🧿️semio, 🧿️semio, 🧿️semio, 🪟️bmp | gltf | wired, not compiled, not tested |
| 🗒️note | 1: 🗒️note | - | wired, not compiled, not tested |
| 🧩️puzzle | 3: ◻️2d, 🖐️5d, 🧊️3d | - | wired, not compiled, not tested |
| 🧱️block | 3: ◻️2d, 🖐️5d, 🧊️3d | - | wired, not compiled, not tested |
| 🪐️space | 1: 🏠️home | - | wired, not compiled, not tested |
| 🪵️sourcing | 1: 🗂️curation | - | wired, not compiled, not tested |

All inferences outside wfc already implemented `InferenceSpec`; none had to be added.

Other fixes: html and tsv declared their inference only by schema publication, now declared with a capability row in `📜️artifact-definition.json`; bim's descriptor had an empty `json_schema`, now embeds `🔣️.json` (67 kB).

## Tests (written, NOT RUN)

- `…/💡️inference/📸️snapshot-service/🧪️tests/🔬️unit/🦀️.rs` with fixture `🧫️fixtures/🔣️.json` (metadata, values, work budget, cancellation between units, cancelled request).
- `✏️s/🧪️tests/💡️declared-inference` (crate `semio-s-declared-inference`, new member of `✏️s/Cargo.toml`): runs 128 inferences on their default snapshot (the 109 declared ones, 15 norm reports, 2 fem statics, architect analysis, generation2d evaluation); `🧪️tests/🔮️ajv/🟦️.ts` validates with ajv and fails for any inference schema leaf without a row. Needs `bun` and `ajv` (`✏️s/node_modules`).
- `infer_field_checkpointed` law in `🧰️framework/🛍️products/💻️os/🔨️modules/💡️inference/🧪️tests/🔬️unit/🔬️public.rs`.
- The fixture's expected values are not separately checked by ajv.
- Flow evaluation: `…/📐️brep/💡️inferences/🧮️evaluation/🧪️tests/` (fixture, parry3d and ajv oracles).
- Norm report: din4108 `…/🧬️schema/🧪️tests/⚖️compliance/🦀️.rs` compares the inference with the report the editor files; that report is checked by the in-repo Python implementation. The other 14 families have only the schema check on the default document.
- Fem statics (older; see "Oracles added" for the closed forms): engine unit test `self_weight_statics_report_balances_the_weight` (analytic reaction sum). No third-party solver exists in the repo, and the schema check runs on an empty document, so **the element result encoding is not checked against a solved model**.
- Architect analysis: fixture `…/💡️inferences/📈️analysis/🧫️fixtures/🔣️.json` and unit test.
- Generation2d evaluation: schema check on the default document only.
- The new checkpointed functions of the plugins have no own cancellation tests.

## For the coordinator (all NOT RUN)

Latest pass first: `repo cargo check -p semio-os-command -p semio-plugin-decl-registry -p semio-plugin`, `repo cargo test -p semio-plugin-decl-registry --lib snapshot_service`, `repo cargo test -p semio-s-declared-inference`, `repo cargo test -p semio-s-artifact-process-process3d-inferences`, `repo cargo check -p semio-s-artifact-process-process3d -p semio-s-artifact-fem-2d -p semio-s-artifact-fem-3d`, and the composed artifact crates above. `Cargo.lock` files need updating (semio-os-command, process3d, declared-inference).

1. `repo cargo check -p semio-plugin-decl-registry --lib`
2. `repo cargo test -p semio-plugin-decl-registry --lib snapshot_service`
3. `repo cargo test -p semio-s-declared-inference` (manifest `✏️s/Cargo.toml`; builds the plugin inference crates, 128 rows)
4. `repo cargo check` of the artifact crates (89): -p semio-s-artifact-animate-presentation -p semio-s-artifact-architect-program -p semio-s-artifact-bim-model -p semio-s-artifact-block-2d -p semio-s-artifact-block-3d -p semio-s-artifact-block-5d -p semio-s-artifact-cad-cad -p semio-s-artifact-dag-dag -p semio-s-artifact-demonstrator-playground -p semio-s-artifact-draw-drawing -p semio-s-artifact-energy-model -p semio-s-artifact-fem-2d -p semio-s-artifact-fem-3d -p semio-s-artifact-flow-flow -p semio-s-artifact-forms-forms -p semio-s-artifact-gis-gisterrain -p semio-s-artifact-imperative-procedure -p semio-s-artifact-layout-layout -p semio-s-artifact-lowpoly-lowpoly -p semio-s-artifact-mathematical-equation -p semio-s-artifact-norm-din16798 -p semio-s-artifact-norm-din18599 -p semio-s-artifact-norm-din4108 -p semio-s-artifact-norm-en1990 -p semio-s-artifact-norm-en1991 -p semio-s-artifact-norm-en1992 -p semio-s-artifact-norm-en1993 -p semio-s-artifact-norm-en1994 -p semio-s-artifact-norm-en1995 -p semio-s-artifact-norm-en1996 -p semio-s-artifact-norm-en1997 -p semio-s-artifact-norm-en1998 -p semio-s-artifact-norm-en1999 -p semio-s-artifact-norm-iso16757 -p semio-s-artifact-norm-vdi3805 -p semio-s-artifact-note-note -p semio-s-artifact-playbook-playbook -p semio-s-artifact-procedural-generation2d -p semio-s-artifact-process-process3d -p semio-s-artifact-puzzle-2d -p semio-s-artifact-puzzle-3d -p semio-s-artifact-puzzle-5d -p semio-s-artifact-raster-raster -p semio-s-artifact-reasoning-wires -p semio-s-artifact-remodel-remodeling -p semio-s-artifact-sequence-sequence -p semio-s-artifact-shooting-shooting -p semio-s-artifact-sourcing-curation -p semio-s-artifact-space-home -p semio-s-artifact-stdio-avi -p semio-s-artifact-stdio-bcf -p semio-s-artifact-stdio-binary -p semio-s-artifact-stdio-bmp -p semio-s-artifact-stdio-csv -p semio-s-artifact-stdio-deflate -p semio-s-artifact-stdio-docx -p semio-s-artifact-stdio-dwg -p semio-s-artifact-stdio-dxf -p semio-s-artifact-stdio-epw -p semio-s-artifact-stdio-gif -p semio-s-artifact-stdio-gltf -p semio-s-artifact-stdio-html -p semio-s-artifact-stdio-ifc -p semio-s-artifact-stdio-jpg -p semio-s-artifact-stdio-json -p semio-s-artifact-stdio-las -p semio-s-artifact-stdio-md -p semio-s-artifact-stdio-mp3 -p semio-s-artifact-stdio-mp4 -p semio-s-artifact-stdio-obj -p semio-s-artifact-stdio-pdf -p semio-s-artifact-stdio-ply -p semio-s-artifact-stdio-png -p semio-s-artifact-stdio-pptx -p semio-s-artifact-stdio-semio -p semio-s-artifact-stdio-step -p semio-s-artifact-stdio-stl -p semio-s-artifact-stdio-svg -p semio-s-artifact-stdio-tiff -p semio-s-artifact-stdio-tsv -p semio-s-artifact-stdio-txt -p semio-s-artifact-stdio-wav -p semio-s-artifact-stdio-xlsx -p semio-s-artifact-stdio-xml -p semio-s-artifact-stdio-zip -p semio-s-artifact-trinity-jack -p semio-s-artifact-trinity-rewriting -p semio-s-artifact-vcs-vcs -p semio-s-artifact-writer-writer
5. `repo cargo test -p semio-os-inference` (checkpoint law).
6. The existing unit tests of gltf, puzzle 2d/3d/5d, the bounds crates, brep, sequence and bim model.
7. Then the describe command above (also for `flow` brep, `fem`, `norm`, `architect`, `procedural`).
8. Latest pass: `repo cargo test -p semio-s-plugin-flow-brep`
9. `repo cargo check -p semio-s-plugin-norm-compliance -p semio-s-fem-model -p semio-s-artifact-architect-program-inferences -p semio-s-artifact-procedural-generation2d` (the norm, fem and architect artifact crates are in item 4)
10. `repo cargo test -p semio-s-artifact-fem-2d-engine self_weight_statics`, `repo cargo test -p semio-s-artifact-architect-program-inferences analysis`, `repo cargo test -p semio-s-artifact-norm-din4108 python_oracle`

## Risks to watch in the first run

- A caller's `work_units` budget must cover the checkpoints: a large BIM, brep or puzzle document needs one unit per entity. The MCP side chooses that budget.
- The follow-up loop edits were done by script and by hand without a compiler; expect import or type errors.

- `inference.definition` errors: an artifact definition lacking the inference capability claim (only html and tsv rows were added by hand).
- Duplicate inference capability rows (`inferences` + `inference_services` both emit one; gismap already did).
- ajv findings: real mismatches between `ToValue` output and the declared schema are likely in some of the 109.
- Harness type paths were derived by a script from the crate module trees; wrong paths show as compile errors.

- Latest pass, written without a compiler: `ValueRefusalKind`/derive use in the new modules, new Cargo dependencies (fem artifact crates, fem model, norm compliance and artifacts, generation2d, flow brep) and `Cargo.lock` updates.
- Generation2d evaluation calls the host's full `evaluate` in one step: no progress inside it, and operators of flow extensions may be missing in that guest.

## Files changed

Composed children, run, modes, preview, oracles:

- `🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🎮️command/` (`🦀️.rs`, `Cargo.toml`), `📡️spr/🦀️.rs`
- `🧰️framework/…/🔌️plugin/`: `📜️declaration/🛬️lifted/💡️inference/` (with snapshot-service, fixture, test), `💡️inference/🦀️.rs`, `🦀️.rs`, `📜️declaration/🌳️tree/`, `🏗️ready-declaration-builder/`
- composers `infer_composed` in flow, dag, sequence, imperative procedure, wires, playbook, process3d, cad, jack (and jack content factory, `🔱️trinity` dev graph)
- `…/📜️procedure/…/💡️inferences/🏃️run/`; `🏗️fem` 2d/3d `…/💡️inferences/🎵️modes/`, `🎵️modal-buckling/🦀️.rs`; `✏️s/🔨️modules/🏗️fem/⚙️engine/🏗️model/` (`🦀️.rs`, `💡️inferences/🎵️modes/`)
- `…/🧊️process3d/…/💡️inferences/👁️preview/`, artifact `🦀️.rs`
- `✏️s/🧪️tests/💡️declared-inference/` (harness, fixtures, `Cargo.toml`)


Latest pass:
- Flow brep: `…/📐️brep/💡️inferences/🧮️evaluation/` (new), `🦀️.rs`, `💡️inferences/📐️geometry/🦀️.rs`, `📦️packages/🦀️rust/Cargo.toml`.
- Norm: `⚖️compliance/💡️inferences/📑️report/🦀️.rs` (new), `⚖️compliance/🦀️.rs`, `⚡️incremental-evaluation/⚙️units/🦀️.rs` (`evaluate_units_checkpointed`), compliance `Cargo.toml`, per family the artifact `🦀️.rs` (iso16757: its `🧾️artifact-definition/🦀️.rs` too), `✏️editor/🧮️incremental/🦀️.rs` and `Cargo.toml` where the dependency was missing; din4108 compliance test.
- Fem: `✏️s/🔨️modules/🏗️fem/⚙️engine/🏗️model/` (`🦀️.rs` derives and report records, `💡️inferences/📊️statics/` leaves, `Cargo.toml`), per artifact `💡️inferences/📊️statics/🦀️.rs`, `🦀️.rs`, subset `🦀️.rs`, `Cargo.toml`, fem2d engine unit test.
- Architect: `…/💡️inferences/📈️analysis/` (new), family `🦀️.rs`, artifact `🦀️.rs`.
- Generation2d: `…/💡️inferences/👁️evaluation/` (new), artifact `🦀️.rs`, `Cargo.toml`.
- Framework: `🌳️tree/🦀️.rs` (`and_snapshot_inference`), snapshot service (artifact schema is the id without its last segment).
- Test crate `✏️s/🧪️tests/💡️declared-inference` (rows, dependencies).

Earlier passes:

Framework (`🧰️framework/🛍️products/💻️os/🔨️modules/`):
- `🔌️plugin/📜️declaration/🛬️lifted/💡️inference/📸️snapshot-service/` (🦀️.rs, fixture, test; new)
- `🔌️plugin/📜️declaration/🛬️lifted/💡️inference/🦀️.rs`, `🏗️ready-declaration-builder/🦀️.rs`, `🌳️tree/🦀️.rs` (same folder `🔌️plugin/📜️declaration/`)
- `🔌️plugin/🦀️.rs`, `📡️spr/🎮️command/🦀️.rs`

Tests: `✏️s/🧪️tests/💡️declared-inference/` (new), `✏️s/Cargo.toml`.

Follow-up round (cancellation and semio id):
- `🧰️framework/…/💡️inference/🏁️driver/🦀️.rs` and its unit test.
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/{🖋️dxf,🏗️ifc,🗽️obj,🧱️ply,🔺️stl,📐️step}/…/💡️inferences/` (assembly and `📦bounds`).
- `…/🧿️semio/…/{📐️cad,🏛️model}/…/💡️inferences/` (assembly and bounds), `{🧊️brep,🖊️drawing,🔺️mesh}/…/💡️inferences/🦀️.rs`, `{🌊️flow,🕸️graph}/…/🧭topology/🦀️.rs`, `✉️base/` (rename).
- `…/🧊️gltf/🦀️.rs`, `…/🏗️dag-assembly/🦀️.rs`, `…/💡️inferences/🦀️.rs`, `…/🧮️decoded-accessors/🦀️.rs`.
- `🏗️fem/{◻️2d,🧊️3d}` and `🧱️block/{◻️2d,🧊️3d,🖐️5d}` `…/💡️inferences/` (assembly and bounds).
- `🧩️puzzle/{◻️2d,🧊️3d,🖐️5d}/…/💡️inferences/` (assembly, flatten, flat position).
- `🌍️gis/…/🏔️gisterrain/…/💡️inferences/🦀️.rs`, `🏙️bim/…/💡️inferences/` (🦀️.rs, `🕸️model-graph`), `📸️remodel/…/💡️inferences/🦀️.rs`, `🎬️sequence/…/🧭topology/🦀️.rs`.

Declaration sites:
- `✏️s/🔌️plugins/✒️writer/🗿️artifacts/✒️writer/🏅️standards/🔖️1/🪆️subsets/✳️any/🦀️.rs`
- `✏️s/🔌️plugins/➗️mathematical/🗿️artifacts/➗️equation/🏅️standards/🔖️1/🪆️subsets/✳️any/🦀️.rs`
- `✏️s/🔌️plugins/➗️mathematical/🗿️artifacts/➗️equation/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🦀️.rs`
- `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🦀️.rs`
- `✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/🦀️.rs`
- `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🏔️gisterrain/🦀️.rs`
- `✏️s/🔌️plugins/🌿️vcs/🗿️artifacts/🌿️vcs/🏅️standards/🔖️1/🪆️subsets/✳️any/🦀️.rs`
- `✏️s/🔌️plugins/🎞️animate/🗿️artifacts/🎬️presentation/🏅️standards/🔖️1/🪆️subsets/✳️any/🦀️.rs`
- `✏️s/🔌️plugins/🎥️shooting/🗿️artifacts/🎥️shooting/🦀️.rs`
- `✏️s/🔌️plugins/🎪️demonstrator/🗿️artifacts/🎪️playground/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🦀️.rs`
- `✏️s/🔌️plugins/🎬️sequence/🗿️artifacts/🎬️sequence/🏅️standards/🔖️1/🪆️subsets/✳️any/🦀️.rs`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/🌐️any/🦀️.rs`
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/🦀️.rs`
- `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🦀️.rs`
- `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🦀️.rs`
- `✏️s/🔌️plugins/🏛️architect/🗿️artifacts/🏛️program/🦀️.rs`
- `✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🦀️.rs`
- `✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🦀️.rs`
- `✏️s/🔌️plugins/💡️reasoning/🗿️artifacts/🔌️wires/🏅️standards/🔖️1/🪆️subsets/✳️any/🦀️.rs`
- `✏️s/🔌️plugins/📋️forms/🗿️artifacts/📋️forms/🏅️standards/🔖️1/🪆️subsets/✳️any/🦀️.rs`
- `✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🦀️.rs`
- `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🦀️.rs`
- `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🦀️.rs`
- `✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚖️en1990/🦀️.rs`
- `✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚡️din18599/🦀️.rs`
- `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌍️en1997/🦀️.rs`
- `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌬️din16798/🦀️.rs`
- `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏋️en1991/🦀️.rs`
- `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏛️en1992/🦀️.rs`
- `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏭️vdi3805/🦀️.rs`
- `✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757/🦀️.rs`
- `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🔩️en1993/🦀️.rs`
- `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧩️en1994/🦀️.rs`
- `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧱️din4108/🦀️.rs`
- `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🪨️en1996/🦀️.rs`
- `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🪵️en1995/🦀️.rs`
- `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🪶️en1999/🦀️.rs`
- `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🫨️en1998/🦀️.rs`
- `✏️s/🔌️plugins/📖️playbook/🗿️artifacts/📖️playbook/🏅️standards/🔖️1/🪆️subsets/✳️any/🦀️.rs`
- `✏️s/🔌️plugins/📜️imperative/🗿️artifacts/📜️procedure/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs`
- `✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/🦀️.rs`
- `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🦀️.rs`
- `✏️s/🔌️plugins/🔱️trinity/🗿️artifacts/♻️rewriting/🏅️standards/🔖️1/🪆️subsets/✳️any/🦀️.rs`
- `✏️s/🔌️plugins/🔱️trinity/🗿️artifacts/🔌️jack/🏅️standards/🔖️1/🪆️subsets/✳️any/🦀️.rs`
- `✏️s/🔌️plugins/🕸️dag/🗿️artifacts/🕸️dag/🏅️standards/🔖️1/🪆️subsets/✳️any/🦀️.rs`
- `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🦀️.rs`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🦀️.rs`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/☁️las/🏅️standards/🔖️1.0/🪆️subsets/🎩️header/🚪️io/🦀️.rs`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🌐️html/🏅️standards/🔖️5/🪆️subsets/✳️any/✏️editor/🦀️.rs`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🌦️epw/🏅️standards/🔖️energyplus/🪆️subsets/✳️any/🚪️io/🦀️.rs`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎒️zip/🏅️standards/🔖️2.0/🪆️subsets/🧱️base/✏️editor/🦀️.rs`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎞️gif/🏅️standards/7️⃣87a/🪆️subsets/✳️any/✏️editor/🦀️.rs`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎥️mp4/🏅️standards/🔖️isobmff/🪆️subsets/✳️any/✏️editor/🦀️.rs`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎨️svg/🦀️.rs`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎵️mp3/🏅️standards/🔖️mpeg1-layer3/🪆️subsets/✳️any/✏️editor/🦀️.rs`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🧩️composition/🦀️.rs`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/💬️bcf/🏅️standards/🔖️2.1/🪆️subsets/🖊️markup/✏️editor/🦀️.rs`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/💾️binary/🏅️standards/🔖️raw/🦀️.rs`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/💾️binary/🏅️standards/🔖️raw/🪆️subsets/✳️any/🦀️.rs`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📊️csv/🏅️standards/🔖️rfc4180/🪆️subsets/✳️any/✏️editor/🦀️.rs`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📐️step/🦀️.rs`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📑️tsv/🏅️standards/🔖️iana/🪆️subsets/✳️any/✏️editor/🦀️.rs`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🦀️.rs`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🧾️artifact-declaration/🦀️.rs`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📜️docx/🦀️.rs`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📝️md/🏅️standards/🔖️commonmark/🪆️subsets/✳️any/✏️editor/🦀️.rs`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📰️xml/🏅️standards/🔖️1.0/🪆️subsets/🧱️base/👁️viewer/🦀️.rs`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📷️png/🏅️standards/🔖️1.2/🪆️subsets/✳️any/✏️editor/🦀️.rs`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📸️jpg/🏅️standards/🔖️jfif-1.01/🪆️subsets/🧱️baseline/✏️editor/🦀️.rs`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📼️avi/🏅️standards/🔖️1.0/🪆️subsets/🎛️hdrl/✏️editor/🦀️.rs`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📽️pptx/🦀️.rs`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🔊️wav/🏅️standards/🔖️riff-pcm/🪆️subsets/✳️any/✏️editor/🦀️.rs`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🔤️txt/🏅️standards/🔖️utf-8/🪆️subsets/✳️any/🦀️.rs`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🔺️stl/🏅️standards/🔖️ascii/🪆️subsets/✳️any/👁️viewer/🦀️.rs`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖊️dwg/🦀️.rs`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖋️dxf/🦀️.rs`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖼️tiff/🦀️.rs`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🗜️deflate/🏅️standards/🔖️rfc1950/🪆️subsets/✳️any/👁️viewer/🦀️.rs`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🗽️obj/🏅️standards/🔖️3.0/🪆️subsets/📐️geometry/👁️viewer/🦀️.rs`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧱️ply/🏅️standards/🔖️1.0/🪆️subsets/✳️any/🚪️io/🦀️.rs`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧾️json/🏅️standards/🔖️rfc8259/🪆️subsets/🧱️base/🚪️io/🦀️.rs`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/✉️base/🚪️io/🦀️.rs`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🌊️flow/🚪️io/🦀️.rs`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🎞️animation/🚪️io/🦀️.rs`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🎬️video/🚪️io/🦀️.rs`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🏛️model/🚪️io/🦀️.rs`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/📊️table/🚪️io/🦀️.rs`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/📐️cad/🚪️io/🦀️.rs`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/📑️document/🚪️io/🦀️.rs`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/📦️object/🚪️io/🦀️.rs`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/📽️presentation/🚪️io/🦀️.rs`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🔊️audio/🚪️io/🦀️.rs`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🔢️value/🚪️io/🦀️.rs`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🔤️text/🚪️io/🦀️.rs`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🔺️mesh/🚪️io/🦀️.rs`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🕸️graph/🚪️io/🦀️.rs`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖊️drawing/🚪️io/🦀️.rs`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖼️image/🚪️io/🦀️.rs`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🧊️brep/🚪️io/🦀️.rs`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🧰️kit/🚪️io/🦀️.rs`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🪟️bmp/🏅️standards/🔖️v3/🪆️subsets/✳️any/✏️editor/🦀️.rs`
- `✏️s/🔌️plugins/🗒️note/🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/🦀️.rs`
- `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🦀️.rs`
- `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🖐️5d/🏅️standards/🔖️1/🪆️subsets/✳️any/🦀️.rs`
- `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🦀️.rs`
- `✏️s/🔌️plugins/🧱️block/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🦀️.rs`
- `✏️s/🔌️plugins/🧱️block/🗿️artifacts/🖐️5d/🏅️standards/🔖️1/🪆️subsets/✳️any/🦀️.rs`
- `✏️s/🔌️plugins/🧱️block/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🦀️.rs`
- `✏️s/🔌️plugins/🪐️space/🗿️artifacts/🏠️home/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs`
- `✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/🦀️.rs`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🌐️html/📜️artifact-definition.json`
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📑️tsv/📜️artifact-definition.json`

## WFC solves: registered executors (latest round)

`s.wfc.{wfc2d,grid2d,grid3d,wfc3d}.solve` were declared, but only tests registered their executor (the `ActionBus` `ToolJobFactory`), so `inference_run` could not run them. Each subset declaration now carries `inference_services` (`wfc2d_inference_service`, `grid2d_inference_service`, `grid3d_inference_service`, `wfc3d_inference_service`), as `bitmap` does. **Nothing of this round is compiled or run in Rust.**

- Generic mechanism: `retained_job_inference_service::<J>` (`🧰️framework/.../💡️inference/🧵️job-service/🦀️.rs`). One job turn per callback, cancellation, admission from the bound artifact pack.
- Request: `{seed?, checkpoint?}`; the published request schemas no longer offer `snapshot`. `seed` replaces the artifact's seed.
- Progress and partial results: a partial result (the commit shape with only the decided cells, plus `solved` and `total`) at most every 250 ms when the decided count or the checkpoint changes. The envelope has no progress field, so the numbers are part of the partial result; the final result does not carry them.
- Checkpoint: the latest engine checkpoint travels as the optional `checkpoint` member of the partial result (left out when the partial would exceed 1 MiB); passing it back resumes. The engine decides the checkpoint cadence; it is not one per solver step, and the host does not persist it, the caller passes it back (said in the request and result schema descriptions, bitmap request included).
- Determinism: same artifact and seed give the same bytes (test below, not yet run).
- Output schemas gained the optional `checkpoint`, `solved` and `total`. `grid3d`'s published output schema described `{request, commit}` although the result is the commit alone; it now describes the commit.

## Declared against runnable, all plugins

`✏️s/🧪️tests/💡️declared-inference/🧪️tests/🪢️runnable/🟦️.ts` compares, per plugin, every declared inference (descriptors and capability rows of kind `inference`) with the services production code builds. It is a source scan, not a runtime registry check, so it proves that a service is constructed from production code, not that it executes. Known differences go in `🧫️fixtures/🪢️runnable/🔣️.json`.

**Remaining differences: none.** The same logic with the five wfc service calls removed reports exactly the five wfc solves, so it detects this mistake. The logic was run with `node` through `🗑️generated/D/node-shim.py`; the test itself has not run under `bun` (one earlier `repo test-file` run used a first, cruder version and reported false positives).

## Tests to run

1. `✏️s/🧪️tests/💡️declared-inference/🧪️tests/🪢️runnable/🟦️.ts`
2. `declared-inference` Rust crate: `every_declared_inference_satisfies_its_schema` (now with the four wfc solves and one January of the energy simulation), `seeded_searches_publish_partial_results_and_resume_from_their_checkpoint` (advancing clock; a checkpoint is required from grid2d `pipes`, the others resume when they publish one) and `seeded_searches_repeat_and_obey_their_rules` (fixture `🧫️fixtures/🎲️seeded-searches/🔣️.json`, ajv for the schemas)
3. The four wfc inference unit test suites and crates (`semio-s-artifact-wfc-{2d,grid2d,grid3d,3d}`), `semio-plugin-decl-registry`, `semio-s-artifact-energy-model-session` (`january_of_bestest_600_matches_energyplus`, `weather_runs_without_weather_and_cancelled_runs_are_refused`) and `semio-s-artifact-energy-model`

Open: whether the grid2d `pipes` example really yields a checkpoint before it is solved is unverified until the test runs.

## Files changed for the energy simulation and the wfc progress

- `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧵️simulation-session/💡️inference/🦀️.rs (new)`
- `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧵️simulation-session/💡️inference/🧬️schema/📥️request.json (new)`
- `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧵️simulation-session/💡️inference/🧬️schema/📤️result.json (new)`
- `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧵️simulation-session/💡️inference/🧪️tests/🦀️.rs (new)`
- `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧵️simulation-session/💡️inference/🧪️tests/🧫️fixtures/🔣️.json (new)`
- `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧵️simulation-session/🦀️.rs`
- `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧵️simulation-session/🧵️run-job/🦀️.rs`
- `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧵️simulation-session/📦️packages/🦀️rust/Cargo.toml`
- `✏️s/🔌️plugins/🔋️energy/🔨️modules/⚡️simulation/⚙️engine/🧪️sim/🔚️close/🦀️.rs`
- `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🦀️.rs`
- `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/📦️packages/🦀️rust/Cargo.toml`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🛬️lifted/💡️inference/🧵️job-service/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🦀️.rs`
- `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/{◻️2d,🔲️grid2d,🧱️grid3d,🧊️3d}: host inferences and result schemas; 🖼️bitmap and 3d contract: checkpoint description`
- `✏️s/🧪️tests/💡️declared-inference: unit tests, seeded-searches fixture, Cargo.toml`

## Build status (2026-12-22, handed to the central build round)

Verified: `semio-s-artifact-wfc-2d` lib check exit 0 with 0 errors (includes the framework job service). Nothing else of the
energy and WFC work is verified by a build; no test of this report has run under Cargo. The 20 % tolerance of the energy test
and the grid2d checkpoint in the resume test are therefore still open.

- Energy session: the last compiling run stopped on unresolved `semio_plugin`, `semio_framework_pack_json`,
  `semio_framework_value_derive` (manifest reset by the replica; declared again, and `keep-dependencies.py` now restores it) and
  `cannot find pack in semio_os_kernel` (crate not identified; to be re-read from the next run).
- Lockfile `✏️s/Cargo.lock` pinned to cached versions for offline builds: `ar_archive_writer` 0.5.3, `kamadak-exif` 0.6.1,
  `plist` 1.10.1.
- Edits for others' unfinished `ArtifactCanonicalJsonText::Octets` variant in the energy snapshot pack and native-extent files.
- One-pass check: `python3 aggregate-check.py --editors <G's crate names>` writes `🗑️generated/G/aggregate` (239 crates,
  lockfile from the hub); it covers the dependencies of the 48 editor plugin components. It checks the native target, not
  `wasm32-wasip2`, and not the three-line cdylib entry files of the components.
- Tests in one go: `sh inference-tests.sh`.

## LoadDocument as a history event: design (not implemented, no store file changed)
1. Event: 8th `HistoryTransition` kind `Load { packDigest, lineId }`; the pack is one content-addressed `.spr` snapshot record per digest, and travels with the envelope on the wire.
2. Fold: a `Load` enters the `(hlt, id)` order as an entry without mutations (id = transition id), so applied line, changes, checkpoints, alternatives, checkout, revert and reinstate work unchanged.
3. Replay: the base is the last applied `Load` (else genesis); only edits after it replay. One `effective_base(applied) -> (snapshot, start)` serves every engine.
4. Undo/redo: no inverse operations; reverting the `Load` replays from the earlier base. Restore of an older edit is unchanged.
5. Compaction: a snapshot record stays while any applied, redo or checkpoint line names its digest.
6. Supersede: an input before an applied `Load` no longer reaches the head; history preview says so.
7. Hub merge: peers' edits ordered after the `Load` apply to the loaded snapshot (failures become today's conflicts); edits ordered before it but unseen by its author open a `Degraded` conflict.
8. Codecs: transition codec (+ controlled decoder) and `.spr` record set, version raised once; `.ops` text; TypeScript fold twin; fixtures by hand.
9. Tests: fixture edits → load → edits → undo past load → checkout before → redo; Rust + TS fold against an independent replay; codec round trip.
10. Cost measured in the code: genesis is read at about 25 places across cold, paged hydration, initialization, reprojection, checkout, checkpoint-read and config replay;
11. and `edit_ids_for_changes` and the retained readers assume every applied id has a ledger edit. Missing one gives a wrong document silently, so it needs compile and test turns of its own.
12. Order: (a) replication transition + fold + TS twin + fixtures; (b) `.spr`/wire record; (c) store replay engines; (d) guest `LoadDocument`, shell and gateway routes (tell A, E, B first).

## LoadDocument step 1: landed (unbuilt)

- Rust `🔨️modules/📡️replication/🔗️causal/🔀️transition/📥️load/🦀️.rs`: `HistoryLoad { pack_digest, line_id }`, `HISTORY_LOAD_TAG = 7`, `history_load_digest`, `encode/decode_history_load`, `history_replay_base`. TypeScript twin in `📡️replication/🟦️.ts`. Fixture `🔗️causal/🧪️tests/🧫️fixtures/🧫️history-load/🔣️.json`; tests in the companion unit test and `🧪️tests/🧪️history-load/🟦️.ts` (oracle `@noble/hashes`).
- Deliberately not a `HistoryTransition` variant yet (replaces item 1 of the design for this step): `decode_history_transition` still refuses tag 7, so no store can silently accept a load it does not replay. The variant joins in the step that changes replay.
- Checks: parse check of the 3 Rust files passed; TypeScript 22/22 passed with Bun (3 new), via a ticket-local vitest config because the module config needs a repo-supplied Vitest policy. Rust test not compiled or run.

## Places that read the initial snapshot

Paths under `🛍️products/💻️os/🔨️modules/` unless stated. "Base" means one new accessor `replay_base(applied) -> (snapshot, start)` built on `history_replay_base`; it becomes the only way to obtain a replay start. The genesis **digest** stays the document identity everywhere.

| # | Place (file:line, function) | Change |
|---|---|---|
| 1 | store/🧾️document/…/📦️pack-scan-and-fold:179 `step_bind_genesis` | current = base plus replayed suffix, not genesis |
| 2 | same:156 | none (identity digest); decode load packs before this phase |
| 3 | store/🧾️document/…/🔁️replay-and-targets:24 `EditReplay::new_counted` | start from base/start |
| 4 | store/🧩️composition/👥️space-member/…/🧾️document:48 `advance_document_snapshot` | `from` default = base of the requested prefix; `edit_ids_for_changes` (:8) and 🪪️member-facets/🧊️reference:276 skip load ids |
| 5 | store/🚪️io/📝️text/🗒️text-files…:226 `loaded_history_replay` | base/suffix |
| 6 | same:376 `print_document_text_with` | keeps printing genesis; ops text gains the load line, the file set gains the load packs |
| 7 | store/🚪️io/📝️text/📦️document-spr-pack…:294 `print_document_pack` | genesis stays; the .spr must carry every referenced load pack |
| 8 | store/🚪️io/📝️text/🔁️replay-ops…:329 `discard_parsed_envelope` | also retire load-pack owners |
| 9 | store/📦️codec/🏭️factory:105 `compile_dsl_impl` | none if the mirror means "initial"; otherwise mirror the base |
| 10 | same:350 `store_from_pair` (agent E) | decode load records before the first replay |
| 11 | store/✉️envelope:262 `try_into_fresh_snapshot` | also require no transitions/loads |
| 12 | store/🏗️initialization/🔁️replay:527 `bind_genesis` | runtime current = base plus suffix |
| 13 | store/⚙️engine/🗄️stage/…/🗄️durable-group:288, 327, 334 | pointer test "is this the genesis Arc" becomes "is envelope-owned" (genesis or a load snapshot), otherwise a load snapshot is retired twice |
| 14 | store/⚙️engine/🧯️close:165 | same ownership helper |
| 15 | …/🎞️live/…/📸️snapshot-reads…:97, 120, 153, 162, 259, 301 | same ownership helper |
| 16 | store/⚙️engine/🔭️derived-replay/📸️checkpoint-read:29 | preview state = base of the checkpoint's prefix |
| 17 | …/🎞️event-sourced-history-reprojection:93 `live_prefix_state` | start = max(ring entry, base); ring entries below the base are unusable |
| 18 | same:295 `prefix_state_recorded` | same rule for every candidate, including live and tail-undo |
| 19 | same:491 `live_base` | same rule |
| 20 | …/🛰️history-lane-commands…:247 `accept_quarantined_events` | suffix replay from base |
| 21 | …/🧮️time-travel-reads…:176 `refuse_blocking_history` | report replay from base |
| 22 | store/⚙️engine/📥️lifted/…/🌱️runtime-seed…:104, 119 | current and report replay from base (:105, :245 are identity) |
| 23 | …/🗑️store-wire-scratch-owner-and-fold-history:244 `fold_history` and 🚦️cursor-admission…:62 | cold projection from base; every caller is covered by this |
| 24 | …/📒️store-log-operations:611 `verify_genesis`, backbone relay and bootstrap (`persist_genesis`, `install_artifact_bootstrap`) | genesis messages unchanged; load packs need their own delivery (backbone, folder actor, bootstrap) |
| 25 | `🌎️hub/🧩️compositions/🌍️gis/💡️inference`:135, 144, 209 `current_parent` (agent A) | current parent = base plus suffix |
| 26 | `🌎️hub/…/📜️space-manifest`:246, `📂️open-space`:55 | already read genesis while ignoring edits; should read the current document |
| 27 | Undo/revert users of `edit.inverse` (store engine: 🧳️bundle, 📬️store-owners-batch…, 📒️store-log-operations:79, 🖱️store-cursor-operations:584, 📣️replay-invalidation…:243, 🛰️history-lane…:276) | a load has no inverse: reverting it replays from the earlier base |

No change: composition genesis builders (`🌱️local-genesis`, `🌱️genesis`), plugin ingress `A::genesis()` (ordinary edits).

## Property test: every fast path equals full replay

- **Oracle:** a test-only pure fold: genesis, then every applied id in order (edit applies, load replaces). No cache, ring, inverse or base helper.
- **Generator:** fixed list of seeds plus one env-overridable seed; steps drawn from apply, undo, redo, checkpoint, branch, checkout, repin, supersede, load, concurrent peer merge (both delivery orders), compaction, close and reopen. A failing run prints the seed and the shortest failing step prefix.
- **Sentinel:** genesis holds a marker entity that no loaded pack contains, and each load pack holds its own marker. A path that starts in the wrong place shows a wrong marker even when the later edits coincide.
- **After every step compare with the oracle:** live `current`; tail-undo cache; every prefix-ring entry; `live_base` and `prefix_state_recorded` for every length; `replay_suffix_partitioned` from every k; `fold_history`; cold reopen from the pair (`store_from_pair`, hydration runtime, initialization runtime); `.ops` text round trip; checkpoint-read and member-store projection of every checkpoint; hub `current_parent`; forward prefix digests against a freshly computed chain; the TypeScript fold on the same trace.
- **So a place cannot be missed:**
  1. Make `genesis.facts().snapshot()/share_snapshot()` crate-private behind `replay_base` and `identity_snapshot`; a source-scan test holds the callers of `identity_snapshot` to a neutral JSON allow-list, so a new reader fails the test until someone classifies it.
  2. Each fast path counts "served after a load"; the test fails when any counter is zero at the end, so an unexercised path cannot pass by default.
  3. Retirement is closed at the end of every run, which catches a load snapshot freed twice or leaked (rows 13 to 15).

## Action audit of editors a–l

Script: `T/action-audit.py` (`python3 <T>/action-audit.py --plugins <regex> [--editor <regex>] [--summary|--json]`). It reads the sources; ids come from the 12-20 composed descriptors plus sources, so it is heuristic. Verified only by `rustc -Zparse-crate-root-only`; no Cargo build, no tests.

| Editor | Fixed | Left, and why |
| --- | --- | --- |
| cad | approval `loadRawRequest`; arguments of 18 actions | — |
| fem 2d, 3d | solver settings of `setAnalysisSettings`; 3d `addMaterial` `nu`, `rho` | `field`/`value` (the single-control form of the same settings); 2d `rotate`/`scale`/`translate` out-of-plane axes |
| flow | arguments of `addWidget`, `runExtensionAction`, `removeGeneration`, `renameGeneration`, `updateGenerationValues` | script still lists the three generate-mode commands: it does not read `.with_args` on `mode_command` |
| gis | approval `importElevationGrid`, `importGeoJson`; arguments of `openSource`, `patchPositions`, `patchRoute`, `patchRoutes` | `positions` is the object form of `positionsJson` |
| architect | approval `importProgramRequest` | — |
| lowpoly | approval `loadMeshRequest`; `setActiveObject`, `setActivePaintLayer` | script still lists aliases the bridge folds (`id`, `index`) |
| animate | `addTile`, `deleteTile`, `patchTileCrops`, `renameTiles` | — |
| demonstrator | `changeSchema`, `setActiveExample` | — |
| forms | `discardResponse` | — |
| imperative | `addStep` position, `addStepAt`, `moveStep`, `moveStepAt`, `removeStepAt`, `setStepParams`, `setStepParamsAt` | — |
| layout | description of `pickImage` | — |
| block 2d, 3d, 5d | arguments of every finding | — |
| dag | `addNode` position, `moveMediaNode`, `renameDagNode`, `patchDagNodes` | — |
| draw | no findings | — |
| energy | no change | 10 listed descriptions come from the stale descriptor; sources generate description and approval per mutation |
| bim | not changed (edited by others) | 8 listed descriptions come from the stale descriptor; sources generate them |

Judgement calls: an action that opens a file picker whose file replaces content needs approval; additive imports and asset swaps do not (undo reverts them); values the host injects (`phase`, `reason`, `windowId`, `sourceRevision`) are not arguments; alternative spellings of one argument are declared once.

Edited in G's range before the split was applied: approval lines in procedural `generation3d` (`importDocumentRequest`) and process `process3d` (`loadModelRequest`); `seed` argument of mathematical `setAlgorithm`.

## LoadDocument step 2: the load in the fold (landed); steps 3+ not written

- Landed: `history_load_fold_edit(load, actor, timestamp)` in `📡️replication/🔗️causal/🔀️transition/📥️load/🦀️.rs` presents a load to the existing fold as an edit whose one operation is the load's transition id. The fold itself is unchanged.
- Fixture: `history` in `🧫️history-load/🔣️.json` (edit, commit, load, edit, undo, undo of the load, redo, and the checkpoint before the load). Rust test `a_load_is_an_undoable_entry_and_keeps_earlier_checkpoints` runs it through the real fold; TypeScript replays every listed state (history load 4/4 passed with Node and Vitest).
- Unverified: the Rust code and test are only parse-checked.
- Not written: the store replay, the `.spr`/wire record, the guest `LoadDocument` path and the MCP `history_get`/`history_apply` rows. Loading still discards earlier checkpoints.
- Reason: the replay base has to replace genesis at the 27 places above, inside retained-ownership and retirement code that several owners are editing. A missed place gives a wrong document without an error, and an unbuilt mistake there stops every plugin build. It needs compile and test turns on the store.
- Consequence: the store is part of every plugin component, so a plugin baseline built before step 3 has to be rebuilt after it.
- Next, in order: (3) `.spr` load record and transition variant, refused by stores until (4); (4) `replay_base(applied)` in the store with the full-replay property test above; (5) guest, shell, gateway and MCP rows. Step 3 is where channel version 26 changes.

## LoadDocument store step: not written (answer to the decision to stage it)

- Nothing was staged under `T/🗑️generated/D/load-document/`. Store replay, `.spr` record, guest load path and MCP rows are not written: it is a change through about 50 store and plugin files that read `edit.forwards` or genesis, and I could not do it completely and correctly in this turn. A partial merge would give wrong documents without an error.
- The plugin baseline should not wait for it.
- Choice A: an owner with a fresh context does the designed store replay with compile turns; plugins are rebuilt once more afterwards.
- Choice B (much smaller, changes the approved design): the load record keeps the previous document archive (`pack`, `spr`); undo of the load loads that archive back. No replay change. Earlier checkpoints are kept, but reachable only after undoing the load, and concurrent peer edits across a load need their own rule.
- Test lines for what exists (unbuilt):
  - `cargo test -p semio-framework-replication-history-tests history_load`
  - `cargo test -p semio-framework-replication-history-tests a_load_is_an_undoable_entry`
  - TypeScript: Vitest over `📡️replication/🟦️.ts`, name filter `history load`.
- No package named `semio-os-store` was found in the manifests under `🧰️framework/🛍️products/💻️os`.

## Norm crates (round 44)

Cause: machines with an older state republished over newer norm publications (g1-m07 at ~1797506630 over g1-m08; g1-m02/m04 at ~1797682560 over g1-m16). Restored the newer published versions; all touched paths are in `kept-files.txt`. Scripts and evidence: `🗑️generated/D/` (`reverts.py`, `scan2.py`, `restore.py`, `put.py`, `sym.py`, `scan.py`, `lost2.json`).

Written by hand, because no published version contains it:

- en1993: `thermal_plate_case`, `restrained_fire_bar_case`, `transient_restrained_bar_case`, the two module mounts and 30 input rows (`📚️inputs/🦀️.rs` and `🔣️.json`). The catalogue, solvers and tests had arrived without them.
- `NativeRetirementDecodeControl::receive_settled_receipt_effect_preserving` (value, `🛬️decode/♻️retirement/🦀️.rs`), which din4108 `zones-none.rs` calls; no published version has it. Test added later, see below.
- din4108 `maximum_bytes: SOURCE.len() as u64`; en1997 `pub mod eccentricity`; din18599 and din16798 module mounts; en1998 `-catalogue-inputs` dependency and `-pipe`/`-tank` crate names.

Open:

- Nothing was compiled or tested; parse checks only.
- The en1993 C93-36 expectation is settled, see below.
- Not restored (the newer side looks deliberate, from g1-m14/m17): compliance incremental units, `⚖️compliance/🦀️.rs`, din4108 evaluation-work and zones-none-admission, en1998 subset `Cargo.toml`.
- en1998 and other fixture JSON that went back and forth was left as it is.

## Norm crates that round 44 never reached (static check, nothing compiled or run)

Method: `🗑️generated/D/check.cjs` (tree-sitter: paths and names, call arity, struct fields, variants, trait members and arity, include targets, crate dependencies) over the dependents of the 17 failed crates and what they depend on (145 crates, now 0 findings), a key comparison of every norm app-surface macro call (`macro-keys.py`, 0 mismatches), and `batches.py`/`remaining.py` for publications lost by overwrite. The checker does not infer types: type, borrow and trait-bound errors can only show in a build.

Fixed:
- din18599: the photovoltaic operating mode (grid export) was in the editor, tests and fixtures, but a later publication of the same machine (g1-m08) had dropped it from the model, checks, SQLite io and schemas. Merged back into the current files: model enum and field, `din18599.9.photovoltaic.full-grid-export` check, SQLite column (Rust, SQL, TS), GraphQL, Proto, TS and JSON schemas, compliance test, four fixtures; `potsdam_pv_irradiation_kwh_m2` re-exported. If the removal was intended, this merge is the thing to undo.
- stdio step geometry: `📤️session-delivery` existed but was not mounted (ISO 16757 editor and the brep test import `StepSessionDelivery`); mounted, `semio-framework-job` added.
- iso16757 editor `Cargo.toml`: added the field-meta, handcrafted and spec-trace dependencies.
- C93-36: `en1993-c93-36/derive.py` (standard library only, from EN 1993-1-2 §3.2.1, Table 3.1, §3.4.1.1, §4.2.5.1) gives an end temperature of 445.44501420550273 °C for 10 kW/m², 100 1/m, 1800 s; +273.15 is exactly the expected 718.5950142055027. The expectation was right and the evaluator wrong: it emitted °C where a `Quantity` is SI (kelvin). Fixed in the evaluator; test and inputs unchanged. No third-party solver is installed (no scipy); the script cross-checks the temperature with an enthalpy integral (445.266 °C).
- Test for `receive_settled_receipt_effect_preserving` on the retirement loan: `retirement_loan_preserves_its_own_post_after_the_settled_one` in `🏭️construction/📦️effect/🧪️tests/retained-outcome.rs`.

Not changed:
- The older °C temperature quantities are fixed; see the next section.
- `semio-framework-3d-brep-engine` mounted `wire_topology` before its file existed (another worker was writing it); the file is there now.

## °C in temperature quantities (static only, nothing compiled or run)

Unit: `Quantity` is documented "SI units", `UnitId::Celsius.to_si` adds 273.15 and `format_quantity` prints temperature quantities with "K". The report quantities are therefore kelvin. The fields `fireExposures[].designTemperature` (en1993) and `thetaA` (en1999) stay °C (field-meta `UnitId::Celsius`).

No comparison mixed °C with K: both sides were °C everywhere, so no pass/fail changes. Wrong were the unit of the values (500 °C shown as "500.00 K") and, once corrected, the utilisation, which is now the ratio of absolute temperatures.

Changed results (every value +273.15; utilisation = (θ+273.15)/(θcr+273.15)):

| Row | Utilisation before → after |
|---|---|
| en1993 `1-2.theta`, showcase fire-ss | 0.8286 → 0.8786 |
| en1993 `1-2.theta`, families-fail fire-1 | 1.8700 → 1.5610 |
| en1999 `1-2.fire.theta-cr`, two feature rows | 2.0923 → 1.5556, 0.2047 → 0.5447 |
| en1999 golden scene (check marker, 7 strips) | 0.48 → 0.73, 2.77/2.78 → 1.92/1.93 |
| en1994 `1-2.4.3.theta`, golden scene | 0.31 → 0.54 |
| catalogue C93-13, C94-12 | same rule |

A failing check stays failing, but the utilisation is now closer to 1, and a passing one can cross a near-limit warning threshold.

Remedy write-back: `applyRemedy` wrote `required` unchanged into the field, which would have put kelvin into the °C fields. `remedy_value` (app-surface edit commands) converts when `current` is the field's value in kelvin. The en1993 design-temperature remedy now takes `current` from the field, not from the computed steel temperature.

Consumers converted: en1999 strip bindings and fire diagrams, en1993/en1999 diagram marker utilisations, the en1993 and en1999 Python oracles, two feature files, two golden scenes (edited by hand, byte comparison not run).

Fixtures: `🧪️tests/🧫️fixtures/🌡️temperature-remedy/🔣️.json` (write-back) and en1993 `📇️catalogue/🧪️tests/critical-temperature.json` (row and check, with the °C ratio beside it). Independent numbers: `en1993-c93-36/derive.py`.

Other norms: en1991 and din4108 already emit kelvin; en1992, en1995 and din18599 have no temperature quantity rows. Still °C and outside this request: din16798 (`🏠️zone-evaluation`) and vdi3805 (`🔥️heat-generator-and-operative-sheet-checks`). Their temperature differences (night setback) are correct.

## Round 53 norm errors (nothing compiled by this owner; parse and static checks only)

- en1998: `KINDS` lacked the six tank-shell kinds (368 against 374 group leaves); appended. All five `order = KINDS` norms now have one kind per leaf, none unknown or repeated; the other norms' catalogues match their leaf folders.
- din16798: the live schema, SQLite, wire, spec-trace and mutation files were a later partial redo (VE-31..33 only) on top of the g1-m07 rollback, so VE-28..30 and VE-34..54 (ventilation effectiveness, inspection evidence) were gone while leaves, checks, oracles and fixtures still used them. Restored the pre-rollback publication of 234 files, keeping the one later change (`artifact_persisted_binary_operation`). `check.cjs`: 0 din16798 findings.
- iso16757: the binary mutation codec now writes and reads `remove-selection-constraint.expectedId`.
- stdio step geometry: a later write had dropped the `📤️session-delivery` mount again; re-added.
- Open, iso16757 editor: `ArtifactCommandWork::uses_claimed_completion` / `step_with_completion` are not in the live trait (g1-m08 versions had them, later g1-server/g1-m14 versions do not) and `ArtifactOutputChunks::original_next_push_demands` is in no stored version of the media declaration.
- Open, din4108 editor: the job package compiles `⏱️context/🪟️facade/🦀️.rs`, which does not export `OriginalNativeFrameStatus`/`Source`/`Outcome`, `OriginalObservedReceivingPoll`, `OriginalObservedReceivingOutcomeExt`, `NativeRetirementDecodeControl` or the two decoder-failure projections; the publisher added them to the unmounted `⏱️context/🦀️.rs`, and `🛬️observed` is mounted only there. `ZoneRecoveryPostOwner::drive_after_retirement`, `drive_owned_take_retirement`, `drive_owned_clear_retirement` are in no version of `zones-none-admission.rs`, and `sliced_receiving_quote` is private.

## iso16757 and din4108 editors in the build copy (live untouched; files in `overlay-by-hand/`)

No older coherent state fits: the stored and git-base versions are the same rework, so the features were ported.

- iso16757 `exportStepGeometry` / `exportIfcGeometry`: `step_with_completion` + `uses_claimed_completion` → `step()` returning `CompleteDownload`; `next_original_push_demands`; `📤️step-output/📬️publication.rs` (claimed-completion publication) is no longer included. Both actions work; nothing refused.
- din4108 `evaluateUnits`: the `build_selected_evaluation_job` override and `🎯️evaluation-work` modules are removed from the copy, so it runs through the same retained command as the other norm editors. Nothing refused. Lost until the framework side is published: the sliced zones-none evaluation with its own progress and cancellation (needs OriginalNativeFrame*, OriginalObservedReceiving*, NativeRetirementDecodeControl, `ZoneRecoveryPostOwner::drive_*retirement`).
- Checked with plain `rustc --emit=metadata` against the existing round metadata (no Cargo): both editors and both hub norm editor apps type- and borrow-check with 0 errors. Not run: tests, the whole `semio-hub-norm` composition. `🏭️bridge` depends only on mutations/models (unaffected).
