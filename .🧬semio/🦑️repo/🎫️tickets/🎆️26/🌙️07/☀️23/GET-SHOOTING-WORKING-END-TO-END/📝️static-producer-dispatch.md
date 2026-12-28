# Static producer dispatch forwarding

Canvas `StageRuntimeAssetsScript`, Infinite `FontsScript`, and the Surface, Editor and NodeGraph `WasmScript` now accept `run(segments, onPublished?)` and forward the optional callback to their existing publication boundary. Canvas dispatch is exported and guarded by `isMainModuleV1`, so an issued caller can import it without running the script router. The ordinary router supplies no callback. Infinite `FontsScript` publishes to its ordinary selected products root; the separately prepared-font publisher still uses its authenticated cut-qualified root.

The callback has `ArtifactPublicationOptions["onPublished"]` type. Its proof is valid only during the callback and must be resolved using the exact issued invocation. These explicit parameters confer no graph authority and issue no receipt; the existing site route remains closed pending the shared static-task authority and matching consumer custody.

A language-neutral list drives focused Bun tests that execute each authored class body with modeled dependencies, verify callback identity and default behavior, and import the actual guarded Canvas module. Three tests passed with 11 assertions. The tests do not compile WASM, run the font packer, or issue real graph authority; no full graph or heavy build ran.
