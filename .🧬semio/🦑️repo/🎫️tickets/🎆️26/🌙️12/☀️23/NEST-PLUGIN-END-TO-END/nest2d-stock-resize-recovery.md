# 2D live stock resize recovery

An invalid intermediate rectangle formerly sent the original rectangle to the solver, causing the target to jump back during a held resize. A stale authored shape could also abort the held slot without clearing transient gesture and shared presence. Invalid movement now retains the last valid transient position and republishes that guarded resize against the current compatible stock. A stale shape, invalid rebased previous position, missing gesture origin, or invalid release aborts and dispatches CancelGesture.

A neutral fixture and Rust unit test cover valid, invalid, recovered and peer-conflicting shapes. An isolated stable-Rust harness ran the actual stock_resize helper with typed stand-ins and simplified rectangle validation; these cases passed. Retained gesture slot, full validator, live solver, Store and mounted pointer interaction were not exercised. Harness source remains in the ticket and the generated binary was removed.
