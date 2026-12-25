# 🕸️ Engine work package: state on 24 December

Crate `semio-s-trinity-port-graph-rewriting` (`✏️s/🔌️plugins/🔱️trinity/🗿️artifacts/♻️rewriting/🔨️modules/🕸️port-graph-rewriting`). The first and second wave of the engine are built, tested and benchmarked.

## Evidence

| Command | Result |
|---|---|
| `sh engine/test.sh` (overlay build, shared lock) | 10 tests passed; benchmark ran |
| `sh native-test.sh engine -p semio-s-trinity-port-graph-rewriting` (native lane, same sources) | 10 tests passed |
| `uv run --no-project --with networkx==3.6.1 --with 'jsonschema>=4.26.0' python3 -I 🧪️tests/🔮️oracle/🐍️.py check` (crate folder) | 273 vectors and 204 conformance cases, 0 mismatched |

## Added in the second wave

| Feature | Behaviour | Vectors |
|---|---|---|
| `any`, `free` ports | bound per match into `Match.ports`; used by edges, right ports, expressions, forbidden and ensured patterns | `second-wave.json`, `random.json` |
| `with_domain` | templates, `links`, `exclusivePorts`; miss reason `inadmissible` | `second-wave.json`, `random.json` |
| mode `all` | conflicts only on changed elements, exclusive ports and `free` ports; a conflicting match is reverted | `second-wave.json`, `rewriting.json`, `conformance.json` |
| `unknown-property` | run warning, budgeted scan before the first step | `second-wave.json`, `random.json` |
| new kinds | the right `kind` of preserved nodes, edges and ports; no separate field | `preserved-kinds-take-the-right-kind` |

The semantics are in the crate `README.md`, the interface in `engine-interface.md`.

## Choices made where the documents are silent

- The `any` names of one pattern node always bind different ports, also with `injective: false`.
- `links` are ordered `source` to `target`; a domain for undirected ports lists both directions. An edge end without a port is not restricted.
- In mode `all`, attaching an edge to a port another match took as `free` is a conflict, with or without a domain.

## Changed expectations (the old mode `all` rule and the new warning)

`conformance.json`: `all-overlap-path`, `all-star-overlap`, `symmetric-all-mode` (graphs), `assign-absent-removes`, `assign-null-on-created`, `invalid-field-absent-to-x`, `observed-by-edge-property-name` (warnings). `rewriting.json`: `all-non-overlapping` is now `all-shares-unchanged-nodes-along-a-path`. `random.json` is regenerated.

## For `compile_rule`

Fill `PatternPort.any` and `free`; `newKind.or(kind)` on the right and `kind` on the left; ports by role; `Strategy.times`; `ForbiddenPattern.condition`. Domain adapters call `with_domain` on `Rewrite` and `MatchSearch`, and a `selected` match carries its `ports`.

## Benchmark

2,000 units per turn, bench profile, on a loaded machine. Every turn stayed under 16 ms.

| nodes | edges | pattern | first match ms | all matches ms | matches | longest search turn ms | exhaustive steps | ms per step | first step ms | all-mode matches | all-mode step ms | longest rewrite turn ms |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1000 | 3300 | edge | 0.708 | 5.8 | 3000 | 0.71 | 200 | 0.043 | 4.81 | 3000 | 29.7 | 2.25 |
| 1000 | 3300 | triangle | 0.389 | 2.2 | 300 | 0.40 | 100 | 0.576 | 4.69 | 100 | 8.2 | 2.22 |
| 1000 | 3300 | star | 0.405 | 15.7 | 5610 | 0.48 | 200 | 0.174 | 4.63 | 935 | 43.7 | 2.23 |
| 1000 | 3300 | any-port edge with domain | 0.475 | 12.5 | 3000 | 0.78 | 200 | 0.067 | 4.85 | 3000 | 41.5 | 2.27 |
| 10000 | 33000 | edge | 0.362 | 36.9 | 30000 | 0.43 | 200 | 0.042 | 50.90 | 30000 | 323.1 | 9.58 |
| 10000 | 33000 | triangle | 0.520 | 24.0 | 3000 | 0.52 | 200 | 1.200 | 50.72 | 1000 | 90.5 | 2.70 |
| 10000 | 33000 | star | 0.428 | 162.7 | 56610 | 0.52 | 200 | 0.177 | 48.02 | 9435 | 459.1 | 12.41 |
| 10000 | 33000 | any-port edge with domain | 0.571 | 121.3 | 30000 | 0.57 | 200 | 0.062 | 50.63 | 30000 | 422.9 | 10.08 |

`first step ms` and `all-mode step ms` are whole steps spread over many turns.

## Not verified

- Turn times with `exclusivePorts`, `free` ports, ensured groups under a domain, mode `all` with many reverted matches, and rules that read properties (the warning scan). The benchmark has none of these.
- `Rewrite::new`, cloning and dropping a graph are not timed.
- Dependents were not built by this package. No public signature changed; `Domain` now reads and writes `exclusivePorts`.
- `conformance/oracle.py` in this ticket, the separate reference behind `author.py`, still has the old mode `all` rule and no `unknown-property`; the crate oracle is current.
