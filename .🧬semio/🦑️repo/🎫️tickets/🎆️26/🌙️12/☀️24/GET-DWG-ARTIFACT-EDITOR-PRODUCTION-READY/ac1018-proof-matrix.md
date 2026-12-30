# AC1018 independent milestone proof matrix

The smallest absent, independently reviewable native safety milestone is to reject a zero reactor handle in the constrained R2004 BLOCK_HEADER frame encoder. The current encoder validates many other zero references but passes reactor handles to the relation writer without testing them. This is a frame-level refusal, not an AC1018 document writer or dispatch milestone.

| Evidence | What it proves | Gap |
| --- | --- | --- |
| `ac1018-block-header-dispatch-contract.json` | `zero-reactor` expects reject; `known-empty` expects encode | Neutral desired outcomes only; no native invocation |
| `ac1018-block-header-contract-oracle.mjs` | SQLite independently evaluates the five contract cases | Evaluates its own predicate, not encoder output or errors |
| Checked-in `r2004-block-header.json` and ticket `r2004-block-header-oracle.cjs` | Independent bit/CRC check of a valid emitted frame | Does not exercise a zero-reactor rejection |
| Checked-in `r2004-block-header-loss.json` and `block-header-loss-oracle.cjs` | Distinct flag/preview source frames and bit boundaries | Metadata-loss evidence, not zero-reactor encoder refusal |
| `dwg-oracle.md` | Independent read metrics for a hash-identified external AC1018 sample, with noncritical unhandled-class status | Sample was generated-directory input, removed; no generated AC1018 DWG or supported DWG writer in pinned WASM wrapper |

A complete acceptance path requires a native test that constructs the valid block-header input, verifies a nonzero reactor remains encodable, substitutes a zero reactor and asserts encoder refusal, with the same cases represented in the neutral contract and checked independently by SQLite. The successful frame can additionally be checked by the existing bit oracle if a matching output fixture is available; a failure has no frame to parse. The current artifacts do not execute this exact native acceptance path, and no compiler or oracle was run for this audit.

The larger source-retention and dispatch work remains blocked by absent typed flag/preview provenance and stale-preview policy; it must not synthesize defaults. The single-record milestone does not establish graph validity, complete-file interoperability, or edited-geometry round trips.
