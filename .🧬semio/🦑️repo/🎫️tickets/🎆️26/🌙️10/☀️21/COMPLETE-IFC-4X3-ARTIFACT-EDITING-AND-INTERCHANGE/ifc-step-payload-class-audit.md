# R285 completed worker payload classes

A separate diagnostic worker build `🗑️generated/step-payload-r285-a`, inventory `21b2cd9d367fb99fac0d0432f9ec6f9cf3aa85438c25605b9eb7c4448eae98a8`, preserves R285 parsing and geometry but adds a test-only request mode. It either sends the ordinary combined snapshot/geometry result or sends those two objects as consecutive independent messages, with worker markers and synchronous postMessage duration. This mode is not application wiring or a production protocol.

`ifc-step-payload-class-probe.ts` ran six fresh Chromium 156.0.8078.4 pages in combined, split, split, combined, combined, split order on the exact retained 2,348,837-byte official Infra-Landscaping IFC. Receipt `20261230T004530378Z-75411-6rmddt` passed equality checks on diagnostic JSON representations of both payloads across all six runs. Those digests establish value equivalence under the diagnostic representation, not alias identity equivalence.

| Measure | Combined (three samples) | Split snapshot | Split geometry |
| --- | --- | --- | --- |
| Page first `event.data` access | 60.4, 61.9, 59.0 ms | 48.6, 48.9, 51.6 ms | 10.4, 9.7, 10.7 ms |
| Worker synchronous `postMessage` | 51.1, 112.0, 55.1 ms | 43.8, 41.4, 48.7 ms | 8.8, 10.3, 10.2 ms |
| Maximum rAF gap | 50.0, 33.3, 50.1 ms | 33.3, 33.4, 33.3 ms for the complete split run | Included in split run |

After the timing window, a diagnostic JSON serialization measured snapshot at 14,182,676 UTF-8 bytes and geometry at 5,907,398 bytes. These are JSON sizes with tagged bigint and negative-zero values, not the browser's structured-clone byte size. Iterative unique-node census recorded snapshot 409,312 objects, 65,654 arrays and maximum array length 2,964; geometry 111 objects, 98,948 arrays and maximum array length 3,192. The snapshot dominates materialization in this sample. The values include runtime and host scheduling effects and should not be generalized as a shipping speedup.

The split probe has no ACK/backpressure, bounded nested chunks, complete alias preservation or application-level atomic publication; either of its two messages remains unbounded. It must not be used as a release design. A next bounded test should target the snapshot's nested value and entity tree first, retain all geometry/diagnostic contracts, and verify exact binary64, bigint, strings and aliases before any end-to-end benchmark. See `ifc-step-worker-completion-boundary-audit.md` for the proposed staged, bounded protocol and `ifc-step-r285-phase-trace-audit.md` for the real app trace.
