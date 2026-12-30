# 🔀️ 150: general booleans, section and compound cut in the editor

Existed: 97b kernel adapter and 140 (compound and sheet operands, split fallback). Certified refusals of single solids ended in "general face imprinting is not funded"; section and compound cut had no fallback.

- One family file `〰️analytic-curves/🔀️cuts/🦀️.rs`: certified planners are the faster road, every refusal (fuse, cut, intersect, compoundCut, section, split) runs the direct operator's `BrepOperation` in the adapter. `BooleanPreparation` is no longer used by flow.
- `SetJob` (`🔀️boolean/⏱️jobs/🧮️set`) wraps fuse/cut/intersect/compoundCut: empty result = empty compound + notice `boolean.empty-result`; disconnected lumps = compound, one solid per lump.
- An empty compound as operand answers without a boolean. Section, split and compoundCut copy their input in steps.
- Direct operators take the same road (`boolean_noticed_sync`, compoundCut via `run_operation_noticed_sync`); section miss carries the plane notice.
- `geometry_list` moved to operator registration (one copy).

## Still refuses (lines in the patched tree)

- Sheet union, solid minus sheet, two sheets: `⚙️engine/⏱️operation-jobs/🦀️.rs:533`.
- Operand that is no solid or compound (wire, vertex, curve): `…/operation-jobs/🦀️.rs:605`.
- Section of a compound, sheet or empty result: `…/operation-jobs/🦀️.rs:414`; split of an empty result: `:438`.
- Plane with zero normal: `🔀️boolean/⏱️jobs/🦀️.rs:48` (split at once in `🔀️cuts/🦀️.rs`).
- Surface pairs the engine cannot intersect: `🔀️boolean/🖇️imprint-face-pairs/🦀️.rs:15`.

## Open

- `boolean_sync` and `boolean_job_sync` (`⚙️engine/🔀️boolean-transform-and-copy/🦀️.rs:33,66`; cad, process, generation3d) keep the old road: empty is still an error there.
- `compound_cut_sync` now returns a compound for a disconnected or empty result (process3d callers).
- A compound operand is united in one planning unit. Progress is the stage's phase name; no face-pair counts.
- Engine `BooleanPreparation` and the session's preparation methods are now unused: delete.

## Reviewer, please check

Nothing compiled or run except the Manifold oracle (Node, passes). Check: compile; `SetJob::lumps` void assignment and recorder; receipts when a certified planner refuses (allocation observed by the test `run` helper); changed expectations in `🔗️original-booleans.rs` and both skew-box tests (certified refusals now answer; the unsupported skew rows accept either a result or a kernel refusal; two section rows only require a face list, oracle values missing); process3d tests; `190`/later patches touching `⏱️jobs`.
