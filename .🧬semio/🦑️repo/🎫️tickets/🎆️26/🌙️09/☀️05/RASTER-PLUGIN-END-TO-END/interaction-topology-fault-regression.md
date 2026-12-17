# Mounted Interaction Topology Fault Regression

The hash-bound ticket script generates a patch for the existing mounted interaction fixture. It injects a single topology failure after a selected item is deleted, directly calls document-change revalidation, and requires the pruned selection to survive the failure and a successful retry. Restoring the item at a fresh document generation must then restore the public selection.

Patch generation passed in run `20261213T170736142Z-24515-q28zvg`. The patch has not been compiled or run. The proposed test is expected to fail on the current implementation at the preserved-pruned-selection assertion; this expectation is source analysis, not a measured red result.

```sh
repo tools exec --light bun -- '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END/stage-interaction-fault-regression.ts'
```
