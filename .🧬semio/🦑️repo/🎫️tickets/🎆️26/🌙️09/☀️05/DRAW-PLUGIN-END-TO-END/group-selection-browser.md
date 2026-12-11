# Grouped selection browser scenario

`group-selection-browser.mjs` and its neutral JSON fixture define a fresh-context workflow: import two SVG rectangles, multi-select their tree rows with the platform modifier, group through the published Arrange Selection command, confirm the imported root now contains a group with both original rows, and compare the single PDF export with an independent SVG raster oracle. The scenario exports only after the import and group.

The harness passed `node --check`. It has not yet been run in a browser: browser capacity is reserved for the concurrent pinned-import probe. The multi-select modifier, generated group row locator, and mounted command route need actual browser validation before this is a passing acceptance result.
