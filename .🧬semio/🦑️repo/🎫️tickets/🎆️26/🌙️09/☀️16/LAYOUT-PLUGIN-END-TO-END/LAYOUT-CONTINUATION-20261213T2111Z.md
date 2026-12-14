# Layout continuation at 22:11 CET

## Implementation

- Replaced Package's two maximum-sized fixed arrays with framework-owned paged lists sized to the retained document's actual link count. An empty Package binds identity without allocating a table. Larger Packages reserve the exact final extent, initialize slots under original Work, and return backing one page at a time. Retirement consumes the existing copy-only slots directly.
- The active Package coordinator now funds paged access during selection, deduplication and commit. The export engine identifies the one manifest-link or ZIP-ordinal lookup required by its current turn, includes its copy and depth demand, and charges work before reading or advancing the output cursor. The fixture checks that a short work loan leaves the lookup and output untouched.
- The existing owned VP8L prelude now shares source-relative state with a paged Original owner. RIFF, header, transform, prefix and Huffman-description cursors use the immutable byte source contract. The production owned Huffman set still needs to accept the paged prelude donor, and several Huffman and output phases still need bounded-work handoffs.
- The Native frame drain can advance an explicitly started closing session one bounded transition at a time, with an exact outgoing completion fence before the first crossing and a retained successor creation future. The live role switch still has its existing behavior. Native direct-input fencing, terminal successor publication, and the physical-destroy gate remain open.
- Added a strict callback-scoped existing-image read to the existing fixed storage backend. It uses the read-only opener and rechecks backing before and after the callback. Fixed child journal-proof enrollment and the conflicting leases boot ledger remain separate work.

## Verification

18 focused Node tests passed in 20261213T210604618Z-30467-7jsv6m. Rustfmt parsed the Package, export and scoped VP8L changes. The final Package parse run was 20261213T211053129Z-32617-pwo60u, and the scoped diff whitespace check passed in 20261213T211053046Z-32618-ixfjpy. Node stripped and parsed the fixed/platform storage edit and test source in 20261213T211024980Z-32484-qtb4uu.

The registered largest-table fixture resolved the exact export-sources unit test, then failed before Rust compilation because assets-build cannot load jsdom from the missing dependency image. The repo reinstall progressed to an active loader and failed on the missing @semio-tech/process package at that same mount. The latest measured free space during the storage audit was about 24.81 GB versus a 29.18 GB dependency image requirement. Managed cleanup could establish no additional safe reclaim, then refused the unrecognized boot-recovery ledger inside the missing leases partition. No storage or replica state was removed or repurposed.

Added source coverage for empty Package allocation, small and largest table lifecycles, bounded page release, short Work refusal before real manifest lookup, paged VP8L prelude custody and Huffman description checkpoints. Full Rust compilation, signed Browser export and cancellation, Native retirement, and performance measurements remain unverified.

The new exact 35-path local custody archive has SHA-256 `913f5ce93a84fba8638ce69da94015f87d6b536e38faa568a062dc5c0ec7bf1d`. Earlier snapshots remain available. Fleet publication is still subject to the coordinator's stale-write guard.
