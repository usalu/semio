# Play build exceeds the owner admission budget (1354 > 1000)

## Symptom

`repo run @semio-tech/semio-tech-play:build` fails in planning (exit 75): 1354 owners, budget 1000 (over by 354); edges `selection` 1, `file` 1342, `task` 11; heaviest admitters `draw-drawing-rs` 690, `flow-plugin` 277, `puzzle-2d-rs` 182, `semio-tech-play` 93, `puzzle-5d-rs` 67, three more with 11 or fewer.

## Where the check lives

- Budget table and default (1000): `🏗️build/🕸️graph/🚪️admission/💰️budget/🧬️schema/🔣️.json` (`defaultOwners`, `budgets[]`; rows carry `measured` or `observedAtRefusal`).
- Judging and text: `💰️budget/🟦️.ts` (`budgetOfSelectionV1`, `scopeBudgetGuardV1`, `refuseOverBudgetV1`); text key `host-graph-scope-budget` in `🏡️resident/🧬️schema/🔣️.json`.
- The walk that counts: `closeBuildOwnerAdmissionV1` in `🕸️graph/🚪️admission/🟦️.ts`. The "heaviest admitters" are the owners that first admitted the most others (`origin.by`), the kinds are the edge that first admitted an owner. A `file` edge is created when an observed owner lists a file whose source owner is a different owner (`value.files` -> `sourceOwner(file)`, line 289).

## Root cause (measured)

Not the input globs. The taxonomy `inputPatterns` (`routing/**/*.ts`, `graph/🛂️manifest/**/*`, the artifact manifests) land in 1 to 44 owners each (draw artifact 44 owners, routing 1, graph manifest 1).

The file edges come from the native observation of the generator owners. `discoverBuildOwnerAdmissionFactsV1` (`🔎️owner-discovery/🟨️.mjs`) treats every selected target of an owner whose `metadata.semio.execution.kind` is not `"source"` as a native (compile) target (`nativeTargets`, line 409; `buildNativeSourceObservationV1` answers `compile`), and then `observeNative()` adds the `Cargo.toml` of every crate in the transitive Cargo path-dependency closure of the owner (`nativeDependencyRoots(..., tests=true)`) as `files`, so each crate's owner is admitted through a `file` edge. The nine `graph-generate` targets of the generator owners (`@semio-tech/draw-drawing-rs`, `flow-plugin`, `trinity-rewriting-rs`, `puzzle-2d/3d/5d-rs`, `reasoning-wires-rs`, `trinity-jack-rs`, `writer-writer-rs`) declared no execution kind, although they run `repo ./📜️script.ts graph-generate`, a TypeScript script that reads manifests and writes `🤖️generated`; no Rust is compiled. Before today's fix of owner discovery (`withReleasePipelinePreparation`, see `graph-slice-taxonomy-dependency.md`) the play closure never reached these targets, so the Cargo closures were never admitted.

Evidence, all measured on this tree with `play-build-graph-budget/measure-cargo-closure.ts` (the real `nativeDependencyRoots`) and `measure-files.ts` (the real `discoverBuildOwnerAdmissionFactsV1`):

| generator target | Cargo closure roots (file edges it adds) |
|---|---|
| draw-drawing-rs:graph-generate | 698 |
| flow-plugin | 851 |
| trinity-rewriting-rs | 957 |
| puzzle-2d-rs | 935 |
| puzzle-3d-rs | 714 |
| puzzle-5d-rs | 1134 |
| reasoning-wires-rs | 812 |
| trinity-jack-rs | 547 |
| writer-writer-rs | 885 |

The union of these overlapping closures with the play project's own 93 gives the 1354 owners; `draw-drawing-rs` alone is first admitter of 690 (698 roots minus roots already admitted). Discovery of `draw-drawing-rs:graph-generate` alone did not finish within 500 s before the change (it walks the whole Cargo closure).

## Decision

(a), over-broad observation, not (b). The play site does not legitimately need these crates to run a generator, so a budget row would only have hidden a wrong observation; a row would also have to be about 1400 and would grow with every crate.

## Change

Schema-first: the execution contract (`🏃️execution/🧬️schema/🔣️.json`, `Source`) already says "this target runs source, not compiler output"; 51 project manifests use it, among them the sibling generator `typegen` of `🎭️actor`, which also sets `sourceInputObservation: "freshness"` (its declared inputs are the observation, no compile closure). The same two declarations now sit on `graph-generate` of all nine taxonomy generator owners (every `generatorContracts` entry whose target ends in `:graph-generate`):

```json
"metadata": {"semio": {"execution": {"version": 1, "kind": "source"}, "sourceInputObservation": "freshness"}}
```

Files: the `📋️project.json` of the nine owners (applied by `play-build-graph-budget/declare-graph-generate-source.py`, which reads the owner paths from the taxonomy so no owner is special-cased). The declared `inputs` of the targets and the taxonomy `inputPatterns` stay as they are: they are exactly what the generator reads (own manifests, the routing and graph manifest sources of its script).

New test: `🏗️build/🧪️tests/🕸️graph/🏷️generator-execution/🟦️.ts` asserts that every taxonomy graph generator target declares `source` execution and `freshness` observation, so a tenth generator cannot reintroduce the Cargo closure.

No budget row was added: the schema default of 1000 applies again.

## Measured closure

- Before: 1354 owners (refusal of the coordinator's run); per generator 547 to 1134 Cargo roots.
- After, one generator: `draw-drawing-rs:graph-generate` observation lists 464 files in 11 owners (367 files in `framework-process`: the TypeScript import closure of the script, 59 in the workspace root), 9 dependencies; 3 min 45 s total for the measuring process, which includes loading the build implementation, against more than 500 s without finishing before. A static import walk of the script gives the same 11 owners.
- After, whole play closure: 565 admitted owners (before: 1354, budget 1000), no refusal.

## Tests

- `build/🕸️graph/🚪️admission/💰️budget/🧪️tests/🟦️.ts`: pass.
- `⚡️caching/🧪️tests/🧬️generator-ownership` and `🧊️preparation` (taxonomy generator contracts): pass.
- `build/🧪️tests/🕸️graph/🛂️admission`, `🌱️native-scope` (includes the release-pipeline generator test of the previous fix), owner-discovery `🔁️observation` and `📜️contract-rows`: pass (7 of 7 files).
- New `🏷️generator-execution`: pass.

## Plan check

`repo inputs @semio-tech/semio-tech-play:build` is not a budget check: `inputs` implies `--exclude-dependencies`, so the closure is the play owner alone (1 owner; the command then ended in an unrelated in-flight edit: `repositoryCommandReadsGraphV1 is not a function` from `🧭️selection`). The planning-only path that evaluates the budget is `repo run @semio-tech/semio-tech-play:build --dry-run`; its admission walk finished with 565 admitted owners (progress line "565 zugelassene Projekte", slice read of 558 owners started) and no `host-graph-scope-budget` refusal. I stopped the dry run during the slice read to give capacity back to the coordinator; the budget decision is made by the admission walk, which had completed. The coordinator's `repo run ...:build` is the final confirmation.
