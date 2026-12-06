# Signed Map Frame Acceptance

The signed shell acceptance now checks the Editor and Viewer canvas with the existing bounded PNG pixel-diversity rule in every flow, including full shell-first, regardless of optional screenshot flags. Blank frames, screenshot failures, and undecodable PNGs emit the existing map-frame-unavailable diagnostic and fail the run. Optional screenshots are stored only after the corresponding canvas passes.

A neutral Editor/Viewer fixture uses real PNG encoding and SQLite as an independent comparison; it tests blank, painted and unreadable frames. A TypeScript syntax-tree check verifies both real flow calls are outside optional branches. The suite passed 2 tests and 16 assertions. No signed product build was run.

The current Map inspector exposes position count and selected feature ID/kind but not the added label or longitude/latitude. The map host renders labels on canvas and exposes a label in a pointer-dependent hover popup; there is no stable public DOM descriptor or coordinates to assert without inventing positioning assumptions. The existing document ID, add/undo/redo, reopened count and saved history checks remain.
