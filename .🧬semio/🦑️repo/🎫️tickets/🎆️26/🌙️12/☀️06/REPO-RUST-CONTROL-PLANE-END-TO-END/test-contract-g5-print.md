# test-contract g5-print

Group `g5-print`: 15 cases under `🧰️framework/🛍️products/📓️print`. Parts: this file (parent: 10 cases and the oracle manifest), `test-contract-g5-print-A.md` (native-chart-grammar), `test-contract-g5-print-B.md` (thesis, page-chrome, frame-junctions, assignment). Probe status of every case is in the table at the end.

## Oracle manifest (`print/🔮️oracles/🔣️.json`)

- Capabilities added: `ajv` gets `print-compilation-entry`, `print-io-ownership`, `viz-chart-inference-result`, `viz-chart-specification`; `d3-array` gets `viz-chart-layout-grammar`, `viz-chart-transform-grammar`, `viz-inferred-layer-pipeline`; `d3-scale` gets `viz-chart-mutation-inference`, `viz-render-scene-graph`, `viz-scale-color-authored` (forks added `viz-native-chart-grammar`, `viz-page-chrome`, `viz-frame-junctions`).
- The `render-scene` no-oracle decision was removed: the case now declares `@oracle-d3-scale` for the same capability, so a no-oracle decision would be misuse.
- No new oracle, no new dependency. `minimatch`, `pdfjs-dist`, `pngjs`, `d3-polygon`, `d3-random` and `@asamuzakjp/css-color` are classified `repository-tooling` in `🔒️dependencies.json`, so none of them was registered as an oracle.

## Cases of the parent

| case | oracle | adapters | what changed |
| --- | --- | --- | --- |
| `🚪️io/🧪️tests/🏛️ownership` | ajv (`print-io-ownership`, `ordered-json-v1`) | TS | the script-style test became one differential scenario. Subject: own codec regex and path rule. Oracle: ajv schema with a negated `pattern` for semantic owners and a path `pattern` for I/O owners. The import side-effect callers (`🚪️typed-inference`, `🚪️io/🪶️sqlite/📸️snapshot/🧪️tests`) no longer import it; the case replaces them. |
| `🔨️modules/🖨️tectonic-template-compilation/🧪️tests/🚪️entry` | ajv (`print-compilation-entry`) | TS | two scenarios: workspace authority of the actual router built from the host's genuine invocation (oracle: caller workspace, source checkout, ajv command branches), and malformed-command refusals (oracle: ajv rejection of the arguments). `🔣️.json` and `🧬️schema` moved to `🧫️fixtures/`. |
| `📜️chart-specification` | ajv | TS (existing) | feature tags (`@capability-viz-chart-specification`, `@comparison-ordered-json-v1`). |
| `📜️chart-inference-result` | ajv | TS | seven feature scenarios plus the semantic/text boundary check got ids and handlers; the 49 neutral vectors are partitioned by name into scenarios (subject: owned `validateJsonSchemaSubset`, throws on disagreement with the vector; oracle: ajv 2020-12). `🔣️.json` moved to `🧫️fixtures/`. |
| `🎨️authored-color-scales` | d3-scale (`viz-scale-color-authored`) | TS | six scenarios with ids and handlers split from the one flat check list (colour contract, preset paints, UTC intervals, unknown fallbacks, missing render, nice). Four fixtures moved to `🧫️fixtures/`, importers fixed. |
| `🎬️render-scene` | d3-scale (`viz-render-scene-graph`, `viz-probe-coarse-v1`) | TS | switched from the no-oracle decision to d3-scale; the grammar outline and a new `legend-foreground` scenario are differential, the structural scenarios stay conformance with the written vectors. Four fixtures moved to `🧫️fixtures/`, importers fixed. |
| `🧬️chart-transform-grammar` | d3-array (`viz-chart-transform-grammar`, coarse) | TS | tags, fixture moved. |
| `🧬️chart-layout-grammar` | d3-array (`viz-chart-layout-grammar`, coarse) | TS | split into `all-layout-kinds` and `layout-customization` over the two fixtures (parameterised native compile and reference); both fixtures moved. |
| `🧮️inferred-layer-pipeline` | d3-array (`viz-inferred-layer-pipeline`) | TS | Outline rows now carry `id`; adapter answers each row from the kernel's own layer checks (subject against d3 reference computations). Fixture moved, probe-script import fixed. |
| `🧬️chart-mutations` | d3-scale (`viz-chart-mutation-inference`) | TS | twelve scenarios with ids/levels/modes and handlers over the existing check list (replay, atomic rejection, CSS paints, closed output, event-loop and layout cancellation, deterministic publication, browser worker). The Rust cargo tests (`🦀️.rs`, ~20 `#[test]`s over crate internals) left the case: moved verbatim to `🧪️tests/🥣️companion/🔬️chart-mutation-laws/🦀️.rs` and re-included by the companion crate. |

## Remaining debt (honest)

- `🧬️chart-mutations`: no Rust adapter. A Rust adapter must register every scenario, but the event-loop, layout-cancellation and browser-worker scenarios are TypeScript-only, and the Rust tests use crate-private items. The Rust laws stay as a legacy cargo module in the companion crate (not a case, not contract-governed).
- Handlers of `🧬️native-chart-grammar`, `🎓️thesis`, `🏷️page-chrome`, `🧩️frame-junctions` and `📝️assignment` have the weak spots listed in the A and B parts (literal-acceptance oracles for source-lint scenarios).

## Verification

See the end of this file for the probe and run results as they were obtained.

### Probe (live tree, `repo tools exec --light bun -- contract-probe.ts "📓️print"`)

- Final run: `cases=119 blocking=0`, covering all 15 cases of the group (the two forks' parts included). The first full run after my edits found 3 breaches in `🧮️inferred-layer-pipeline` (a duplicated `Feature:` line from my header insertion), fixed and re-probed clean. The plain `repo tools exec bun` form was queued behind 40+ capacity waits for over 30 minutes, so the probe was run with the documented `--light` option.
- Fixture URIs: only `shared://`/`asset://`/`schema://` resolve; the entry case's private fixture is therefore read by import, not named in the feature.

### Not verified (machine capacity)

- `repo typecheck` of the ten touched adapters ran 40 minutes behind memory waits and was cancelled by me (exact PID); no result.
- `test-parity` (`--owner …/📓️print/🚪️io --case ownership`) never left the capacity queue and was cancelled; no case of the group was executed. Handlers that depend on host facts need a first real run: the entry case uses `ctx.invocation` as the genuine invocation (legacy used a private repository workspace), `render-scene` `legend-foreground`, the 20000-row cancellation and browser-worker scenarios of `chart-mutations` (`@level-long`), and every `@level-long` scenario of `native-chart-grammar`, `chart-layout-grammar`, `chart-transform-grammar`.
- Rust compile of the relocated companion module (`🥣️companion/🔬️chart-mutation-laws/🦀️.rs`, only its `#[path]` include changed) was not run.