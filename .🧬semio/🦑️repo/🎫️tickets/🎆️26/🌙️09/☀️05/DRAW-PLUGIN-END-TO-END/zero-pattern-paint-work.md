# Zero-opacity pattern paint work

The active Canvas2d painter previously constructed a CanvasPattern and Path2D and issued a draw even for an authored pattern opacity of zero. The neutral `pattern-zero.json` fixture reproduced one unnecessary pattern creation in `20270101T164822308Z-36210-d9kuv1`. This work occurs on a fresh repaint even though normal source-over compositing cannot change the image.

`Canvas2dHost/🎨️paint/🟦️.ts` now skips zero-opacity pattern fill and stroke work for normal-blend layers. Non-normal blend modes and ink overrides retain their original rendering path. This includes the case where a transparent source has destination-in mask semantics. Existing alpha-zero draw-call tests were adjusted to assert no draw; nonzero opacity assertions remain.

The focused @napi-rs/canvas test compares exact output to independently issued direct Canvas commands for transparent and visible fills/strokes and transparent destination-in fill/stroke masks (`20270101T165102793Z-86707-9s25fv`). Related tests passed four cases across three files (`20270101T165030056Z-76870-fkh40o`), and the established painter Vitest suite passed 25 (`20270101T165014198Z-71563-n6j5ei`).

The actual bundled painter in system Chrome produced zero CanvasPattern/Path2D constructions for zero-opacity normal fills and strokes, retained one of each for visible paints and both mask controls, and matched independent direct Canvas pixels exactly (`20270101T165053472Z-83602-sid528`). These are resource-construction counts, not a timing benchmark or full Draw journey. Pinned Playwright Chromium was unavailable; system Chrome was selected without installing a browser. No native build was started.
