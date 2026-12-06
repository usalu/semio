# Wasm Source Policy

Wasm compiler policy rejected the full Cargo source-boundary policy because its local schema omitted `unitLimits`. The actual regression was reproduced by the focused neutral case before the fix. The Cargo source admission schema now owns a stable schema identifier; the Wasm policy references that schema and the runtime validator registers it as a sibling document. Existing Wasm schema validation remains closed, and unit rules pass through unchanged.

The fixture checks a valid exact test allowance and rejects an unknown kind, absolute manifest, extra field and oversized byte limit. The actual Wasm policy reader and independent Ajv both agreed. The managed 256 MB Bun run passed both the new case and the existing explicit policy test: 2 passed, 26 assertions. No Wasm compiler build was started.

The existing canonical Cargo schema permits `../Cargo.toml` lexically; this change does not alter that separate authority.

A direct invocation of the editor’s logged native wrapper exited before compilation because it requires the original parent Script process invocation. It did not issue or copy an artifact. The managed target graph remains the supported replay for the three browser WebAssembly owners.
