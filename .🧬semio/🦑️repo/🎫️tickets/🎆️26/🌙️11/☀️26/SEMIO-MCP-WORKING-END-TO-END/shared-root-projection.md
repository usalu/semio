# Shared Root Projection

The value facade imported a macro absent from the projection crate. The existing shared-root law tests and 2D and 3D authorities require a deep clone through SharedRootCursor, with original custody, independent closure, and empty derived caches. Git history and sealed snapshot searches did not locate an implementation.

Added the projection cursor adapter and macro to `🧰️framework/🔨️modules/🌱️value/📽️projection/🔗️shared-root/🦀️.rs`, exported through `🧰️framework/🔨️modules/🌱️value/📽️projection/🦀️.rs`. The macro implements retained clone and projection for each shared root. The adapter delegates the lifecycle to SharedRootCursor.

The `repo test-file` route failed to load `vitest/config`. `repo cargo --store=shared --configuration=prototype -- test -p semio-framework-value-snapshot-projection --test shared_root` could not acquire an automatically chosen lane: lane p19c53 reported host-free space insufficient for its image. A focused `repo test-rust` was started separately.

The managed isolated Cargo conformance run completed successfully: all six `shared_root` tests passed, including deep unique publication, original-source cancellation and cancellation at fixture cuts.
