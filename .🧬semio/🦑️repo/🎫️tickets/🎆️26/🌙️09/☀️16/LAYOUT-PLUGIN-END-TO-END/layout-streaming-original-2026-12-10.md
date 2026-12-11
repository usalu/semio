# Layout original streaming and mounted verification

## Filesystem-backed upload

The Hub document socket continues to accept 16 KiB sequential pages. It keeps payloads through 1 MiB in the established in-memory path and uses the database's filesystem-backed staged ingress above that threshold. The upload offer limit is now 64 MiB. The authenticated check-in verifier uses the same operation limit. Commit still requires the live scope and expected document frontier, and the staged ingress returns the canonical BLAKE3 identity. Cancel can report an infrastructure failure when removing the staging object fails.

The native socket regression submits 1,048,583 bytes through the real request and response path, checks pre-commit visibility, and verifies the returned hash and last seven bytes from the persisted source. Noble BLAKE3 matched the fixture digest in run `20261210T181827591Z-48312-u7erm5`. Pinned rustfmt parsed the Hub sources and tests in `20261210T181947733Z-49485-ko6hul`. SQLite independently matched ten offers, seven page cases, four cancellation cases, and six receipt tags in `20261210T183412161Z-65440-aeum0e`. The current native socket test has no execution verdict.

## React and WGPU

The React shell now captures retained guest requests and sends upload open, poll, page, commit and cancel through the current Store worker. The request keeps the exact mounted plugin, session, worker, space, document and client identity. The Store worker fences the Hub socket, request ID, session and frontier. The current Store worker module passed an isolated run in `20261210T182504856Z-54289-4h3hdu`. The [React port verification script](react-original-upload-port.cjs) exercised the current port and actual Pack framing, matched all six neutral receipt bytes, and passed foreign-owner, paged commit and retirement cases in `20261210T183349410Z-64971-ltovgi`. TypeScript syntax passed. The full OS typecheck was stopped by host swap-exhaustion protection in `20261210T183307138Z-64134-e9yqug` before it emitted diagnostics. The signed direct browser actor needs its own retained, scope-bound ingress and completion because the local plugin handle does not own it.

The WGPU browser renderer accepts a verified original of up to 4 MiB one at a time and downsamples to at most 262,144 pixels. Its cache retains bounded PNG output. The new path covers PNG, JPEG, GIF, and WebP under the existing 2,048-pixel limit per axis. The neutral schema and independent Sharp cases passed. Live browser paint and the WebAssembly build remain unverified. [Renderer evidence](CANVAS-ORIGINAL-SELECTOR.md)

## Runtime status and remaining ownership

- The older pinned WGPU build painted Layout and published a Width-only edit to 8,192 × 4,096 in `20261210T170009477Z-37295-zi2cyo`. It predates the current source.
- The pinned React Package missing-original run `20261210T174920335Z-86095-avgy8z` verified the retained publication and served the pinned files. Chromium started, then the owned service was cancelled. Exit 130 contains no browser verdict.
- The native selection `20261210T173750112Z-63905-9mnp7s` was still live at 18:33 UTC within its build prerequisites. No test receipt exists.
- The LOG backend's internal staged chunk/manifest path passed Rust parsing in `20261210T183327476Z-64501-vbg6tt`. Backend routing and abandoned stage cleanup still need ownership and runtime proof.
- Hosted Package still needs paid source-bound Layout replay through its semantic query. The current actor reaches the typed envelope; the paid initializer requires owned actor, catalog and source admissions.
- Mounted Page Drawing still needs the actual parent-issued selected-child loan and command authority, same-member revision and undo/redo, and export/reopen of the same selected child.
