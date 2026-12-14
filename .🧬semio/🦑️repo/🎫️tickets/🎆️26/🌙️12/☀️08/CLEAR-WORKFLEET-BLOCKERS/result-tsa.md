# Lane TSA: uncompiled TS1/TS2 splits (12/12 afternoon)

All commands: `SEMIO_LANGUAGE=en repo cargo --store=shared --configuration=prototype -- check -p <crates> --tests --keep-going`, run from the owning workspace dir. Logs in `🗑️generated/tsa/`. Check only; no test was run. The seven ifc crates now have their own joint verdict (follow-up below).

## Fixes made
- rules-tests: `use super::{..., NewMachine}` in machine-tests.rs and machine-model-tests.rs (`RetainedMachine::new` is now a trait fn); `&mut *machine` -> `&mut machine` in machine-root-tests.rs.
- ifc `📥️source/🗂️index/🧪️.rs`: two old `close_original_retained_step` closures moved to the `close_original_retained_effect_step` API.
- mvd population-tests: foreign-close law rewritten on the effect-step retirement API (was `work.close_step`), snapshot donor is now `Lease::new(Arc)`.
- puzzle-3d-editor: `gumball_app` moved from the panel-options gumball laws into the shared `🧰️context` drivers (`pub`), since editor-panels also uses it.
- layout commands-4: re-exports `NATIVE_PLACEMENTS` from commands-2.
- norm-en1993-editor-tests: companion root imports the former private root items; buckling/connection/profile tests import `crate::signature_tests`; `live_entities`/`live_handles` in the editor root are now `pub`.
- norm-compliance-tests: dropped seven redundant `use <submodule>::*` lines (items already come from `incremental_evaluation::*`).
- mvd facade: no downstream importer of IfcBodyConcept*/IfcAlignment* exists outside the owning crates; nothing to re-point, no shim added.

## Table
| crate | compiles (check --tests) | run id | remaining error |
|---|---|---|---|
| stdio-ifc4x3-mvd | yes | 20261212T165045244Z-37805-g9lxjq (exit 0) | none |
| stdio-ifc4x3-mvd-body | yes | 20261212T164431091Z-9612-uch4ek (only mvd failed, exit 101) | none |
| stdio-ifc4x3-mvd-alignment | yes | same run | none |
| stdio-ifc4x3-rules | yes | same run | none |
| stdio-ifc4x3-rules-tests | yes | same run (6 errors fixed afterwards, no error left in that run) | none |
| stdio-ifc4x3-evaluator | yes | same run | none |
| stdio-ifc4x3-evaluator-tests | yes | same run | none |
| puzzle-3d-editor (incl. editor-panel-options, editor-snapshot-camera) | yes | 20261212T172711448Z-73053-0vl2re (exit 0) | none |
| layout-editor-commands-4 (+commands) | yes | 20261212T175949268Z-26292-n4mqbw (exit 0) | none |
| norm-en1993-mut-general-cases / -materials / -general | yes | 20261212T181432497Z-43952-ckis2c (exit 101, only editor-tests failed) | none |
| norm-en1993-editor-tests (+editor-laws) | yes | 20261212T190939176Z-34704-do5rm8 (exit 0) | none |
| plugin-norm-compliance-tests | yes | 20261212T192239467Z-51858-05n04o (exit 0) | none |
| stdio-pdf-xref-stream-tests (+xref-stream) | yes | 20261212T202951082Z-1972-sfu1sg (exit 0) | none |
| fem-3d-editor | yes | 20261212T223452779Z-88401-myljn7 (exit 0) | none |
| fem-2d-editor | yes | 20261212T222851637Z-77925-t9tz80 (exit 0) | none |

## Not done
- No moved test was executed (`cargo test`); only `check --tests`.
- Row 7 hard crates not started (per coordinator).
- Cargo.lock refreshes for the new crates not done; mvd `pub` narrowing not done.
- Admission-tempfail and one `Custody(WouldBlock)` interrupted several runs; each was rerun until it gave a compiler verdict (see run ids above).

## Follow-up (12/13 00:00-01:10)
1. One check over all seven mvd/rules/evaluator crates: `check -p mvd -p mvd-body -p mvd-alignment -p rules -p rules-tests -p evaluator -p evaluator-tests --tests --keep-going` -> exit 0, run 20261212T224422849Z-16599-wq5ppv. All seven proven.
2. Tests (`repo cargo ... -- test -p <crates> --no-fail-fast`, batches of at most two):
| crate | compiles (run id) | tests passed/failed (run id) | cause of failures |
|---|---|---|---|
| mvd | yes wq5ppv | 9/12 (147ipp, with mvd-body) | framework retained-clone: `staged original source retains its paid input custody` (framework `🪪️staged/🦀️.rs:58`), `job child receipt exceeds original remaining retained grant`; framework carries live `TFXDBG` debug output (another lane). Not a file-move effect. |
| mvd-body | yes wq5ppv | 4/27 (147ipp) | same grant/custody errors, plus 2 assertion mismatches (left/right) in body tests; unproven vs. pre-split because the pre-split tree cannot be rebuilt |
| mvd-alignment | yes wq5ppv, 1gugtd | 1/19 (0a6vxc) | `job child receipt exceeds original remaining retained grant`, `admission birth changed its original Work or Source` |
| rules-tests | yes wq5ppv | 12/21 (0a6vxc) | `express.call-arity`, `express.receive-file-schema`, grant errors in local/typeof tests: evaluator/framework semantics, not path/visibility |
| evaluator-tests | yes wq5ppv | 16/3 (d4zw53) | `native_population_retains_independent_named_failures` (extra bound diagnostics), `native_official_populations_match_independent_empty_diagnostics` (`express.work-budget`), `native_complete_official_corpus...` (express.bound on IFCBSPLINESURFACE): evaluator production behavior |
| rules, evaluator | yes wq5ppv | 0 tests (lib has none after the move); batch 3 run dy1vq5 hit "No space left on device" in the cache image (72/72 GiB, capacity error exit 75, not a compile error); evaluator-tests alone re-run ok |
Not run (time): puzzle-3d-editor, layout commands-4, norm en1993 / compliance, pdf-xref-stream, fem-2d/3d editor test suites. They compile (see table above).
Test counts from sources, `#[test]`/`async_test`/`tokio::test` markers, parent of the split (0aa75758822) vs now: ifc mvd dir 71 -> 71; ifc validation dir 60 -> 60; puzzle-3d editor 565 -> 565; en1993 editor 73 -> 73; norm compliance 127 -> 127; pdf xref 48 -> 48; layout editor 514 -> 536; fem-2d editor 375 -> 395; fem-3d editor 331 -> 336 (growth is other lanes' additions; none lost). Failures were not "fixed" or weakened: they come from framework/evaluator behavior, listed above for their owners.
3. Locks: `repo cargo -- metadata --locked` exit 0 for ifc (3zhxxl), layout (4e5xxd), en1993 (q6x495), norm (sy850k), pdf (rbf7o9), puzzle-3d (9sy9w0), fem-2d, fem-3d. Hub lock was stale: refreshed with `repo cargo -- metadata --offline` (no manual edit; it also picked up other lanes' new crates, e.g. brep-engine-session-cursors, solid-exchange), then `--locked` passes. Backup of the old lock: `🗑️generated/tsa/hub-Cargo.lock.before`.
4. mvd narrowing: `lease` is now private (`mod lease`); the ifc-4x3 facade re-exports an explicit list of the published scope surface instead of `pub use mvd::*`, so native/preparation/population/source_index/concept_types stay reachable only for the body and alignment crates. Check of mvd + mvd-body (gf3vz2 exit 0) and mvd-alignment (1gugtd, no error in it). The ifc-4x3 umbrella lib compiles; its `--tests` build fails with 14 errors (`editor::tree_probe` missing, `APPLY_TEMPLATE_ACTION`, `action`), unrelated to mvd. Item-level `pub` inside native/preparation/population was left (body/alignment need them).

## Correction and failure triage (12/13, reading and writing only, no cargo)
Correction: the failing counts are 12+27+19+21+3 = 82 failures and 9+4+1+12+16 = 42 passes (not 119). Runs: t1 147ipp (mvd, body, 00:40), 0a6vxc (alignment, rules-tests), d4zw53 (evaluator-tests); all started before DEC's fixes were certain (TFXDBG removal sealed 00:22, discard_demands fix in round 3), so they may be out of date.

| group | tests | message and line | belongs to |
|---|---|---|---|
| A | 43 (28 in mvd+body, 15 in alignment+rules-tests) | `job child receipt exceeds original remaining retained grant`, raised by `⏱️context/🦀️.rs:480` (`post_retained`, charge not covered by the child's retained grant); every instance has the same effect shape, one item of 4768 copy bytes, 0 capacity, 0 release, under `work_turn(grant(), 1, ..)` (items 1, work/fuel 1) | GXA: an indivisible 4768 B item above a fuel-1 loan is the case of result-gxa.md line 66 (fuel-1 stall, indivisible quote above the loan). TMP's floor refusal (`🧵️job/📬️outcome/🪙️budget/📦️stock/🎟️scope/🦀️.rs:90`, `quantum < floor => Ok(None)`) is a refusal before the charge, so it cannot produce this message; it can only turn today's charge-time error into "no turn granted" for the same tests. Not caused by the split (same grants and bodies as before the move). Not touched. |
| B | 8 (mvd population tests) | `staged original source retains its paid input custody` at `🪪️staged/🦀️.rs:58` (`Drop for StagedSourceAdmission`, panics when not empty and not already panicking) | DEC: each of these runs printed `TFXDBG drop phase=Settled ...` from `OriginalConstructionAction::drop`, the print that allocated and was removed at 00:22; a drop that allocates under the heap-count laws leaves custody non-empty. Likely gone in a fresh run; if it stays, it is its own bug at line 58 (a cursor dropped without its paid close). |
| C | 2 in body/mvd | `assertion left == right failed` (false vs true; 2 vs 1) | unassigned, own bug (no message to attribute; needs the new run's line numbers) |
| D | 2 in alignment | `admission birth changed its original Work or Source` | own bug, or GXA if a fuel-1 loan makes the birth re-quote (unverified) |
| E | 5 in rules-tests (local, typeof) | `express.call-arity` (3), `express.receive-file-schema` (2) | own bug in the EXPRESS rule program or its domain call table, not file-move related (same sources) |
| F | 3 in evaluator-tests | `express.work-budget` (official populations), extra `express.bound` diagnostics for IFCBSPLINESURFACE.CONTROLPOINTS.upper | `express.work-budget` is a fuel limit: GXA family; the bound diagnostics are an evaluator semantic difference, own bug |
Not reproduced here: whether any of A, B, D, F disappears with DEC's discard_demands fix or GXA's rule; that needs a fresh run.

## ifc-4x3 umbrella `--tests` fix (written, not compiled)
- `crate::editor::tree_probe` (13 errors: mvd facade `header-editor-tests.rs:33` and `templates/✍️apply/staging-native/tests.rs` x12): `✏️editor/🦀️.rs` now mounts `#[cfg(test)] #[path = "tree-probe-tests.rs"] pub(crate) mod tree_probe;` (the integration targets mount it themselves via `🧪️support.rs`).
- `action()` (1 error, `templates/✍️apply/chooser-tests.rs:10`): the function never existed (not at the pre-split commit either); the test now looks the action up in `create_ifc4x3_any_editor().actions` by `APPLY_TEMPLATE_ACTION`.
- `APPLY_TEMPLATE_ACTION` (2 errors, `editor-render-work` target): `🧪️support.rs` imports `crate::templates::application::APPLY_TEMPLATE_ACTION`.
- Risk: the ActionDefinition field and method names used by chooser-tests (`args`, `control()`, `schema`) were never compiled; a compile run can reveal more errors behind it.

## Single most informative command
`SEMIO_LANGUAGE=en repo cargo --store=shared --configuration=prototype -- test --no-fail-fast -p semio-s-artifact-stdio-ifc4x3-mvd -p semio-s-artifact-stdio-ifc4x3-mvd-body -p semio-s-artifact-stdio-ifc4x3-mvd-alignment -p semio-s-artifact-stdio-ifc4x3-rules-tests -p semio-s-artifact-stdio-ifc4x3-evaluator-tests` (run from `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc`): all five failing crates in one run; it shows after DEC/GXA/TMP which of the groups A-F remain, with new line numbers. The umbrella fix is then checked with `check -p semio-s-artifact-stdio-ifc-4x3 --tests`.

## Groups C, E, F: decisions (read/write only, not yet compiled)

Authority: ISO 10303-11 and the released IFC4X3_ADD2 schema in the catalog (`all_attributes`, derived `UUpper = SIZEOF(ControlPointsList) - 1`). No ifcopenshell oracle exists under the 4x3 tests (only the 4x4 tests reference it), nothing installed.

- E1 entity constructor arity (3 typeof tests): ISO 10303-11 entity constructors take one parameter per explicit attribute including inherited ones (`IFCCOLOURRGB(Name, Red, Green, Blue)`, 4 args). The machine (`machine-population.rs`) and the evaluator (`evaluator.rs`) compared against direct `attributes` only. Both now use `all_attributes`; the machine's field loop (stage 20) too. Assertions untouched.
- E2 `express.receive-file-schema` (2 local tests): `receive.rs:309` correctly requires `FILE_SCHEMA = ('IFC4X3_ADD2')`; the test fixture `snapshot()` in `machine-local-tests.rs` built an `IfcSnapshot` with an empty header. Fixture fixed to carry the released schema header.
- F bound diagnostics (3 tests): the label is `CONTROLPOINTS.upper` / `.item.upper` (lowercase in program.json). The evaluator `population.rs` compared `side == "UPPER"` and `segment == "ITEM"` case-sensitively, so it compared the LOWER index (0) with UUpper and never descended into items; the rule machine (`machine-rules.rs:368`) already used eq_ignore_ascii_case. Evaluator fixed to match. Correct bound per ISO 10303-11: HIINDEX of the 0-based derived ARRAY equals UUpper = size - 1. The expected set (no bound diagnostics for valid data) is right.
- C `LENGTH('😀A')` got 0, expected 2: the `LENGTH` call frame reused `frame.position` (byte cursor) without resetting it, stale from call-argument evaluation (`position = 1`), so `get(1..)` skipped the first char boundary region and failed. `machine-population.rs` now sets `frame.position = 0` before the loop.
- C remaining, not attributed: mvd `preparation-tests.rs:35/106`, alignment `direct/terminal-population-tests` (0 vs 1), rules-tests `machine-custody-tests.rs:19` (custody numbers); these depend on GXA's retained-work rule and DEC's fixes and need a fresh run.
