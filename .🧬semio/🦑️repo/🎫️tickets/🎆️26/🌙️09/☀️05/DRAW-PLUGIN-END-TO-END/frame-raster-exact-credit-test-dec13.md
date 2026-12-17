# Exact-Credit Frame Raster Conversion — December 13

The [private harness](check-frame-raster-exact-credit-dec13.py) compiles the newest `wgpu-mounted-canvas-raster-exact-credit-dec13.zip` frame conversion and its exact-credit conversion, collector, staged binary source, image and PNG decoder, ledger, finalizer and producer. It checks every extracted stage or supplemental peer body against its recorded SHA-256. It also extracts the staged prepared fixed-list, page allocation and private producer admission methods into a small structural input fixture with unrelated draw fields omitted. The [test cases](frame-raster-exact-credit-test-dec13.rs) passed under a 768 MB reservation in run `20261213T193438754Z-88421-8vru7u`.

Three tests passed:

- A 3 × 2 PNG traversed frame collection, decode, exact extent claim, finalization and private producer admission; its bytes matched an independent `png` crate decode. The frame owner, producer and input page were retired.
- Two retained pressure claims caused a 1,024 × 512 output claim to fail before any allocation marker reached 2,097,152 bytes and before any producer entered the private input. Frame and pressure owners then closed.
- Cancellation after 0, 1, 2, 4, 8, 16, 32 and 64 conversion turns retired the frame's collector and decoder owners in the fixture.

The tests call `step` with ample work and retained grants. They do not prove exact per-turn scheduling, the `step_preallocated` route, the whole real `PreparedRenderInput` owner or its permit and draw retirement, a mounted frame transaction, renderer publication, host transport, or GPU behavior. The output-allocation check observes the effect allocation marker and tests this particular pressure case; it is not a process-wide memory bound. No production source, publication or host activation was changed.
