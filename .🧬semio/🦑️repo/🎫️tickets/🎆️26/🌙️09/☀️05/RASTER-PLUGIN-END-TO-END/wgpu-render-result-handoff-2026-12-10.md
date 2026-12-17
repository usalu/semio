# WGPU Render Result Handoff

Held run `20261210T084727588Z-4198-fjw8f7` observed the actual typed-operation download page for operation 320 on a Composite render turn. The prior surface-render path accepted its submitted and patch-acceptance turns through `leftoverFriendlyEffects` without the typed result scanner, leaving the page unacknowledged. The independent archive workflow also observed a lane 0 result on a render turn.

The render driver scans every submitted and accepted turn through `WgpuTypedOperationDrive`, carries every resulting page acknowledgement to the existing standing drain even on the error path, forwards caller-answering frames to the normal outcome broadcast, and places uncorrelated progress under the same policy as the standing drain. Its neutral fixture has a SQLite oracle. The targeted test failed on zero acknowledgements before the edit (`20261210T084934533Z-10421-icizfn`); afterward the entire existing owner suite passed 34 tests (`20261210T085023890Z-13804-4384mu`), and the added download/lane-0 and acceptance-failure cases passed `20261210T085445428Z-31889-yxe6f7` and `20261210T085504264Z-33158-ges405`.

The real fixed-worker run `20261210T085249564Z-24068-xziyue` reached the typed page scan but has not yet shown a subsequent acknowledgement or download. The scan invokes the download router before recording acknowledgements. The router decodes lane 9 as the four-element JSON metadata tuple emitted by the Rust publication source; an exception there would explain the observed missing acknowledgement. The current trace does not show the actual exception or payload and therefore does not establish a metadata mismatch.

Frame worker generation used the existing `generateFrameWorker` owner (`20261210T085230507Z-22538-godzuz`) after the declared task runner encountered live source churn; browser boot used `renderBrowserBoot` (`20261210T085313983Z-25699-qm3lvy`). The original owner checks re-rendered and matched both files in `20261210T085322864Z-26274-i9znjw`. Frame worker SHA-256 `d6d6c9c33da8625cf9596b1b64d94e269fb2bedc0ca72f30abbee8f7e82f3530`; browser boot SHA-256 `6a01aea69e1f96ff075276b594223e72feac2e07e543af0f4d312dec6ddb38fe`.

## Corrected Probe and Final Outputs

The later missing-ACK signal in `20261210T085249564Z-24068-xziyue` was caused by the passive witness itself: it referenced an undefined variable immediately after the router consumed valid metadata `["image.png","image/png","base64",1400584]`. It is not evidence that the production download router refused that metadata.

The final source removed an unnecessary optional broadcast guard and passed the full owner suite, 35 tests and 228 assertions, in `20261210T085604603Z-37334-3vn6j7`. Final frame worker generation and exact freshness check passed `20261210T085535621Z-35256-6e9lk1`; SHA-256 `839844eedc9a06801ec3d1d000ea398d97a03f6472b3334a607746d0bcd0ee6b`. The browser boot freshness check remained green `20261210T085553785Z-36600-xu1mnr`.

The corrected live witness `20261210T085527902Z-34698-66uboc` observed operation 320 download-page custody, its download completion, and browser delivery; the browser-saved PNG decoded through Sharp and the workflow advanced to the real Import PNG step. The full uninstrumented carrier and pixel result remains pending.
