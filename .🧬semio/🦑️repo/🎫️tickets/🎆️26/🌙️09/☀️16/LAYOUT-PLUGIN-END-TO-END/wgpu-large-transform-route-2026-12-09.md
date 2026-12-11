# WGPU Large Sheet and Transform Route

Read-only inspection, 2026-12-09. No build, server or browser was started.

## Current published artifacts

The Layout component exists at .cache/b/p/m/browser/prototype/modules/📏️layout, with receipt sourceTreeDigest 252f2b014ef076a233cd43f4fa614ded8b42ac3aa7d2f213c1143a9fde5dff1a. A WGPU renderer JS and Wasm publication exists at .cache/b/p/m/renderer/513017abe154c7333be5/prototype/wasm. Their presence does not establish a matched current activation: .cache/b/p/m/browser/prototype/runtime contains only react, and runtime/wgpu/layout is absent. No live source identity comparison or server readiness check was performed.

The published-only shortcut layout-published-browser.mjs explicitly chooses React; repo dev playground's --serve-existing is declared only for React or native, not WGPU. Do not treat either as a WGPU reuse route. The WGPU serveWgpuPlayground implementation checks the WGPU activation receipt and runs preparation/activation when absent; with required inputs it also verifies component freshness, fonts, vendor/shard and renderer identity. Thus no verified zero-build WGPU shortcut is established by the individual cached binaries.

## Next executable route after capacity is released

Use the declared owner route: repo run @semio-tech/framework-os-dev:serve-layout-wgpu-prototype --output=stream. It depends on activation, can do substantial work and must not be started concurrently with the memory-reserved React activation. Wait for the WGPU ready listener on 127.0.0.1:6179 and inspect the actual activation/source receipt. A failed or stale publication is not a browser pass.

With that live listener and one Chromium available, run separately through repo tools exec bun, with distinct SEMIO_PROBE_OUT values under this ticket:

- browser-journey.mjs --large-sheet-preview: authors the fixture's 32 rectangles on an 8192 × 4096 page, independently parses the actual SVG, exercises wheel zoom and middle-button pan using WGPU read-only introspection plus stable painted pixels, and checks SVG equality after viewport motion.
- browser-journey.mjs --physical-interactions: runs the complete main journey first, including exports and archive restoration, then hover, translate, uniform resize, rotate and Escape cancellation, comparing native gesture trace with inspector geometry. This is not a focused or quick transform-only driver. The two switches are mutually exclusive. Both use a 600-second overall deadline and Chromium WebGPU flags, and produce generated report.json/console.txt.

The reusable verifyResizeRotateCancel helper in browser-transform-extras.mjs could support a future dedicated transform driver, but it expects a restored selected frame, armed transform utility, inspector controls and read-only WGPU chrome tracing. Merely invoking it without those live UI steps would not be an end-to-end witness.

## Preflight repair command

The action verb is deleteSelection; the fully scoped action is app.layout.s.layout.layout@1/*#editor.deleteSelection. Its declared command is explicitly in_palette: false, so searching the palette cannot find it. The command binds Delete and Backspace; the selected-frame context menu exposes deleteSelection. Its retained handler deletes the frame IDs in the live elements selection. Use a focused Blueprint and a confirmed selected frame, activate the context menu item or keyboard shortcut, then wait for the frame to disappear and the reopened preflight issue list to republish without the missing-asset row. Earlier Delete after export did not establish the necessary focus; the failed palette lookup was expected and is not evidence that the action is unavailable.
