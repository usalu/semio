# WGPU Provenance Capture, 2026-12-02

`wgpu-provenance-capture.ts` is a ticket-local, one-shot capture for the renderer build. It reads only one explicitly named direct compiler lane and the finite `semio-wasm-provenance/<24-hex>/wasm.json` children. It uses the repository's `runtimeWasmObservationAdmittedV1` schema and `runtimeWasmPublicationMatchesV1` marker validator. It requires a positive explicit epoch-millisecond start, exact expected compiler-owner source path, prototype profile, valid observation timestamps after that start, exact stable publication path and owner, matching roster, and SHA-256 agreement for every referenced source, compiler observation, raw artifact, transformation and stable output. Zero or multiple matching observations are refused.

After selecting, the helper copies the observation, publication marker and the referenced evidence to a new ticket `🗑️generated` directory, verifies each source and copy hash and checks the observation and marker again. It records source freshness as **not established**. This capture validates the observed file identities and time boundary; it is not a full compiler-provenance semantic verification and cannot prove that the source snapshot matches the live tree. Supply the actual job start and expected owner from trusted job context. A matching old stable output roster alone is insufficient.

```sh
T='.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️09/PROCEDURAL-3D-END-TO-END'
repo tools exec --light bun -- "$T/wgpu-provenance-capture.ts" <direct-lane> <start-epoch-ms> "$PWD/.cache/b/p/m/renderer/513017abe154c7333be5/prototype/wasm" <exact-owner-source-path> <unique-label>
```

The focused Bun tests initially failed with the absent implementation and then passed two tests and seven assertions covering valid, stale, ambiguous, wrong-owner, changed-output and wrong-profile observations. The tests exercise selection with synthetic identities, not an actual live compiler receipt or the copying loop. No build, live capture or running job was changed during this audit.
