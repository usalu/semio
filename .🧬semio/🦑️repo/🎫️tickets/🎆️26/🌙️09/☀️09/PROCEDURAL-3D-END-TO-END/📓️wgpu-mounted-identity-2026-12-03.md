# WGPU Mounted Identity

The canonical watcher now requires the current declared Generation3D WGPU port, the actual sole listener PID, a fresh canonical serve log and its pre-launch epoch bound. It pins the listener process creation identity using the repository process reader and checks the listener before and after the component wire proof and journey. The WGPU wire proof selects the same shared module and extension roots as the canonical server, without a React instance-root override. The renderer witness uses the existing issued `currentWgpuRendererWasmV1` verifier and binds the two renderer publication hashes around verification; the watcher checks the witnessed hashes against both publication and HTTP bytes at each boundary. Activation receipt and witness bytes are also pinned across the checks.

Set `T` to the absolute ticket path, `SEMIO_WORKSPACE_ROOT` to the workspace root, `SEMIO_BUILD_MODE=prototype`, and use the same unique `SEMIO_PROBE_RUN_ID` throughout. Record `SEMIO_PROBE_SERVE_AFTER` before launching `repo ./📜️script.ts dev playground generation3d wgpu prototype`, capture its fresh output in absolute `SEMIO_PROBE_SERVE_LOG`, and set `SEMIO_PROBE_PID` to the actual sole listener PID and `SEMIO_PROBE_PORT` to the current declared port. Run the issued source witness after that lower bound, then the watcher:

```sh
repo tools exec --light bun -- "$T/native-launch.ts" . repo tools exec --light bun -- "$T/wgpu-current-witness.ts"
repo tools exec --light bun -- "$T/🔍️canonical-wgpu-watch.ts"
```

The witness must run with a valid issued compiler-store capability and has a fresh exclusive run-ID output; old unstructured witness logs cannot be reused. No React-only source-cut argument is accepted by the WGPU root route. Unix listener discovery requires `lsof`; Windows requires `Get-NetTCPConnection`. Unavailable or ambiguous ownership is refused.

The watcher pins observed endpoints and process identity at boundaries, but the canonical WGPU server does not publish a lease binding its process to the log or a continuous source witness. The operator must supply the actual listener from the fresh canonical launch, and source changes or a transient replacement between observations cannot be excluded. A new source witness and mounted run are required after source changes; browser acceptance still requires the live run.

The lightweight `🔍️canonical-wgpu-identity.test.mjs` passed: seven identity cases independently checked with SQLite and five witness cases, including stale, missing and substituted evidence. Both TypeScript scripts passed Bun transpilation. No browser, compiler or full build was started by this change.

A real ephemeral loopback listener on macOS initially exposed `lsof -Fp` file-descriptor records alongside process records; the strict parser now admits both and successfully returned the exact owning PID. Linux and Windows listener adapters were not exercised here. Renderer file and HTTP hashes stream incrementally. Inherited `SEMIO_PROBE_` controls are removed from both child checks. The combined focused run passed seven tests across the identity and shared evidence suites.
