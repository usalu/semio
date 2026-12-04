# WGPU Wasm Source Admission

The root WGPU playground previously admitted the renderer Wasm through existence alone. The canonical compiler retains Wasm observations in its owned lane. The existing runtime verifier locates those observations and checks transformation bytes, publication roster and owner, Cargo invocation, current compiler source and resource inputs, tool identities, and retained raw and output hashes.

The WGPU root path now uses that verifier under bounded, cancellable compiler-store control without a diagnostics or runtime-graph report lease. It reuses only a current source-bound observation; otherwise it runs the canonical compiler and requires a current observation before serving. Existing source-cut limitations remain: WGPU source-cut serving is not admitted by the current playground schema. No build or real observation was run for this change, so live current-witness acceptance, acquisition costs and integration behavior remain unverified.

A neutral fixture and SQLite oracle test warm reuse, missing/stale witness rebuild, and refusal when post-build validation still fails. Together with the browser publication tests, five Bun tests passed with 31 assertions. Existing verifier transformation and roster tests passed five tests with 79 assertions.

## Focused current-witness probe

`wgpu-current-witness.ts` calls the actual currentness adapter without invoking the compiler. It still opens the managed compiler store, reads retained evidence, and may initialize store/toolchain custody; it is not a zero-resource operation. The following focused invocation uses the existing native provider envelope, with a provisional 512 MB host reservation whose sufficiency has not been measured:

```sh
T='.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️09/PROCEDURAL-3D-END-TO-END'
SEMIO_WORKSPACE_ROOT="$PWD" SEMIO_BUILD_MODE=prototype repo capacity run --memory=512 --cpu=1 -- repo tools exec --light bun -- "$T/native-launch.ts" . repo tools exec --light bun -- "$T/wgpu-current-witness.ts"
```

The observed host status reported warn pressure, 21 GB swap in use, two jobs running and four waiting. No live probe was launched under that pressure; this command remains unverified. It prints a JSON currentness result and does not compile. Scoped helper tests pass six cases with 33 assertions.
