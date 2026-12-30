# 🧷️ grid2d constraints (2026-12-27)

## Behaviour

1. **Cell count limits.** A tile has `minCells` and `maxCells` (optional). Masked cells count for nothing. The interactive fill job, the inspector propagation and the headless inference use them. A contradiction names the limit in the inspector's Cause row (cell selection and summary) and in the run reason `limit-contradiction`.
2. **Connected tiles.** A tile has a `connected` switch. All cells of every switched-on tile form one network of side-by-side neighbours (periodic edges count, diagonals do not). The engine has no notion of tile sides connecting, so the label says "touching side by side".
3. **Duplicate tile** (`duplicate-tile`, Shift+D, inspector row). Copies media, weight, symmetry, limits, switch and every rule naming the tile; a rule of the tile with itself also allows copy/original both ways. Pins and restrictions are not copied.
4. **Learn rules** (`learn-rules`, Shift+L, inspector summary). Allows every eastward/southward neighbour pair seen between pinned cells (Keep Preview pins them). Forbidding rules of such a pair turn into allowing ones; nothing is removed. One transaction.

## Design

- Mutations `change-tile-limits` (binary tag 20) and `change-tile-connected` (tag 21), each with inverse, diff, text, binary, SQLite, JSON schema, TypeScript, GraphQL, protobuf, Python reference and a committed vector.
- Engine: `WfcJob::with_limits(Option<JobLimits>)`, `WfcRestore::with_limits`, `WfcJob::limit_breach()`. Without limits the job holds `None` and does nothing extra. Counters update in constant time per domain change (`🔢️constraints-card/🧮️incremental`). Connectivity checks a removal around the removed cells and floods the grid only on a real split or after a backtrack (`🔗️constraints-conn/🌊️incremental`). The batch constraints of the same folders are the second opinion in the tests.
- The limit digest is folded into the checkpoint's settings digest, so a checkpoint of other limits is refused.

## Known limits

- The named limit is the last one that acted before the failure. After a long search it takes part in the contradiction but need not be its only reason.
- Connectivity reflooding costs O(cells) after every backtrack.
- Duplicate and learn create one mutation per rule; no new mutation kind.

## Status (2026-12-27 16:00): not in live

| Check | Result |
| --- | --- |
| Engine job crate tests in tree2 (`test -p semio-s-plugin-wfc-engine-job`) | 57 passed, 0 failed, 1 ignored; includes the three limit laws |
| Limit fixture, TypeScript enumeration oracle | 14 passed |
| Learn-rules fixture, TypeScript oracle | 6 passed |
| Python reference replay | 23 vectors, 0 failures |
| grid2d Rust (check, tests), schema and SQLite TypeScript suites | never run |
| Three grid2d and three bitmap examples | never compiled by me |

Blocker: / below the 13.5 GiB hard watermark from about 15:30 (repo blocker g1-m20-1088).

## Resume

1. The test copy `~/.cache/semio-wfc/tree2` holds grid2d as serve2's version plus this batch and the live examples (its framework is older than live's: live grid2d's tile raster does not build there).
2. `grid2d-constraints-cargo.sh check-lib check --workspace --keep-going`, then the tests.
3. `python3 grid2d-constraints-to-live.py` (dry run: 117 files, 0 conflicts at 16:00), then `--write`, then `python3 grid2d-constraints-literals.py <live grid2d folder>` (new struct fields in literals, also in the new examples), then check and test in live, then the TypeScript suites in live.

Differences between the two variants: in tree2 `learn-rules` calls serve2's three-argument `change_rule`; live has five arguments (already so in the live-bound copy).

## Outside this batch

- Tile labels are a single string in the schema, so the example tile labels cannot carry two languages.
- "Seed ändern" remains in wfc3d's graph window (`🧊️3d/…/🕸️graph/🦀️.rs`); grid2d already says "Startwert".
