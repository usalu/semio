# Lease Namespace Fence Schema Restoration

Authored the missing closed schema at the existing fence owner. Protocol paths, names and canonical field order follow the current TypeScript and Rust implementations and their independently maintained fixtures. Revisions are bounded to JavaScript safe integers, requests leave room for increment, and the 2048-byte record cap covers the 256 UTF-16-unit escaped partition and fixed fields. Refusal strings retain the cross-runtime proof's required diagnostic substrings. No fence implementation or lease access checks were changed.

The focused Bun test passed one test with 46 assertions, including Ajv and a SQLite transition oracle. `validate-fence-admission-fixtures.ts` independently checked both native admission fixture shapes with Ajv. The existing native proof is `native-lease-fence-rust-proof.py` in the `REPO-RUST-CONTROL-PLANE-END-TO-END` ticket; it could not run because its exact retained producer log and archive are absent. A successful TypeScript test is not a native proof.

The first noninteractive warm restart exited after input closed and admission was aborted. A PTY restart reached managed staging after reporting the expected missing published artifact. Its actual publication and current GIS end-to-end result remain pending.

The PTY run admitted 706 source units, planned 1129 Cargo units and recorded 368 compiler-artifact messages. Its owner retried after compiler admission waits, preserving finished units. At the parent request following macOS application-memory exhaustion, the owned wrapper received SIGINT, exited 130 and reported released leases. It did not publish a native receipt; no unrelated process was stopped.
