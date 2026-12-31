# Draft attachment restart recovery

Updated 2026-12-30 at 19:45 UTC.

The mounted outbox now records an attachment intent in its version-1 IndexedDB store before pinning any bytes. One strict transaction publishes the numeric draft row and moves its string-key journal to live custody. Acknowledgement, exact scoped discard and explicit sign-out deletion write release custody in the same transaction that removes a current generated draft. Any retained or failed release leaves a durable record. Document worker startup scans the journal in pages of 32 and makes an interrupted intent eligible for release only under its producer's Web Lock.

The store stays at database version 1. Journal records use the opaque pin holder as the primary string key and omit the predecessor's user, scope and entry index fields. The A/B extraction test uses the SHA-pinned installed predecessor. Its indexed count, adoption, removal and clear leave journal records alone. Numeric sequence allocation continues across string-key records. The same browser blob-store owner performs pin and release. A repeated operation ID now retries its first immutable payload and keeps the originally admitted attachment set.

The recovery scan preserves live pins even when a predecessor has removed their numeric row without writing release custody. This avoids inferring acknowledgement from disappearance. In that case the predecessor's physical row deletion remains unresolved. Pending records created where Web Locks are unavailable stay retained because the scanner cannot prove their producer is gone. Pre-existing installed slash-key pins still use their original row authority. The implementation preserves unknown legacy blob associations on sign-out.

| Evidence | Run | Result |
| --- | --- | --- |
| Seven journal cases, mounted recovery entry point, installed predecessor and journal visibility | `20261230T194547992Z-93690-1hm2iv` | 23 passed, 167 assertions |
| Attachment identity and durable retries | `20261230T194315449Z-86003-wf040h` | 5 passed, 16 assertions |
| Worker and actor integration retry | `20261230T194447402Z-90947-9083ma` | 85 passed, 662 assertions |
| Isolated imported-image delivery retry | `20261230T194417225Z-89407-1e4psk` | 2 passed, 15 assertions |
| Copy isolation | `20261230T194547983Z-93691-41rxog` | 1 passed |
| Independent blob owner | `20261230T194408118Z-88890-h8xt1z` | 18 passed, 93 assertions |
| Independent SQLite protocol model | `20261230T194351076Z-88025-4xel6q` | 4 interleavings passed |
| Current source publisher | `20261230T194351076Z-88024-rladk7` | TS and Rust channel 29 |
| Predecessor file hashes and candidate presence | `20261230T194458001Z-91469-nj75v7` | Installed predecessor matches, candidate absent |

The baseline with journal tests failed all four initial laws in `20261230T193916902Z-74668-o87bt4`. A separate red run `20261230T194212642Z-82812-8zb4es` showed that retry admitted a different payload under the same draft ID. One combined worker run timed out in the imported-image test while a folder fixture emitted status 507. Both its isolated rerun and the full 85-case rerun subsequently passed.

The native Chromium journal harness was resubmitted as session `67961` in `20261230T194351085Z-88026-9g8i1z`. It was observed waiting for 512 MB in normal capacity admission. It is an isolated protocol test, separate from the candidate's actual browser gates. The Energy and Stdio build remained live at 13,125 seconds of initial admission wait. Three renderer cores and the font pack were verified earlier, while optimized Energy and Stdio output and the candidate remain pending. [Native harness](outbox-v1-journal-chromium.md) [Release status](production-readiness-current.md)
