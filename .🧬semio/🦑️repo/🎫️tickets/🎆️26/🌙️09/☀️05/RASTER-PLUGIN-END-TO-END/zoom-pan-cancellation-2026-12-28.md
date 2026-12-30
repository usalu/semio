# Zoom pan interruption ownership

ZoomOverlay previously previewed a pan with `ended=false` but discarded its gesture on pointer cancellation, lost capture, or Escape without publishing the camera. Paint2dHost consequently retained its held-camera flag and could ignore subsequent authoritative scene cameras. Blur and unmount also left an active pan unsettled. A second pointer could cancel or replace the owner.

The zoom surface now settles the visible camera once on interruption, blur, or unmount, and ignores foreign pointer cancellation and press while a pointer owns the gesture. A cancelled zoom rectangle remains discarded without a camera change. This preserves the host’s existing pan settlement behavior.

The language-neutral `🔍️zoom/🧪️tests/🔣️cancel.json` drives mounted tests with an independent `gl-matrix` camera calculation. The eight interruption and ownership assertions failed before the change (run `20261228T143347581Z-97263-bkupdd`) and passed after it; a ninth rectangle-cancellation assertion also passes (run `20261228T143546615Z-1304-5069ho`). Existing zoom interaction tests pass, 3/3 (run `20261228T143546583Z-1303-2g9nza`). Tests use JSDOM, not a real browser.

Production: `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost/✍️editing/🔍️zoom/🟦️.tsx`. Tests and fixture are in its `🧪️tests` folder; the ticket-local Vitest config is `zoom-cancel.vitest.config.ts`. Frozen B and Pages were untouched.

The frozen mirror passed the same nine focused mounted checks in `20261228T143712912Z-4126-ra272y`.
