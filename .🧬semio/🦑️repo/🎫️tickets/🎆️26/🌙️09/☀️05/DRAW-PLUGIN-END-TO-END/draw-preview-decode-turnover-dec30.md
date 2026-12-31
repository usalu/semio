# Draw preview replacement while image decodes retire

Replacing a Draw scene previously left cancelled image decodes occupying all preview slots until the browser settled their promises. The renderer now returns each slot when the source is removed, starts the replacements immediately, and ignores late completions from the cancelled image objects. The active queue still admits at most four previews at a time. This covers switching drawings and other changes that retire raster sources.

The neutral regression holds four cancelled decodes, replaces the scene with five pictures, and verifies that the first four replacements start immediately. It then completes all old decodes and proves that none paints or opens another slot. Completing one live decode paints the first replacement and starts the fifth. The original source-ownership fixture was updated only for the earlier start of the queued replacement; its cancelled source still completes late without publishing.

The regression reproduced an empty replacement queue in `20261230T160638728Z-7773-5jhayh`. The current Canvas2d suite passed 64 tests and 336 assertions in `20261230T160735484Z-24568-vsectj`. The mounted startup, layer boundary, and original demand suites passed 16 tests in `20261230T160657599Z-13322-c0yypk`.

At 16:07 UTC the two production jobs still awaited host recovery, with staging, browser verification, and Pages promotion waiting on the same live runs. The Rust scene check still awaited a Cargo lane, and repository cleanup was scanning oversized ignored files.
