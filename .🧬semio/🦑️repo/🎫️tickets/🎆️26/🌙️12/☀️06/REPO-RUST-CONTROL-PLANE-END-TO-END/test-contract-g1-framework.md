# Test contract g1-framework

Group: the 12 case dirs of `g1-framework.txt` (the stray `🔣️.json`, `🥒️renderer-inputs.feature` and `🧬️schema` entries belonged to those cases and are gone).

## Result

Contract probe (`🗑️generated/test-contract/g1-framework/probe-g1.ts`, one pass over every case, run with `repo tools exec --light bun`): **12 of 12 cases, `blocking=0`** (`probe-g1-light.out`). Every file listed as a stray in `g1-framework.txt` no longer exists.

NOT verified at run time: no `test-parity` run, no `repo typecheck` and no Rust compile finished. The machine has about 5 GB available against a 3.3 GB floor plus the request, and 80+ probes of all agents sit in the capacity queue ("not enough free memory ... other programs hold the rest"). The only run that fit was the `--light` probe. A parity run of the gate case is queued (`parity-gate.out`); treat all runtime cells below as open.

Detail per fork: `test-contract-g1-framework-A.md` (text, viewer, expression), `-B.md` (graph, storage, process), `-C.md` (replication, value).

## Cases

| Case | Oracle (registered where) | Adapters | Probe | Run |
| --- | --- | --- | --- | --- |
| `2d/📝️text/⚓️alignment` | `chromium-native-canvas` (Playwright 1.64.1, native canvas `fillText`), `📝️text/🔮️oracles` | TS: subject = bundled `paintDrawingScene`, oracle = native canvas; both project a pixel digest | 0 | no, Chromium not provisioned here |
| `3d/.../🖥️viewer/🎭️stage` | `three-solid-geometry` (three.js; gained capability `model.viewer.stage`, profile `model-viewer-float-v1`), `🗿️model/🔮️oracles` | TS: Stage, `sceneOfGeometry`, `mergeScenes` vs three Box3, SkinnedMesh, Triangle, distances | 0 | no |
| `🧮️expression/📜️conformance` | `expression-python-ast-networkx` (ast, math, decimal, networkx 3.6.1, jsonschema 4.26.0), `🧮️expression/🔮️oracles` | Python oracle (pytest file converted), Rust subject (`sut`, host `Json`); crate `[[test]]` removed | 0 | no, Rust never compiled |
| `🕸️graph/🧩️native-prerequisites` | `networkx-native-prerequisites` (ancestors, topological generations), `🕸️graph/🔮️oracles` | TS subject (`withNativePreparation`), Python oracle | 0 | no |
| `💾️storage/🎟️gate` | `python-sqlite3-native-storage` (CPython sqlite3 recursive lineage CTE), `💾️storage/🔮️oracles` | TS: real reservation gate vs oracle; fixture moved to `🧪️tests/🧫️fixtures/🎟️gate/` | 0 | queued |
| `🏃️process/.../⏳️renewable-cleanup-funding` | `python-sqlite3-script-process`, `📥️invocation/🏃️process/🔮️oracles` | TS adapter, 1 differential scenario | 0 | no |
| `.../🌊️drain` | same | TS adapter, 4 differential scenarios | 0 | no |
| `.../📈️progress` | `sqlite-script-progress` (bun:sqlite), same manifest | TS adapter, 26 scenarios | 0 | no |
| `📡️replication/🚪️io/🏛️ownership` | `replication-io-protobufjs` (protobufjs 8.8.1, minimatch 9.0.3, Ajv, node:crypto) | TS subject and oracle, 7 scenarios | 0 | no |
| `🎮️mutation/📦️unpublished-owner` | `unpublished-owner-sqlite` | TS oracle, Rust subject (`sut`) | 0 | no, Rust never compiled |
| `🔗️source/🔐️custody` | `clone-source-custody-sqlite` (bun:sqlite + Ajv) | TS subject and oracle | 0 | no |
| `♻️retirement/⏱️work` | `retirement-sqlite` (bun:sqlite + Ajv 8.20.0) | TS oracle, Rust subject (`sut`); `🧬️schema` dir removed from the case | 0 | no, Rust never compiled |

## Shared edits outside the cases

- `🔒️dependencies.json`: playwright reclassified `test-oracle`; protobufjs and minimatch `test-oracle`; Ajv, networkx and jsonschema carry the new oracle ids; `bun:sqlite` row added.
- Legacy runners removed: ownership import and native unpublished-owner cargo laws in `📡️replication/📦️packages/🦀️rust/📜️script.ts`, `test-clone-source-custody` in `🌱️value/📋️project.json`, the pytest call in `🧮️expression/🧪️tests/🔬️rust-package-commands`, the alignment entry in `◻️2d/🧪️tests/🎚️config/🟦️.ts`, the `[[test]]` and dev-dependencies of the expression crate.
- The shared Rust `Work` helper moved to `♻️retirement/🧪️tests/🔬️unit/⏱️work/🦀️.rs` (8 `#[path]` consumers updated).

## Known weaknesses (honest)

- `📈️progress`: the 26 legacy test bodies became 26 scenario functions that still self-judge against their inline bun:sqlite reference; the oracle handler returns the same verdict, so the parity comparison itself is trivial. Splitting each body into an oracle half and a subject half remains.
- `🌊️drain`, `⏳️renewable-cleanup-funding`: the oracle is a SQL rule table restating the admission and funding rules, not an independent execution.
- `🎭️stage`: "pixels equal the one-document world" and the tint and prefix-draw checks have no third-party renderer; the oracle states them as laws.
- `📜️conformance`: `canonical-text` and `syntax-errors` rest on committed vectors; Python has no counterpart of the Semio printer or error spans.
- `🧩️native-prerequisites`: `🥒️renderer-inputs.feature` was deleted because its scenarios need the draw-playground catalog of `✏️s/🧑‍💻dev`, whose own legacy bun test (outside this group, untouched) still covers them with Nx. Nx is classified `repository-tooling`, so networkx replaces it as the oracle of the remaining two scenarios.
- Runtime state of all Rust adapters and every TS typecheck is unknown until capacity frees: run `repo run @semio-tech/repo-test-domain:test-parity -- quick --case <slug>` per case and `repo typecheck --no-importers` on the touched `🟦️.ts` adapters.
