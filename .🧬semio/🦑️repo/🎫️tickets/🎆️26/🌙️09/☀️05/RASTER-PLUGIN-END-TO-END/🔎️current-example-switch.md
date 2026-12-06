# Current Raster Example Switch

React’s Example picker first performs on-demand example activation, then dispatches `setActiveExample` with the focused app’s controller and `{exampleId}`. Emblem Study uses `emblem-study`; No example uses the empty string. A subsequent selection aborts the previous activation. Missing session, focused app/program or plugin causes the dispatch callback to return without handoff.

Current Raster validates that existing layers are editable, resolves the exact example, and emits one `LoadDocument { pack, spr }` effect. Unknown IDs and an already matching complete snapshot are no-ops. No example constructs the empty document. The test `emblem_study_switches_with_materialized_media` proves the cold handler produces a load effect; the pack round-trip law checks Demo media. These are source/test witnesses, not proof the held 74eb browser’s host completed its effect.

For the mixed 6084 preview, distinguish listbox interaction, on-demand activation outcome and `openingExample`/`exampleRefused` notice, actual input terminal and emitted load effect, host old-document persistence and load completion, and both scene document IDs. An accepted menu click or picker label alone is insufficient. Earlier 8e38 WGPU success establishes only that historical instance; mixed-host source/guest custody is a separate limitation. No browser or build was run.
