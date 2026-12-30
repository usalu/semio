# Page resource lifetime, 28 December 2026

## Findings and changes

- The pending-picture registry retained a global set of claimed layer identifiers indefinitely. It also kept a later document's placeholder visible if that document reused an identifier. Live and bundle now use the already-existing per-document pending-entry baselines. A language-independent fixture fails before the change and passes after it; all nine pending-picture tests pass in each tree, including the Sharp image-size oracle.
- Transform previews retained decoded `ImageBitmap`s and lifted canvases, and abandoned late decodes after abort without closing them. Live and bundle now own previews per effect, close pictures and reset canvas storage on replacement or unmount, and release late or failed work. Five ownership cases pass in each tree; four existing transform and gl-matrix oracle cases pass in live. These objects can be full image size. Their contribution to a browser process peak has not been measured.
- Paint asset parsing and resolution held up to eight global scene revisions in each cache, including large inline base64 data, beyond document close. Live and bundle now retain at most one oversized current revision per cache, otherwise share a 4,194,304-character budget, and clear both when the last mounted paint surface closes. The caches remain shared while another surface is open. Separate live and bundle lifetime tests cover reuse, replacement and close for large parsed and resolved scenes; the Sharp-backed transport suite passes. A mounted live test confirms two surfaces hold the cache until the last closes. The mounted test reports jsdom canvas warnings and does not render real pixels.

## Open performance and measurement questions

The cache policy bounds stale revisions rather than absolute bytes: one active revision may exceed the budget. Its memory and interactive performance need measurement. No new browser process was launched during compilation. The previous Chromium process-tree ceiling of 3,850 MB is an observed peak, not attribution to these particular resources; remeasure memory and latency after a new build.

The host frees its raster session, cancels its frame scheduler and disconnects its resize observer on unmount. The pixel editing sampler closes its decoded bitmap in `finally`. Pending pictures close their bitmaps on explicit drop and stale decode; retirement without another mounted surface remains dependent on the import settlement path and was not proven for a permanently stuck operation.
