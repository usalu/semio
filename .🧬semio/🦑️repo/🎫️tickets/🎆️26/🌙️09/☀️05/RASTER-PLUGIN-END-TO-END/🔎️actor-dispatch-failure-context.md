# Actor Dispatch Failure Context

The canonical Raster browser launch stopped in the descriptor-emitter native prerequisite: the plugin guest call uses `OriginalActorContextSlot::dispatch_step_with_failure`, but the live actor retained-context owner did not expose that method. This is a shared Rust source mismatch, not a Raster component link failure.

The actor borrow can fail while servicing an original return-birth request after the real receiving `StepContext` has been created and charged, before the semantic producer is invoked. The plugin needs its existing failure-origin capture to run while that same context is still borrowed. The actor owner now exposes the requested dispatch and invokes its callback at that exact birth-service failure; normal dispatch delegates to the same implementation with a no-op callback. Authority checks and original receipts remain in that shared implementation. The plugin’s producer still captures its own semantic failure separately.

A focused actor Rust test asserts that unadmitted authority cannot manufacture a callback, context or receipt. The existing reactor neutral-fixture TypeScript check now requires both the entrypoint and in-context failure hook. The pre-fix compiler error is the red evidence; these changes still require compilation and actor/runtime tests. No browser outcome is inferred.
