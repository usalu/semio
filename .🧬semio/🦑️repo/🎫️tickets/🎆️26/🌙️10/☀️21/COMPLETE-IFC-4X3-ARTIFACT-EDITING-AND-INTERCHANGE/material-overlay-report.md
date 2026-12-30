# Typed material reassignment overlays

The ticket-only `material-inspector-overlay.ts` and `material-authoring-overlay.ts` use static typed imports and no `any`. Imports point from the ticket to the production prototype and must be retargeted to sibling paths when promoted. Initial assignment retains its API; shared material, occurrence and name predicates now serve both commands and the inspection projection.

`reassignable` is emitted only for one direct bare association exclusively referencing the selected occurrence with no inspection findings. Choices omit the currently assigned material in that case. The mutation captures and inspects the current graph again, checks the expected relation and material, and creates a reversible sparse diff. New names reject blank text, lone surrogates and labels over 255 Unicode scalar values.

The overlay test was red before the export existed (`20261228T024848530Z-98061-lis6pn`) and passed two tests with nine assertions (`20261228T024952293Z-99570-piuf41`), covering the projection, reversal, shared relationship, stale selection, invalid name and original assignment. The independent WebIFC oracle for the equivalent candidate is recorded in `material-reassign-report.md`. No production files were changed and no compiler was started.
