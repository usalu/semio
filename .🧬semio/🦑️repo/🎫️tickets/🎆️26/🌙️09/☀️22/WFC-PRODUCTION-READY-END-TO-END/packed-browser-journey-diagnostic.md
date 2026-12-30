# Packed browser journey diagnostic

Receipt under test: `c8a4f9a8d3e96a8941a553b479af3ab4f7a1b878e63b8a748a84bd486d58554b`, served from `/Users/ueli/Documents/wfc.semio-tech.com` read-only.

The first packed journey was interrupted after Bitmap English. Its canvas witness expected `data-wfc-trace-layers`, which is injected only by the ticket Vite transform; the packaged site is not transformed. This produced false `input-rendered-before` failures. A second run with `WFC_CANVAS_WITNESS=0` used the actual canvas. Example selection changed the rendered input, change seed and resize output passed, resize input passed, and undo/redo restored and reapplied the corresponding pixels. One earlier change-seed timeout did not recur.

The second run also observed fill start, stable pause, resume, completion, rendered solution, preview retained after dismiss, abort with no writes, retained preview after abort, a changed seed hiding the old solution, and a successful refill. Four progress/step assertions failed because the observer reads only the separate `.progress` node, which was empty, although the visible status showed `Paused · Propagating compatibility (4/10)` and later `Finalized · Complete (10/10)`. The step parser reads only that empty progress field, so it did not actually wait for step advancement. Step and progressive preview remain unverified, not proven broken. The run was interrupted before reload or other locales and variants to release memory for the main capture.

A separate mobile Chromium diagnostic at 390 × 844 loaded the Bitmap route and reached shell ready. The desktop `playground.navbar.fixture` picker was absent from the DOM, explaining the mobile smoke timeout. The visible controls were Menu, Panel, Input, Output, Actions, Utilities and More. Whether example selection is available through another mobile control remains unverified. The diagnostic was interrupted before exploring those controls. `mobile-picker-diagnostic.ts` preserves the probe.


## Harness and accessibility follow-up

The packed journey now defaults to actual canvas pixels, while the development witness and explicit overrides retain their original behavior. The run observer uses a normalized parenthesized status count when the separate progress attributes are absent; Running and Paused with the same count remain identical. Status counts represent phases and may be too coarse to prove an individual step. Fixture cases record the observed English labels, explicit progress precedence, and abort; Ajv validates the fixture against its schema. Nine Bun tests for canvas witness settings and progress semantics pass. The development trace anchor was updated to match the current completion subscription signature.

The WebKit report was made against an earlier package. Current source already has a separately owned tablist, a named drag handle with an image role, and matching visible/accessibility labels on the desktop role switch. The dock accessibility fixture had a schema/data mismatch; it now supplies the intended rule object and includes the prohibited-attribute rule. Its existing axe-backed DOM suite passes eight tests. The role-switch DOM suite passes eleven tests in both locales and layouts with the ticket-local jsdom configuration. The regular `repo test-file` classified that test as plain Bun and failed before assertions because no DOM was present. A successor package still needs browser accessibility verification; these tests do not establish that the older package is fixed.


## Standard test ownership

The scope suite was absent from the renderer React Vitest configuration’s explicit list of colocated test suites, so `repo test-file` classified it as plain Bun and did not provide a DOM. Added the existing suite to that list. A standard `repo test-file --dry-run` now identifies the renderer React Vitest configuration. Its queued full command was cancelled to leave capacity for native work; executing that same configuration through `repo tools exec --light vitest` with the long test level passed all 11 tests. No browser was launched.
