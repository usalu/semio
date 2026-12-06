# Native warm snapshot verification

A public Go test using the retained 623-input release advanced six files in a checkout with 184,624 entries. The profile attributed 16.86 seconds to checking presence, size and execute permission in the command lane. Eight entries were symbolic links. The existing TypeScript code performed a synchronous filesystem metadata call per path.

The repository’s Rust worker now accepts bounded batches of up to 8,192 ordinary paths and verifies them on four threads. The operation retains input ordering and cancellation, and its reply identifies every missing or mismatched entry by index. The original link observer handles link identity. A portable implementation is used when the worker is unavailable. Content digest verification remains a separate operation with its existing owner.

The Python filesystem oracle and maintained bridge tests cover missing paths, mismatched sizes and executable bits, directories, links, ordered results across batch boundaries, and invalid path rejection. An independent real process received SIGINT during an 8,192-file scan, exited 130 in 4.62 ms and emitted zero partial reply bytes. The exact native Rust source audit passed macOS ARM64, Windows x64 and Linux ARM64 configurations.

Six alternating measurements read the same physical manifest and pin on the Mac. All found zero defects and the pin and manifest hashes stayed constant. Median elapsed time was **16.83 seconds with the portable observer and 5.50 seconds with the Rust worker**. The subsequent ordinary public Go command exercised the integrated development binary and reported 184,630 entries checked in the native route. Its materialization phase took 9.24 seconds under a different load. Its Go test passed. Different changed paths, cache state and host load preclude treating the two complete Go invocations as a matched benchmark.

[Matched lane verification](🗑️generated/routes/lane-materialization-matched.log) · [Real cancellation](🗑️generated/routes/lane-materialization-interrupt.json) · [Public Go command profile](🗑️generated/routes/16bc6be272d6-go-warm.stderr) · [Source hashes](🗑️generated/routes/native-lane-materialization-materials.json)

The managed TypeScript check of the final bridge, caller and portable tests passed with exit 0.
