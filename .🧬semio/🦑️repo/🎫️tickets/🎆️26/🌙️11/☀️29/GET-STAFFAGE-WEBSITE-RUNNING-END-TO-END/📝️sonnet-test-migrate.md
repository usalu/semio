# 📝️ sonnet-test-migrate (2026-12-12)

Scope: the "Still red" taxonomy and adapter reds of `📝️sonnet-test-lineage.md`, under `🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/`. No assertion, tolerance or fixture changed. Claims: the only live claim (`🔨️modules/🏗️structure/🟦️.ts`, another agent) was not touched.

## Taxonomy (helpers leave the case folders; precedent `🧪️tests/🧰️support/<name>/🟦️.ts`)
| Case | Cause | Fix |
| --- | --- | --- |
| `🔭️multiview-coverage` | 7 loose `.ts` in the case | moved to `🧰️support/🔭️multiview-coverage/` (`🧰️.ts` became `🟦️.ts`), imports and `@see` fixed in the case, in `🧊️solid-sweep/🟦️.ts` and the `include` of `📦️packages/🟦️typescript/tsconfig.json` |
| `🧊️three-views` | `🧰️.ts` was a stale copy of `🧰️support/🧊️three-views/🟦️.ts` (identical but paths) | deleted; `📑️multiview-sheet/🟦️.ts` now imports the support module |
| `📏️print-size` | `🧰️d3-format.d.ts` loose | moved to `🧰️support/d3-format.d.ts` (beside `gltf-validator.d.ts`) |
| `🧊️catalog-silhouette` | `🔍️oracles/` dir and a `🐍️.py` that was a byte copy of the section script (the oracle is JS: sharp + polygon-clipping) | `🔍️oracles/🟦️.ts` to `🧰️support/🧊️catalog-silhouette/🟦️.ts`, `✂️section.py` to `🧰️support/🐍️oracles/`, the loose `🐍️.py` deleted, paths in the subject and the feature prose updated |

## Adapters and registry
- `🖊️dwg-reopen`: `🦀️.rs` was a stale duplicate of the crate's cargo test `🔨️modules/📤️export/🖊️dwg/📦️packages/🦀️rust/🧪️cargo/🖊️dwg-reopen.rs`; removed. The case keeps its TS subject and ezdwg oracle.
- `🖊️dwg-format` (revised after coordinator review): restored as a contract case `🧪️tests/🖊️dwg-format/` (`🥒️.feature`, `🟦️.ts` subject, `🐍️.py` oracle) with the registered third-party oracle `ezdwg-staffage-dwg` (ezdwg 0.19.2, the reader of `🖊️dwg-reopen`; no new registry entry needed). The Rust-internal functions (CRC, LZ77, bit codes, JSON) are not reachable from the wasm module, so the language-agnostic scenarios assert them where ezdwg observes them: ezdwg verifies page checksums, decompresses the sections, decodes the bit codes and walks the object map. Six scenarios: `container-model`, `container-sheet`, `container-empty`, `container-large` (4000 polylines, more than 3 pages), `bit-codes` (200x20 coordinates over 10 magnitudes with perturbed low bits, exact equality) and `json-text` (escapes, surrogate pair, exponent positions). The subject states the header variables, extents, object count (36 fixed objects + layers + polylines + texts, measured on e0..e5 probe scenes) and types; ezdwg reads `list_object_map_entries`, `list_object_headers`, `list_object_type_names`, `header_variables`. The crate cargo test (`🧪️cargo/🖊️dwg-format.rs`, acadrust, serde_json, ezdwg-core) is kept: it adds the byte-level comparisons (CRC-16/32, Adler, magic, AC18 decompressor, bit reader, serde_json) that the wasm surface cannot expose. The `uncompiled` entry in `🔬️test-file/🔣️.json` is not restored: it named `🧪️tests/🖊️dwg-format/🦀️.rs`, which no longer exists (the case has no Rust adapter; the cargo test compiles as a crate test). The ezdwg oracle was smoke-checked offline: probe DWGs written through the wasm module were read with the same ezdwg calls (order of polylines/texts equals write order, extents equal the scene bbox, empty scene gives +-1e20).
- `🧊️loft-shape`: new python contract adapter (`🐍️.py`, 11 oracle handlers: numpy/scipy sections, shapely hulls, jsonschema, restated validator rules) and the missing oracle `numpy-scipy-shapely-staffage-loft-shape` registered in `🔮️oracles/🔣️.json` (versions as installed: scipy 1.18.1, shapely 2.1.2, jsonschema 4.26.0). The kernel reach is taken at 64 section segments, the segment count of the kernel tessellation, so both agree to the last bit.
- `🧊️lateral-spread`: oracle now declares `staffage-geometry-mm-v1`; its `shapely_extents` returned the whole case instead of `["extents"]` and the gull rows were numpy booleans (not JSON), both fixed.
- `🧊️model-glyph-edges`: step `When, per variant, ...` is not Gherkin; reworded to `When the primitives ... in every variant`.
- Oracle confirmation: `🧊️catalog-silhouette` keeps `@oracle-sharp-polygon-clipping-staffage-catalog-silhouette` (JS oracle in its TS adapter) and reads the section also through `🧰️support/🐍️oracles/✂️section.py` (numpy/shapely); `🧍️plan-projection` keeps `@oracle-gl-matrix-staffage-plan-projection` and shapely via `🧰️support/🐍️oracles/📏️plan-span.py`. Both deleted `🐍️.py` files were byte copies of those scripts, which exist.
- `🧍️plan-projection`: `🐍️.py` was a byte copy of `🧰️support/🐍️oracles/📏️plan-span.py` (oracle is gl-matrix in the TS adapter); removed.
- `📏️print-size` (oracle bug, found by the run): `formatPrefix(".3r")` is forced to fixed decimals by d3 (`999.000 kN`); the oracle now uses `.3s`, d3's significant-digit SI format, for prefixed units.
- `🔭️multiview-coverage/🐍️.py`: the TS subject runs it as a script; it imported `semio_repo_test` unguarded and had lost its `main`. Guarded import and `main()` restored.

## Evidence (`repo test-file`, fleet/gate, run logs under `.cache/f/runs/`)
- `🧊️loft-shape` 22 pass, parity 11/11; `🧊️lateral-spread` 22 pass, parity 11/11; `🧊️model-glyph-edges` 4 pass; `🧍️plan-projection` 12 pass; `🧊️three-views` 10 pass (all after the fixes above).
- Results of the last batch (`print-size`, `multiview-coverage`, `multiview-sheet`, `solid-sweep`, `catalog-silhouette`, `dwg-reopen`): see "Last batch" below.

## Last batch
- `📏️print-size` 8 pass, parity 4/4. `🔭️multiview-coverage` 84 pass, parity 42/42. `🧊️solid-sweep` 12 pass, parity 6/6. `📑️multiview-sheet` 40 pass, parity 20/20.
- `🧊️catalog-silhouette`: contract/taxonomy phase green, but the run again ends in `ResourceLoanDeadlineExhausted` after ~320 s under host load (same as the lineage report); not a verdict on the case.
- `🖊️dwg-reopen`: subject errors "DWG module could not be built with `repo ./📜️script.ts wasm`", "a promotion is already in flight" (concurrent wasm build by another agent); oracle then fails for lack of subject output. Environmental, rerun when the wasm build is idle.

## catalog-silhouette budget
No quick run of this case ever finished (even before my moves): the lineage and fable-components reports call it "hours" for 152 assets. `asset-agreement` and `every-pose` (per-asset tessellation, projection, sharp rasterisation at every pose and scale) are now `@level-long` (precedent: `📑️multiview-sheet`, `🧊️model-digests`); steps and assertions are untouched. The quick level keeps `catalog-found`, `cut-faces`, `member-widths`, `body-listing`.

## Left
- `🖊️dwg-format` cargo test not compiled/run here; `repo cargo` run recommended.
- `🧊️catalog-silhouette` and `🖊️dwg-reopen` previously died on `ResourceLoanDeadlineExhausted` under host load (contract phase green); rerun result below.
- Scripts that call `🧪️tests/🔭️multiview-coverage/📊️matrix.ts` or `🔎️scan.ts` in older tickets now find them under `🧪️tests/🧰️support/🔭️multiview-coverage/`.
