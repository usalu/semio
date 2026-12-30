# Component preview reconciliation — December 28

The production renderer creates each preview through `createWorldComponentPreview`, drives its detached `stage` generator, checks `canPresent`, then publishes all grouped members through `createComponentPreviewGroupV1`. The ticket oracle called the removed `update` method; it now uses the existing `presentComponentSample` helper to drive the actual stage and presentation protocol.

The owned fixture imported a nonexistent `componentPreviewTargetsV1`; the renderer previously selected grouped targets over the single target inline in two places, including treating an explicitly empty group as authoritative. The helper now owns that exact selection and both production callers use it. The fixture checks single, grouped and cleared cases and group presentation.

The coordinator ran current live files via the light Bun lane: the owned preview suite passed 9 tests and 222 assertions (`20261228T033013868Z-20103-s98ys6`); the independent Three.js ticket oracle passed 2 tests and 20 assertions (`20261228T033013876Z-20104-jyvh0o`). The managed snapshot test request was cancelled while waiting for capacity; these results are live-file checks, not a pinned release build or browser proof.
