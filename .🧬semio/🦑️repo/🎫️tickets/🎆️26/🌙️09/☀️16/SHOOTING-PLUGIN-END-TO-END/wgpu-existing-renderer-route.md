# Existing Shooting WGPU renderer route

The root playground request accepts `shooting wgpu prototype --serve-existing --renderer-source-cut=<64 lowercase hex characters>`. It reopens the exact managed renderer checkout, verifies the existing renderer without compiling, checks the host–guest contract and ordinary boot module freshness, then performs normal WGPU activation. The existing source policy applies to the boot guest. `SEMIO_DEV_STALE_COMPONENT_POLICY=serve` permits attested guest source drift only where the host–guest contract has not changed. The boot component and support artifacts are checked under owned activation leases before startup. Vite checks the complete renderer roster against the compiler observation under its own artifact read lease and copies those bytes into its private session. The renderer source snapshot remains held for the listener.

The neutral SQLite and Ajv request regression passed all 49 assertions. A real request selected this route and held the intended a8 cut, then correctly refused before activation. Its WGPU browser files, owner, compiler witness, raw Wasm, wasm-bindgen, transformation output and all 12,165 invocation inputs matched. The Cargo lane no longer had 49 observed unit artifacts, including syn, serde_core, serde and hashbrown outputs. The shared renderer verifier requires those bytes and refused to restore trust from the remaining browser files alone. There is no registered byte-restoration-only command for that witness. An ordinary warm run can produce a new valid witness and reach activation under the same compatibility policy.

The wider retained-cut parser suite has an independent pre-existing fixture conflict. Its SQLite query omits bitmap, grid and WFC variants that its fixture marks accepted, and its assertion fails before calling the parser.

The same explicit renderer cut is also accepted without `--serve-existing`. That form calls the existing renderer producer only when its proof needs regeneration and uses the reopened exact cut for that work. It then uses the same ordinary already-staged guest, activation checks and listener path. It does not stage or compile the guest. The standalone renderer cut is mutually exclusive with the combined prepared source cut, emitter pin and fresh-lane flags.

The first successful listener logged a lease-order inversion because the earlier implementation kept the activation artifact group held when Vite requested compiler capacity. Vite already releases shared publication leases before starting its compiler. The route now completes activation verification before entering Vite. Its owned capture checks the unchanged renderer file roster and hashes against the prior observation while holding the current publication read lease, then preserves the verified private copy. The real private-capture regression reproduced acceptance of a wrong digest before the fix. After the fix, wrong digests and wrong file rosters refused, the matching publication captured, and all four related tests passed. A listener restart is needed to exercise the corrected ordering.

## Fresh renderer with the existing Shooting guest

Run the ordinary command after the renderer source change lands. It captures the current managed renderer cut and verifies or builds that cut before the boot stage.

```sh
SEMIO_LAND_CACHE="$HOME/.l" SEMIO_DEV_STALE_COMPONENT_POLICY=serve \
  repo --language=en dev playground shooting wgpu prototype
```

The compatibility policy is inherited by the boot-stage child. The production selector currently says the ordinary Shooting guest is prepared despite nine changed source files because its contract has zero changes. It selected no guest builds. If that remains the verdict after the renderer change lands, the ordinary run reuses the already staged guest. If shared contract churn changes the verdict, normal staging can require a guest build. The explicit renderer-cut route requires a cut already captured by an owner. The standalone registered Wasm target publishes an unqualified renderer and cannot populate the ordinary source-scoped publication.

The existing process held port 6119. The next launch can capture and compile before its listener needs the port, but stopping the existing listener after browser verification and before launching removes the port race and frees its memory reservation. This audit started no builds and changed no processes.
