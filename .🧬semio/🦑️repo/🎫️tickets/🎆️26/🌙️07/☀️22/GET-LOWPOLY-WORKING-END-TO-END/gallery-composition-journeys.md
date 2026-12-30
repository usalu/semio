# Gallery composition journeys

`journeys/gallery-compositions.ts` registers six menu, native text and archive journeys for Forest Pavilion and Market Square, plus three catalogue insertion and history journeys for those scenes and House. Run each in both locales against the candidate site with `lowpoly-journeys.ts --site=<site> --run-id=<id> --lang=<en|de> --only=<journeys>`. The harness discovers the module automatically.

The runner's `--list` passes and registers all nine. Browser execution is pending the candidate build and browser gate. Text group parsing, archive behavior, renderer receipt completeness and exact round-trip assertions have not yet been confirmed against a live browser.

`catalogue-all-examples` is the release journey for inserting all eight drawable entries in one editor session. It opens each localized gallery source, inserts that source into a four-object Tree document through the catalogue, compares mesh data, transforms and paint, and undoes the insertion before proceeding. Its peak is 47 objects; execute in both locales. Its browser result is pending.

The earlier `r4` concrete forest archive journey timed out waiting for the command palette input after focusing the model and pressing ControlOrMeta+P. The established CAD archive browser journey first blurs the active element and focuses the body, then invokes Meta+P on macOS or Control+P elsewhere; the new archive journey uses that established focus sequence. This is an evidence-based hypothesis, not a confirmed fix.
