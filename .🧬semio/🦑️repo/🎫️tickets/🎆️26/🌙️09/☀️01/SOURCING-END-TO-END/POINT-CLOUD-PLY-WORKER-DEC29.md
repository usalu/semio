# PLY point preview worker

The point decoder runs in a dedicated module worker on an owned ArrayBuffer. It accepts PLY 1.0 ASCII, little-endian binary and big-endian binary vertex records. It supplies finite Float32 positions, optional linear RGB and rendered-coordinate bounds. It skips topology after the vertex element and allocates only the point attributes plus a bounded scalar buffer. File reads and renderer retirement belong to the separate mounted source owner.

The preview source bound is 200 MiB, aligned with the Sourcing picker. The 1,048,576-vertex ceiling follows the native scene’s decoded-point budget. The worker also bounds header text and ASCII scalar tokens before decoding. It checks declared integer ranges, refuses incomplete bodies or unrepresentable positions, and terminates on completion, failure or cancellation.

Six tests with 29 assertions used the actual Bun worker and Three.js as an independent geometry and color oracle. They covered all three encodings, face-bearing input rendered as points, malformed declarations, invalid byte colors, truncation and the original abort reason. A 100,000-point, 1,500,180-byte in-memory binary fixture took 8.67–31.77 ms in three direct parser runs in Bun. These samples exclude browser transfer, worker startup, GPU work and first paint and vary with the host load.

The worker was not yet mounted when its focused tests passed. The source and renderer integration is tracked separately. No production Pages artifact was emitted.
