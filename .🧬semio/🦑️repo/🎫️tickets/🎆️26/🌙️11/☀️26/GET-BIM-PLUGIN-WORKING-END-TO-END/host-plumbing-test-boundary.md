# Host Plumbing Test Source Boundary

The live host-plumbing test source closure measured 274,361 bytes against its 262,144-byte boundary before this change. The browser input-wire contract tests were mounted as a private unit module despite depending exclusively on the public input-wire API. Their separate JSON fixture remains unchanged.

The browser input-wire tests now run as the named Cargo integration test `browser_input_wire`, with the same test cases and fixtures. Only their import changes to the public API; runtime input-wire behavior is unchanged. This moves the separate browser contract suite and its included fixtures out of the host-plumbing library test compilation.

`repo limits` reports the host-plumbing test source closure at 226,124 / 262,144 bytes, zero over. `repo test-file --dry-run` maps the browser suite to `semio-renderer-wgpu-host-plumbing --test browser_input_wire` and the native source suite to `semio-renderer-wgpu-host-plumbing --lib`. These are selection and source-boundary checks, not test execution. At verification the capacity broker reported minus 2,972 MB spare with five runs active and three waiting; the focused Rust runs were not started to avoid competing with the integrated native build.
