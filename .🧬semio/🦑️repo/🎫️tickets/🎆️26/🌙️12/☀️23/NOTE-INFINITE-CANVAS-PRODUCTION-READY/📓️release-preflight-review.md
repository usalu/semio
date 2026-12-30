# Release qualification preflight

Static inspection: the release journey driver validates all required names before launching browsers and requires the exact release URL and release-profile site identity. The large-asset regression archive exists (1,703,306 bytes). Release capture exists, but its success, freshness and native emitter receipt were not evaluated. As inspected, `🗑️generated/site/site-release.json` and `🗑️generated/browser-matrix-release.json` are absent; publication requires a built release and matching Chromium, Firefox and WebKit matrix results. The release gate also requires a passing, fault-free report for every listed journey bound to the exact artifact and URL.

Low-memory preflight: run the journey driver with `--list` through repo’s managed Node tool to verify imports and registered names, then compare that list to `releaseJourneys`; it does not fetch or start a browser. This was not executed in this review. Running the actual journeys requires the release server and browser resources.

## Follow-up

`publish` checks journey and browser-matrix evidence only; it neither reads `cold-editor-transfer-release.json` nor validates its artifact, transfer bytes or failures. The cold probe itself checks identity before and after and writes a profile-specific receipt, but defaults to port 6082; a current release measurement is therefore not a publication predicate. Prototype measured first block at 1.45 seconds; the cold probe allows 30 seconds for navigation, then 30 seconds for the first block and 10 seconds for network idle. Those timings do not establish that any deadline is too short for release.

Stage accepts `--emitter-capture` and validates a captured executable digest, or uses `SEMIO_DESCRIPTOR_EMITTER` / the prototype tools path without a capture. It still compares the native descriptor with the module and checks release source freshness. No emitter binary was found in the inspected products tree; the actual fallback path and any external override were not proven. A stage preflight cannot establish success without a current WASM and emitter.
