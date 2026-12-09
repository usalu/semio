# Test contract g2-ui-A: charts, pointer-routing, window-contour

Probe (`repo tools exec --light bun -- contract-probe.ts <case>`): `blocking=0` for all three cases.
Run status of `test-parity` and `repo typecheck` is in the last section.

## 🔬️charts (`@capability-tui-charts`, `@oracle-tui-charts-d3`)

- Oracle: `tui-charts-d3` (javascript): d3-scale 4.0.2 (`scaleLinear`, `scaleThreshold`), nested d3-array 3.2.4, d3-format 3.1.0 and decimal.js 10.6.0. All four are already in `node_modules`, root `package.json` and `bun.lock`; baseline entries are `test-oracle` with the oracle id.
- Adapters: `🦀️.rs` (subject, 16 scenarios, `Adapter::new("rust").subject(..)` under `feature = "sut"`) and `🟦️.ts` (oracle).
- Differential scenarios: `scale-quantization`, `level-thresholds`, `column-resampling`, `value-formatting`. The oracle recomputes every value from the vector inputs and throws when it disagrees with the committed Python vector (checked by running every oracle handler against the fixture: all 16 answer, none throws).
- Conformance scenarios (specification snapshots held in the fixture under `snapshots`, one array per scenario id): sparkline vectors, sparkline/line chart/gauge/stat snapshots, sparkline range and aggregate, gauge polarity, paint roles. The oracle answers with the pinned rows.
- Migrated: the whole legacy `🦀️.rs` test file (the `SNAPSHOTS` table moved into `🧫️fixtures/📈️charts/🔣️.json`) and the in-crate companion crate `semio-ui-tui-charts-laws` was deleted, with its `Cargo.toml` workspace member line, its `Cargo.lock` package and its `📋️build-owners.json` entry. The inline assertions (fixed range, low-is-bad levels, painted roles) became snapshot entries.

## 🖱️pointer-routing (`@oracle-tui-pointer-routing-cli-truncate`)

- Oracle: `tui-pointer-routing-cli-truncate` (javascript): cli-truncate 4.0.0 with nested string-width 7.2.0, plus the routing model of the legacy vitest file. `cli-truncate` changed from `repository-tooling` to `test-oracle` in the baseline.
- Adapters: `🦀️.rs` (subject: replays every case in `semio-ui-tui-engine`, paints the scene, reads chip layout) and `🟦️.ts` (oracle, `defineTestAdapter`).
- Scenarios: `chrome-controls-carry-their-tab-index`, `press-focuses-the-containing-focusable`, `drags` (differential: the model derives the chrome signals), `wheel-and-capture`, `click-counting`, `hover-and-gutter` (conformance against the table), `painted-geometry-is-hit-geometry`, `elision-matches-cli-truncate` (differential).
- Migrated: `🟦️.tsx` (vitest) and `🔬️pointer-routing/🦀️.rs` (in-crate adapter) were deleted and the `mod pointer_routing` block of the shared `🥣️companion/🦀️.rs` removed. Every fixture case got a `scenario` field. The vitest cases for source-excluded insertion and contract flags live in the oracle (insertion drives the drag model, the contract flags are asserted before the geometry answer).
- Subject host packages added: `semio-ui-tui-frame`, `semio-ui-tui-engine`, `semio-ui-tui-widgets`, `semio-ui-tui-charts`.

## 🖼️window-contour (`@oracle-tui-window-contour-networkx`)

- Oracle: `tui-window-contour-networkx` (python): networkx 3.6.1 (already in `pyproject.toml` test group and `uv.lock`); the contour is a `networkx.Graph` of cells, glyphs come from incident directions and `number_connected_components` gives connectivity.
- Adapters: `🦀️.rs` (subject, reports painted glyph rows with captions masked, colour roles, surfaces, chip geometry, own BFS components) and `🐍️.py` (oracle).
- Scenarios (all differential): `box-outline`, `chips-inside`, `chip-row-surfaces`, `junctions`, each over every fixture case in dark and light.
- Migrated: the legacy `#[test]` (which used a hand BFS and a tiny-skia raster) and its `mod window_contour` block in the shared companion were removed. The raster check is replaced by the per-cell colour role projection.

## Verification

| check | charts | pointer-routing | window-contour |
| --- | --- | --- | --- |
| contract probe `blocking=0` | verified | verified | verified |
| TS oracle executed against the fixture | verified (16 of 16 answer, d3 agrees with every Python vector) | verified (8 of 8 answer; model chrome signals equal the fixture's chrome signals for all 30 cases) | not run (see below) |
| Rust subject compiled and compared (`test-parity`) | NOT verified | NOT verified | NOT verified |
| `repo typecheck` of the two TS adapters | NOT verified | NOT verified | n/a (Python) |

Remaining breach and root cause: no contract breach is left (blocking=0). The runtime parity, the Rust compile of the three subject adapters and the typecheck are unverified because the machine never granted capacity in about 25 minutes: every `repo run ... test-parity`, `repo typecheck` and `repo tools exec uv` request sat in the capacity queue ("not enough free memory ... the request exceeds the 0 MB this host can provide now", held by other programs and by the gc job) until I stopped them. The Rust adapters (`🔬️charts/🦀️.rs`, `🖱️pointer-routing/🦀️.rs`, `🖼️window-contour/🦀️.rs`) were therefore written against the legacy test code and the public API only and are uncompiled; the window-contour Python oracle was only read, never run (the system python has no networkx and `uv run` queued). Next step for whoever has capacity: `SEMIO_TEST_LEVEL=long repo run @semio-tech/repo-test-domain:test-parity -- quick --case charts|pointer-routing|window-contour`.

Registry edits (all through the merge helpers): oracles `tui-charts-d3`, `tui-pointer-routing-cli-truncate`, `tui-window-contour-networkx`; subject host packages `semio-ui-tui-charts`, `semio-ui-tui-frame`, `semio-ui-tui-engine`, `semio-ui-tui-widgets`; baseline `test-oracle` entries for d3-scale, d3-array, d3-format, decimal.js, cli-truncate, string-width and networkx (existing entries gained the new oracle ids). Scratch scripts (probe and harness inputs) stay in `🗑️generated/test-contract/g2-ui-A/`; all tool output was deleted.
