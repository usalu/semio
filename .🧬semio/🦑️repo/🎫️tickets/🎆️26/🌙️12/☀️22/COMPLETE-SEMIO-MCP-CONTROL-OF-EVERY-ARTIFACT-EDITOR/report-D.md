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
| energy simulation | `🔋️energy/…/✏️editor/🖥️editor-impl/🦀️.rs:151` (`EnergySimulationRunJob`) | **NOT DONE**, see below |
| process3d placement preview | preview panel | built: `s.process.process3d.preview` (input `machineId`, `capabilityId`, optional `position`, published request and result schema). Generic rules only: the per-machine placement planners of the workpiece window, which also read the selection, are **not** included |
| bim diagnostics, wfc, generation3d, gltf, jack topology, media durations | - | already returned by an inference |
| sequence, dag, equation | no further computed result found by search of the editor code | topology only; see the child finding |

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

## Energy simulation: not done

No service and no code. `EnergyJob`/`EnergyBatchRun` work under an original-owner contract (grants, paid close, abandonment registry, `Drop` checks). A multi-step inference needs a `RetainedArtifactInference` of the size of the wfc `BitmapRoute` with exact retirement accounting; written without a compiler it would most likely break the energy crate for everyone. Design for the next pass, in the simulation-session crate: stages capture (`CaptureCensus`/`ModelCapture`) → `EnergyJob::new` → `EnergyBatchRun::admit` → `step` per turn, progress and partials from `cursor()`, then `take_results` and `close_step`. The template comes from the request, because an inference has no config store.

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
