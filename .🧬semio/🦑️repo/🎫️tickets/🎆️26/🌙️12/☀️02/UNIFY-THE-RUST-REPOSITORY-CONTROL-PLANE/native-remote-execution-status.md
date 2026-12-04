# Native Remote Execution Status

The public `repo remote-execution status` handler owns parsing, checkout selection, deadlines, cancellation, capability protobuf decoding, and the closed JSON report in Rust. It returns an unconfigured status directly when both the checkout’s local facts and explicit endpoint or scheduler selections are absent. An explicit `--join` continues to poll the scheduler even without a configured execution endpoint.

Configured status launches the exact authored observation module through the checked-in runtime registry’s pinned Bun, including on an isolated machine profile. The module uses the existing checkout-scoped fleet endpoint, credential, TLS/HTTP2, and signed scheduler transport. It transfers bounded raw capability bytes and scheduler text to Rust. Rust checks the observation against explicit selections and validates the server and resulting report independently. The transport requires a successful terminal gRPC status after a response frame. Progress goes to stderr, credentials are redacted, and cancellation settles the owned helper before returning an exit status. Other remote-execution verbs and the existing global build-selector paths remain with their current owner.

## Verification

- The pinned native debug CLI built successfully. The macOS arm64 candidate was frozen at `🗑️generated/execution-status-final/repo`, SHA-256 `22bcb52cfb03e8cc2e9437c50ae319b5073d711db4e22fafdd0f4b0dd5fe0fa5`.
- The Rust leaf passed three tests. The neutral capabilities fixture tests a packed enum with an unrecognized value, low/high API versions, and a typed execution flag. The independent public harness re-encoded and decoded the exact same bytes with protobufjs. The existing protobuf and endpoint suites passed all 13 tests, including their third-party protobufjs and Ajv comparisons.
- The frozen public CLI passed unconfigured, configured bearer, and join-only cases plus four interleaved configured signed comparisons with the retained implementation. The fixture starts the actual HTTP and gRPC servers in private state, creates the real fleet identity, and records the local copy of genuinely published private facts. Requests without that signer were refused. A gRPC response frame followed by a refusal trailer stayed unreachable, and a SIGINT during a stalled transport returned 130 with empty stdout. The command emitted only credential presence, with no token leak. The scoped TypeScript compiler completed with zero diagnostics.
- Independently captured Linux and MSVC unit graphs each passed 357 physical source-envelope checks, including the status leaf at seven files, 162,742 bytes, and 379 active lines. Actual execution was verified on macOS only.

## Live checkout

Five signed attempts on the live macOS checkout took 88.5–256.0 ms end to end by the command profiler, with a median of 96.5 ms. The archived full public path took 3,958.5 ms, including 1,880.5 ms in build source capture. The signed probes took 10–13 ms, compared with 9 ms in the archive. With the optional token unset to match the archive, all five runs reproduced fleet generation 13, endpoint and scheduler selection, execution availability, REAPI 2.1/2.3, SHA256, and the version-1 scheduler response. Dynamic scheduler counters and timings can change between calls. This measurement compares one archived retained public profile with five current candidate profiles.

The executable fixture is `verify-remote-execution-status.ts`. Harness, compiler, profile, and source-envelope outputs are recorded under `🗑️generated`.
