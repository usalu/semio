# Canonical WGPU Transfer Acceptance

The WGPU watcher now runs a separate transfer probe only after the wire proof and complete journey pass, verifying the same listener identity, activation receipt, served renderer hashes and witness before and after the transfer. It reserves a new run-specific directory and binds the result to the PID, log, origin, receipt, witness and start time. A nonzero child, missing or stale result, mismatch, page error, or incomplete phase fails the watcher. Inherited probe substitutions are stripped.

The probe loads the authored hexagonal mushroom example, requires its current published mesh census and authored geometry oracle, executes the WGPU export chord twice, reads the actual browser download, checks valid nondegenerate ASCII STL facets and source bounds, and answers the real picker with those exact bytes. It requires the imported graph IDs, current rendered instances and imported mesh bounds; after a browser reload it requires fresh graph and mesh traces and the same geometry again. The STL SHA-256 is recorded. The reload evidence establishes the imported graph and matching rendered bounds, but the WGPU introspection used here does not establish byte-for-byte persistence of the original imported payload or full mesh topology.

Invocation, after the existing canonical WGPU mount and witness are prepared, with the same `SEMIO_PROBE_RUN_ID`, `SEMIO_PROBE_PID`, `SEMIO_PROBE_SERVE_AFTER`, `SEMIO_PROBE_PORT`, absolute `SEMIO_PROBE_SERVE_LOG`, and optional `SEMIO_PROBE_DEADLINE` supplied to the watcher:

```sh
repo tools exec --light bun -- "$T/🔍️canonical-wgpu-watch.ts"
```

Focused verification:

```sh
repo tools exec --light bun -- test "./$T/🔍️wgpu-transfer-evidence.test.mjs"
repo tools exec --light node --check "$T/🐍️wgpu-transfer-probe.mjs"
repo tools exec --light node --check "$T/🔍️wgpu-transfer-evidence.mjs"
```

The two synthetic tests pass, including bounds compared against the independent Three.js STL loader and negative evidence cases; both JavaScript syntax checks pass. The mounted browser phase has not been run, per the no-browser/no-build instruction. Its query selection, current interaction timing, reload persistence, and fresh graph/mesh traces remain runtime verification gaps until the canonical watcher succeeds against a fresh witnessed mount. Historical IO probes do not establish this new round trip.
