# Forms POC environment preflight

The POC waits for the current release run, verifies the selected preview/build output, packs a temporary site under the ticket, and then discovers and runs the bilingual Chromium smoke journeys. The default local Playwright browser path is repository-owned. A bounded probe (20261227T094324274Z-99835-k8tmkb) found the suite-resolved Playwright package, the pinned Chromium 1248 executable with execute permission, the Forms logo, React and React DOM package metadata, and the repository license. This is a presence check, not a browser launch or a validation of completed site output.

The static server binds loopback and requests port 0 by default, so it obtains an available ephemeral port rather than assuming a fixed port. Its actual bind and browser launch remain untested. The Chromium configuration defaults to headless and requests Metal/WebGPU on Darwin; SwiftShader is an explicit alternate configuration, not an automatically validated fallback.

The required packed site includes the Forms bridge, guest, descriptor, receipt and core Wasm assets. Those must be checked against the actual completed preview by the existing harness. The preview marker and browser smoke have not yet been verified on the live build. No deterministic first-run failure was established by this static and file-presence preflight.
