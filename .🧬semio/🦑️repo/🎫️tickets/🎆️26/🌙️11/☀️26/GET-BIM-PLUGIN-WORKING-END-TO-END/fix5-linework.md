# Fix round 5: sliver test and house measure table (no build run)

`S` = `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any`.

## 1. `a_sliver_at_the_end_of_an_outline_joins_its_neighbour_and_an_isolated_one_is_dropped`
- Root cause: the test was wrong, `joined()` is right. `joined` (`S/🧬️schema/💡️inferences/🖼️view-linework/👁️hidden-lines/🦀️.rs:412`) only treats pieces shorter than `floor` = `MIN_STROKE` = 1e-4 m (line 35) as slivers. The test's slivers were 0.0003 m, three times above the floor, so they are real strokes and were correctly kept (`other` and `alone` unchanged). The test was written with the old 1 mm floor in mind. `joined` is called on the vertical path (`🏛️vertical/🦀️.rs:125`) with `MIN_STROKE`; the round-4 elevation and scale-invariance tests are untouched by this edit (implementation unchanged).
- Re-derivation of the rule against the new data (slivers 0.00003 m): `long` [0,1] and `other` [1,1.00003] touch (run.lo <= open.hi), `other` is a sliver, so they merge with `long` as leader (element kept) to [0,1.00003]; `alone` [2,2.00003] is a sliver with no neighbour and `settle` drops it. Result: one piece `long` [0,0]..[1.00003,0]. The `tiny` case (0.00005 < 1e-4) was already consistent.
- Fix: `S/🧬️schema/💡️inferences/🖼️view-linework/🧪️tests/🔬️unit/🦀️.rs:308,310` `1.0003` to `1.00003`, `2.0003` to `2.00003`.
- Round-4 laws: `the_elevation_of_a_room_is_its_outer_rectangle` and the scale test depend only on `joined`/`MIN_STROKE`, not changed here.

## 2. oracle table `v-elevation-east.lines`
- The implementation did not change, so the committed `🚪️svg/🏠️house/🏠️house.svg` (written by cycle 67 with round-4 linework, 03:37) is current; the table (21:51 the evening before) was stale (e.g. v-elevation-east lines 804 vs 764 measured).
- Regenerated with the oracle's own `write` mode (via `uv run --offline --no-project --with lxml --with shapely`, since the bare python lacks lxml); `check` then agrees, and `SEMIO_LANGUAGE=en repo test-file .../🎨️export-bim-1-svg/🐍️.py` passes.
- Files changed: `S/🧪️tests/🧫️fixtures/🚪️svg/🏠️house/🔬️measure/🔣️.json` (notated and components tables rewritten byte-identically, no diff).

## Another bless needed?
No, provided the next cycle writes the same svg as cycle 67. This fix changes no export behaviour.

## Unverified
No Rust build: the corrected test is read-derived only. Oracle run with lxml 6.2.0 / shapely 2.2.0 for `write`; repo's lxml 6.1.3 / shapely 2.1.2 agree on `check`.
