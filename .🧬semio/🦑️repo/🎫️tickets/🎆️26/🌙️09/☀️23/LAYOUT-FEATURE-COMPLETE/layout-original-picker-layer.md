# Original image picker placement layer

**Place Image** now uses the Blueprint's **Frame Placement Layer**. The picker reads the initiating window's typed settings and scans its page and layers in funded turns, advancing at most one candidate per turn. The issued intent carries the captured page and layer ordinal. Positive values are one-based. Layer word zero means create the first layer on a genuinely layerless page. A different page's preference, or a hidden, locked or missing preference, resolves to the first editable local layer. A populated page with no editable local layer refuses placement before opening a file picker.

The original-image worker checks the target in its own funded turn before opening the upload, then resolves the same exact page and eligible layer after the verified committed receipt. The existing document, instance and revision loan fences still apply. The selected Original's data stays with the existing funded picker and upload owner, and cancellation and retirement follow their existing paths. Changing the chooser while a file dialog is open cannot reroute the eventual placement. The **Frame Placement Layer** chooser now covers Draw, Add Frame, Paste, Drop and Place Image.

## Verification

- [Independent Original picker oracle](layout-original-picker-layer-oracle.mjs) passed eight captured-target cases, 11 returned-target cases, and two laws for window changes and document revision changes. Lodash supplied an independent layer-order selection and Ajv independently verified target words. The source checks include the bounds and editability gate, pre-upload validation, revision custody and committed receipt branch. Run `20261227T133204691Z-17935-n3cjkx`.
- The retained ingress and original authoring oracles and all three SQLite descriptor tests passed in the same verification batch. Tree-sitter parsed the changed Rust sources. Native compilation and execution and Chromium file picker verification remain pending for the next live build. The sealed replay received no changes.
- Mounted native selectors
  - `semio-s-artifact-layout-layout-editor::image_picker::tests::original_picker_captures_one_eligible_layer_from_each_neutral_case`
  - `semio-s-artifact-layout-layout-editor::image_picker::tests::retained_image_picker_emits_exact_document_bound_intent`
  - `semio-s-artifact-layout-layout-editor::reserved_import_job::committed_image::tests::original_picker_revalidates_exact_page_layer_and_creation_sentinel`
  - `semio-s-artifact-layout-layout-editor::reserved_import_job::committed_image::tests::places_the_committed_hash_with_original_pixels_and_fitted_frame`

## Chromium acceptance

1. Open a Blank Layout in Blueprint. Use `[id="layout-play-inspector.patchPage.addLayer.input"]:visible` twice, then choose the later layer with `#layout-authoring-layer:visible` and confirm `data-published-value="layer:<id>"`.
2. From the palette select `[data-command-item-id="command.app.layout.s.layout.layout@1/*#editor.pickImage"]:visible` (**Place Image**), and supply a small PNG through the chooser. Inspect the new frame's layer ID and the original metadata in the resulting layout. The selected layer should own the new frame and the stored link should reference the committed Original.
3. Repeat with the target hidden or locked to verify fallback. To test capture, delay the chooser's return and select Automatic through another control while keeping the document revision unchanged. Complete the original chooser and verify it still uses the issuing destination. For a revision change, repeat with a document edit before returning the selected file. Expect revision refusal and no new frame.

The [automated Chromium journey](pages-original-picker-layer.mjs) opens Blank Layout, adds an editable layer, starts Place Image there, switches the chooser to Automatic while the file dialog is pending, then supplies a Sharp-generated PNG. Public Export JSON must show the exact selected layer, the frame's layer membership, and the independent BLAKE3 of the input bytes. Run it twice on the next live package with `repo capacity run --memory=1536 --cpu=1 -- repo tools exec --light --language=en bun -- <journey> <pages-folder> <en|de>`. Syntax passed in `20261227T134438858Z-64340-1mz4rp`. Browser execution is pending the live guest.
