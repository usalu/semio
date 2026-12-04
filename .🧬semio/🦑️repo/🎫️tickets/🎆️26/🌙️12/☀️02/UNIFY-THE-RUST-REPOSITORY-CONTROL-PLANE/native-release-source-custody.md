# Native Release Source Custody

The release branch of the repository MCP build now captures source through the existing managed checkout-snapshot owner before running Cargo. The source cut and compiler store stay distinct from the writable checkout. The normal Cargo planner receives that specific source root and its config, validates the completed compiler capture, and then borrows the same published compiler executable under the snapshot’s own artifact receipt. The prototype build keeps its original path.

The release directory publishes `repo` or `repo.exe` and `release-source.json` as one transaction through the existing artifact publisher. The sidecar records the snapshot digest, the compiler-observed lock, config and toolchain file digests, the actual Rust toolchain identity, the Cargo recipe, plan and observation, and the digest and extent of the delivered binary. The compiler must have observed the same input bytes on the sealed source path. Publication rereads the snapshot and captures the binary against its expected digest. There is no source digest minted from the writable checkout after compilation. The snapshot reader now authenticates a managed source in machine state outside the live checkout before deriving the artifact owner from that source.

## Installation

Release installation holds the existing shared artifact lease while it reads the physical receipt and validates its closed canonical schema, platform binary, filename, byte length and SHA-256. After the help and registered-tool probes it rereads both files against the first observed digests before invoking the native publisher. Automation can also pass `expectedRelease: {binaryDigest, receiptDigest}` to pin an already-verified candidate inside that same lease. Prototype installation accepts the executable without a release sidecar.

## Verification

The combined release, installer and reader gates passed five tests with 1,780 assertions. The complete installer plus release fixture passed nine tests with 2,067 assertions under an issued Original, including the actual system-shell PATH test. A real pinned `rustc` compiled an isolated source file from an actual managed snapshot. A separate child rewrote the live lock during publication. The staged executable still returned the lock bytes compiled from the sealed source, and Ajv independently validated the exact sidecar. The gate refused substitutions for the observed lock, config and toolchain, an observation named under the live root, an equal-length replacement executable, and a modified snapshot. Both the previously committed binary and its receipt survived refusal. Installation checked the exact candidate pins, refused missing and invalid receipts and wrong name, size and digest, rejected a different valid receipt and modified binary after probing, and preserved prototype installation without a receipt. The reader tests use an independent SQLite path oracle and cover a snapshot in a separate managed state directory.

The isolated gate uses fixture observations for the Cargo receipt and recipe, and a real pinned Rust compiler for the binary. The installer test uses its production shared artifact lease and observes whether the native publication callback is reached. Integrated optimized Cargo release, native Windows execution, and activation still require verification. The installed `20a7ecaf…` binary does not acquire retroactive source provenance.

## Repeat

```sh
SEMIO_RELEASE_PROOF_DIRECTORY=/Volumes/semio-input-proof \
  SEMIO_RELEASE_PROOF_RUSTC=/absolute/path/to/pinned/rustc \
  repo --lang=en tools exec --light bun -- --smol test "$T/verify-frozen-release.ts"
```

The full installer fixture uses the short ticket-owned proof volume for the shared lease’s queue path.

## Registered regression coverage

The producer and installer share a neutral fixture in the release owner. The normal repo-mcp test-install command registers the suite, including checks for a receipt rewritten during probing. The host-native header fixtures exercise that path on ordinary runs. An optional pinned Rust compiler adds a real compiled payload and execution check. A regression test exposed acceptance of a UTF-8 byte order mark by the installer. Its byte-exact receipt decoder now rejects all three authored invalid prefixes before probing. The combined installer, UI input, and release suites ran on macOS with the pinned compiler.

11 tests passed, zero failures,
 2101 expect() calls

## Build cache ownership

The repository build mode is already included through the production shared globals. A separate cache issue affected publication. The general task cache could replay repo-mcp:build without entering the frozen source builder, even though its declared inputs cover only part of the checkout captured by the release. The build target now declares driver-owned freshness. Cargo and the content-addressed artifact driver still own reuse. The actual task decision and an independent SQLite reading of the project declaration both matched the contract. The previous declaration failed the new check. The three macOS suites passed 12 tests and 2,103 assertions.

Activation also checks the immutable installed receipt digest against the one accepted by the planner and interface gates. End-to-end public activation still awaits a complete source-bound release.
