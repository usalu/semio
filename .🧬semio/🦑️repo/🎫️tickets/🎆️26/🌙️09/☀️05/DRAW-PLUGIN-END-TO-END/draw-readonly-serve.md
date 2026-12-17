# Read-Only Draw Serve Control

The ticket-local `draw-readonly-serve.ts` installs a Bun process-local loader that supplies the inventory bytes from the held source tree when the live inventory is imported. It preserves live resolution for dependencies and uses the real Draw Vite config; it does not edit either source tree. Its fail-closed interception count proves the substitution occurred. Other inventory modules pass through unchanged.

A control launch on port 6078 using held tree `/Users/ueli/.lv/o/3f08/c/119fdbd10e38`, `SEMIO_PLUGIN=draw`, `SEMIO_BUILD_MODE=prototype`, and `SEMIO_VITE_CACHE_DIRECTORY=/Users/ueli/Documents/semio/.cache/b/p/m/vite/draw-readonly` started successfully. HTTP GET `/` returned 200, text/html, 4187 bytes. The control process was stopped. This verifies server initialization and HTML only; it does not validate browser Wasm or prove that the existing activation receipt identifies the newly published candidate.

The existing Draw activation receipt has artifact SHA-256 `679d307afec673cd73dda8bbb39b11c62428eacaf3645b6c04b5bd4a6d6994d8` and source content SHA-256 `406b330810b9fbed15bb7ccff384251915179598e68801fad78571411f9fe28e`. Verify these against the candidate using the official publication path before claiming end-to-end success. The control cache is isolated under the required products namespace; Vite may write there.

A second control with `SEMIO_DEV_STALE_COMPONENT_POLICY=serve` returned the hosted component receipt with `wasmSha256` `c47ba98e37a5382c39cba486f4806cfae5cbcfd944d0614e7b679a81df4666c0`. SIGTERM stopped the process; the wrapper reported 143 and the listening port closed. This demonstrates termination, not a graceful exit code.

The shared overlay is `draw-held-inventory.ts`; `draw-held-inventory-preload.ts` installs it using `DRAW_BROWSER_HELD_ROOT`. A Bun preload import test verified the visitor is available, and the refactored server repeated the root and old receipt checks. The overlay uses `SEMIO_WORKSPACE_ROOT` when supplied so registered scripts can run from their own directories.

At 03:16 UTC the restored live inventory had the exact held hash, so the helper bypassed the substitution. The real Vite config served HTTP 200 on port 6079, and the control closed its listening port after termination. The fresh Draw component had not yet published.
