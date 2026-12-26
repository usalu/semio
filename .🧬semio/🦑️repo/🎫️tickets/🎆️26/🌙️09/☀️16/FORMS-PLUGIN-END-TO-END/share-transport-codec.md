# Share transport codec

The share link reads and emits the same literal JSON definition as the Forms JSON codec. Prefills use decoded intrinsic values. The shared fixture covers step and question conditions, expression, default, extension parameters, and score; TypeScript compares intrinsic values and checks the emitted payload with Ajv. Rust already reads the shared fixture in its sharing test.

The focused Bun suite first reported 17 passes and 3 failures for literal decoding and prefills; after the fix it passed. Rust parity execution was not attempted locally because the shared host has limited disk and capacity; the existing Rust fixture test includes the added vector.

The focused sharing TypeScript configuration passed (`20261226T152105502Z-29393-1jy4fy`). The final Bun run passed 20 tests (`20261226T152052519Z-28135-3kobtw`).
