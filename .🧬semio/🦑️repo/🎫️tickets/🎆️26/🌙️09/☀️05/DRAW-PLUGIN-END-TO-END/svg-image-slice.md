# SVG image slice import

The SVG document importer now stores `preserveAspectRatio` slice as an editable source-pixel image crop and keeps the image frame at the original SVG viewport. The full embedded asset remains available for crop reveal; artboard sizing is unchanged. The importer continues to accept the existing literal aspect-ratio syntax and leaves meet and none behavior unchanged.

Shared fixture `📄️document/🧪️tests/🧫️fixtures/🖼️slice.json` covers horizontal and vertical minimum, middle, and maximum alignment. Both Rust and TypeScript unit tests read the fixture. The TypeScript test compares source and projected cropped image pixels with Sharp. The test failed before the importer change and the complete Bun suite passed 112 tests (run 20270101T090124023Z-81915-aoo4h2). Scoped repo limits report no over-limit rows. Native test has not run due to shared native build capacity.

During source inspection, repaired two Rust inherited gradient color call sites: fallback uses a fresh empty color cache, and the gradient loop passes its shared cache, matching the TypeScript implementation. This also fixes the undefined local and argument count mismatch.

The shared fixture checks integer source-pixel crops with identity ancestor transform. The importer composes its existing inherited affine transform with the image viewport translation; transformed/fractional crops have not been independently pixel-verified in this batch. Embedded PNG and JPEG data URLs remain subject to the existing aggregate image-pixel admission limit; external images and other embedding forms are outside this repair. The pre-existing parser restricts alignment and `meet`/`slice` to its supported literal grammar.

Oracle red run: 20270101T085856018Z-89703-kmxgix. Targeted green run: 20270101T090115466Z-69849-ewp5r9. Full importer suite and Sharp oracle: 20270101T090124023Z-81915-aoo4h2. Scoped `repo limits` reported zero over-limit findings.
