# Connected Transpiler Stream Audit

The repository helper used by connected activation, transpilePluginComponentModulesAsync, accepts an artifact path. It reads that path, strips debug sections into a separate .nodebug.wasm path, then invokes nativeTranspileBinaryV1 with nativeTranspileArgsV1 and removes the second file after the child exits. This is the repository-selected native twin of JCO, not a direct JCO stream interface.

The native tool parses a required component path, rejects arguments beginning with a hyphen as unsupported options, and reads the component using std::fs::read. It has no stdin or stream option. Consequently, an authenticated no-disk intermediate cannot be added to this ticket harness through its existing contract without changing the production tool or using a named-pipe workaround. Neither was made.

The helper currently materializes a second intermediate while the ticket staging input exists, so peak temporary input disk can approach the sum of both inputs for one component, in addition to generated output. Actual stripped Space and Stdio components remain nearly raw-sized. No real transpilation, pipe, image write, or full activation was performed in this audit.
