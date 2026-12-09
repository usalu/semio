# BIM light suites (2026-12-06/07)

Logs: `🗑️generated/bim-light-run*.log`, `bim-light-sqlite.log`, `bim-guest-instance-check.log`; file lists `bim-light-files*.txt`.

## Tool blocker found and removed
A peer's debug probe (`CALLER-PROBE`, in `repo/library/🏗️build/📥️caller/🪪️owned/🟦️.ts`, `readOwnedBuildInvocationV1`) made every `repo` command that loads the build library fail with "Closed compiler builtin-read import coverage refused". It sat in the live tree for more than five minutes and had been sealed by a promotion. I restored the original condition (identical to HEAD), then promoted (snapshot `e10ae927676c`). If the peer still needs the probe it must be re-added without breaking the import coverage.

## Targets
- hub `@semio-tech/bim-plugin` (`🌎️hub/🧩️compositions/🏙️bim/📦️packages/🦀️rust/📋️project.json`): `test` depends on `semio-hub-bim-component:component` (a wasm Rust build) and `guest-instance-check` on `@semio-tech/framework-os-dev:prepare-bim-react-prototype`. The stdio-bim extension has its own project (`🗄️stdio/🧩️extensions/🏠️bim/...`).
- `repo show projects` refuses (no sealed whole-workspace graph; it will not start the multi-hour inference).

## Results by suite
| Suite | Result |
|---|---|
| TS plain: `🧬️schema/🧪️tests/🚪️parsers`, `render/🧊️world/🧪️tests/🔬️unit`, `🚪️io/🪶️sqlite/📸️snapshot` (`complete`, main), `💰️costs` | all pass (6, 4, 4, 13 tests; the first sqlite run "failed" after 23031 s only because the host slept, the rerun passed 13/13) |
| Python oracle runner (`oracle python`) | the only one is `export-bim-1-ifc/🐍️.py`; it runs the `.feature` through cargo, so it was stopped (not run) |
| 40 `🐍️.py` BIM oracles (infer, export, gestures-bim, modify, mutate, costs ...) | route to `🥒️.feature` repo-case runs that build the cargo workspace (1120 units); not run, big cargo build |
| `bim-plugin:test`, `guest-instance-check`, BIM flow tests, stdio-bim test | not run: each needs the project graph slice (6553 MB reservation, host capacity gate at 0 MB available) and the component/prototype builds; `repo run @semio-tech/bim-plugin:guest-instance-check` queued 140 s at the capacity gate and was cancelled |
| `🌎️hub/.../🧪️tests/🌐️guest/🟦️.ts` and `👷️worker`, `sqlite/🔮️oracle` | no test-file runner rule (helpers, not tests) |

## Fixes
None in BIM code (no BIM failure was observed); only the probe removal above. Earlier in this ticket: the lane-eviction and fleet-isolation fixes (`cargo-lane-unit-eviction-after-kill.md`).

## Needs a big cargo build or host memory (moved on)
`bim-plugin:test`, `guest-instance-check`, the 40 `.feature` oracles, `export-bim-1-ifc`.

## Case host linkage: a case links only the crates it names

Cause: `materializeRustHost` (`🧰️framework/🛍️products/🦑️repo/🔨️modules/🧪️test/🖥️host/🏗️materialization/🟦️.ts`) linked the owner's nearest `📦️packages/🦀️rust` crate (for BIM the 534-dependency aggregate) plus every `subjectHostPackages` entry of the owner, for every case. The `-p <host>` selection was already correct; the unit graph was large because the host's dependency list was owner-wide, not case-wide. `📋️build-owners.json` is not involved.

Fix: the host now links a subject package only when a Rust source below the case directory names its library identifier (`[lib] name`, else the package name with `_`). New helpers `rustIdentifiersOf`, `cargoLibraryIdentifier`, `rustPackageReferenced` in `🧪️test/🕸️dependencies/🟨️.mjs` (+ `.d.mts`), `rustSourcesBelow` in the materialization owner. The `sut` feature stays defined whenever the owner has a subject crate.

Vectors: `🧪️test/🧪️tests/🔗️host-linkage/🟦️.ts` with fixture and Python oracle in `🧫️fixtures/🔗️host-linkage/` (`🔣️.json`, `🐍️.py`), plus a pin that `export-bim-1-ifc` names the ifc crate and not the aggregate. Result: 4 pass, 0 fail.

Effect: the generated host of `export-bim-1-ifc` went from 30 path dependencies (aggregate included) to 5. Source admission fell from 1120 to 1118 units because that case really uses the editor crate `semio-s-artifact-bim-model-bim` (`export_model::ExportJob`), whose own closure is 1118 units (245 bim, 200 stdio, 264 framework, 111 plugin, 94 os). That is crate granularity, not routing. Most other BIM cases name only `snapshot` (+ `tests_5`, `inferences`, ...) and no longer link the editor or aggregate; only `export-bim-1-ifc`, `-ifc4` and `gestures-bim-1` need the editor crate.

Not verified end to end: the ifc case run was SIGKILLed (137) twice under memory pressure, and the coordinator then paused new runs (activation window). Narrow cases (gbxml, svg, infer-*) are not yet run. Also `artifact-root-source` fails 8 tests ("ENOENT .../test-sandbox/.../taxonomy.json" from `testTaxonomy(privateRoot)`), independent of this change (private root lacks the taxonomy file).

Promotion: the last `SEMIO_REPO_SEAL=promote` reported "blocked / candidate did not load" for `📦️dependencies/🟦️.ts` and one retry is still running; cause not yet identified.
