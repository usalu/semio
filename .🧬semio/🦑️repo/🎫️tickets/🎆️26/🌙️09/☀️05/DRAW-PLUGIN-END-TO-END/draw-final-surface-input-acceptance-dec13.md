# Draw Final Surface and Input Acceptance

The staged presenter advances offscreen commands as before and stops before acquiring the platform surface. In the final turn it checks the input witness, acquires the render acknowledgement and raster release reservations, then runs the platform submission inside the checked input callback. A stale input witness, a busy raster reservation, or a failed surface submission leaves the previous input and packet current. After the platform succeeds, the candidate input is promoted, the already-reserved render and raster acknowledgements commit, and the GPU cursor enters its existing incremental retirement.

The staged GPU cursor preserves a successful final surface receipt if the final timing sample loses its clock or reaches the sustained-overrun threshold. These conditions produce diagnostic receipts. The existing pre-submit clock requirement and sustained overrun rejection for unfinished GPU work remain in force.

| Guarded candidate | Scope | SHA-256 |
| --- | --- | --- |
| [Presentation acknowledgement authority](🗑️generated/wgpu-present-commit-authority-dec13.zip) | Six paths for the packet and raster guards, GPU completion receipt, and presenter integration. | `e77027d88f3d3bd178d289e6734e7ea7279bd103b115c3c4074a6574544f1e72` |
| [Final surface and input commit](🗑️generated/wgpu-final-present-input-commit-dec13.zip) | Five paths spanning the final presenter turn, UI engine, shell and chrome ledger. Supersedes the gate and presenter files in the prior archive. | `b644f3a0c8a2f059824ed97ada81ff3706905d675fb3dcabe38fcd09c2a6e737` |

## Verification

- All nine combined Rust files parsed with the pinned nightly. Three native tests used the exact staged reservation methods, timing wrapper and input-check prefix. SQLite 3.50.4 independently checked four surface acceptance cases. Run `20261213T032422815Z-3460-saeent`. Harness SHA-256 `7902ba8fd9fb70d063f3f642b9174c34a9fa06f68d94a0e4dbf3ab3f9fd70778`. The harness uses platform and UI fixtures. It does not execute the linked presenter or exercise OS window behavior.
- All nine guarded bases matched the [coordinator capture](🗑️generated/wgpu-final-present-input-commit-peer-dec13.zip) through 116,087 replayed journal events. No scoped path differed locally. Shared source files and signed artifacts were untouched.
- The [guarded Canvas adapter](canvas-mounted-adapter-dec13.md) provides a typed frame-wide effect aggregate and a retained host entry. The concrete painter still needs bounded input construction and retirement before the adapter can be activated. The [private raster ingress](frame-canvas-raster-ingress-dec13.md) admits one producer at a time into the unpublished prepared input, without putting the grouped frame's batch into the global queue. Its scene-host install call remains open.

The checked input callback is live only in the staged presenter candidate. The existing accessibility and input publication bodies still perform allocations. A linked build is needed to validate type integration, lock behavior and final submission with the actual GPU and input system. Canvas hit and framing payloads still need to reach this commit and retire safely on refusal. The 03:23 build recheck had no ready or idle fleet worker, a remote HTTP 401, no serving sealed graph, and a 13.34 GB local disk admission shortfall. No build submission, worker restart or cache deletion was run.
