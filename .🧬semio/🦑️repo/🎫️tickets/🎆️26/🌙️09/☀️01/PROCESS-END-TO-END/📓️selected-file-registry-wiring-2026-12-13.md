# Selected File Registry Wiring

The operation completion's owned demo load reached `applyLoadDocumentEffect` through `useApplyHostEffects`. The load and picker effects both require the same `SelectedFileRegistryV1`, but the hook constructed no registry and passed neither required argument. Consequently every otherwise valid document load called `claim` on undefined before the archive loader.

The hook now retains one registry for its lifetime and supplies it to both picker dispatch and load handling. Existing operation identity, generation, retirement, cancellation and ownership rules remain in the registry.

A React server-rendered hook integration test sends an owned load through the real host effect dispatch and asserts archive load, operation settlement and history refresh. Before the fix it reproduced the same undefined `claim` failure and reached none of those steps. Afterward the live managed Bun run of that test and the selected-file ownership suite passed 9 tests and 23 assertions, including exact operation/generation, pre-admission, cancellation, retirement and commit timing. No browser or component Cargo work was run.
