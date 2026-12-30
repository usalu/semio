# Release pipeline audit

After successful release capture, from the workspace root run:

1. `repo tools exec --light bun -- <ticket>/🐍️stage-note-component.ts release` (default capture: `🗑️generated/wasm/release-capture.json`; use `--capture <path>` if different). It requires capture schema `semio.cargo.capture/v1`, successful exit and matching provenance receipt, explicit `--profile release` in observed Cargo arguments, linked artifact digest and release size bound. Source drift is warned and activation can reject it.
2. `repo tools exec --light bun -- <ticket>/🐍️activate-note-native.ts release`. It selects the release module root and requires a prepared component, a release font pack at the path derived by `fontAssetPublicationRootV1(products, release)/FONT_ASSET`, then publishes release activation and playground-session receipts.
3. `repo tools exec --light node -- --max-old-space-size=2700 --experimental-transform-types <ticket>/🐍️build-note-site.ts build release`. Release writes `🗑️generated/site`; prototype writes `site-prototype`. The wrapper `🌍️site-from-wasm.sh release` runs these three stages but does not compile the WASM.
4. Serve the release directory on 6081 and run all required release journeys against it. A live HTTP probe confirmed the bytes on port 6081 match `🗑️generated/site/index.html`, and the bytes on port 6082 match `🗑️generated/site-prototype/index.html`. Publication checks the release fingerprint and required journey evidence, then copies the site to the Pages checkout.

No stage-file schema mismatch was established by static reading; actual capture and receipt were not inspected, and stage compatibility is unverified until run. The release stage defaults to `release-capture.json`, unlike the prototype wrapper capture `capture.json`.

After serving `🗑️generated/site` at `http://127.0.0.1:6081/`, run both release checks against that URL.

- `SEMIO_PROBE_URL=http://127.0.0.1:6081/ repo tools exec --light bun -- <ticket>/🐍️journeys.mjs --release`
- `SEMIO_PROBE_URL=http://127.0.0.1:6081/ repo tools exec --light bun -- <ticket>/🐍️browser-matrix.mjs`

Then use the managed Node build command above with `publish` instead of `build release`. Its gate compares the verified fingerprint to the bytes being installed, requires the newest passing result from every required journey, and requires complete save and reopen checks from Chromium, Firefox and WebKit. It replaces only the checkout’s managed site inventory. The user owns the subsequent Git commit and push.
