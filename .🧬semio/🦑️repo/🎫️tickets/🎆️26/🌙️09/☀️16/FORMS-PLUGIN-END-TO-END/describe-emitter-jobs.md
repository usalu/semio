# Browser descriptor emitter job limit

Installed repo dev browser-describe --help and the browser-describe argument parser accept component IDs, --snapshot-root and --compiler-placement=repository; no jobs flag. The parser chooses release/browser and forwards the original invocation.

The managed native-build jobserver explicitly caps local tokens at positive CARGO_BUILD_JOBS. The artifact builder uses this as requested capacity when no inherited jobserver exists, then supplies its granted pool to Cargo. The describe driver creates its environment with buildModeEnvironment(mode), which spreads process.env, and passes storage environment into the artifact owner. CARGO_BUILD_JOBS=1 is therefore a source-supported candidate control for a future owner, subject to normal admission.

This is not a universal single-job guarantee: the artifact owner deliberately skips the local capacity request cap with an inherited jobserver, and configured remote light slots can add jobs. This audit did not establish the live owner inherited environment, validate propagation end-to-end in a run, or show whether one compiler fits available memory. No retry or cancellation was performed.
