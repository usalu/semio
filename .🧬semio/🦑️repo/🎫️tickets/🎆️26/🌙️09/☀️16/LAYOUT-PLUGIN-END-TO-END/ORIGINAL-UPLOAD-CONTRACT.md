# Document Original Upload Contract

The schema defines staged upload Open, Page, Commit and Cancel messages on the authenticated socket. The Store chooses its latest committed server frontier for Open. Page extents are bounded to 16 KiB and decoded with the existing bounded page reader before allocation. The server alone determines the final BLAKE3 hash. Client and server Rust and TypeScript wire variants use client tags 11–14 and server tags 19–23.

Guest WIT and kernel effects use a separate fixed-size receipt codec; retained Host calls share the per-instance revocable epoch. The Store mailbox gives one upload its own bounded response channel and queues cancellation even when the ordinary mailbox is full. Native and browser actors discard queued page and commit messages after disconnect and use the exact request ID when routing responses.

The receipt fixture and its schema passed AJV and an independent JavaScript length/tag oracle. Native compilation, real Hub upload, shell integration, browser round trips and cancellation/reconnect execution remain unverified. These components are in parallel development.
