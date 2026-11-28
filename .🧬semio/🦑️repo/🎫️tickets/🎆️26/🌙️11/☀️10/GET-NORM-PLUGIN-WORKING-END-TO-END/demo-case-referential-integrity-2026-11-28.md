# Demo case referential integrity (2026-11-28)

Status: law and fixes written; the Rust law is NOT yet compiled or run in any workspace. The en1998 run (`repo capacity run ... cargo test -p semio-s-artifact-norm-en1998-mutations-demo referential_integrity`) was granted capacity but sat in "waiting for compiler image headroom" (about 14 GiB free disk) for over 9 minutes. The language-agnostic TS law ran green.

## Causes

1. The demo cases are hand-written, not generated. The macro `#[derive(Mutations)]` (`🧰️framework/.../🔁️mutations-expansion/🦀️.rs`) only calls a `demo_mutation_cases()` that the owner defines. Nine norms define one: en1990, en1991, en1994, en1995, en1998, din4108, din16798, iso16757, vdi3805. en1996 and en1997 carry an inline `every_mutation()` list in their text unit tests. en1992, en1993, en1999 and din18599 have no list; their cases are the `✅apply` JSON vectors.
2. en1998 `🎲️demo-cases/🦀️.rs` was a one-off split (`d_en1998_mutations.py`) of placeholder ids (`building-1`, `foundation-1`, `tie-beam-1`, `x`, `bldg-office2`, ...) applied to `En1998Snapshot::example(De)`. That document has one building and no foundations, soil layers, bridges, piers, tie beams or slopes. Almost every case was dangling. `InsertBuilding` also cloned the base building (duplicate id), and `InsertPier`/`InsertJoint` reused ids `pier-2`/`joint-2` that the showcase holds.
3. Other norms: din16798 used `"x"` for every id and enum; din4108 used `z0/e0/b0/pressure-test` on a document with `zone-living/wall-north/tb-window-reveal` and no case; en1990, en1991 and en1996 removed `case-1` while the base case is `case-durability` etc., inserted a clone of an existing case (duplicate id), and used values equal to the base (altitude 1200, annex De, entry E90.04); en1995 mixed showcase ids with `x`, `panel-layer-1` and inserted rows with existing ids; en1997 used `f1/p1/w1/s1/L1/case-1/alt`.
4. The en1998 `✅apply` vectors had 26 dangling references (`bldg-office2`, `x`, `F1`, `L1`, `br-1-2`, ...) and 19 no-op vectors (`ChangeTieBeam*`, `ChangeSeismicSlope*`, `changePierStiffnessBasis`: the new value equalled the old one, so the committed diff was empty although the status said `applied`).

## Shared law (the norm testing kit)

`🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧰️test-support/🦀️.rs`: `mutation_demo_case_failures(base, cases)`. Per case it asserts: every `id`/`…Id` reference of the payload resolves to a row id of the base document or to a row the case inserts (`newX` over a root property and `newId` are assignments, empty ids are unset); the semantic decision is admitted (no Error/Fatal); the diff is not empty; the diff applies and changes the document. One line per breach.

Wired (each adds `demo_mutation_base()` next to its cases and the test `every_demo_case_resolves_its_ids_and_is_accepted`):
- en1998: `🧬️mutations/🎲️demo-cases/🦀️.rs` (base `demo_mutation_base()` = showcase + second bridge `br-2`; ids rewritten with `🧰️scripts` copy `demo-case-integrity/en1998-ids.py`; test in `🎲️demo-cases/🧪️tests/🔗️referential-integrity/🦀️.rs`), plus `every_variant_has_diff_and_inverse` now uses that base.
- en1990, en1991, din4108, din16798, iso16757, vdi3805: text `🧬️mutations/🦀️.rs` and `🧪️tests/🔬️unit/🦀️.rs` (en1990 gained the test-support dev-dependency).
- en1994: `🧬️schema/🧬️mutations/🧰️testkit/🦀️.rs` + `🧪️tests/🔬️unit/🦀️.rs` (dev-dependency added).
- en1995: `🚪️io/📝️text/🧬️mutations/🧪️tests/🔬️op-round-trip/🦀️.rs` (base showcase, annex De, plus `beam-B2`, `conn-C2`).
- en1996, en1997: inline `every_mutation()` lists (placeholders replaced by document-derived ids, inserts get new ids).
- Not wired: en1992, en1993, en1999, din18599 (no demo list exists).

Expected first-run fallout (unverified): values equal to the base (iso16757 `AddSelectionConstraint` for existing `constraint-default`, vdi3805, en1994 `1.5` values, din4108 `ChangeUsage`) will be reported as no-op or refusal and need a one-line value change each.

## Language-agnostic law over the committed vectors

`📕️norm/🧪️tests/🔗️demo-referential-integrity/🟦️.ts` (+ `🥒️.feature`): for every applied `✅apply` vector, every referenced id resolves in the vector's `before` (catalogue keys `entryId`, `materialId`, `newMaterialId` exempt) and `after != before`. Families enabled: en1998, din18599, din16798, vdi3805, en1995, din4108. Result: `repo test-file`, 737 pass, 0 fail. Also green after the en1998 edits: wire-twins 11956 pass, operation-consistency 19, mutation-aggregate 30.

en1998 vector repair (script `demo-case-integrity/fix-en1998-fixtures.py`, 68 vectors changed): tie beams `en1998-tie-beam-N` -> `tb-N`, slopes `en1998-slope-N` -> `sl-N`, `F1/F2` -> `fd-1/fd-2` (+ `fd-3`), `L1` -> `l1` (+ `l2`), the missing bridge, building, pier, member, foundation rows added to before and after, new reference targets point at them, no-op values changed (x1.25, `computed`), after and diff patch updated. The Rust vector law (`mutate-en1998-1`) was not run on them.

## Vector repair for the remaining families (done)

Scripts in `demo-case-integrity/`: `fix-alt-fixtures.py` (clone the base row for `-alt`/`-changed` ids), `fix-refs.py` (add the missing referenced row, cloned from the first row of the matching collection in the family's vectors), plus three hand fixes: placeholder `alt` ids renamed (en1992 `prestress-steel-2`, en1993 `fatigue-detail-2`, `mat-s355-web`), en1999 `newElementId` now points at the existing `shell-pass`, iso16757 got rows `class-towel-radiator`, `series-pr-plus`, `prop.width` in before and after. Every added row is in both before and after, so diffs are unchanged. The TS law now covers all 15 families: `repo test-file` 2778 pass, 0 fail. wire-twins 11956, operation-consistency 19 and mutation-aggregate 30 stay green. The Rust vector tests (`mutate-<norm>-1`) were not run on the edited vectors.

Exempt by rule, not dangling: `entryId` (design-case catalogue), din4108 material ids (material catalogue), `newProjectId`/`newStructureId` (assign a root property), iso16757 `function_id` (the rule's own function).

## en1992, en1993, en1999, din18599 and the Rust law

They genuinely have no demo list: no `demo_mutation_cases` or equivalent exists in any of their crates (the en1992 and en1993 text unit tests call a `demo_mutation_cases` that is defined nowhere and the module is not mounted). Their cases are the `✅apply` vectors, covered by the TS law above. Not wired to the Rust law.

The orphan en1992 and en1993 text unit tests (`🚪️io/📝️text/🧬️mutations/🧪️tests/🔬️unit/🦀️.rs`, never mounted, calling a non-existent `demo_mutation_cases`) are now mounted via `#[cfg(test)] #[path] mod tests;` in the sibling `🦀️.rs`, and rewritten to iterate the family's `✅apply` vectors through `decode_<norm>_mutation_json` (asserting at least one vector) for the op text and binary round trip. Nothing else tests that codec round trip over the vectors (the TS laws are JSON-only, `mutate-<norm>-1` applies them), so they were kept, not deleted. Not compiled yet.

## Run record

- TS: three norm test files and the new law green (above).
- Rust en1998 RESULT: first run found 3 no-ops (case 31 ground type, 74 limit state, 151 cracked-inertia ratio), values changed (B, Nc, 0.7); rerun `🗑️generated/en1998-2.log`: 5 passed, 0 failed incl. `every_demo_case_resolves_its_ids_and_is_accepted` (the wrapper rc=101 comes from rustfmt-diff noise in the log, not a test). Other workspaces still unrun.
- (superseded) en1998 had been waiting for compiler image headroom (about 13 GiB free, process alive; its log moved to `🗑️generated/en1998-1.log`, the final `rc=` line will be lost because `/tmp/dci` was removed), not run. Other workspaces not run (one worker, sequential). Agent ad038c2e246128316 was messaged with the changed workspaces (en1990, en1991, en1994, en1995, en1996, en1997, en1998, din4108, din16798, iso16757, vdi3805, plus the framework test-support).
- Run per workspace with `repo capacity run --memory=2400 --cpu=1 -- repo cargo --store=shared --configuration=prototype --parallelism=1 -- test --offline -p <crate> every_demo_case` (omit `--locked` for en1990 and en1994, whose lock files change).
