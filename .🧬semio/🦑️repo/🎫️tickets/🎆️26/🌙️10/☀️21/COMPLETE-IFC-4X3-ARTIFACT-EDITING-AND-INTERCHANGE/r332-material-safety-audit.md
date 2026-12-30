# R332 material replacement safety audit

Gate: no concrete wrong-source mutation or history/draft corruption found in this narrow static audit. This is not an independent browser execution or a proof of all interleavings.

- The guarded R332 composition checks the frozen receipt hash, exact source preimages and transformed byte hashes. The integration overlay changes only the identified anchors.
- The owner proves a unique direct singleton association, validates the selected original and replacement, and checks revision and snapshot identity after asynchronous proof, source preflight and copying. The final history check verifies the same undo/redo event is still at the stack top before mutation.
- Repeated replacement retains the original source reference per relation. The worker records the current resulting value, removes the export span when it equals the source original, and otherwise exports exactly one checked span per relation. Undo and redo use the same path and source preflight.
- The panel retains a dirty material name or replacement choice as stale when the same selection receives a new revision, preventing application until reset/reinspection. The existing model form guards cover selection changes. The owner revision check prevents concurrent accepted edits from committing against the older snapshot.
- Scope limitation: composite-source opens instantiate the IFC2X3 owner without source authority (ifc-earlier-composite-open.ts:51), so the new replacement choices are unavailable for that path. This is a conservative availability limitation, not a wrong-source mutation; it was not browser-tested here.

Evidence inspected: ifc-standalone-r332-portable.ts, ifc2x3-material-replace-integration-overlay.ts, ifc2x3-material-replace-owner-overlay.ts, ifc2x3-material-replace-proof.ts, ifc2x3-material-replace-source.ts, and the underlying edition-worker.ts and material-panel.ts. The supplied authenticated build pin was not independently recomputed in this static audit.
