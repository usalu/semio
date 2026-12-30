# Forms authoring recheck

## Cross-page duplicate references

Select All Questions gathers question IDs from every page and the duplicate-blocks command sends that selection to the shared edits planner (20261228T142428303Z-17371-th4dwf). Both Rust and TypeScript planners allocate all copied IDs within each page and then process the next page, while keeping the map between pages (20261228T142342684Z-12668-1ir5j2). The map therefore rewrites a later page's reference to a copied earlier question but cannot rewrite the converse. A direct live TypeScript planner reproduction selected an earlier question `a` whose condition refers to later selected `b`; the generated `q-1` still refers to original `b`, while the duplicate of `b` is `q-2` (20261228T142403984Z-14834-xjs4y3). The expression shape is part of the authored model. The same-page rewrite and cross-page retained map show internal-reference remapping intent, but whether a forward dependency is useful in a particular form depends on its answering flow.

Owners: `✏️editor/❓️questions/🧰️edits/🦀️.rs` and `🟦️.ts`. Extend their shared `🧪️tests/🧫️fixtures/🔣️.json` with both directions and multiple pages; `🧪️tests/🟦️.ts` uses fast-json-patch to independently apply edits (20261228T142503108Z-20970-0wcxju). Add a native command or planner law and check unselected external references remain original. Assign every selected ID before rewriting any copy, preserving event order and ID generation. The native twin is source-inspected, not executed.

## Oversized choice label inspector admission

Choice and vector rows use `text_row` directly for stored child labels and values. Unlike scalar rows, those fields do not first test `fits`; `input_row` calls `ui_text_value`, which returns a `ui.fixed-capacity` assembly error above the UI text limit (20261228T142421437Z-16590-easqix, 20261228T142449331Z-19597-ptu1y4, 20261228T142520523Z-22919-lharae). The option window propagates the error (20261228T142514189Z-22142-ieeys9). Playbook options contain unconstrained Strings in their Rust model (20261228T142526909Z-23563-bc54gd). This is a more severe code path than the previously documented clipped scalar-field limitation: an oversized label can prevent the option row from assembling. Exact admission of such imported content and rendered failure are not established without the native/browser run.

Owner: `✏️editor/📌️panels/🔍️inspection/🧱️controls/🦀️.rs`; existing authoring laws are `✏️editor/📌️panels/🔍️inspection/🧪️tests/🔬️authoring/🦀️.rs`. Test boundary-length ASCII and multibyte labels and values, verify full inspector rendering and accessible indication, preserve unedited data, and cover replacement/removal only where the existing action contract can carry the identity safely. Do not silently clip an editable value. No native test was run and no production file was changed during this audit.


### Choice inspector bounded text repair

The inspector now keeps option fields within the fixed UI text and ID limits. Oversized labels use the existing read-only clipping indication; a value too large to carry in a command makes its option read-only. Addressable values whose derived IDs exceed the limit receive an index-based bounded ID. Single/multiple default and score choice controls also guard values and clip display labels. No persisted value is changed by rendering.

The neutral fixture covers ordinary, long ASCII and multibyte labels, addressable values with oversized derived IDs, and unaddressable values. The native law is oversized_choice_text_is_safe_in_the_inspector. The independent Ajv/TextEncoder fixture and byte-bound check passed (20261228T143118604Z-57899-4xlfgk). Tree-sitter parsed both changed Rust files successfully (20261228T143245103Z-61554-x701sc). Native Rust execution and compilation remain pending; no compiler job was started.
