# Follow-ups after the main delivery (state 2026-12-24, 02:00)

Order: 1 to 4 first, they concern people's data.

1. Shell part B (reload, kept files, closing): stages/shell-reload with OPEN.md; two ways to lose typed text are open; third review, type check and browser run missing. Goes together with 2 and 3.
2. own-actors (undo after a reload): stages/own-actors, reviewed; build job 60, hub law 61.
3. delete-document ("Delete from this device"): stages/delete-document, reviewed; Rust twin in job 60; the two choices in the shell belong to B.
4. Source window: a shared string no cell uses is emptied on save when it was edited or added as text (snapshot/sources `keep_named_strings`, line 136); recalculation on Apply ignores the host's clock and notation.
5. Source window in parts: stages/memory with OPEN.md; afterwards remove the fixed 96 MiB of the guest estimate and raise the limit (measured: 58 MiB at 21,000 cells, 123 MiB at 100,000).
6. Hidden tabs are rendered on every refresh: withdrawn (Source tab stayed empty); hypothesis in compose-1223.md.
7. Archive pages of 4 KiB at opening (about 750 turns at 100,000 cells) need a protocol change.
8. filter-apply is sent twice by the panel; the second one is ignored now, its sender is unknown.
9. xlsx-second: previews, totals, stepped arrays, atomic gestures (with own-actors-gestures), chart sheets, blobs: second/notes/RESUME.md.
10. Save: for XLSX the file is not tied to the revision the save started on (can be newer, never older).
11. Turn the fleet status display on again: `launchctl bootstrap gui/$(id -u) ~/Library/LaunchAgents/tech.semio.fleet.worker-status.plist`.
12. Never land: the four jpg io files of 14:22 in xlsx-next; traces in xlsx-next.
13. Clearing or typing over the first cell of a long filled-down (shared) formula writes the formula out in every row: typing is refused from about 20,000 rows of a long formula, clearing is always admitted and could trap with little memory free. Clean fix: move the shared formula's master instead (stages/memory/OPEN.md).
14. artifact-opening/catalog: two manifest types of live do not match (`workflows`), one new type error, no effect at run time.
15. Never land `TiledMapHost` (live imports a `place-search` module that does not exist yet).
16. WorldTerrainLayer/overlays/contour-label.ts: live imports `declutterTerrainContourLabels` and `terrainContourLabelOccluded`, which nobody wrote (page does not load). We ported both from the Rust overlay (10 of 10 shared cases). At landing: if live has its own by then, live wins and our file leaves the stage.
