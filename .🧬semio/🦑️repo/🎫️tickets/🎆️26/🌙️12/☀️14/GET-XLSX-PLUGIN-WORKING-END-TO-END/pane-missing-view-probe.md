# Missing worksheet view source probe

The lightweight Rust probe extracts the current pane.rs missing-view planner branch and actual frozen-view construction helpers. It consumes all three pane-fixture.tsv missing-view cases. Both freeze cases match the expected XML and the modeled inverse restores the original structure. The unfreeze case returns no patch and rejects a stale expected revision. Run 20261227T143750581Z-39259-i51rrx passed.

The independent lxml/openpyxl oracle passed all three fixtures in run 20261227T143647390Z-31577-a18sz8.

The probe models XML nodes, diff application, selection, namespace matching and revision; selection is forced to missing. It does not compile the whole production module, exercise actual revision hashing, namespace resolution, native undo/control, or prove concurrent conflict behavior. A real native integration law remains needed for those boundaries. The production container-revision guard was added after the previously identified sibling-loss risk; this harness does not validate that guard.

## Restore and redo extension

Run 20261227T144521413Z-94035-z18sfy typechecked the current extracted worksheet_pane_restore and passed: both created-view fixtures restore exactly and redo, existing-view freeze/unfreeze and strict-prefixed fixtures restore exactly and redo, and restoration refuses text, a non-pane element, and a pane with children. A concurrently added view causes removal of a created container to refuse without changing it; removal of a created view inside an existing container preserves another added view under modeled revisions.

The XML diff, revision, namespace and selection implementations are modeled. In particular modeled revisions do not implement actual sibling-address hashing, so acceptance of the last case is not evidence that real revision policy permits it; native publication and conflict checks remain necessary. The independent lxml/openpyxl fixture check remains the earlier run reported above.
