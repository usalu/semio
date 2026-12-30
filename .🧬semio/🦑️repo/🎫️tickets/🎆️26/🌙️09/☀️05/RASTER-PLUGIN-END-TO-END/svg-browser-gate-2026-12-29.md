# SVG packed-browser gate

`site/raster-svg-gate.ts` tests a native chooser and Chromium CDP file drag against a packed Raster site. A neutral SVG fixture describes a supported opaque rectangle and a forbidden external image reference. Sharp independently rasterizes the supported original, and both exported canvases are compared pixel-for-pixel. The refusal check preserves image keys, total layer count, and exported pixels while an intercepted external origin must receive zero requests.

The scenario is explicitly opt-in: set `RASTER_SVG_GATE=1` and select `RASTER_SCENARIOS='SVG chooser and native drop'` when invoking the existing `site/raster-release-browser.ts` runner against the packed proof. The default publication roster is unchanged. The gate expects the existing native chooser and Chromium native CDP drag; it is not a Firefox gate.

Bun parsed both TypeScript sources and Sharp verified all pixels of the supported fixture in run `20261229T204359342Z-29171-t1j7kf`. No browser was started. Replay is still implementing the mounted route and its `import-svg-unsupported` notice; the selector and actual packed behavior require a coordinated browser run against the rebuilt proof.

Replay confirmed the notice is exposed as `data-notice-code`; the gate now waits for the exact `shell.documentTransfer.import-svg-unsupported` code. The refused fixture uses an otherwise supported rectangle with an external `url(...)` fill, exercising the reference policy itself. The packed behavior is still unverified.

## Local gradient extension

The native chooser now imports a 16×12 rectangle filled by a locally defined red-to-blue linear gradient; the native drop retains the solid rectangle. Both routes decode their exact original SVG with Sharp and compare the entire centered PNG export. The fixture stays within the host’s tested local-gradient subset. The Sharp oracle and TypeScript syntax passed in run `20261229T210214466Z-66546-oeel2a`: gradient edge pixels are `[247,0,8,255]` and `[8,0,247,255]`. The external-reference refusal and opt-in roster are unchanged. No browser ran, so packed rendering and potential renderer-specific gradient rounding remain unverified. The expected centered placement follows the existing TIFF chooser gate and the existing CDP file-drop path; it still needs a packed run.
