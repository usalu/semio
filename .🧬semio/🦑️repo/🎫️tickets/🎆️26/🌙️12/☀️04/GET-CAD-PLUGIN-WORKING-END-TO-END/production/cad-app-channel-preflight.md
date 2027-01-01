# CAD app-channel source preflight

The [preflight](preflight-cad-app-channel.mjs) compares the canonical app-channel pin with the renderer and guest declarations. At channel 30 it requires the exact ordered SubmitMediaExport field names on both sides. For a retained checkout it verifies the stated full digest and all five source-file hashes against the managed ledger. This checks source parity before compiler admission. Codec behavior still requires its own tests.

Run the probe with `repo tools exec --light bun -- <probe> .` for live source, or replace `.` with the managed snapshot path and full digest. The frozen cut `cd9e33d84e54` passes with three version-29 declarations and identical five-field commands (`20270101T122610965Z-40136-o7md8k`). Live fails with pin 29, TypeScript 30 and Rust 29. The TypeScript roster includes both window fields, while the Rust roster includes only the added variant (`20270101T122610965Z-40135-wsg3r3`).

All five neutral scenarios pass under Node, including matching 29, matching 30, a pin-only bump, the live divergence and matching 30 constants with an incomplete Rust roster. The fixture compares the source regex parser with a separate delimiter-based parser (`20270101T122610961Z-40137-iakugn`).
