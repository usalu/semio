# XLSX Recalculation Work

The edit planner evaluated all scalar formulas during its initial discovery pass and discarded those results before evaluating scalars again against the refreshed arrays. It also eagerly copied the edit mutations, copied the snapshot again after applying the edits, and cloned each calculated array cache before committing it.

The first pass now discovers affected arrays with the same dependency rules used by the final pass. Workbooks with no array groups skip that initial index entirely. The mutation planner transfers its already-owned snapshot and cache results and appends follow-up mutations without cloning the incoming operations.

An isolated harness compiled the current Rust calculation source and passed the nine array examples, refreshed scalar dependents, cache invalidation, shape and bound checks, and direct affected-group discovery. The independent Python formulas evaluator agreed with all nine fixture results. The registered model law checks both a relevant and an unrelated edit. Focused source limits reported no overages. The mutation integration remains dependent on a later native build because all current managed jobs captured earlier snapshots.

## Applied editor previews and recalculation

The array command now runs one canonical creation plan and applies its diff once to obtain the cache preview. Clipboard creation uses the same path and passes its already-advanced worksheet snapshot into recalculation after all planned edits. Generic cache planning applies the first mutation against the borrowed base, so it avoids an extra full clone before the first diff. An empty generic edit still recalculates as before. An empty clipboard edit still skips recalculation. The returned mutations remain typed and are independently applied by the Store. An array creation preview refusal is now surfaced before it is sent for publication.

The current-source Rust harness observed one worksheet resolve and one apply for creation, no replay when extending the applied preview, sequential generic apply, preserved empty behavior, and fallback to the original typed mutations when cache projection failed. XML, apply and calculation boundaries used local stubs where the full package was unavailable. The native law compares the creation preview against the actual cold apply and compares its recalculated mutation sequence with the established replay route. It remains pending. Earlier actual-source/OpenPyXL geometry and restore checks also passed. Source limits passed with base-mutations at 3,977 of 4,000 active lines. The normal editor job still executes preview computation synchronously, and cancellable Store publication remains open.

## Forward array planning without undo construction

Array preview and ColdMutation diff planning now validate and construct the forward array insertion without hashing a post-edit worksheet address or cloning the original sheetData for undo. The true inverse route still constructs the exact restore payload and retains workbook calculation-property undo. Both modes keep worksheet and array validity checks and calculation diff admission.

The current-source Rust harness checked identical forward diffs in both modes, no inverse-address call during forward preview, and one inverse-address call when constructing undo. Its workbook apply and address boundaries used small test stubs. The registered native law compares both diffs and the typed inverse and exact snapshot restore. It is still pending. The source check reported zero violations and 3,986 of 4,000 active base-mutations lines. The forward planner still prepares an edited worksheet synchronously. Actor publication remains open.

## Indexed array identity during recalculation

Recalculation now indexes the previous array groups by exact worksheet name and closed rectangle. It marks the new groups in document order without comparing every new group against every old group. The rule still treats a case-only rename, other rename, or changed rectangle as a new group. Formula and cache validity are checked separately by the existing evaluator.

The focused current-source Rust harness matched 8,000 generated cases against the prior comparison and checked 50,000 ordered array flags. Five neutral fixture cases matched array metadata read back from OpenPyXL-created workbooks. This covers the identity calculation, while native package and browser verification remain pending. The editor and Store still need retained mutation execution.

## Worksheet root reuse during array discovery

Recalculation borrows each nonempty worksheet root through the existing named-cell lookup. That lookup still selects the first matching worksheet and validates the representative cell, including the shared-string lookup. Array discovery skips cell revision hashing and reuses the already borrowed XML root. Real cache writes still construct the typed cell addresses they need.

An isolated Rust harness compiled the current lookup, worksheet vocabulary, revision hash, and shared-string code against a small package wrapper. OpenPyXL wrote and reopened a workbook with four named worksheets and sparse cells. The harness selected the same XML parts and coordinates and matched prior address failures for absent cells, exact-case names, invalid coordinates, and an unbound attribute prefix. Six isolated tests passed. The native regression test also covers a shared-string cell. Repo limits found no overages, with base mutations at 3,991 of 4,000 active lines.

The managed native test, Office descriptor build, and authenticated Hub matrix were still running at verification time. Their snapshots predate this change. A fresh component publication and browser replay are still required for the edited code.
