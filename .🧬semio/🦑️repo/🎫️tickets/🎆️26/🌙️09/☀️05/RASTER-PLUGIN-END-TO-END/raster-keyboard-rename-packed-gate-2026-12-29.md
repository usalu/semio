# Packed keyboard layer rename gate

The existing packed roster covers Enter/Space drawing, keyboard layer reorder and deletion, and mouse-driven opacity; it does not exercise inline layer rename. The previously reproduced focus-stealing and stale-pristine rename regressions in `tree-rename-focus-2026-12-28.md` and `tree-rename-pristine-2026-12-28.md` were tested in mounted JSDOM, not against the packed browser.

The opt-in `Keyboard layer rename` scenario imports one opaque fixture, enters the actual Artifact panel and ARIA multi-select tree by Tab and arrow keys, selects the exact image layer and uses F2 to start its labeled inline textbox. Escape cancels a typed draft and returns focus to the same layer; a second F2 and Enter commits a different name and returns focus. It checks the original name, renamed state, Undo and Redo on the same layer and asset IDs. Sharp independently constructs the complete expected transparent-canvas composite, compared byte-for-byte before and after each history operation. The gate uses keyboard events for the interaction under test; the existing test fixture importer and download helper are setup and observation paths.

Neutral inputs and expected name transitions are in `site/raster-keyboard-rename.fixture.json` and `site/raster-keyboard-rename.schema.json`; the test validates with Ajv, executes an independent SQLite state oracle and checks Sharp-produced samples. Gate and pixel oracle: `site/raster-keyboard-rename-gate.ts`, `site/raster-keyboard-rename-oracle.ts`. Test-first failure on the missing oracle: 20261229T160310176Z-24730-1pq2w5. Focused offline green: 2 tests, 12 assertions, 20261229T160431375Z-30511-s8ricw, including explicit opt-in schedule check.

The scenario is absent from both default and full release unless `RASTER_KEYBOARD_RENAME=1`; existing publication gates remain unchanged. After the packed candidate and memory are available, run:

    RASTER_KEYBOARD_RENAME=1 RASTER_SCENARIOS='^Keyboard layer rename$' repo tools exec --light bun -- ./.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END/site/raster-release-browser.ts /absolute/path/to/packed/site

No browser, build or production edit was made. This is a gate awaiting its first real packed run; actual focus behavior, target accessibility, imported pixels and undo semantics remain unverified. It checks the browser React tree and does not establish native Wgpu keyboard access or the independent remote-rename focus-race cases.
