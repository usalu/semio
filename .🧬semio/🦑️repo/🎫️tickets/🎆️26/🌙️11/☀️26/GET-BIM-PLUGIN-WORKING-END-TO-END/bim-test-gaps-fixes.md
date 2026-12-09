# BIM Test Gap Fixes

Source: `bim-test-coverage-audit.md`. S = `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any`. No cargo, `repo run` or heavy build was run. Python oracles were run in check mode: all agree.

## 1. Oracle registry (verified)
`S/🔮️oracles/🔣️.json` gained `bim-1-bcf-xml`, `bim-1-jsonschema-numpy-energy`, `bim-1-py-straight-skeleton`, `bim-1-numpy-curtain-layout` (19 entries, key set matches existing ones). Every `@oracle-` tag in the features now resolves. The skeleton entry is registered but no feature tags it (one `@oracle-` tag per feature; solids-rest keeps shapely).

## 2. Costs duplicate (verified)
`S/🧪️tests/💰️costs/🧪️.feature` deleted: untagged paraphrase of `🥒️.feature` (same four scenarios, no capability, oracle or comparison tags). Nothing referenced it.

## 3. Latency suite (needs cargo)
`S/✏️editor/🧵️gestures/🧪️tests/⏱️latency/🦀️.rs`: `#[ignore]` replaced by `cfg_attr(not(debug_assertions), ignore)`, so it runs in the prototype profile (debug) and stays an opt-in for the interactive profile (release). It validates its results against `🧬️schema/📊️results/🔣️.json` with a small embedded checker plus a self-test of that checker, and writes `$SEMIO_TEST_ARTIFACT_DIR/bim-tool-latency/results.json`. Verified in Python: the Python re-judge runs (6 skip without results), a valid record passes the schema and a stray field or wrong type fails. Risk: the full debug run (200 moves, 51 tools, 2 models) may take minutes; trim with `SEMIO_BIM_LATENCY_MOVES/_STOREYS/_TOOLS/_MODELS`. No results committed.

## 4. Differential suites (oracles verified, Rust adapters need cargo)
Each: `🥒️.feature`, `🐍️.py`, `🦀️.rs`, expected table under `S/🧪️tests/🧫️fixtures/💡️inferences/`.
- `🪞️infer-bim-1-curtain-layout` (numpy, new tag `bim-1-numpy-curtain-layout`): 1 and 4 curtain walls.
- `🏯️infer-bim-1-roofs` (shapely): 18 roofs, 2 without a solid. Unverified assumption: roof `surface_area` equals the sloped upward area from the subject.
- `🚧️infer-bim-1-railings` (shapely): 11 railings; length, height, balusters, infill area.
- `📐️infer-bim-1-grids` (shapely, numpy): lines, bubbles, labels per storey.
- `🧮️infer-bim-1-quantities`: new scenario `quantities-frame-joins` and case `🏛️frame-tilt-joins` (8 columns, 4 beams, 12 elements) covering column and beam. `check` agrees over all cases. Beam and column profile cases (`columns-profiles`, `beams-profiles`) are unusable by this oracle (custom profiles, missing `bt-none`).
Roofs check needed `uv run --with py-straight-skeleton`; the workspace python lacks that library.

## 5. Unit tests (need cargo)
- Structure gesture: `S/✏️editor/🧵️gestures/🦴️structure/🧪️tests/🔬️unit/🦀️.rs`, 10 tests, wired by the `structure` mod in the unit mirror `✏️editor/🧵️gestures/🧪️tests/🔬️unit/📦️packages/🦀️rust/🪞️mirror/🦀️.rs`.
- Costs: `S/🧬️schema/💡️inferences/💰️costs/🧪️tests/🔬️unit/🦀️.rs`, 9 tests (half-up rounding table from Python `decimal`, sums per scope and currency, precision bounds, diagnostics, overflow, empty input), wired in `💰️costs/📦️packages/🦀️rust/🦀️.rs`. Existing TS costs test passes via bun (4 pass).

## 6. Snap precision (oracle verified, Rust needs cargo)
- `S/✏️editor/🧵️gestures/🧲️snap/🧪️tests/🔬️unit/🐍️.py`: shapely and numpy compute 20 queries (endpoints, midpoints, edge projections, grid intersections, grid-line points, 45 degree orthogonal snaps) on the room fixture plus grids g-a and g-1; writes `🔣️.json` beside it. `check` agrees.
- `…/🔬️unit/🦀️.rs`: new test `every_snap_target_of_the_room_lands_on_the_point_the_oracle_computed` reads the same JSON and asserts kind and point to 1e-9. Runs through the existing `snap` mod of the unit mirror.

## Needs a cargo run
Latency compile and real run; all new Rust adapters (curtain-layout, roofs, railings, grids, quantities frame-joins); structure, costs and snap unit tests. Mismatches between subject and oracle (notably roof surface area, and edge versus grid kind priority at pointers lying on a grid line) would surface there.
