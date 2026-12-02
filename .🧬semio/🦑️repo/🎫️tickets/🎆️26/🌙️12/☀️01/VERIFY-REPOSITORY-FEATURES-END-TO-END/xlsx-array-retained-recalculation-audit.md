# XLSX Array Retained Recalculation Audit

Read-only audit, 2026-12-02. No build was started. This complements `xlsx-array-production-cancellation-seam.md` and `xlsx-array-store-input-adapter.md`.

## Existing boundaries

No `RetainedRecalculation`, `RecalculationCursor`, `RetainedMutation`, or `RetainedDiff` implementation exists in the XLSX Rust tree. The recalculation entry is `xlsx_append_recalculated_caches` and its private `recalculated_from` in `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🧬️mutations/🧮️recalculation/🦀️.rs:21,45`. It projects workbooks, discovers array ranges, evaluates and produces follow-up mutations synchronously. Model vector limits do not bound workbook projection, discovery, dependency indexing, or follow-up application. Extract resumable stages; wrapping the function in one work turn does not bound it.

`ArrayCreationPreview` in `…/🧬️mutations/🧭️canonical-edit/🦀️.rs:131–190` provides retained vacancy and formula-content inspection. Its `prepared_diff` and `finish` remain cold. `finish_array_formula_plan` (:204–224) builds cell insertion, captures exact original sheetData for `ReplaceArrayCells`, and plans calculation properties. `XlsxPlan { diff: XlsxDiff, inverse: Vec<XlsxMutation> }` (:46) describes existing semantic output but is crate-private and is not an authority-bearing Store handoff. Preserve forward and inverse ordering; calculation undo precedes the cell restore. The restore address must be bound to the post-forward snapshot.

Central Store primitives are `RetainedMutation<XlsxSnapshot>` and `RetainedDiff<XlsxSnapshot>` analogues of IDML implementations, with `MutationApplyEdit` and `PagedOneItemPreparationFactory` in `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📬️paged-one-item/`. Domain decision produces a genuine diff, central preflight admits it, domain inverse is derived under original issuer authority, and `commit_retained_diff` applies it to the private staged post. `CompleteRows` and one-item seal carry inverse and canonical digest. This API admits a typed mutation, not an arbitrary precomputed diff/inverse. A prepared-input optimization needs a new non-forgeable mutation- and read-bound capability, retaining central preflight; preview or Arc identity alone is insufficient.

## Smallest complete pipeline

1. Capture the Store-issued read, validate fields, resolve worksheet and vacancy incrementally using the staged adapter and existing address/content cursors. Keep input, diagnostics, Arc alias and preview owners under quoted allocation and retirement.
2. Implement retained XLSX mutation decision for array creation: incrementally construct canonical sparse XML diff, calculation property edit and exact original restoration payload. Admit each path, string, node and vector growth; derive inverse against the staged forward post and preserve error precedence. Preflight centrally and commit only to a private post.
3. Extract recalculation into resumable projection, array discovery, dependency/evaluation and follow-up construction over stable before/after owners. Every workbook-sized loop and allocation, including malformed-input and error paths, needs fuel, storage demand and incremental close. Bounded vector evaluation alone is insufficient.
4. Prepare each emitted cache mutation as its own one-item mutation against the preceding post, including preflight, inverse and seal. Fold forward rows in order and inverse rows in reverse batch order, preserving each multi-row inverse. One multi-forward candidate cannot substitute for these one-item seals.
5. Revalidate generation, revision, Store issuer and publication authority at final batch publication. On cancellation, staleness or refusal, publish nothing and drain semantic, diff, staged post, inverse, read and error owners through quoted close; late ticks must remain inert.

The lowest-risk implementation recomputes retained semantic decision inside Store after the editor preview. Avoiding duplication is a separate capability design, not an existing reusable interface. Existing `XlsxMutation`, `XlsxDiff`, `XlsxPlan` semantics, `ArrayCreationPreview`, address/content cursors and generic Store contracts are reusable; there is no complete XLSX retained recalculation or diff implementation to wire up.

## Verification needed

Mounted tests must use the actual three profile factories and Store issuer, one-unit grants, cancellation at every long stage, late ticks, and unchanged snapshot/root identity, generation, revision and history; then prove a subsequent edit succeeds. Cover multiple cache follow-ups and multi-row inverse exact undo, malformed and duplicate paths, staleness before publish, refusal parity, and independent package-reader output. Existing isolated calculator, cursor and IDML tests do not establish this end-to-end property.

### Bounded calculation property selection

`xlsx-calculation-placement-stage.rs` stages work on a verified workbook root. It advances qualified-name and namespace cursors through workbook children, records the first canonical insertion boundary and detects duplicate calculation properties before scanning the present element's full recalculation flag. It produces positions without cloning the workbook or existing property node. A later stage must use those positions to build the property diff and exact inverse under the original Store issuer.

`audit-xlsx-calculation-placement.py` ran two isolated Rust tests. The harness extracts the live cold property selection and namespace helpers and uses the existing neutral calculation-property fixture. The staged cursor matched the insertion and existing flag decisions, including Strict names, foreign elements, a manual-mode flag and invalid duplicate/unbound cases. Zero fuel was inert and each active step used one unit. The harness does not execute workbook mutation, full recalculation or mounted undo.

### Bounded reversible calculation property edit

`xlsx-calculation-edit-stage.rs` stages the reversible calculation property after positioning. It takes the original property and separately admitted forward node, moves the full-recalculation flag and constructs one diff edge in separate turns, and returns the displaced flag for retirement. Cancelling recovers the original supplied owners at either prefix.

The isolated harness passed against the actual cold property edit and inverse bodies for the existing neutral cases. Forward and inverse structures matched for both insertion and replacement, and an enabled flag remained a no-op. Each cancellation prefix recovered the original flag allocation. The harness supplies a lightweight workbook/Store model and creates the pre-admitted nodes up front. It does not show bounded clone construction, native receipt accounting or mounted Undo.
