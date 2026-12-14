# Wasm Cut Cache Handoff

In official run 20261212T065304279Z-94372-qz9629, the live wasm-pack Cargo process and sealed wrapper carried the retained cut root, origin, and digest but did not carry SEMIO_UNIT_CACHE_WORKSPACE_ROOT. The sealed wrapper cannot infer the workspace from its sealed script directory; its fallback has no .cargo/config.toml. Thus its authenticated cut selection failed. At 07:13 UTC the shared, uncorrelated lane-d log recorded 322 hits, 264 misses and 264 publishes since run start; those counts cannot be attributed exclusively to this run. The first 176 inspected new published entries lacked a cut tag. The rooted component driver had not yet started, so this observation does not test its separate handoff.

The retained Wasm source owner now also exports its already-verified authority workspace as SEMIO_UNIT_CACHE_WORKSPACE_ROOT alongside the snapshot triplet. The live/no-cut branch is unchanged. The existing JSON-schema fixture and independent SQLite oracle were extended; the expected assertion failed before the change, then both tests passed (43 assertions). A read-only check against the actual retained cut confirms the resulting frame is accepted and a wrong digest is rejected. No active run was changed or restarted; the fix applies to future Wasm launches.

Touched:

- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🕸️wasm/🔣️policy/🟦️.ts
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🕸️wasm/🔣️policy/🧪️tests/🟦️.ts
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🕸️wasm/🔣️policy/🧪️tests/📸️source.json
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🕸️wasm/🔣️policy/🧪️tests/📸️source.schema.json
