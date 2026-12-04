# Raster Host Initializer Original Source

The combined native host run first failed because the initializer fixture constructed a bare `StepContext` without the required parent source supplier. Four subsequent initializer cases failed from the resulting poisoned shared lock.

The test-only initializer helper now retains the existing framework `OriginalJobFixtureCaller` and native decoder through stepping and cleanup. It issues the original work loan for the requested 0, 64, or 4096 fuel, preserves the intentionally stale source identity and limits close turns to their quoted grants, and retires the decoder and caller. A structural census found six source owners and six matching close calls.

No heavy build was run. The focused native host suite is required to verify compilation and behavior.
