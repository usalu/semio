# Effect cache recovery after a failed filter

`CanvasEffectCache.show` published a new cache entry before its initial filter completed. If the offscreen canvas operation threw, the incomplete surface remained keyed as a valid result. A later paint with the same scope and content reused it, so even a transient graphics failure could leave a blank effect until another invalidation.

The cache now discards and removes a failed entry before propagating the original exception; a replaced prior entry is also removed when retired. A later paint can retry the effect. This does not schedule a retry, suppress the initial failure, or assert recovery from a persistent resource shortage.

A focused Vitest integration test sends a neutral JSON scenario through real `paintCompositedLayers` and `CanvasEffectCache`, with a canvas double that fails its first filter draw then succeeds. Before the fix the retry reused the failed entry and painted the scope only once. Afterward the next paint rerenders and draws the root; the complete effect suite passed 6/6. Run: `repo tools exec --light vitest -- run --maxWorkers 1 --config '<ticket>/draw-effect-viewport-vitest-dec30.mjs' --configLoader native`. This is simulated failure and a subsequent explicit paint, not a real low-memory browser or automatic recovery test.
