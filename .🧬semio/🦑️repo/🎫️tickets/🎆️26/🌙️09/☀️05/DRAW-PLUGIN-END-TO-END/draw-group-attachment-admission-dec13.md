# Draw Group Attachment Admission and Coordinator Convergence

The guarded presentation candidate puts the full group attachment demand behind one reservation on the issuing GPU device. Live and offscreen contexts which clone a device share that ledger. A present cursor owns its group stack, depth targets, and packed backdrop through command submission and cancellation. The cursor retires one attachment owner at a time. The charge follows the submitting queue until completion. Waiting frames hold no partial GPU reservation.

| Candidate | Scope | SHA-256 |
| --- | --- | --- |
| [Device attachment ledger](🗑️generated/wgpu-attachment-memory-dec13.zip) | Three paths. Immutable device capacity and reservation transfer to queue-retired ownership. | `b5db9f3002ffbb815efdf000a1b0c2fcdaa096b8f4f3d6b8f4ec21b8a062b3d5` |
| [Prepared group builder](🗑️generated/wgpu-prepared-group-builder-dec13.zip) | Six paths. Measures group depth, extents and copy demand during the existing incremental frame scan. The cursor stores at most 255 begin-layer indices. | See [builder report](wgpu-prepared-group-builder-dec13.md). |
| [Reconciled frame ingress](🗑️generated/wgpu-group-cut-frame-ingress-reconciled-dec13.zip) | Four paths. Captures the device extent and grant when the frame is admitted and carries it through deferred preparation. | `73773bf2651e8d283d101c6343332f9c2e00fd610bd8b891e3c581a29a0a4f99` |
| [Prepared presentation](🗑️generated/wgpu-group-attachment-presentation-dec13.zip) | Nine paths. Performs allocation preflight, owns attachments on the cursor, selects the actual group parent and submits the cropped WebGPU compositor. | `d1ed2ecaed9b4a77848e1a1624791bbb928138ba3174864c1ae1197eb19ce76f` |

## Verification

- Four native tests and a 23-step SQLite 3.50.4 oracle passed for the exact staged device ledger in reservation `20261213T022542882Z-52477-tf020l`. Independent device capacity, eight racing clones, lease retirement, and retry after completion were exercised with a controllable queue.
- Three native tests passed in reservation `20261213T024259778Z-66043-59mlx1`. A 1,688-byte bundle admitted on a 2,000-byte device; a competing bundle waited without allocating, malformed packets charged zero, retirement kept the charge until completion, and both frame constructor paths moved the same owned input. Harness SHA-256 `73178ef4695e58ae16e2cb61a19a501424e8d94e2392d5b4760f73a8e5d550cb`. GPU calls in this harness use a test double.
- All nine final presentation source files passed the pinned nightly Rust parser in reservation `20261213T024229088Z-65638-psj7m6`. The [previous shader run](draw-wgpu-group-compositor-verification-dec13.md) independently compared the exact WGSL with Chromium Canvas pixels across blend modes and formats.
- All 22 guarded bases matched the [coordinator capture](🗑️generated/wgpu-group-presentation-peer-dec13.zip) through 93,743 replayed journal events. One local frame-job test used an older function signature. The reconciled stage preserves the coordinator's current test behavior, and the capture retains the original local bytes. Shared source files and the retired replica daemon were untouched.

## Remaining checks

A source-matched full build and a real GPU run of the assembled renderer remain open. The [build-route recheck](draw-build-route-recheck-dec13-now.md) found no ready fleet execution route and a local disk admission shortfall. No signed Draw artifact was updated. The candidate exposes an explicit trusted host grant. Native and browser roots still need to supply that grant, and export packet preparation must use the offscreen cut. The [scene executor verification](wgpu-group-scene-executor-dec13.md) uses a test double. Actual retained scene insertion and image upload need the same atomic ownership boundary before publication.

The fleet worker memory issue is tracked in the separate [coordinator convergence](worker-memory-coordinator-convergence-dec13.md) and [physical-witness verification](worker-memory-physical-witness-gate-dec13.md). The guarded learning change records measured worker-tree peaks on cancellation. Deployment and verification across workers are still open.
