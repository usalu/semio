# aadm39 graph admission selection

## Cause
`readBuildGraphV1` validates a graph against `build/🧬️schema/🔣️.json`. Its `admission.selection` was an inline `oneOf` of `all | tasks | owners`. The selection schema `build/🧬️schema/🚪️selection.json` (used by `readBuildGraphSelectionV1`, the type `BuildGraphSelectionV1`, the loader and the planner) additionally has the `closure` kind (`{kind:"closure",roots:[{project,target,configuration?}]}`), added in the live tree. The target-selected activation run writes a `closure` selection, so the graph schema matched 0 branches.

## Fix
- `build/🧬️schema/🔣️.json`: added the `closure` branch (identical to the one in `🚪️selection.json`) to `properties.admission.properties.selection.oneOf`.
- Fixture `build/🧪️tests/🧫️fixtures/🕸️graph/🔣️.json`: new row `graphAdmissionSelections` (all, owners, tasks, tasks with excludeDependencies, closure).
- Test `build/🧪️tests/🕸️graph/🛂️admission/🟦️.ts`: "graph schema admits every closed selection kind as its admission selection" asserts the kind sets of both schemas are equal, every fixture row validates under both and reads, and malformed closures are refused.

## Service refresh
`🏡️resident/🔄️reload/🟨️.mjs` (`createHostReloadV1`) ticks, identifies the sealable implementation of the tree, waits the quiet period and replaces the service; a blocked (unsealable) identity keeps the old service and is shown in the status frame. No manual restart is needed once the tree seals.

## Tests
See the report of the run in the chat summary.
