# WGPU Renderer Build Route Audit

Read-only source inspection on 2026-12-10. No build was started and no running process was stopped.

The active run record `20261210T135401395Z-19625-ojnpmt` says `repo run @semio-tech/framework-renderer-wgpu:wasm:prototype --output=stream`; its output log was empty at inspection. Fleet reported an overdue graph plan in inference, 161/829, admitted 3988 MB and using 2835 MB, and the task's run process as running. Fleet does not establish a direct ownership link between that graph process and the run, so treat the relationship as an inference.

The ticket's existing standalone entry is invoked from the workspace root as:

```sh
repo ./.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️16/LAYOUT-PLUGIN-END-TO-END/build-wgpu-renderer.ts
```

The repository's root router documents `repo ./📜️script.ts` as its script entry syntax. The ticket entry registers the actual renderer `BuildScript` with the Rust package root, dispatches `build prototype`, and requests fresh build bootstrap capabilities for the same neutral target. Its own code does not invoke the graph planner. Source inspection does not prove that bootstrap or admission can never block, nor that a concurrent attempt is safe or will finish; it was not run.

Both routes reach the renderer owner, which requires an issued resource control, compiler admission, products storage, a compiler lane, Cargo capture, and owned staging. The direct script installs signal cancellation and does not bypass capacity or leases. Its completed `wasm.json` receipt is under a random `semio-wasm-provenance/<24 hex>/` directory in the compiler build directory, next to `compiler.json`. It includes `kind: wgpu-wasm`, profile, manifest, owner and compiler hashes, raw Cargo artifact, wasm-bindgen transformation, output paths and hashes. The location is not printed as a receipt path by this script; the published directory is logged. Receipt existence and hashes must be verified after actual success.

The no-cut build stages to the same canonical products path keyed by the SHA-256 prefix of the Rust owner and prototype mode, `.cache/b/p/m/renderer/513017abe154c7333be5/prototype/wasm` on this host. A prepared source-cut invocation instead adds `cut/<digest>/wasm`; this ticket script supplies no source cut and cannot stand in for source-cut attestation or activation. The active neutral target has no explicit source-cut option in its recorded command; exact equivalence remains subject to its actual invocation capabilities and output receipt.

Keeping the running managed request preserves its existing scheduler identity, graph dependencies, task cache and any in-flight graph work, but completion time is unknown. A separate direct request avoids its explicit graph-planning route and uses the same owned compiler and publication, but skips the managed task graph and task-cache/dependency orchestration, can wait for the same capacity and compiler leases, and can contend for or overwrite the shared publication if both proceed. It also starts a fresh process with current loaded code; a running process can have an earlier implementation pin. Do not start it concurrently without accounting for those effects. A renderer publication alone does not establish a matched Layout activation or end-to-end browser pass.
