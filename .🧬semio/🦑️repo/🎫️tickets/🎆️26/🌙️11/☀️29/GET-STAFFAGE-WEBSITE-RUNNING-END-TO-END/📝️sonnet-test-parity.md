# 📝️ sonnet-test-parity (2026-12-12)

Lane `sonnet-test-parity`. Scope: the staffage test reds listed under "Still red" in `📝️sonnet-test-lineage.md`, fixed at the cause and verified with `repo test-file` under the capacity gate. No tolerance or assertion was loosened.

## 1. Subject vs oracle parity (11 features, all green after the fixes)

| Feature | Side at fault | Cause | Fix |
| --- | --- | --- | --- |
| `🏗️structure-projection` | none | passed alone on rerun (20/20, parity 10/10) | none |
| `📏️print-suitability` | oracle | `negative-space-sliver` returned `np.bool_`, which the host cannot encode (result `null`) | `bool()` / `float()` in `🐍️.py` |
| `📐️paper-dimensions` | oracle | `model-origin` took the centre of the figure box as the model origin; the fixture figure starts at model x = 0 | origin x = left edge of the figure path |
| `🔄️continuous-rotation` | oracle | `two-turns-per-loop` read the joint of bone 0 (fixed stand) instead of the wheel's revolute joint, so it reported `loop-closing` | joint looked up by the bone id of the fixture |
| `🔤️caption-fit` | oracle | exact tie 6.5625: Python `round` goes to even (6.562), the subject's `Math.round` goes half up (6.563) | `half_up` (Decimal, ROUND_HALF_UP) in the oracle |
| `📐️dimension-clearance` | subject | segment crossing test treated collinear but disjoint segments as intersecting (extension line on the line of a box edge) | proper collinear overlap test in `🟦️.ts` |
| `🧊️axial-twist` | subject and oracle | (a) oracle sampled revolved circles at 360 points, the subject draws `UNION_CIRCLE_SEGMENTS = 32`; (b) subject listed the frames of all bones, the oracle only of bones that are moved or below a moved bone | (a) oracle uses 32 segments, (b) subject filters to moved bones by the oracle's rule |
| `🧊️axonometric-depiction` | oracle | `sheet-cell` read `axonometric-kind` from `staffage:scene`; sheets write it on the `staffage:view viewpoint="axonometric"` element | oracle reads that element |
| `🧊️chain-state` | test vs catalog | `revolved-radius` filtered a revolved solid on bone `umbrella`; the canopy is now authored as pleated extruded `canopy-*` shapes (9 other scenarios failed as a cascade, "admission closed") | filter by `canopy-` id prefix |
| `🧊️model-scales` | oracle | `lists-differ` read `tags` of the fixture entry, the fixture now stores `region` (TypeError, cascade over 4 scenarios) | `thermalHead.region === "head"` |
| `🧊️solid-sweep` | oracle | `surface-carrier` called `.find` on a `null` parent (root bone) | `parent != null` |

Evidence (`🗑️generated/sonnet-test-parity/v2/*.log`, all `exit 0`): structure-projection 20/20 parity 10/10; print-suitability 16/16 8/8; paper-dimensions 10/10 5/5; continuous-rotation 10/10 5/5; caption-fit 14/14 7/7; dimension-clearance 4/4 2/2; axial-twist 12/12 6/6; axonometric-depiction 18/18 9/9; chain-state 24/24 12/12; model-scales 12/12 6/6; solid-sweep 12/12 6/6.

## 2. Deadline exhaustion (`ResourceLoanDeadlineExhaustedV1`)
The quick level budget is 300 s (`TEST_LEVEL_BUDGET_MS`), the loan deadline about 310 s. Cases whose fixed cost is larger belong to `@level-long` (900 s), as in `🧊️model-digests` and `🧊️three-views`.

| Feature | Finding | Fix |
| --- | --- | --- |
| `🎭️style-schema` | real slowness: the catalog now has 1 916 rendition files (583 MB); the python-jsonschema oracle validated all of them in two scenarios and rebuilt the validator per call | rendition files only in `catalog-documents` (now `@level-long`, as the subject already validates them there); `vector-verdicts` keeps vectors and style files (oracle, subject, vitest group and scenario text adjusted); validators cached, `is_valid` instead of `iter_errors`. Quick run: 8/8, parity 4/4, 47.8 s |
| `🦴️lateral-rest` | the `consumers` scenario runs ten end-to-end exports (SVG, PDF, DXF, DWG, GLB, FBX, cast) through svgelements, jsdom, PDFium, ezdxf, ezdwg and three; the oracle side finishes in seconds, the subject exceeded 300 s | `@id-consumers` is `@level-long` |
| `📑️multiview-sheet` | subject phase > 300 s; scenarios after `dwg-encoder-handoff` produced no output: `dwg-sheets` (8 sheets, each written by the wasm writer and read back by a fresh `uv run` ezdwg process) and the DWG, MP4 and ZIP scenarios behind it | see "Open" |
| `🧊️axonometric-exports`, `🧊️model-batch`, `🧊️model-catalog` | not yet measured, runs were queued at the gate | see "Open" |

## Files changed
- `🧪️tests/📏️print-suitability/🐍️.py`, `📐️paper-dimensions/🐍️.py`, `🔄️continuous-rotation/🐍️.py`, `🔤️caption-fit/🐍️.py`
- `🧪️tests/📐️dimension-clearance/🟦️.ts`
- `🧪️tests/🧊️axial-twist/🐍️.py`, `🟦️.ts`
- `🧪️tests/🧊️axonometric-depiction/🟦️.ts`, `🧊️chain-state/🟦️.ts`, `🧊️model-scales/🟦️.ts`, `🧊️solid-sweep/🟦️.ts`
- `🧪️tests/🎭️style-schema/🐍️.py`, `🟦️.ts`, `🥒️.feature`
- `🧪️tests/🦴️lateral-rest/🥒️.feature`
- scripts: `🧰️sonnet-test-parity/time-dwg.ts` (timing of the DWG write and read)

## Open
1. `📑️multiview-sheet`: confirm with `time-dwg.ts` which DWG step dominates and move `dwg-sheets` and `dwg-sheet-export` to `@level-long` (or batch the ezdwg reads in one python call in `🧰️support/🖊️.ts`).
2. `🧊️axonometric-exports`, `🧊️model-batch`, `🧊️model-catalog`: rerun alone, apply the same decision rule (real slowness first, otherwise the level).
3. Long-level run of `🎭️style-schema` (`catalog-documents`) and `🦴️lateral-rest` (`consumers`) to prove they pass inside the 900 s budget.
