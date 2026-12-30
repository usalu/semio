# Surface menu and pointer linkage

Restored `capturePointerIfDownV1` using the existing World3D helper semantics: it tolerates only the browser NotFoundError for an ended pointer. Restored `useWindowSurfaceMenuV1` at the interpreter surface-menu boundary; it captures the window and editor owner, rejects stale asynchronous menu responses after replacement or unmount, and stamps the request with the original window ID. The shell menu failure and fallback behavior remains in `openSurfaceContextMenu`.

The pointer Bun test passed in 20261228T104641635Z-36299-s1qery. The scoped Vitest ownership regression passed in 20261228T104817489Z-38898-4928u3. An earlier unscoped Vitest run included cached copies and failed on the test helper API; the test was corrected and the passing run used the ticket directory as root. The coordinator reports the actual Flow linkage passed in 20261228T104641626Z-36296-2holza.
