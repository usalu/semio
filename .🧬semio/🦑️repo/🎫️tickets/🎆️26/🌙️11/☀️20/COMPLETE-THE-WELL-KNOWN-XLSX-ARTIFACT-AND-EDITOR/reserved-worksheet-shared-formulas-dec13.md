# Reserved Paste Shared-Formula Directory

## Behavior exercised

- Reuse the production worksheet coordinate and formula scanners and retain only raw positions. Scan the entire worksheet in document order once, preserve the first shared formula with nonempty immediate text for each exact `si`, and borrow original Text/CDATA fragments for translation. Index values `0`, `000`, empty and Unicode retain their exact spellings.
- The reserved text selection now signals an indexed follower with its physical formula and attribute positions. An unindexed empty formula remains a direct empty formula. The directory uses both nibbles of each index byte without storing a duplicate text string. A lookup needs at most two transitions per byte and one terminal read and never enumerates cells. The builder owns its storage and lookup is exposed through the sealed directory.
- Test run `20261213T002702578Z-9601-vgy2ta` passed four tests. ElementTree independently produced the physical first-nonempty answers. The test scans 16,384 cells with 16,383 followers before their master and checks that all lookups reuse the seven-node directory without touching the XML view. Openpyxl independently translated four signed horizontal offsets. The test passed from the scoped follower attribute through lookup and the original master fragment to the existing synchronous translator. It also checked that partial scans cannot seal and an interrupted scan returns its owned storage. The separate selector/equality fixture `20261213T002548665Z-8150-63e9il` passed ten tests.
- Fresh polls confirmed the wider mounted, native packet and standalone worksheet compiler sessions are still live in capacity admission.

## Candidate and remaining integration

Candidate directory and selector live under the ticket’s generated directory. The small formula scanner accessor diff applies to the recorded FE preimage. This proof uses a fixture arena with a retriable denied insertion. It does not establish real retained allocation, native Work, or end-to-end paste performance. Keep the directory lazy, open it only if a follower needs resolution, and bind the build, storage and lookups to the exact worksheet snapshot and Source episode. The paid arena needs separate reserve, append and parent-link posts, and cancellation must retire a private appended tail before releasing pages. See [the arena audit](shared-master-arena-audit.md). On a found master, the reserved route must fund and concatenate its immediate fragments, translate by follower minus master coordinates and compare logical expression text. Orphans use empty expression as in the workbook projection.

The selector candidate and directory have not been shipped or applied to the live shared tree.

Source preimages, followed by candidate hashes

- `formula-cell.rs` 5e91d4a88de773df6b746826c8a696b639c8c38c7a4f76f0c81e3dcb7bb13dcf
- `select.rs` 4cbb9f6b71f1fa11efafc791427fd2380ec002bc0e89f554b5bd0fcfbe65e9a5
- `directory.rs` e545fbaad24fe8bc167012b2c0f9841c71febd87a159ff39f9cbaeeeeeab92aa
- `select.rs` 9a574d2aea5e303b5fd61d0adab19c354217453f7aba1fffcbbd2e89516e48c7
- `formula-scanner.patch` cad044f5a6815c28cf2713381171eb16b98ac756ead4ee5f3e420016fbbdbf5e
