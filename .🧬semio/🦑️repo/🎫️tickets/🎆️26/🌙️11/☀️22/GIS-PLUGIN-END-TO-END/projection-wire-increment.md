# Projection Wire Increment

The WIT contract now specifies an owner-issued exact projection stamp and host session-bound capture. The portable capture schema and corpus cover edit, undo, redo, replacement, byte validation and the u64 boundary. JSON generations use decimal strings to preserve the entire u64 range. Ajv validated the corpus and identity comparisons through `repo test-file` (one test passed).

Artifact-bound guest inference now fails closed before dispatch while the stepped live capture, transport, caller assertion and publication-time owner validation remain unimplemented. Canonical pack/spr remains unchanged. This disables those inference requests until the complete capture and admission chain is installed. The corpus test does not validate production capture or execution.

The schema also declares a stepped operation with status, bounded contiguous page reads and explicit cancellation and acknowledgement. This describes the planned transport; no runtime codecs or owner job implement it yet. The page request carries an operation ID, offset and maximum byte count; ready carries the captured stamp.

The MCP schema crate now contains strict production types and JSON parsers for stamp, session identity and capture. Parsing requires all leaves, rejects unknown fields, empty identity leaves, noncanonical or overflowing u64 generations and invalid bytes. Exact comparison checks the host session and every ordered stamp leaf. The host still must mint non-reused session IDs and integrate these helpers into owner admission and publication; parsing alone cannot establish authority. A Rust test exercises the same corpus and invalid assertions. Its targeted repo test was cancelled after waiting for memory capacity and produced no compile or test result.

The later authority decision replaces the full wire stamp with an opaque fixed 32-byte owner receipt bound to an exact retained Store witness and host session. WIT, the MCP parser and portable corpus were updated; the new Ajv corpus test passed (one test, 14 assertions). The Rust parser has not been compiled. Receipt minting and validation, SPR command/frame codecs, page custody and the live admission/publication path remain unimplemented; the previous full-stamp text above records the superseded design only.

The plugin channel now has a live-instance receipt issuer: platform entropy supplies a 128-bit session nonce, and a checked 128-bit per-session counter completes the 32-byte receipt. The issuer is removed as soon as instance closure begins. Portable Ajv/BigInt issuer and capture corpus tests passed; the Rust issuer test and live session integration have not run. The issuer alone does not validate Store witness currentness. The SPR and mounted operation integration remains outstanding.


## SPR projection transport increment

Channel version 26 introduces begin, poll, bounded page read, cancel and acknowledge command variants and status/page replies. The fixed 32-byte owner receipt is transported as four little-endian varint words. Page requests are restricted to 1–65,536 bytes; ready status requires a 32-byte receipt. The flat, paged and retained original command routes and streamed frame receiver share the same bounds. The exchange retains poll and page receivers over pending turns and retains malformed status for retirement. Mounted capture remains unavailable and artifact-bound inference remains closed until issuer/session, owner witness and publication are wired end to end.

The shared command fixture is checked by the TypeScript codec, an independent BigInt implementation and protobufjs. The focused Bun run passed with protobufjs (two tests, eight assertions). The narrow Rust test reached capacity admission after the warden repair, but could not start alongside active builds; it remains uncompiled.

The host now constructs Begin with a receipt issued for the exact live instance and retains a private handle binding artifact, session, receipt and operation. Poll rechecks session and operation and only accepts a matching ready receipt. These helpers are not yet a full capture route: page transfer, close, and immediate pre-publication Store-witness validation are still required.

The host lifecycle now checks the ready receipt and bounded total, reads only contiguous pages up to 65,536 bytes, checks terminal against the exact end, and gates acknowledgement on a fully drained capture. A cancel request or Cancelled status alone does not establish paid owner closure. The page extent corpus has an independent Ajv/BigInt oracle and a Rust caller law; the Ajv/BigInt oracle passed (one test, nine assertions) through the retained tool envelope, while the Rust law remains pending capacity. The mounted witness/publication gate is still required.

The fail-closed resolver was compiled in an isolated native harness using the live function: no artifact returns no binding, while an artifact with or without a declared binding is refused. The three-row shared fixture also passed an independent Ajv oracle (one test, four assertions).
