# Package Original Replay and Retained Requests

The document-original wire contract now permits one contiguous scan and one contiguous replay on the same live Hub source. A caller starts the one replay by pulling from offset zero after consuming the complete scan. A single-pass caller can close early. The Hub refuses skipped ranges, repeated ranges within a pass and a third pass. It closes the exact DB payload owner after replay, on cancellation or after its idle deadline. The Store response channel stays live through the first end-of-file and receives an explicit closed response. A zero-byte original emits open followed by close.

The Layout Package coordinator can quote and advance a bounded provider action separately from its scan/ZIP work. It calls Open before acquiring a typed original, Pull before reading missing scan or replay bytes, and Close after the scan or replay no longer holds the source. It scans and releases a duplicate without replaying it. Scope remains the existing original document projection, operation, generation and retained provider identity. Resident fixture sources continue to use their existing paid reads without a provider action. The mounted Package job still requires the live provider and effect completion hookup.

The mounted shell now has an owner-checked Store source opener bound to the current plugin, instance, binding generation, actor URI and exact typed document key. Original Open/Poll/Read/Close guest effects and bounded binary receipts are declared across the kernel, WIT, TypeScript effects and retained Host API. The open carries the exact document ID, link and expected BLAKE3. The shell scheduling bridge and normal owned-job context capability are in progress. Package capture into durable image custody and full hosted Layout candidate receiving remain outstanding.

The actor request registry now shares its existing bounded slots across threads through a read-write lock. Retained replies transfer the original result, then wake after releasing the registry lock. A native regression issues the request on a worker and reenters the actor registry from its completion waker. This registry regression is authored and unrun.

## Verification

- SQLite independently matched six ordered Hub scan/replay/refusal cases in 20261210T162645800Z-86570-zmgm8u.
- SQLite independently matched twelve Layout provider turns, including scan-only duplicate custody and replay of unique sources, in 20261210T163012513Z-31067-kp892r.
- The guest paging receipt corpus passed the independent Node Buffer checks and Ajv validation. See ORIGINAL-GUEST-PAGING.md.
- Verified the specific pending Hub syntax session 97385 was live at 16:33 UTC. Capacity reporting named foreground swap pressure and queued planner/Cargo reservations. Earlier native DB/Hub and mounted React/WGPU processes were still pending. No new Rust or mounted pass is established.
