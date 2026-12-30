# Blueprint authoring layer

The Blueprint measures rail exposes **Frame Placement Layer** in English and **Ebene zum Platzieren von Rahmen** in German. Its choices have distinct names based on page layer order. The action carries the displayed page ID and selected layer ID and publishes only to the exact Blueprint's persisted local WindowConfig. Preview has no chooser and refuses the verb. Another Blueprint starts with its own preference. The saved choice is one page-and-layer pair per Blueprint and applies only while showing that page.

Add Frame and ordinary catalogue shape placement resolve an editable explicit choice, then the first visible unlocked local layer. A layerless page uses the existing first-placement layer creation. Pages whose local layers are all hidden or locked refuse placement. Draw pins the resolved destination at pointer down, and the gesture applies only on the same page and document revision. A stale preference displays an explicit unavailable status and the effective Automatic fallback. Set Automatic to clear it. Undo can restore the same layer identity. Explicit Add Layer uses the operation-derived ID so recreating a layer with the same name does not reactivate the deleted layer's preference.

Clipboard Paste, linked drops, ordinary file placement and Place Image use the same local preference. Place Image captures the destination at chooser opening and validates the page revision and exact target when the selected Original returns. The same-authoring-window conditions and API ownership are in [the design](layout-active-authoring-layer-design.md). See the [ingress report](layout-active-layer-ingress.md) and [Original picker verification](layout-original-picker-layer.md).

## Verification

- The Blueprint config shape includes authoringLayerPageId and authoringLayerId in Rust, JSON Schema, GraphQL, protobuf and TypeScript. The mutation bills all three strings. The optional drawLayerId agrees across transient surfaces. Preview config supports neither field.
- The new command is appended to the typed command rows, preserving prior binary ordinals. The action bridge, Blueprint action references, migrated status, retained IDs, retained proof entries and WindowConfig-only publication lane agree.
- The [independent oracle](layout-active-layer-oracle.mjs) passed nine Lodash fallback vectors, distinct English and German targets via JSDOM and Testing Library, GraphQL and protobuf field reads, Ajv Blueprint and Preview separation, and source closure checks (run 20261227T131758667Z-64694-oy28eb).
- The TypeScript window-ownership fixture passed its independent Ajv and fast-json-patch comparisons, including scoped choice and captured Draw target (run 20261227T131758551Z-64696-gfkvbw). All three Bun/SQLite descriptor tests passed (run 20261227T131805009Z-65118-bt6ju9). Tree-sitter parsed 20 touched Rust source files and strict TypeScript checked the two authored transport modules (run 20261227T132031990Z-74285-66swli). The existing Inspector accessibility witness passed after switching to shared numbering.
- Mounted native tests are authored. Their exact Rust selectors are listed below. Native compilation and execution and the Chromium journey are pending for the next live build. A native test-file dry-run found the mounted app test, and it did not resolve the three companion child paths; the companion library actually mounts them through its module graph. No native build was started while the sealed guest used the build lane.

## Native test selectors

- `semio-s-artifact-layout-layout-editor-tests::canvas_gestures::the_blueprint_layer_chooser_routes_add_and_pins_draw`
- `semio-s-artifact-layout-layout-editor-commands-tests::canvas::tests::active_layer_resolution_and_captured_draw_target_follow_reference_cases`
- `semio-s-artifact-layout-layout-editor-commands-tests::modes::edit::windows::blueprint::config::tests::layout_window_ownership_mutations_match_neutral_fixture_and_codecs`
- `semio-s-artifact-layout-layout-editor-commands-tests::patch_document::tests::patch_page_adds_a_layer_and_patch_frame_moves_onto_it`
- `semio-s-artifact-layout-layout-editor-commands-tests::patch_document::tests::typed_editing_vectors_reach_native_layout_state`

## Chromium acceptance

1. Open a Blank Layout in Blueprint. Select the Inspection tab, use `[id="layout-play-inspector.patchPage.addLayer.input"]:visible` twice, and close the tab if it covers the canvas. The exact chooser is `#layout-authoring-layer:visible` with role combobox and the localized name above.
2. Open it with Enter and select the later numbered Layer option using the keyboard. Its portal receives `[id="<aria-controls>"] [role="option"]:visible`. Assert the chooser's `data-published-value` changes to the chosen option's `layer:<id>`. Use the earlier numbered row and repeat by click to verify distinct accessible targets for duplicated names.
3. In the command palette select `[data-command-item-id="command.app.layout.s.layout.layout@1/*#editor.addFrame"]:visible`, keep Rectangle and execute with `[id="command-app.layout.s.layout.layout@1/*#editor.addFrame-execute"]:visible`. Activate Draw Rectangle with its `r` shortcut and drag on `[data-surface-window-kind-id="layout-blueprint"] canvas:not([aria-hidden="true"]):visible`. Inspect the saved layout payload or the selected frame's layer field to verify both new frames use the chosen layer ID.
4. Switch to a second page. The chooser's published value is `automatic` and it never resolves the first page's saved layer ID as an explicit target. Return to the first page to see the explicit choice. Open Preview and assert it has the Page chooser and no visible authoring-layer chooser.
5. On the first page, add and choose an unused layer. Hide it by the Inspector Visible toggle, then add a rectangle and verify its fallback layer. Unhide it to verify the preference can recover. Delete the unused layer, click Add Layer again, and verify the replacement has a new ID and the chooser retains the unavailable status until Automatic or another eligible layer is chosen.
