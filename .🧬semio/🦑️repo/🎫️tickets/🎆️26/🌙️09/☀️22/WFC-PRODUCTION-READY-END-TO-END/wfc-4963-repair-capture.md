# WFC 4963 repair capture

Read-only bounded source check `20261228T133446784Z-29472-a4hj68`: retained cut `4963c0e9c079135c48aef9323199ce447350179919aa108142a26c82fc3cc75a` and current live tree matched byte-for-byte on the nine selected repair files, with no change observed during each live read.

- Bitmap views root `9c096ee14569` has both nested public mutation reexports; views manifest `01dc4428422b` has the direct `machine` dependency.
- BRep spline preview `dade3055bd6f` uses `(s0, s1, mut segment)` and curve API `7710a5f7f8eb` returns `(f64, f64, RationalBezier3)`.
- Canvas shape-and-command `b6f8513bd913` gates `replay_into_with` outside wasm32-p2.
- WGPU present leaves `1639a31781bf` and `8e88aadc80c0` match the prior repaired hashes.
- Artifact-editor trait `8b28f97fa3ea` retains fallible `Result<PastePlacement, ClipboardError>`; clipboard declaration `646df28f7a3c` matches the earlier repair audit. The trait hash differs from the earlier audit, but matches this live read and has the required signature.

These are source and structural observations, not a compilation or full dependency-closure proof. Concurrent live edits after the read are not excluded.
