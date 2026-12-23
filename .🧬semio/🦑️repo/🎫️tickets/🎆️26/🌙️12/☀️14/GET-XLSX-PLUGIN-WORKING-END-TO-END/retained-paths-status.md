# Are the 333 "never used" XLSX files really unused? (independent check, 2026-12-23)

## Answer
**No, not as stated.** And nothing should be deleted from `Z/retired-paths/stage.json` as it stands.
1. Some candidates **run today**: ordinary cell addressing and the undo of an array formula use them.
2. Four bulk edit kinds are **what paste, cut and clear emit in integration-8**.
3. The array-formula path (progress, cancel) is **not "never wired"**. All three editors registered it in the shared worktree of 12-11 and 12-12. It never reached git. This is lost work.
4. Retained single-cell insert, replace and remove are indeed **never executed**, but they are compiled into the product.
5. The list is not a drop-in deletion: the stage has no edits (`bases` 0, `deletes` empty), and kept code and manifests still name these files.

Read-only: nothing compiled or run. E = `…/🧱️base/✏️editor`, M = `…/🧱️base/🧬️schema/🧬️mutations`, S = `…/🧱️base/🧬️schema`.

## Per group (live tree; sums to 333)
"Product" = `.rs` files mounted in a crate that the XLSX artifact crate depends on. "Dead" = no `mod` mounts them.

| Group | Files (product / other workspace crate / test / dead / data) | Used? | State | Recommendation |
|---|---|---|---|---|
| Addressing and revision (cell-address parts, vocabulary) | 12 (12/0/0/0/0) | **Used** | Current code, replaced by line identities in the multi-user stage | Retire only with that stage |
| Bulk kinds (set-numeric, insert, replace, clear) | 22 (2/6/2/1/11) | **Used** in integration-8; live: only `set-numeric-cells` is a declared kind, no editor authors it | Superseded by `set-cells` | Retire only with `set-cells` |
| Array pipeline and everything above it | 171 (88/10/8/29/36) | Unused today | **Lost wiring** | Keep; decide restore and port |
| Retained scalar insert | 30 (28/0/0/0/2) | Compiled, never executed | Unfinished | Retire with multi-user, if you accept item A |
| Retained SetCell replacement | 49 (37/0/3/1/8) | Compiled, never executed | Unfinished (native laws passed, no route) | Same |
| Retained cell removal | 9 (9/0/0/0/0) | Compiled, never executed | Unfinished | Same |
| Numeric batch writer | 32 (0/13/6/0/13) | Unused | Unfinished | Keep or retire by decision; it compiles on new identities |
| Viewport index | 8 (0/2/1/0/5) | Unused | Unfinished | Finish |

## Evidence
**Runs today**
- `xlsx_worksheet_address` → `WorksheetAddressCursor` uses `🧭️worksheet-identity` and `🧭️worksheet-output` (`S/💡️inferences/🧭️cell-address/🦀️.rs:681,686,971`). It is called from `E/🦀️.rs:599` and `E/automatic-spill.rs:49`.
- Every cell revision goes through `🔤️shared-string-index` and `🔤️shared-string-table` (same file `:221-264`), e.g. `xlsx_cell_address` at `E/🦀️.rs:607,704`.
- `vocabulary/🧭️revision/removal.rs` serves the cold `remove_array_anchor` plan (`M/🧭️canonical-edit/🦀️.rs:11,622`).

**Bulk kinds**
- Live: `SetNumericCells` is in the enum (`M/🦀️.rs:170`), `KINDS` (`:331`), the text codec (`S/../🚪️io/📝️text/🧬️mutations/🦀️.rs:79,118`) and the oracle list (`🔮️oracles/🔣️.json:147`).
- Integration-8: `E/📋️clipboard/🦀️.rs:438-464` authors `ClearCells`, `SetNumericCells`, `ReplaceCells`, `InsertCells`.

**Retained insert, replace, remove**
- `retained_package_route` returns only ContentType, Relationship, Calculation (`M/retained-relationship.rs:50-57`); everything else takes the cold factory (`E/🏭️store-preparation/📦️packages/🦀️rust/🦀️.rs:43,47`).
- Still compiled: `insert-cell`, `set-cell`, `remove-cell` implement their traits, and `XlsxMutationDispatch` names their types.
- The 12-12 archive (partial) has no dispatch implementation either.

**Array pipeline**
- Live has no registration: `array-command-job.rs` is mounted, but only tests construct `XlsxArrayCreationCommandWork`; `create-array-formula` is the reducer.
- Archives `…/26/11/20/…/🗑️generated/xlsx-coordinator-second-wave` and `…-dec12-0349`: `work: array_command_job::xlsx_native_edit_work` in the Base, Strict and Transitional editors (Base `E/🦀️.rs:755`), routing `create-array-formula` to the paid work.
- `xlsx-readiness-frontier.md` records creation, cancel, retry and history replay verified natively then. `git log -G` finds no commit with that registration. `lost-work-audit.md` item 6 agrees.
- The 29 dead files were never compiled in the live tree. **Do not delete them before comparing with the archives**: `range-cache/prepare.rs` and siblings belong to the same lost work (I did not check which the archives mount).

**Other checks**
- No cargo feature gates any candidate (only `testkit` in mutations); the only cfg gates are `test`. Native, wasm and hub builds use the same crates.
- No registration macro, `include!` or descriptor string starts them. No `.rs` or `.toml` outside XLSX names a candidate-only crate, but `🪐️space/…/🏠️home/🧪️tests/🔀️xlsx-dependency/🔣️.json` lists their names per lockfile.
- Also referencing them: the root XLSX workspace manifest, `base → reference-work`, `commands → numeric, worksheet-source`, `mutations → retained-*`, the generated schema index and catalog, and `🔮️oracles/🔭️third-party-generators/🪟️viewport-index.py`.
- The multi-user stage's own `deletes` holds only the 22 bulk files. Its notes (`P/work/out-of-proportion.md`) keep the address-bound groups on disk **unmounted** because porting is a redesign, and say "unused code keeps compiling" is **not met for 243 files**. That is a different reason from "never used", and it needs your decision.

## Abandoned or unfinished, and what the framework wants
- The framework offers two families and orders neither: "cold sibling, never a default" of retained (`🏪️store/📬️paged-one-item/❄️cold-apply/🦀️.rs:3`); `RetainedMutation` requires retained semantics of those that opt in.
- Retained is the common direction: by name search, 48 artifacts use `mutation_apply_preparation_factory`, 16 the cold factory (7 both), XLSX both. I found no goal or AGENTS rule ordering migration. CLAUDE.md does require progress and cancel for expensive work.
- The framework code is active (commits through 12-22). XLSX candidate files last changed in git mostly 12-04 to 12-17, a few up to 12-22. The frontier still lists "extend retained work to general calculation and array updates", a retained numeric writer and a worksheet index as open.
- Who: every commit is by the archivist (Ueli Saluz), so git cannot say which worker wrote or dropped what.

## What users lose, and what is missing to make each the product path
- **A. Insert, replace, remove:** nothing today. Cold preparation works on a copy of the whole workbook, so a per-cell retained path is what would keep edits on large files responsive and cancellable (cost not measured). Missing: routes in `retained_package_route`, and a port to line identities and content revisions.
- **Array:** progress and cancel for array formulas, and publishing formula and cache together (already lost since 12-11). Missing: the `work:` registration in three editors, the range-cache phase from the archive, and the port (`CreateArrayFormula{area, revision}`, inverse, line addresses, new quotes).
- **Numeric batch:** nothing today. Missing: a mounted writer with revision proof, undo, cancel, one publication.
- **Viewport index:** nothing today; scrolling and rendering large sheets stays costly. Missing: publish and invalidate it through the render owner, then measure.

My recommendation: do not call this "removing unused code". Retire the bulk and addressing files with the multi-user stage; open a ticket to restore the array registration; keep its sources until then; decide A explicitly.

## Not determined
- Whether it builds after any removal: references were found by module graph and names, not by the compiler.
- Runtime reach was read along call chains, not traced; I did not prove each of the 12 addressing files executes, only the ones cited.
- How the 12-12 registration got lost, and whether those archived laws would pass today.
