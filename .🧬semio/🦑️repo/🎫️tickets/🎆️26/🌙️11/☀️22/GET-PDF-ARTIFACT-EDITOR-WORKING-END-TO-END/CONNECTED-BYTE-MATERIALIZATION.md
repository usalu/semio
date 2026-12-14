# Connected Byte Materialization

For archived custody only, connected activation now verifies the gzip receipt, applies the same ticket name-section stripping in memory, and supplies those bytes to the materializer. The materializer writes its existing single debug-stripped native input, uses the same selected executable and owned command, and removes that input in its existing cleanup. Raw custody retains its previous file path. The source byte reference is cleared before awaiting the native child.

The focused archive tests passed: 3 tests and 29 assertions, including Python gzip/hash verification, malformed and mismatched archive rejection, the existing raw path, and byte-exact native input and tool-selection checks with an injected runner. Both changed TypeScript files parsed. No full component transpilation or activation was run.

One native input remains required: the verified Stdio fixture previously measured approximately 247 MB after stripping, exceeding the roughly 154 MiB reported free before this change. Generated outputs also require space. This reduces duplicate input files but does not establish sufficient capacity for activation.

The local rerun covered archive materialization, retained catalog overlay preflight, and captured MCP source and executable provenance. All six tests passed with 48 assertions. The earlier preview returned HTTP 200 on port 52663. The volume reported 156.8 MiB available, still below the verified Stdio input size alone. The fresh playground owner still requires a current catalog receipt before planning generated inputs, so the latest source browser journey and connected export remain unverified.
