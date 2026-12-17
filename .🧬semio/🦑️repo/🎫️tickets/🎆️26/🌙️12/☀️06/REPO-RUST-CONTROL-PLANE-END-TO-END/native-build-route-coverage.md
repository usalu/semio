# Native Build Route Coverage

The build operation catalogue declares 37 operations. Thirty-three name a `nativeHandlers` entry after adding the `serve` reader. The four without that entry are `stage`, `graph`, `show`, and `inputs`. The count measures catalogue declarations. The graph request family has a separate dispatch path, and a handler can still decline an unsupported input, backend, or graph policy. Count executable admission cases when measuring native coverage.

`inputs` declares `pinned-inputs` and `current-graph` in the native graph request catalogue. It reports the selected implementation’s input files, environment, runtime values, dependent outputs and external packages. The catalogue explicitly leaves Bazel input reporting to its build-parity evidence. A native acceptance case should preserve that backend-specific behavior.

The next routing tests should cross default, current and fresh graph policies with pinned and live sources. Include requests that cancel before output and project selectors that require providers or external input data. Unknown providers and unsupported selectors should exercise the documented fallback without producing a partial plan. Compare execution or publication side effects as well as result bytes.

The remaining stage and serve paths need command-level inspection. Evidence for one nested operation cannot qualify all the stateful operations in either family. Scope verification to staging identity and cancellation for stage, and process ownership, readiness and cleanup for serve. No product route was executed for this inventory.

The separate script-runtime ingress already handles a narrow Stage lock and deterministic Cargo metadata scope. Its placement and physical lifecycle are detailed in [Native Stage Coverage](native-stage-coverage.md).
