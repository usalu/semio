# Process End-to-End Verification, December 6

## Build and artifact receipts

The managed editor WASM target failed while recording a receipt for its artifact in the relocated machine cache. The checkout still held an unrelated directory at the historical cache path, so the former receipt alias could not resolve to the published artifact. A regression test reproduced the refusal against a relocated store without a checkout mount.

Publication now records portable cache paths. Local verification, fleet upload and restore, native host discovery and package binding resolve those paths through the machine-state contract. The original workspace-relative receipt format still identifies task outputs. Tests prove that a stale checkout mirror cannot satisfy a receipt and that a second machine can restore both the bytes and their package link in a different state directory.

Thirty receipt and fleet tests passed, including the independent SHA-256 reference and the producer/consumer round trip. The six-file managed typecheck passed and confirmed the tested inputs matched the live tree.

## Native, TypeScript and Chrome

- The latest complete native Process3D workspace receipt from December 5 reported 525 successful tests across 73 Rust test and documentation groups. It includes the editor cursor and workshop regressions.
- All 11 Process JavaScript acceptance tests and the scoped strict TypeScript gate passed on December 6. The retained-route audit covered all 34 declared routes.
- Playwright launched installed Google Chrome 158.0.8127.37. The retained Process guest rendered and the trusted timeline drag produced the expected order with zero reported browser errors. Process and Robotic assets matched the published bundle and provenance before and after the Chrome run.
- The retained release and the fresh source-cut dev launch are tracked independently. The Chrome cancellation replay passed all 16 steps with zero browser errors. Demo remained rendered after a 60-second delay, Viewer and Editor both mounted, and the final canvas had 80,717 differing pixels at 1440 × 842. Current publication still requires its terminal receipt.

## Repository operations

The repository MCP resource returned 202 goals. The exact existing ticket was already open, and MCP refused an unnecessary reopen. The current native command was built successfully and handled the MCP handshake from its workspace publication. User-wide installation refused the existing executable because it belongs to a different installer.

The request specified Opus, Sonnet and Haiku 5.5 agents. Those models were unavailable in this client, so the coordination and three agents used the available default model. Browser testing switched to Playwright with the Chrome channel after the user requested Chrome.

A live verification witness read the relocated seven-file WASM package directly and verified its portable receipt. Both signed Linux and Windows dispatch attempts reported no fleet. The local runs continue.

The strict Chrome Concrete Forest route confirmed seven mounted steps, 14.0896 m³ of volume and rendered geometry before and after the role handoff. Chrome tutorial recording passed all 12 steps for Editor and Viewer. The fresh source cut completed its attestation, and overlay validation found two ignored, orphaned tool staging links into the pre-relocation cache. The links were confirmed untracked and dangling. Removing those exact local links allowed a new canonical retry while preserving the general overlay escape check.

The managed native cancellation test passed all five focused regressions on its pinned source. Chrome reproduced and then verified the shared role handoff fix against the retained guest and updated frontend. Both selecting Viewer during a successful load and cancelling while Viewer is queued preserve the actual settled archive with zero browser errors. The fresh source-cut run reached descriptor validation. The installed descriptor had a verified stale Cargo-home origin after relocation. The normal managed dev route is exercising the descriptor-origin repair.

The managed normal dev route rebuilt the stale descriptor. The next preflight found one private Stdio library whose WASI intermediates reached 260 UTF-16 units. That library now has a compact Rust target name with the original package identity. The relocated path tests passed and the managed normal dev route restarted with hot reload disabled before the fresh Chrome run.

## Fresh Process Publication

The normal dev target completed and published the fresh Process component on macOS. Run `wcMxrTa` recorded 1,037 compiled units and 11 stage runs in 4,330 seconds, with zero stage failures. It used the locked WASI prototype graph and the current build accepted 980 source selections covering 8,074 files. The raw WASM SHA-256 is `5d40c30c9bb5a947b84eb5dcb6913b5606f57564033487a0fc869d3fd9d98c92` over 305,631,763 bytes. Source identity is `68f44729656910531e79e8e358e8f1aae785880392b022aa3016fefcd66f8fb2`, and provenance SHA-256 is `a20632584d2300e79bbb809b834f3981373ab4306ac855296e792302e15fd503`.

The managed Process browser receipt and local module bytes verified. All nine unused retained folders that conflicted with managed publisher ownership were moved intact to adjacent machine cache. The normal target proceeded to the first extension and reused 44 Cargo units by its three-minute report. Serving and browser acceptance depend on completing the four-extension closure. [Retained cache move](retained-browser-cache-move.md) [Activation verification design](fresh-process-closure-2026-12-06.md)
