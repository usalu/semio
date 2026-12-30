# Newer worksheet selection cancels pending focus

When a keyboard destination had not yet streamed, a later pointer selection cleared its pending selection but left the old deferred focus request alive. Once the old destination arrived, it stole focus from the user's newer cell without changing the selection. The same issue affected pending row-only navigation. The mounted red runs `20261227T101449160Z-90151-adcv4v` and `20261227T101615478Z-97730-a8u179` reproduced the cell and row variants respectively.

A newer pointer pick now clears the outstanding cell and row focus requests together with the pending keyboard pick. It does not change the new pointer selection or the usual virtual navigation path. The language-neutral fixture covers both an offscreen cell target and an offscreen row target while the later pointer-selected cell remains mounted.

The focused repo Vitest run `20261227T101638166Z-99756-ho76xh` passed all 30 tests. The independent openpyxl/jsonschema oracle checked the worksheet-qualified cell coordinates and fixture bounds. This is a jsdom mounted test; it is not a full browser or WGPU run. Other kinds of user focus change outside the table are not covered by this pointer-specific cancellation.

## Shared-tree restoration

Both focus resets and the two mounted laws were restored after disappearing from the shared tree. Red run `20261227T103749590Z-9628-oajim0` independently reproduced the delayed cell and row stealing focus. The merged suite passed 31 tests in `20261227T103800313Z-10511-zdtyr1`, including the held clipboard pointer law. A post-run source read confirmed both resets, both mounted variants, and the held-controls replay and source token remain present. The existing neutral fixture and openpyxl oracle remain unchanged.
