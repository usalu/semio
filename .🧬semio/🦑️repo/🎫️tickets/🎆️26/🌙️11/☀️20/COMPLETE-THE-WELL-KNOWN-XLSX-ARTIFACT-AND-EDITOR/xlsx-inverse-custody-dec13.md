# XLSX Inverse Custody and Partial Publication Cleanup

December 13, 2026.

The staged history start admits the inverse frame directly into the permanent inverse owner. It no longer seats the frame in a temporary slot and transfers it on a later paid turn. That temporary slot could repeatedly seal a frame after cancellation without advancing its retirement. The permanent owner already handles its frame's paid retirement. It rejects admission while closing, while its frame is resident, or after it has an output resident. The driver now checks the same eligibility when quoting. A failed callback after seating leaves the exact frame with the permanent owner for cleanup.

The staged forward owner now quotes and drives inverse work against the same publication that delivered the Store diff. It rechecks the exact compared worksheet and group, preserves publication identity through recovery, and gives the inverse driver the actual Store-admitted diff. An unchanged or refused result cannot request this inverse route.

The changed-publication close now admits cancellation after the path callback has settled even when frame backing is only partially allocated. It returns that backing before retiring the bound path and publication. An active path callback still has to recover first. This keeps cancellation of a partly framed change separate from completing the edit.

## Verification

- Six history-start and revision tests passed in `20261213T204648515Z-44012-qtdyc5`. The real staged history-start and admission code ran with modeled framework effects. The test checks forward and restore admission, insufficient item grants, wrong group, substituted diff, one-time destination occupancy, and cancellation around admission.
- Six inverse-driver and retirement tests passed in `20261213T204616624Z-43682-fs6gth`. The staged driver and owner ran through modeled cutpoints including an injected error after frame seating, plus rejection of new work after retirement. The start adapter in this fixture is modeled.
- Six forward operation fixture tests passed in `20261213T204921136Z-45742-9kdc3l`. The changed path checks publication identity through pending inverse recovery, rejects substituted admitted sources, and transfers the inverse once. The unchanged path rejects inverse work. The native history owner is modeled in this combined fixture.
- The partial publication close fixture passed in `20261213T204927739Z-45820-d1sgee`. It retains a partially allocated backing on a short work grant, drains it before the path, and then recovers path and publication with the original loan. The backing and allocator are modeled.

## Remaining integration

Keep history, publication, and qualification in the final forward operation owner. Complete history retirement before fencing the publication. Keep the accepted group, ingress, and original source authority available until qualification aliases and publication paths have drained. A partially compared worksheet still has to return from qualification before worksheet cleanup. Current close callbacks in the central retained preparation contract carry the mutation factory, while several staged close methods still reconstruct the original draft and snapshot from ingress. Production integration needs a way to preserve that authority, including original-source loans during partial cancellation, before enabling the new route. [Close source audit](🗑️generated/inverse-pending-action/research.md).

The history-start actions themselves settle synchronously. Pending inverse capture is a later action, and native close recovery across nested owners still needs an integrated suspended-callback test. The staged operation remains unregistered in the live editor. This origin was still retired with shared-source trust blocked at the latest sample. No live product source changed. Native compilation, mounted paste and undo/redo, independent reopen, and performance verification remain open.

[Forward operation driver and registry status](xlsx-forward-array-drive-dec13.md).
