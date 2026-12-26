# Shooting browser smoke and release audit

## Current evidence

The Shooting route test (`✏️s/🧑‍💻dev/🧩️catalog/🧪️tests/🎥️shooting-route/🟦️.ts`) checks manifest parsing against TOML, validates contribution schema, checks source AST wiring and transpilation. It does not launch a browser or exercise import, preview or exported bytes. Numerous Shooting Rust unit, contract and fixture tests exist, but their presence does not establish a browser end-to-end pass.

Current SVG extraction (`🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖼️IconRenderHost/🎯️targets/🧊️wgpu/📤️export/📐️svg/🧱️model/🦀️.rs`, lines 212–233) rejects assets without mesh indices or edges before reading projected analytic curves. Thus an analytic-only asset is rejected even with a valid projected curve payload. Supporting that case also requires valid bounds. This is a source finding; no execution was performed for it.

The local Pages checkout `/Users/ueli/Documents/3d-to-2d.semio-tech.com` contains a previous generated package. Its freshness is not established; the site owner is preparing the current package. Computer-use browser discovery on this host returned no available browser. Therefore no runtime or visual pass is claimed.

## Release smoke recipe

Run against the freshly generated package on its actual deployment path and record build identity, browser and OS. Use a disposable public 3D fixture with known asymmetry and expected bounds; retain its source and independently inspect output in a separate viewer.

1. Load the app with an empty browser profile; verify the editor becomes interactive, the visible language is explicitly chosen, and all controls are named and keyboard reachable.
2. Import the fixture through the real file picker. Confirm progress or an actionable error, then confirm recognizable nonempty geometry in the scene. Orbit, zoom, adjust transform and camera; verify the preview changes without freezing and the orientation matches the fixture.
3. Create and select a shot, change scene lighting, shape and output dimensions, then verify the icon preview reflects each change. Save and reopen the document and check the same asset, shot and camera are restored.
4. Export SVG, PNG and PDF where offered. Open each in independent software; verify nonempty geometry, orientation, dimensions, clipping, transparency and visual correspondence to preview. Inspect SVG with an independent XML parser, PNG with an independent image decoder, and PDF with an independent PDF renderer. Include an analytic-curve-only input and a mesh with hidden edges and occlusion where supported.
5. Export multiple shots, observe progress, cancel mid-work, and verify no later downloads appear for the cancelled batch. Check an invalid file, missing asset and oversized file yield actionable errors and allow retry. Repeat keyboard-only, at narrow viewport, and in English and German.
6. Repeat in supported browser/OS combinations and check responsiveness on a representative large model. Record failures, timings, screenshots and exact fixture identities under the ticket; generated outputs belong under its generated folder and are removed after the ticket.

This recipe is an unexecuted acceptance plan, not evidence that these features currently work. PDF availability must be established in the current UI before claiming that format is supported.

## Existing package execution, 2026-12-26

Served the pre-existing Pages checkout at localhost and ran headless installed Chrome through Playwright with the packaged placeholder GLB. The page returned 200, showed one scene canvas and the default icon, and reported no console, page or failed-request errors. The file picker accepted the GLB and the UI reported browser-local persistence. A screenshot showed a spherical scene and icon. Export Active Shot produced a 6,881-byte SVG; Python standard-library XML parsing found a 256×256 viewBox and two nonempty paths. Export as PDF produced 7,797 bytes beginning `%PDF-1.7`; PDF content was not independently rendered. Selecting PNG in Icon window options and exporting produced a 4,644-byte 256×256 PNG; Chromium independently decoded 9,664 nontransparent pixels and 14 distinct RGBA colors. These are limited smoke observations of the earlier generated package and a simple placeholder, not a fidelity, current-build, multi-platform or comprehensive acceptance pass.

The reusable browser script is `browser-smoke.ts`; it requires a local HTTP server on port 18743 serving the Pages checkout and installed Chrome on macOS. It imports the placeholder, selects PNG and checks decoded pixel counts.

## Imported asset follow-up

Import of the bundled hexagonal-cut concrete forest GLB returned a visible request-size error; the asset list retained only Base. A second attempt with the 2,376-byte bundled balcony collider reported no error but, after five seconds, Artifact listed only Base as active. No output comparison or reload persistence was established. These observations concern the earlier Pages package and do not establish the failure mechanism.
