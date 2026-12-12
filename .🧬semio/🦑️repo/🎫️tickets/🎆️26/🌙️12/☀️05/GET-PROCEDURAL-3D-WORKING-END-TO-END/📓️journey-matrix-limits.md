# Journey matrix limits: phase bound and name targets

## Findings
- The "mount plan has more than 16 phases" failure had one cause. A row runs as a mount plan with one phase per step. The mount schema allows at most 16 phases, but the matrix schema allowed 32 steps per row, so any row with 17 to 32 steps passed the schema and then failed at run time.
- The 16-phase bound is sound.
  - Phases of the mount plan are distinct stages. A journey with more than 16 steps is no longer one focused journey.
  - The mount plan also caps the total at 60000 ms. A row's `budgetMs` is the deadline of every step, so `budgetMs * steps` must fit that total. That was a second run-time-only failure.
- Accessible-name targeting already existed in the matrix: `role` plus `name` (a catalogue label, localized per run) plus `exact:false` for contains. Regex matching was missing.
- I kept `id`. It is not redundant: panel buttons, the fixture combobox and the undo/redo buttons are located by their stable schema ids, which survive renames in both languages. The id pattern is not the problem; tree items simply carry generated ids (`panel:...` + unit separator + `n:amount`) that a name target avoids.

## Changes
- Matrix schema `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🧮️matrix/🧬️schema/🔣️.json`
  - New `pattern` on `Target`: a regular expression the accessible name must match, 1 to 128 chars. It counts as a target on its own (`anyOf` id, name, pattern) and combines with `name` and `exact`. Documented as for model data (node names), never for product text.
  - `Row.steps` maxItems and policy `maximumSteps` are 16, derived from the mount plan bound. The description says so.
- Matrix `🧮️matrix/🟦️.ts`
  - `MatrixTargetV1.pattern`, passed through `localizeTargetV1`.
  - The Playwright cross-check ANDs `getByRole(name)` with `getByRole(name: RegExp)`, so the in-repo resolver and Playwright must still agree.
  - `parseMatrixV1` now also refuses patterns that do not compile and rows whose `budgetMs * steps` exceed the mount total, with the row id in the reason (before any browser starts).
- Resolver `♿️accessible/🟦️.ts`: `AccessibleTargetV1.pattern`, matching (`new RegExp(pattern, "u")` over the computed name) and `describeAccessibleTargetV1` (`treeitem /^Inset/`).
- Tests
  - `♿️accessible/🧪️tests/🔣️.json`: a language-neutral case for pattern alone, pattern plus contained name, exact-anchored pattern and no match. `🟦️.ts` checks it against the third-party oracle (`@testing-library/dom` with a RegExp name, `dom-accessibility-api` for the filter) and checks the description.
  - `🧮️matrix/🧪️tests/🟦️.ts`: new `matrix pattern targets` block. It covers Ajv and in-repo admission, localization, empty and oversized patterns, a non-compiling pattern, the 16/17 step bound, the budget total, a click that finds exactly one node, and an ambiguous pick. The fake page now honours `exact:false` and `pattern`.
- Rows `✏️s/🧑‍💻dev/🎭️variants/🌀️procedural/🧭️journeys/🧊️generation3d/🧮️matrix/🔣️.json` (no new journeys; both stay within their existing journey files)
  - Node target: `{role: treeitem, name: g3d-terms:status_ok, exact: false, pattern: "^(?:Inset|amount)\\b"}`. The status label is the localized part, so it works in en and de. The pattern is the node name.
  - `edit`: 12 steps, 5000 ms per step. Mount example, open Artifact, expect 7 Evaluated, select the node and expect it selected, open Inspection, expect 0.1, ArrowRight, expect 0.11, expect 7 Evaluated again, expect the 3D viewport.
  - `undo-redo`: 14 steps, 4000 ms per step. The same setup, edit to 0.11, open History, undo, expect 0.1, redo, expect 0.11. The node click needs no selected expectation because the slider value check proves the selection.
  - Both old rows had 31 and 16 steps with a count of 9 (not 7) and re-opened panels. I removed the re-clicks of the Inspection tab, since panel buttons toggle.

## Validation
- `T/🧪️validate-matrix.mjs`: matrix valid, journeys equal rows, files exist.
- `repo test-file` on the matrix tests: 31 pass, 0 fail. On the accessible tests: 16 pass, 0 fail. Logs are in `🗑️generated/matrix-tests.log` and `accessible-tests.log`.
- `repo test-file` on the `edit` and `undo-redo` journey files: both reach the origin check and fail only with `SEMIO_TEST_SERVICE_ORIGIN is missing`. So suite parsing, matrix parsing (including the new bounds) and the label admission of every name in en and de succeed. Logs: `🗑️generated/journey-edit-validate.log` and `journey-undo-validate.log`.

## Needs a live browser run (en and de)
1. Node name. A treeitem's name is the node label plus its status description. The node label is `node.name`, else the node id. For the slider node of `amount` I accept `Inset` (the DSL label) or `amount` (the id). If the step reports `ambiguous`, the neuron `inset` has a display name starting with `Inset`, and the pattern needs to become `^amount\b` or `^Inset\b` once the real name is seen. The error message names the count.
2. Panel layout. Both rows assume that Artifact, Inspection and History open as independent toggles (aria-pressed) that stay open, so the slider stays visible after History opens. If History replaces Inspection in a shared dock, add an Inspection re-click after the History click. Re-click only if the live tree shows Inspection unpressed.
3. The slider thumb is named `Value` / `Wert` and ArrowRight changes 0.1 to 0.11 with one history entry.
4. The 7 Evaluated treeitems only appear once the evaluation stall (see `📓️native-serve-journeys.md`) is fixed. Until then both rows stop at step 4.
5. The step deadline on step 4 (4000 and 5000 ms) holds the whole evaluation time. Raise `budgetMs` only down to the 60000 ms total: 16 steps allow 3750 ms, 12 steps allow 5000 ms.
