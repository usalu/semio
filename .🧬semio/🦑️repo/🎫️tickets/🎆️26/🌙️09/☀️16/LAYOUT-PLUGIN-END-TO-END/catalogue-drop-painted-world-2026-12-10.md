# Catalogue Drop Placement After Framing

React and WGPU originally sent catalogue releases in screen coordinates. Layout mapped releases through its saved camera, which could place a frame away from the visible cursor after viewport framing. The renderer hosts now include the painted world coordinates in the terminal action. React captures the coordinates before awaiting drag-leave dispatch. WGPU derives them from the same resident viewport used by pointer gestures. Layout routes the release through the shared world resolver and leaves the document alone for an incomplete world pair.

The schema admits a complete numeric pair in the action arguments. The opaque drag data goes unchanged to the strict Layout decoder. The [boundary audit](catalogue-drop-boundary-audit.md) found the Drawing viewer is the only other source-level consumer and it ignores these arguments.

## Verification

- AJV checked all 15 neutral catalogue transport rows, including a complete world pair, half-pair and non-numeric coordinate in `20261210T195649971Z-98264-iwfu6g`.
- The [focused source test](catalogue-drop-source-check.cjs) executed the current React hook and actual camera math with simulated hooks. Captured coordinates matched the fixture after the camera changed while drag-leave was pending, and the drop followed drag-leave in `20261210T200014005Z-2885-u6nnf2`.
- The existing isolated Rust harness passed 28 neutral rows and the singular guard in `20261210T200039848Z-3529-nj1ijk`, including three shared drop-world resolver cases. SQLite independently reproduced all three in `20261210T200110065Z-4202-cair1n`.
- The affected TypeScript source and mounted fixture parsed in `20261210T200110061Z-4201-2ps3ln`. Pinned rustfmt parsed affected Layout and WGPU source and tests in `20261210T195927804Z-1819-f66btt`. The current WGPU and Layout integrated Rust tests have no execution verdict.

- The complete mounted React input contract passed all 33 tests in 8.55 seconds in `20261210T200249152Z-6477-ck90ru`. The checks cover painted-world drop placement, framing, and modifier and cancellation behavior. See [the mounted test receipt](canvas-mounted-input-receipt.md).

The [Page Drawing acceptance driver](page-drawing-browser-framing.md) now checks the held preview and committed shape at the actual pointer corners after Zoom to Page. The full current-source browser journey has no verdict.

At 20:08 UTC the fleet doctor `20261210T200817586Z-20827-vme3ba` exited 2 because it could not connect to the cache health endpoint. The latest local sample reported 4,145,025,024 bytes under the 8 GiB lookahead floor. The cache warden had already started reclamation. The exact current product build remains unverified.
