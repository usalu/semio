# Inspector layer destination accessibility

The previously authored accessibility fix survives in the live Layout inspector. Both the local layer selector and the inherited frame’s parent-layer selector use the same `choice_row` path. It prefixes each layer title with the localized layer word and its position in the full owner list. Repeated default names therefore appear as **Layer 1** and **Layer 2** in English, with distinct **Ebene** positions in German. Authored custom names remain visible. The selected description uses the same label, and opening a later virtual window preserves full-list numbering.

The action carries the layer’s actual ID along with the page ID, frame ID and the distinct local or parent field. A local frame’s choices come from its page. An inherited frame’s choices come from the parent assigned to that page. Both command branches recheck destination ownership before writing. The shell uses the projected row labels and the row’s existing activation binding.

The existing neutral `layer-choice.json` fixture and mounted inspector test cover English and German, duplicated default names, a custom name, currently selected state, both fields and two virtual offsets. The independent Testing Library/JSDOM witness checked the unique accessible names, focus and exact IDs across all eight combinations using the live label templates. Source checks cover the actual UI choice and command ownership wiring. Invocation `20261227T121412787Z-97177-a3m0w6`. No production source changes were needed for this follow-up.

```sh
repo tools exec --light --language=en node -- '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️23/LAYOUT-FEATURE-COMPLETE/layout-layer-choice-accessibility-oracle.mjs'
```

The existing native fixture and physical browser/assistive technology path remain pending on a build that includes these live sources.

```sh
repo cargo --store=shared --configuration=prototype -- test -p semio-s-artifact-layout-layout-editor-panels frame_layer_choices_with_equal_titles_keep_distinct_names_and_destination_ids
```
