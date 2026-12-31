# Standalone lock 412 recheck

412 refused the Remodel standalone Cargo.lock under --locked. At inspection live lock and 48aa9b0d4ee7 lock were identical, 460,223 bytes, SHA-256 e4d50e91b1adf70e33eb438364237d28fe036f063f3d8bad612994119e0026ec. Both still list semio-framework-test-original-snapshot-owners and serde_json under the model package.

The live model manifest and the 48aa frozen manifest both lack those dev declarations and the paged-snapshot and camera-capture test mounts. The missing serde_json is required by mounted lib cfg(test) bodies, while both dev dependencies are needed for the unmounted paged-snapshot test; camera-capture also needs serde_json. The earlier model-test-mount audit contains exact paths. Thus the intended repair is to restore those declarations and mounts, preserving the existing lock edges; deleting edges would cement the missing test coverage.

repo limits --json on the standalone workspace reports precisely those two stale model edges and no other findings at inspection. No lock or manifest was changed in this audit; the coordinator owns the manifest restoration. A governed --locked validation remains necessary after restoration, and a new release capture is needed to include it.
