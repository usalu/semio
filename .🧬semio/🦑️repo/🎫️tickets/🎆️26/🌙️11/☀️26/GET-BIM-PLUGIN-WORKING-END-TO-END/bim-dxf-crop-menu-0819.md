# BIM sheet DXF, Section picks and Plan menu

## Sheet DXF

The [six-file DXF layer](bim-sheet-dxf-underlays-fragment-0818.json) projects visible vector underlays into the placed view, clips them to its paper window and writes them beneath the model linework on a dedicated layer. It uses the same visibility, transform, colour and dash inputs as the existing sheet renderers. Mounted export decodes at most four reference units per step, so the existing progress and cancellation path also covers underlay decoding. The R12 output uses the existing colour palette and dashed linetype. The editor reports in English or German when an image underlay is omitted.

The [focused DXF check](bim-sheet-dxf-underlays-check.mjs) compiled the exact staged Rust clipping and entity methods with minimal local type stubs. The crossing, disjoint and closed geometry cases matched Three.js in 20261230T081735840Z-70003-9eeof6. Native tests for the actual parser and the reference chunk cursor are staged and still need to run. The final DXF document encoding remains a single step, as before. No new Cargo dependency was required.

## Interaction

[Section and elevation crop](bim-section-crop-fix-0811.md) clips synthetic room and opening targets before picking and highlighting, preserving the existing tolerance around the visible outline. Independent polygon intersection and schema checks passed. The full native picking fixture remains unrun.

[The Plan context-menu layer](bim-plan-menu-evidence.md) updates the framework fit-selection row from that canvas's retained layers. Two tests with 19 assertions, including the actual React context menu controller in JSDOM, passed. Keyboard focus and guest callbacks remain intact when the selected highlight arrives. The interval before the canvas receives a newer highlight can still expose the previous scene. The full Plan workflow needs browser acceptance.

The [empty-model speed gate](bim-empty-speed-gate-0813.md) requires measured preview, draw, drag, edit and undo results. Existing p95 targets and the proof format remain in place. The independent SQLite cases and focused acceptance tests passed. Real browser performance measurements are pending.

## Release state

The exact source draft `🗑️generated/sheet-draft-0819.json` contains 83 paths, 34 guest and 49 host. SHA-256 `d74d8d457e7b27adc3cc9d0329a750c7af0922698d8515945c8f4a751d74e596`. Schema, object digests and TypeScript/JSON syntax passed in 20261230T081851637Z-85757-3a41qd. The seven new crop and DXF Rust files parsed in 20261230T081851637Z-85756-ln63ci. The focused suite passed 161 tests and 526 assertions in 20261230T081851637Z-85755-527t2f.

The native resolver reached item 13/254, WFC bitmap bridge, with terminal **35779** still live. The authenticated request 9500968df46af4688ec1eda1648fe5c5 was raised. Readback **16674**, viewport **53583**, ShellHost **61578** and Chromium smoke **98256** are live. The lock group has yet to publish. The verified Pages descriptor still hashes to `4064e1a5e144c07498fbaa7794eed5c209fbae519c459a2f0e556d3738a1d17a`. Native compilation, real browser acceptance, measured speed and Pages installation remain pending.
